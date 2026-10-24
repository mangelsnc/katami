//! What a data directory may hold, and what it may never hold (ADR 0015).

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use eternia_store::{GeneratedSecret, Heir, NewVaultRequest, Store};

const CREATED: &str = "2026-10-19T00:00:00Z";

fn heirs(n: usize) -> Vec<Heir> {
    (0..n)
        .map(|i| Heir {
            name: format!("Heir {i}"),
            email: format!("heir{i}@example.org"),
            phone: format!("+3460000000{i}"),
        })
        .collect()
}

fn request<'a>(name: &'a str, threshold: u8, heirs: &'a [Heir]) -> NewVaultRequest<'a> {
    NewVaultRequest {
        name,
        threshold,
        heirs,
        created: CREATED,
    }
}

#[test]
fn vault_password_and_k_shares_yield_the_same_data_key() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(5);
    let new = store.create_vault(&request("Legacy", 3, &people)).unwrap();

    let by_password = store
        .open_vault(&new.record.id, new.password.as_str())
        .unwrap();
    assert_eq!(by_password.as_bytes(), new.data_key.as_bytes());

    let quorum: Vec<_> = new.shares[1..4].to_vec();
    assert_eq!(quorum.len(), new.record.threshold as usize);
    for share in &quorum {
        eternia_core::threshold::verify(share).unwrap();
        assert_eq!(share.package, new.record.id);
        assert_eq!(share.split_id, new.record.split_id);
    }
    let by_shares = eternia_core::threshold::combine(&quorum).unwrap();
    assert_eq!(by_shares.as_slice(), new.data_key.as_bytes().as_slice());

    // k - 1 shares must not reconstruct it.
    assert!(eternia_core::threshold::combine(&new.shares[0..2]).is_err());
}

#[test]
fn wrong_password_and_tampered_key_fail_alike() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    let wrong_password = store
        .open_vault(&new.record.id, "WRONG-SECRET-ENTIRELY")
        .unwrap_err();

    let mut tampered = new.record.clone();
    let mut ct = B64.decode(&tampered.wrapped_data_key.ct).unwrap();
    ct[0] ^= 0x01;
    tampered.wrapped_data_key.ct = B64.encode(&ct);
    let altered = eternia_store::unwrap_data_key(&tampered, new.password.as_str()).unwrap_err();

    assert_eq!(wrong_password.to_string(), altered.to_string());
    assert!(matches!(wrong_password, eternia_store::Error::Opaque));
    assert!(matches!(altered, eternia_store::Error::Opaque));
}

#[test]
fn invalid_threshold_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();

    let five = heirs(5);
    assert!(store.create_vault(&request("k below 2", 1, &five)).is_err());
    assert!(store.create_vault(&request("k above n", 6, &five)).is_err());

    let too_many = heirs(256);
    assert!(store
        .create_vault(&request("n above 255", 3, &too_many))
        .is_err());

    // The boundary cases the rejections must not swallow.
    assert!(store.create_vault(&request("k equals 2", 2, &five)).is_ok());
    assert!(store.create_vault(&request("k equals n", 5, &five)).is_ok());
    assert!(store
        .create_vault(&request("n equals 255", 3, &heirs(255)))
        .is_ok());
}

/// Every form a secret could plausibly reach disk in: the characters
/// themselves, their bytes hex-encoded, their bytes base64-encoded, and the
/// characters split across a line break, which is what a pretty-printer or a
/// wrapped text export produces without anyone intending it.
fn forms(secret: &[u8]) -> Vec<Vec<u8>> {
    let hex: String = secret.iter().map(|b| format!("{b:02x}")).collect();
    vec![
        secret.to_vec(),
        hex.clone().into_bytes(),
        hex.to_uppercase().into_bytes(),
        B64.encode(secret).into_bytes(),
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(secret)
            .into_bytes(),
        line_broken(secret),
    ]
}

/// The secret with a newline inserted at its midpoint. A searcher that only
/// looks for the contiguous bytes walks straight past this one.
fn line_broken(secret: &[u8]) -> Vec<u8> {
    let (head, tail) = secret.split_at(secret.len() / 2);
    let mut out = head.to_vec();
    out.push(b'\n');
    out.extend_from_slice(tail);
    out
}

/// The first form is the secret verbatim, and nothing else in `needles`
/// forces that: a lossy derivative of the right length passes both the length
/// and the control checks while letting the secret itself sit on disk unseen.
#[test]
fn raw_needle_is_the_secret_itself() {
    let secret = b"FKAST-ZZZ29-QWERT-MNBVC-HJKLP";
    assert_eq!(forms(secret)[0], secret.to_vec());
}

/// Constraining each form says nothing about which forms are looked for. The
/// searched set has to carry every form the builder produces, for every
/// secret the creation hands back: a search that drops one lets that encoding
/// of the secret sit on disk unseen.
#[test]
fn every_built_form_is_searched_for() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(4);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    let searched: Vec<Vec<u8>> = needles(&new).into_iter().map(|(_, n)| n).collect();
    for (what, bytes) in creation_secrets(&new) {
        for (i, form) in forms(&bytes).into_iter().enumerate() {
            assert!(
                searched.contains(&form),
                "form {i} of the {what} is built but never searched for"
            );
        }
    }
}

/// A form that is derived from the secret, long enough and unlike a control
/// can still be any arbitrary mangling. Each one has to be the encoding its
/// name promises, which is shown by decoding it back to the secret.
#[test]
fn each_form_is_the_encoding_it_claims() {
    let secret = b"FKAST-ZZZ29-QWERT-MNBVC-HJKLP";
    let built = forms(secret);
    assert_eq!(
        built.len(),
        6,
        "a form was added or removed without a check"
    );

    assert_eq!(built[0], secret.to_vec(), "the raw form is not the secret");

    let hex = std::str::from_utf8(&built[1]).expect("the hex form is not text");
    assert_eq!(
        decode_hex(hex),
        secret.to_vec(),
        "the hex form does not parse back"
    );

    let upper = std::str::from_utf8(&built[2]).expect("the upper hex form is not text");
    assert_eq!(
        upper,
        hex.to_uppercase(),
        "the upper hex form is not the hex form upper-cased"
    );
    assert_eq!(decode_hex(upper), secret.to_vec());

    assert_eq!(
        B64.decode(&built[3])
            .expect("the base64 form is not base64"),
        secret.to_vec(),
        "the base64 form does not decode back to the secret"
    );
    assert_eq!(
        base64::engine::general_purpose::URL_SAFE_NO_PAD
            .decode(&built[4])
            .expect("the url-safe form is not url-safe base64"),
        secret.to_vec(),
        "the url-safe base64 form does not decode back to the secret"
    );

    // The line-break form is the secret with exactly one newline spliced in:
    // removing that newline must give the secret back.
    let broken = &built[5];
    assert_eq!(broken.iter().filter(|b| **b == b'\n').count(), 1);
    let rejoined: Vec<u8> = broken.iter().copied().filter(|b| *b != b'\n').collect();
    assert_eq!(
        rejoined,
        secret.to_vec(),
        "the line-break form is not the secret split"
    );
}

/// A secret chosen so the two base64 alphabets disagree on it: the bytes
/// `fb ff bf` encode to `+/+/` under the standard alphabet and `-_-_` under
/// the url-safe one. A secret made only of alphanumerics would leave the two
/// engines indistinguishable, and the mutation swapping them would survive.
const PINNED_SECRET: &[u8] = b"\xfb\xff\xbfLEAK-PROBE\xfb\xff\xbf";

/// Each form of `PINNED_SECRET`, spelled out rather than recomputed.
///
/// Every other guard here is relative — a form against a control, the built
/// set against the searched set — so each one still holds when both sides
/// degenerate together. These literals are the floor: they cannot move with a
/// refactor of `forms`, because nothing in `forms` produced them.
#[test]
fn forms_match_their_literal_encodings() {
    let built = forms(PINNED_SECRET);
    assert_eq!(
        built.len(),
        6,
        "a form was added or removed without a check"
    );

    assert_eq!(built[0], PINNED_SECRET.to_vec(), "the raw form");
    assert_eq!(
        built[1],
        b"fbffbf4c45414b2d50524f4245fbffbf".to_vec(),
        "the hex form"
    );
    assert_eq!(
        built[2],
        b"FBFFBF4C45414B2D50524F4245FBFFBF".to_vec(),
        "the upper hex form"
    );
    assert_eq!(
        built[3],
        b"+/+/TEVBSy1QUk9CRfv/vw==".to_vec(),
        "the standard base64 form"
    );
    assert_eq!(
        built[4],
        b"-_-_TEVBSy1QUk9CRfv_vw".to_vec(),
        "the url-safe base64 form"
    );
    assert_eq!(
        built[5],
        b"\xfb\xff\xbfLEAK-\nPROBE\xfb\xff\xbf".to_vec(),
        "the line-break form"
    );
}

/// A third secret, named by no other guard here, whose standard-base64
/// encoding contains both `+` and `/`.
const UNPINNED_SECRET: &[u8] = b"\xfb\xffVAULT-SWEEP-DIFFERENTIAL\xbe\xef";

/// `forms` must apply the same transformations to every input. Pinning one
/// vector constrains `forms` only on that vector: a branch that keeps the
/// pinned path intact and encodes every other secret under the standard
/// alphabet satisfies every other guard here, because `URL_SAFE_NO_PAD`
/// decodes the standard alphabet too — so a url-safe-encoded secret on disk
/// would go unseen while the suite stayed green.
///
/// Asserting the alphabet directly, on a secret no other guard names, is what
/// a branch cannot satisfy without transforming every input alike.
#[test]
fn forms_are_secret_independent() {
    let built = forms(UNPINNED_SECRET);

    assert_eq!(
        built[3],
        b"+/9WQVVMVC1TV0VFUC1ESUZGRVJFTlRJQUy+7w==".to_vec(),
        "the standard base64 form of a secret that distinguishes the alphabets"
    );

    let url_safe = &built[4];
    assert!(
        !url_safe.contains(&b'+') && !url_safe.contains(&b'/'),
        "the url-safe form carries a standard-alphabet character, so forms() \
         is not applying the same encoding to every secret"
    );
    assert_eq!(
        url_safe,
        &b"-_9WQVVMVC1TV0VFUC1ESUZGRVJFTlRJQUy-7w".to_vec(),
        "the url-safe base64 form"
    );
}

/// The names of the secrets a vault creation hands back, written out here so
/// the sweep is measured against a fixed list.
///
/// `every_built_form_is_searched_for` reads `creation_secrets` on both sides
/// of its containment check, so deleting an entry shrinks both sets and the
/// comparison holds. Pinning the names makes a deleted secret fail here.
#[test]
fn creation_secrets_are_pinned() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(4);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    let swept = creation_secrets(&new);
    let names: Vec<&str> = swept.iter().map(|(what, _)| what.as_str()).collect();

    assert_eq!(
        names,
        vec![
            "vault password",
            "destruction key",
            "data key",
            "share 0 material",
            "share 1 material",
            "share 2 material",
            "share 3 material",
        ],
        "the swept set is no longer the three vault secrets and one entry per share"
    );

    for (what, bytes) in &swept {
        assert!(!bytes.is_empty(), "the {what} is swept as an empty value");
    }

    // The names are only a label: each has to carry the secret it names.
    let by_name = |name: &str| {
        swept
            .iter()
            .find(|(what, _)| what == name)
            .map(|(_, bytes)| bytes.clone())
            .unwrap()
    };
    assert_eq!(
        by_name("vault password"),
        new.password.as_str().as_bytes().to_vec()
    );
    assert_eq!(
        by_name("destruction key"),
        new.destruction_key.as_str().as_bytes().to_vec()
    );
    assert_eq!(by_name("data key"), new.data_key.as_bytes().to_vec());
    assert_eq!(
        by_name("share 0 material"),
        B64.decode(&new.shares[0].data).unwrap()
    );
}

fn decode_hex(text: &str) -> Vec<u8> {
    assert!(
        text.len().is_multiple_of(2),
        "a hex encoding has an even length"
    );
    text.as_bytes()
        .chunks(2)
        .map(|pair| {
            u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16)
                .expect("a hex encoding holds only hex digits")
        })
        .collect()
}

/// Each secret creation hands back, paired with the name an assertion reports.
fn creation_secrets(new: &eternia_store::NewVault) -> Vec<(String, Vec<u8>)> {
    let mut sources = vec![
        (
            "vault password".to_string(),
            new.password.as_str().as_bytes().to_vec(),
        ),
        (
            "destruction key".to_string(),
            new.destruction_key.as_str().as_bytes().to_vec(),
        ),
        ("data key".to_string(), new.data_key.as_bytes().to_vec()),
    ];
    for (i, share) in new.shares.iter().enumerate() {
        sources.push((
            format!("share {i} material"),
            B64.decode(&share.data).unwrap(),
        ));
    }
    sources
}

/// A control input of the same length as `bytes`, differing from it in every
/// position. Encoding it through the same `forms` shows whether a form
/// carries its source: a form built from a constant comes out identical for
/// both, and one derived from the bytes cannot.
fn control_for(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().map(|b| b ^ 0xff).collect()
}

/// The byte strings whose absence from disk is the property under test.
///
/// The guard lives here rather than at the call site because a needle that
/// degenerates makes the search pass while proving nothing. Degenerating in
/// two different ways, so both are checked: a source that renders as nothing
/// or as the same bytes as another secret, and a form that is the right length
/// yet built from a constant instead of from its source. The second is caught
/// by encoding a control of the same length through the same `forms` and
/// requiring every form of a real secret to differ from the control's.
fn needles(new: &eternia_store::NewVault) -> Vec<(String, Vec<u8>)> {
    let sources = creation_secrets(new);
    let mut seen: Vec<&[u8]> = Vec::new();
    for (what, bytes) in &sources {
        assert!(
            !bytes.is_empty(),
            "the {what} renders as nothing, so searching for it proves nothing"
        );
        assert!(
            !seen.contains(&bytes.as_slice()),
            "the {what} is identical to another secret, so it is not derived from its own"
        );
        seen.push(bytes);
    }

    let mut out: Vec<(String, Vec<u8>)> = Vec::new();
    for (what, bytes) in &sources {
        let built = forms(bytes);
        let control = forms(&control_for(bytes));
        assert_eq!(
            built.len(),
            control.len(),
            "the {what} yields a different number of forms than the control input"
        );
        for (i, form) in built.iter().enumerate() {
            assert!(
                form.len() >= bytes.len(),
                "an encoding of the {what} is shorter than the secret itself, \
                 so it no longer identifies it"
            );
            assert_ne!(
                form, &control[i],
                "form {i} of the {what} equals the same form of a fixed control \
                 input, so it is not derived from the secret"
            );
            out.push((what.clone(), form.clone()));
        }
    }
    for (i, share) in new.shares.iter().enumerate() {
        // The share text form: what the owner hands to the heir.
        out.push((
            format!("share {i} text"),
            serde_json::to_vec(share).unwrap(),
        ));
        out.push((
            format!("share {i} data field"),
            share.data.clone().into_bytes(),
        ));
    }
    out
}

fn assert_absent_from(dir: &std::path::Path, needles: &[(String, Vec<u8>)]) {
    let mut files = Vec::new();
    every_file(dir, &mut files);
    assert!(!files.is_empty(), "the data directory holds no file at all");

    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        for (what, needle) in needles {
            assert!(
                !bytes.windows(needle.len()).any(|w| w == needle.as_slice()),
                "{what} appears in {}",
                path.display()
            );
        }
    }
}

fn every_file(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            every_file(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn no_secret_from_creation_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(4);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    assert_absent_from(dir.path(), &needles(&new));
}

/// The line-break form is only worth carrying if it catches a secret the
/// contiguous forms miss, so it is shown doing exactly that.
///
/// The probe leak is written out here rather than through `line_broken`: a
/// test that builds its leak with the function under test passes however that
/// function degenerates, because the leak degenerates with it.
#[test]
fn line_broken_secret_is_detected() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(4);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    let password = new.password.as_str();
    let leak = format!(
        "{}\n{}",
        &password[..password.len() / 2],
        &password[password.len() / 2..]
    );
    // The contiguous password is absent from the probe, so only a form that
    // tolerates the break can find it there.
    assert!(!leak.contains(password));
    std::fs::write(dir.path().join("export.txt"), leak.as_bytes()).unwrap();

    let root = dir.path().to_path_buf();
    let needles = needles(&new);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let swept = std::panic::catch_unwind(move || assert_absent_from(&root, &needles));
    std::panic::set_hook(previous);

    let complaint = swept
        .expect_err("a vault password split by a newline went unnoticed")
        .downcast::<String>()
        .expect("the sweep must fail through its own assertion");
    assert!(
        complaint.contains("vault password") && complaint.contains("export.txt"),
        "the sweep failed for some other reason: {complaint}"
    );
}

#[test]
fn list_returns_created_vaults() {
    let dir = tempfile::tempdir().unwrap();
    let five = heirs(5);
    let three = heirs(3);

    let (first, second) = {
        let store = Store::open(dir.path()).unwrap();
        let a = store.create_vault(&request("Alpha", 3, &five)).unwrap();
        let b = store.create_vault(&request("Beta", 2, &three)).unwrap();
        (a.record, b.record)
    };

    let reopened = Store::open(dir.path()).unwrap();
    let listed = reopened.list().unwrap();
    assert_eq!(listed.len(), 2);

    for expected in [&first, &second] {
        let found = listed
            .iter()
            .find(|v| v.id == expected.id)
            .unwrap_or_else(|| panic!("{} is not listed", expected.name));
        assert_eq!(found.name, expected.name);
        assert_eq!(found.threshold, expected.threshold);
        assert_eq!(found.total, expected.total);
    }
}

#[test]
fn wrong_destruction_key_leaves_vault_intact() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    assert!(store
        .destroy_vault(&new.record.id, "NOT-THE-DESTRUCTION-KEY")
        .is_err());
    // The vault password is not the destruction key either.
    assert!(store
        .destroy_vault(&new.record.id, new.password.as_str())
        .is_err());

    assert!(store.list().unwrap().iter().any(|v| v.id == new.record.id));
    let key = store
        .open_vault(&new.record.id, new.password.as_str())
        .unwrap();
    assert_eq!(key.as_bytes(), new.data_key.as_bytes());
}

#[test]
fn right_destruction_key_removes_vault() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let kept = store.create_vault(&request("Kept", 2, &people)).unwrap();
    let doomed = store.create_vault(&request("Doomed", 2, &people)).unwrap();

    store
        .destroy_vault(&doomed.record.id, doomed.destruction_key.as_str())
        .unwrap();

    let listed = store.list().unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, kept.record.id);
    assert!(store
        .open_vault(&doomed.record.id, doomed.password.as_str())
        .is_err());

    let mut files = Vec::new();
    every_file(dir.path(), &mut files);
    for path in &files {
        let bytes = std::fs::read(path).unwrap();
        let needle = doomed.record.id.as_bytes();
        assert!(
            !bytes.windows(needle.len()).any(|w| w == needle),
            "the destroyed vault is still in {}",
            path.display()
        );
        assert!(
            !path.to_string_lossy().contains(&doomed.record.id),
            "the destroyed vault's file is still there: {}",
            path.display()
        );
    }
}

/// The alphabet `generate()` renders a secret in. Repeated here on purpose: a
/// test that read the constant from the code could not catch the code
/// changing it.
const ALPHABET: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

/// Characters needed for 160 bits, given 32 symbols: each one carries
/// log2(32) = 5 bits.
const CHARS_FOR_160_BITS: usize = 32;

fn both_secrets() -> Vec<(&'static str, GeneratedSecret)> {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();
    vec![
        ("vault password", new.password.clone()),
        ("destruction key", new.destruction_key.clone()),
    ]
}

#[test]
fn generated_secret_has_the_entropy_it_claims() {
    for (what, secret) in both_secrets() {
        let drawn = secret.as_str().chars().filter(|c| *c != '-').count();
        assert!(
            drawn >= CHARS_FOR_160_BITS,
            "the {what} carries {} bits, not the 160 claimed: {drawn} characters of {} symbols",
            drawn * 5,
            ALPHABET.len()
        );
    }
}

#[test]
fn generated_secret_uses_only_the_alphabet() {
    for (what, secret) in both_secrets() {
        for c in secret.as_str().chars().filter(|c| *c != '-') {
            assert!(
                ALPHABET.contains(c),
                "the {what} contains {c:?}, which is not in the alphabet"
            );
        }
    }
}

/// Samples drawn per secret. A generator that expands `d` drawn bytes over
/// more characters repeats some position pair in every sample it produces,
/// while an honest draw sustains a given pair only by chance: 1/32 per pair
/// per sample. Eight samples bound a false alarm over all candidate periods
/// at roughly 3e-11.
const PERIOD_SAMPLES: usize = 8;

/// `generate()` must draw one random byte per character it emits. Counting
/// the characters, as the sibling guards do, cannot see the difference: a
/// generator that drew twenty bytes and cycled them over thirty-five
/// positions emits the full count while carrying the entropy of twenty.
///
/// A short draw spread over a longer output leaves the output periodic --
/// position `i` and position `i + d` are rendered from the same byte, so they
/// agree in every secret produced. Searching for a period that holds across
/// independent samples measures the draw width from the rendered secret
/// alone, which is what keeps `SECRET_CHARS` and `ALPHABET` private to the
/// crate (their duplicates above are load-bearing).
#[test]
fn drawn_bytes_match_emitted_characters() {
    let draws: Vec<Vec<(&str, GeneratedSecret)>> =
        (0..PERIOD_SAMPLES).map(|_| both_secrets()).collect();

    for (slot, what) in ["vault password", "destruction key"].iter().enumerate() {
        let samples: Vec<String> = draws
            .iter()
            .map(|d| d[slot].1.as_str().chars().filter(|c| *c != '-').collect())
            .collect();

        let chars = samples[0].len();
        assert!(chars > 1, "the {what} is too short to carry a period");
        for s in &samples {
            assert_eq!(s.len(), chars, "the {what} varies in length between draws");
        }

        for period in 1..chars {
            let holds = samples.iter().all(|s| {
                let b = s.as_bytes();
                (0..chars - period).all(|i| b[i] == b[i + period])
            });
            assert!(
                !holds,
                "the {what} repeats with period {period} across {PERIOD_SAMPLES} draws, \
                 so it renders {chars} characters from at most {period} drawn bytes"
            );
        }
    }
}

/// A verifier's hex digest, read back through the serialisation the record
/// uses. The field itself is private, so the digest is only reachable here.
fn digest_of(secret: &str) -> String {
    serde_json::from_value(serde_json::to_value(eternia_store::Verifier::of(secret)).unwrap())
        .unwrap()
}

/// A verifier holding an arbitrary digest, built through the same
/// serialisation a record is read with. It lets a test ask whether `matches`
/// looks at a chosen position of the digest.
fn verifier_with_digest(digest: &str) -> eternia_store::Verifier {
    serde_json::from_value(serde_json::Value::String(digest.to_string())).unwrap()
}

#[test]
fn destruction_key_is_compared_whole() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    let real = new.destruction_key.as_str();
    let verifier = &new.record.destruction_verifier;
    assert!(verifier.matches(real));

    // Every proper prefix of the real key, extended back to full length with
    // a character the alphabet does not contain so no candidate can be the
    // key itself. A comparison examining only a prefix of the digest would
    // not notice; a comparison examining only a prefix of the key would let
    // the longest of these through.
    for cut in 0..real.len() {
        let candidate = format!("{}{}", &real[..cut], "=".repeat(real.len() - cut));
        assert!(
            !verifier.matches(&candidate),
            "a candidate sharing the first {cut} characters of the destruction key was accepted"
        );
    }

    // A comparison that stops at the first byte of the digest accepts one
    // candidate in sixteen, so a surviving mutation needs a deliberate
    // collision rather than a batch and a hope. This candidate's digest
    // begins with the real digest's first byte and differs after it.
    let target = digest_of(real);
    let collision = (0u32..)
        .map(|i| format!("COLLISION-PROBE-{i}"))
        .find(|c| {
            let d = digest_of(c);
            d[..2] == target[..2] && d != target
        })
        .expect("a first-byte collision exists among 256 probes with overwhelming probability");
    assert!(
        !verifier.matches(&collision),
        "a candidate whose digest only agrees on its first byte was accepted"
    );

    // A candidate colliding on everything but one chosen byte cannot be found
    // by search, so the disagreement is placed in the stored digest instead:
    // a verifier holding the real digest with position `i` altered must reject
    // the real key. A comparison skipping any position — the head, the tail or
    // anything between — accepts it at that position.
    assert_eq!(
        target.len(),
        64,
        "the stored digest is no longer SHA-256 hex"
    );
    for i in 0..target.len() {
        let mut altered: Vec<char> = target.chars().collect();
        altered[i] = if altered[i] == '0' { '1' } else { '0' };
        let altered: String = altered.into_iter().collect();
        assert!(
            !verifier_with_digest(&altered).matches(real),
            "the real key matched a digest differing at position {i}, \
             so position {i} is not examined"
        );
    }
}

/// Guards the wiring of the constant-time comparison, not its timing.
///
/// A timing measurement cannot be made stable here: the difference between an
/// early-exit compare and a constant-time fold is tens of nanoseconds, below
/// the noise of the test environment. The behavioural property rests on
/// `subtle` (ADR 0004). What this test proves is that the constant-time path
/// has not been refactored away — the regression is someone comparing the
/// digests with `==`, or letting the derived `PartialEq` decide a match.
/// The executable part of a snippet of Rust: comments — both `//` and
/// `/* */`, which may open and close mid-line — and the contents of string
/// literals removed, so a guard over it cannot be satisfied by a mention of
/// the construct it looks for inside prose or a message.
fn code_only(snippet: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = snippet.chars().collect();
    let mut i = 0;
    let mut in_string = false;
    let mut block_depth = 0usize;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if block_depth > 0 {
            match (c, next) {
                ('/', Some('*')) => {
                    block_depth += 1;
                    i += 2;
                }
                ('*', Some('/')) => {
                    block_depth -= 1;
                    i += 2;
                }
                _ => i += 1,
            }
            continue;
        }
        if in_string {
            match c {
                '\\' => i += 2,
                '"' => {
                    in_string = false;
                    out.push('"');
                    i += 1;
                }
                _ => i += 1,
            }
            continue;
        }
        match (c, next) {
            ('/', Some('/')) => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
            }
            ('/', Some('*')) => {
                block_depth = 1;
                i += 2;
            }
            ('"', _) => {
                in_string = true;
                out.push('"');
                i += 1;
            }
            _ => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

#[test]
fn constant_time_comparison_is_still_wired() {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/secret.rs"))
        .expect("the source of the module under guard must be readable");

    let body = source
        .split("pub fn matches(")
        .nth(1)
        .and_then(|rest| rest.split("\n    }").next())
        .map(code_only)
        .expect("`Verifier::matches` must still be there to guard");

    assert!(
        body.contains("ct_eq"),
        "`Verifier::matches` must compare through `ct_eq`: {body}"
    );
    assert!(
        !body.contains("=="),
        "`Verifier::matches` must not decide the match with `==`: {body}"
    );
    assert!(
        !body.contains("self == ") && !body.contains("== other") && !body.contains("self.eq("),
        "`Verifier::matches` must not defer to the derived `PartialEq`: {body}"
    );
}

#[test]
fn wrapped_key_does_not_move_between_vaults() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let donor = store.create_vault(&request("Donor", 2, &people)).unwrap();
    let host = store.create_vault(&request("Host", 2, &people)).unwrap();

    let mut transplanted = host.record.clone();
    transplanted.wrap_salt = donor.record.wrap_salt.clone();
    transplanted.wrapped_data_key = donor.record.wrapped_data_key.clone();

    // The donor's own password is the one that unwraps this key in the donor's
    // record, so only the vault id can be what makes it fail here.
    let moved = eternia_store::unwrap_data_key(&transplanted, donor.password.as_str());
    assert!(
        moved.is_err(),
        "a wrapped data key unwrapped inside another vault's record"
    );

    let home = eternia_store::unwrap_data_key(&donor.record, donor.password.as_str()).unwrap();
    assert_eq!(home.as_bytes(), donor.data_key.as_bytes());
}

#[test]
fn each_vault_gets_its_own_salt() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);

    let first = store.create_vault(&request("First", 2, &people)).unwrap();
    let second = store.create_vault(&request("Second", 2, &people)).unwrap();

    assert_ne!(
        first.record.wrap_salt, second.record.wrap_salt,
        "two vaults created in a row share an Argon2id salt"
    );
    assert!(
        !first.record.wrap_salt.is_empty(),
        "a vault carries no salt at all"
    );
}

/// A vault record's wrapped data key must be stored as ciphertext, not as the
/// key material it seals.
///
/// The ciphertext is asserted on its shape rather than searched for a needle:
/// a search for the key's bytes inside base64 only matches when they begin on
/// a three-byte boundary of the encoded source.
#[test]
fn wrapped_key_is_not_readable() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let people = heirs(3);
    let new = store.create_vault(&request("Legacy", 2, &people)).unwrap();

    let stored = std::fs::read(
        dir.path()
            .join("vaults")
            .join(format!("{}.json", new.record.id)),
    )
    .expect("the record was not written where the store keeps it");
    let record: serde_json::Value = serde_json::from_slice(&stored).unwrap();
    let wrapped = &record["wrapped_data_key"];

    let nonce = B64
        .decode(
            wrapped["nonce"]
                .as_str()
                .expect("the nonce is not a string"),
        )
        .expect("the nonce is not base64");
    assert_eq!(nonce.len(), 12, "the stored nonce is not a GCM nonce");

    let ct = B64
        .decode(
            wrapped["ct"]
                .as_str()
                .expect("the ciphertext is not a string"),
        )
        .expect("the ciphertext is not base64");
    if let Ok(text) = String::from_utf8(ct.clone()) {
        assert!(
            serde_json::from_str::<serde_json::Value>(&text).is_err(),
            "the wrapped data key decodes to readable key material: {text}"
        );
    }

    let key = new.data_key.as_bytes();
    assert!(
        !ct.windows(key.len()).any(|w| w == key.as_slice()),
        "the wrapped data key carries the data key in the clear"
    );
}
