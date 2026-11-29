use eternia_core::{
    share_from_text, share_to_text, unlock, Bundle, DataKey, Document, Share, SplitParams,
    UnlockFailed,
};

const CREATED: &str = "2026-10-19T12:00:00Z";

fn heirs(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

fn documents() -> Vec<Document> {
    vec![
        Document {
            id: "doc-1".into(),
            title: "Bank".into(),
            body: "IBAN ES00 0000 0000 0000".into(),
        },
        Document {
            id: "doc-2".into(),
            title: "Letter".into(),
            body: "A body with accents: ñ, á, 漢字, and a newline\nat the end.".into(),
        },
    ]
}

fn sealed_vault(vault_id: &str, people: &[String], threshold: u8) -> (Bundle, Vec<Share>) {
    let key = DataKey::generate();
    let params = SplitParams {
        package: vault_id,
        custodians: people,
        threshold,
        created: CREATED,
    };
    let shares = eternia_core::split(key.as_bytes(), &params).unwrap();
    let bundle = Bundle::seal(vault_id, &key, &documents(), &shares).unwrap();
    (bundle, shares)
}

fn text(share: &Share) -> String {
    share_to_text(share).unwrap()
}

/// What the owner hands each heir.
fn json(share: &Share) -> String {
    serde_json::to_string(share).unwrap()
}

/// Flips one bit of the share material, leaving the commitment untouched.
fn corrupt(share: &Share) -> Share {
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;

    let mut data = B64.decode(&share.data).unwrap();
    let last = data.len() - 1;
    data[last] ^= 0x01;

    let mut broken = share.clone();
    broken.data = B64.encode(&data);
    broken
}

#[test]
fn share_text_round_trip_is_one_line() {
    let people = heirs(&["Ana", "Bruno", "Carla"]);
    let (_, shares) = sealed_vault("vault-text", &people, 2);

    for share in &shares {
        let line = text(share);

        assert!(
            !line.chars().any(char::is_whitespace),
            "a pasted share must carry no whitespace at all: {line}"
        );
        assert_eq!(line.lines().count(), 1, "a share must be a single line");
        assert!(
            line.starts_with("ETERNIA-SHARE-1:"),
            "a share must be recognisable by a versioned prefix: {line}"
        );

        let back = share_from_text(&line).unwrap();
        assert_eq!(&back, share, "the decoded share must be identical");
    }
}

#[test]
fn text_decoder_rejects_anything_else() {
    let people = heirs(&["Ana", "Bruno", "Carla"]);
    let (_, shares) = sealed_vault("vault-reject", &people, 2);
    let line = text(&shares[0]);

    let body = line.strip_prefix("ETERNIA-SHARE-1:").unwrap();
    let rejected = [
        String::new(),
        "   ".into(),
        "hello".into(),
        body.to_string(),
        format!("ETERNIA-SHARE-2:{body}"),
        format!("eternia-share-1:{body}"),
        format!("ETERNIA-SHARE-1:{}", &body[..body.len() - 4]),
        format!("ETERNIA-SHARE-1:{} {}", &body[..8], &body[8..]),
        "ETERNIA-SHARE-1:bm90LWEtc2hhcmU".into(),
    ];

    for candidate in rejected {
        assert!(
            share_from_text(&candidate).is_err(),
            "must be rejected as a share: {candidate:?}"
        );
    }
}

#[test]
fn k_text_inputs_recover_every_document() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-ok", &people, 3);

    let inputs = vec![text(&shares[4]), text(&shares[0]), text(&shares[2])];

    assert_eq!(unlock(&bundle, &inputs).unwrap(), documents());
}

#[test]
fn k_json_inputs_recover_every_document() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-json", &people, 3);

    let inputs = vec![
        format!("  {}\n", json(&shares[3])),
        format!("\t{} ", json(&shares[0])),
        format!("\r\n{}\r\n", json(&shares[1])),
    ];

    assert_eq!(
        unlock(&bundle, &inputs),
        Ok(documents()),
        "k shares as the JSON the owner hands out must open the vault"
    );
}

#[test]
fn share_json_and_text_forms_decode_identically() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego"]);
    let (_, shares) = sealed_vault("vault-forms", &people, 3);

    for share in &shares {
        let from_json = share_from_text(&json(share)).unwrap();
        let from_text = share_from_text(&text(share)).unwrap();

        assert_eq!(&from_json, share, "the JSON form must decode to the share");
        assert_eq!(&from_text, share, "the text form must decode to the share");
    }
}

#[test]
fn k_inputs_mixing_forms_recover_every_document() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-mixed", &people, 4);

    let inputs = vec![
        text(&shares[4]),
        json(&shares[1]),
        text(&shares[0]),
        json(&shares[3]),
    ];

    assert_eq!(
        unlock(&bundle, &inputs),
        Ok(documents()),
        "k shares, some in each form, must open the vault"
    );
}

#[test]
fn one_share_in_both_forms_counts_once() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-both-forms", &people, 3);

    let inputs = vec![json(&shares[0]), text(&shares[2]), text(&shares[0])];

    assert_eq!(
        unlock(&bundle, &inputs),
        Err(UnlockFailed),
        "one share entered in both forms is one share, not two"
    );

    let with_a_third = [inputs, vec![json(&shares[4])]].concat();
    assert_eq!(
        unlock(&bundle, &with_a_third),
        Ok(documents()),
        "the repeat must be dropped, not poison the set"
    );
}

#[test]
fn json_decoder_rejects_anything_but_a_share() {
    let people = heirs(&["Ana", "Bruno", "Carla"]);
    let (_, shares) = sealed_vault("vault-json-reject", &people, 2);
    let complete = json(&shares[0]);

    assert_eq!(
        share_from_text(&complete).unwrap(),
        shares[0],
        "the complete JSON of a share must be accepted"
    );

    let mut without_data: serde_json::Value = serde_json::from_str(&complete).unwrap();
    assert!(without_data
        .as_object_mut()
        .unwrap()
        .remove("data")
        .is_some());

    let rejected = [
        "{}".to_string(),
        "[]".into(),
        "null".into(),
        serde_json::to_string(&text(&shares[0])).unwrap(),
        complete[..complete.len() - 1].to_string(),
        without_data.to_string(),
    ];

    for candidate in rejected {
        assert!(
            share_from_text(&candidate).is_err(),
            "must be rejected as a share: {candidate:?}"
        );
    }
}

#[test]
fn corrupted_input_is_ignored_when_k_valid_remain() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-corrupt", &people, 3);

    let inputs = vec![
        text(&shares[0]),
        text(&corrupt(&shares[1])),
        text(&shares[2]),
        text(&shares[3]),
    ];

    assert_eq!(
        unlock(&bundle, &inputs).unwrap(),
        documents(),
        "a corrupted input must be discarded, not fail the whole unlock"
    );

    // Without the commitment check the corrupted material would reach
    // `combine` and reconstruct a wrong key, so the unlock must also fail when
    // the corrupted input is all that stands between the good ones and k.
    let too_few = vec![
        text(&shares[0]),
        text(&corrupt(&shares[1])),
        text(&shares[2]),
    ];
    assert_eq!(unlock(&bundle, &too_few), Err(UnlockFailed));
}

#[test]
fn stale_split_input_is_ignored() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego"]);
    let (_, superseded) = sealed_vault("vault-stale", &people, 3);
    let (bundle, current) = sealed_vault("vault-stale", &people, 3);

    assert_ne!(
        superseded[0].split_id, current[0].split_id,
        "two splits of the same vault must not share a split id"
    );

    let inputs = vec![
        text(&current[0]),
        text(&superseded[1]),
        text(&current[1]),
        text(&current[2]),
    ];

    assert_eq!(
        unlock(&bundle, &inputs).unwrap(),
        documents(),
        "a share of a superseded split must be discarded"
    );

    let only_stale = vec![
        text(&current[0]),
        text(&superseded[1]),
        text(&superseded[2]),
    ];
    assert_eq!(unlock(&bundle, &only_stale), Err(UnlockFailed));
}

#[test]
fn blank_and_garbage_inputs_are_ignored() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-blank", &people, 3);

    let inputs = vec![
        String::new(),
        text(&shares[1]),
        "   \t ".into(),
        "I think I lost mine, sorry".into(),
        text(&shares[3]),
        "ETERNIA-SHARE-1:not-base64-$$$".into(),
        text(&shares[4]),
    ];

    assert_eq!(unlock(&bundle, &inputs).unwrap(), documents());
}

#[test]
fn surrounding_whitespace_is_tolerated() {
    let people = heirs(&["Ana", "Bruno", "Carla"]);
    let (bundle, shares) = sealed_vault("vault-trim", &people, 2);

    let inputs = vec![
        format!("  {}\n", text(&shares[0])),
        format!("\t{} ", text(&shares[2])),
    ];

    assert_eq!(unlock(&bundle, &inputs).unwrap(), documents());
}

/// Inserts `\n` after every `every` characters, as an email client or a
/// printout wrapping a long key would.
fn wrapped(input: &str, every: usize) -> String {
    let chars: Vec<char> = input.chars().collect();
    chars
        .chunks(every)
        .map(|chunk| chunk.iter().collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_share_broken_across_lines_is_read() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-wrapped", &people, 3);

    let whole_json = json(&shares[1]);
    let data_at = whole_json.find(&shares[1].data).unwrap() + shares[1].data.len() / 2;
    let broken_json = wrapped(
        &format!("{}\r\n{}", &whole_json[..data_at], &whole_json[data_at..]),
        37,
    );

    let broken_text = |share: &Share| {
        let line = text(share);
        let middle = "ETERNIA-SHARE-1:".len() + (line.len() - "ETERNIA-SHARE-1:".len()) / 2;
        wrapped(&format!("{}\r\n{}", &line[..middle], &line[middle..]), 40)
    };

    let inputs = vec![
        broken_json,
        broken_text(&shares[3]),
        broken_text(&shares[4]),
    ];
    let originals = [&shares[1], &shares[3], &shares[4]];

    for (input, original) in inputs.iter().zip(originals) {
        assert!(input.contains('\n'), "the input must be broken: {input:?}");
        assert_eq!(
            share_from_text(input).ok().as_ref(),
            Some(original),
            "a share broken across lines was not read"
        );
    }

    assert_eq!(unlock(&bundle, &inputs).unwrap(), documents());
}

#[test]
fn duplicate_input_does_not_count_twice() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-dup", &people, 3);

    let inputs = vec![text(&shares[0]), text(&shares[1]), text(&shares[0])];

    assert_eq!(
        unlock(&bundle, &inputs),
        Err(UnlockFailed),
        "two distinct shares plus a copy of one are two shares, not three"
    );

    let with_a_third = vec![
        text(&shares[0]),
        text(&shares[1]),
        text(&shares[0]),
        text(&shares[4]),
    ];
    assert_eq!(
        unlock(&bundle, &with_a_third).unwrap(),
        documents(),
        "the duplicate must be dropped, not poison the set"
    );
}

#[test]
fn failure_does_not_identify_inputs_or_threshold() {
    let people = heirs(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let (bundle, shares) = sealed_vault("vault-opaque", &people, 3);
    let (_, other_vault) = sealed_vault("vault-elsewhere", &people, 3);

    let too_few = vec![text(&shares[0]), text(&shares[1])];
    let wrong_vault = vec![
        text(&other_vault[0]),
        text(&other_vault[1]),
        text(&other_vault[2]),
    ];
    let all_garbage = vec![String::new(), "nothing here".into(), "   ".into()];

    let failures: Vec<UnlockFailed> = [&too_few, &wrong_vault, &all_garbage]
        .iter()
        .map(|inputs| unlock(&bundle, inputs).unwrap_err())
        .collect();

    assert_eq!(
        failures[0], failures[1],
        "too few inputs and inputs of another vault must be indistinguishable"
    );
    assert_eq!(
        failures[1], failures[2],
        "inputs of another vault and unusable text must be indistinguishable"
    );

    let message = failures[0].to_string();
    let debug = format!("{:?}", failures[0]);

    for rendering in [&message, &debug] {
        for forbidden in ["3", "2", "1", "0", "index", "input 1", "threshold", "need"] {
            assert!(
                !rendering.to_lowercase().contains(forbidden),
                "the failure must not reveal {forbidden:?}: {rendering}"
            );
        }
    }
}
