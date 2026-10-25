//! Integrity and freshness of a single share, checked by its holder alone.
//!
//! What is deliberately not tested here, because the feature does not claim
//! it: that a verifying set of shares reconstructs the intended secret. A
//! commitment binds the material a custodian holds, not the honesty of
//! whoever produced it (ADR 0012).

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use eternia_core::integrity::{commit, material_digest, split_id};
use eternia_core::{split, verify, Digest32, Share, SplitParams, COMMITMENT_LEN};

const CREATED: &str = "2026-09-09T12:00:00Z";

fn custodians(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

fn params<'a>(package: &'a str, custodians: &'a [String], threshold: u8) -> SplitParams<'a> {
    SplitParams {
        package,
        custodians,
        threshold,
        created: CREATED,
    }
}

fn secret() -> Vec<u8> {
    (0u8..32).collect()
}

fn flip(d: &Digest32, at: usize, mask: u8) -> Digest32 {
    let mut bytes = *d.as_bytes();
    bytes[at] ^= mask;
    Digest32::from_bytes(bytes)
}

fn a_split(threshold: u8, names: &[&str]) -> Vec<Share> {
    let people = custodians(names);
    split(&secret(), &params("inheritance", &people, threshold)).unwrap()
}

#[test]
fn valid_share_verifies_on_its_own() {
    for share in a_split(3, &["Ana", "Bruno", "Carla", "Diego", "Elena"]) {
        verify(&share).unwrap_or_else(|e| {
            panic!(
                "the share held by {} should verify alone: {e}",
                share.custodian
            )
        });
    }
}

#[test]
fn every_single_byte_alteration_is_detected() {
    let share = a_split(2, &["Ana", "Bruno", "Carla"])[0].clone();
    let original = B64.decode(&share.data).unwrap();

    let mut checked = 0;
    for i in 0..original.len() {
        for bit in 0..8u32 {
            let mut altered = original.clone();
            altered[i] ^= 1 << bit;
            let mut tampered = share.clone();
            tampered.data = B64.encode(&altered);

            assert!(
                verify(&tampered).is_err(),
                "flipping bit {bit} of byte {i} went undetected"
            );
            checked += 1;
        }
    }
    assert_eq!(
        checked,
        original.len() * 8,
        "every bit of the material must be covered"
    );
}

#[test]
fn share_from_another_split_is_rejected() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let first = split(&secret(), &params("inheritance", &people, 2)).unwrap();
    let second = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    // A custodian who kept the material of a superseded split and the
    // commitment of the current one: the freshness case.
    let stale = Share {
        data: first[0].data.clone(),
        ..second[0].clone()
    };
    assert!(verify(&stale).is_err(), "a stale share must be rejected");

    // And the same material presented under the other split's identity.
    let mislabelled = Share {
        split_id: second[0].split_id,
        commitment: first[0].commitment,
        ..first[0].clone()
    };
    assert!(verify(&mislabelled).is_err());
}

#[test]
fn metadata_tampering_is_detected() {
    let shares = a_split(2, &["Ana", "Bruno", "Carla"]);

    let mut wrong_split = shares[0].clone();
    wrong_split.split_id = flip(&shares[0].split_id, 0, 0x01);
    assert!(
        verify(&wrong_split).is_err(),
        "an altered split id must be detected"
    );

    let mut wrong_commitment = shares[0].clone();
    wrong_commitment.commitment = flip(&shares[0].commitment, 31, 0x80);
    assert!(
        verify(&wrong_commitment).is_err(),
        "an altered commitment must be detected"
    );

    // Another custodian's commitment on this custodian's share: the
    // participant id is inside the commitment, so the swap does not verify.
    let swapped = Share {
        commitment: shares[1].commitment,
        ..shares[0].clone()
    };
    assert!(verify(&swapped).is_err());

    let mut old_format = shares[0].clone();
    old_format.v = 1;
    let err = verify(&old_format).unwrap_err().to_string();
    assert!(
        err.contains("regenerated"),
        "an old format must say what to do: {err}"
    );
}

#[test]
fn verification_works_below_the_threshold() {
    let shares = a_split(4, &["Ana", "Bruno", "Carla", "Diego", "Elena"]);

    // One share in existence, three short of the threshold, no group to call.
    let alone = shares[2].clone();
    drop(shares);

    verify(&alone).unwrap();
    assert!(
        eternia_core::combine(std::slice::from_ref(&alone)).is_err(),
        "the threshold is not reachable, which is the point of this test"
    );
}

#[test]
fn split_id_identifies_the_split() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let first = split(&secret(), &params("inheritance", &people, 2)).unwrap();
    let second = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    for share in &first {
        assert_eq!(
            share.split_id, first[0].split_id,
            "every share of one split must carry the same split id"
        );
    }
    assert_ne!(
        first[0].split_id, second[0].split_id,
        "two splits of the same secret must be distinguishable"
    );

    for share in &first {
        for other in &first {
            if share.custodian != other.custodian {
                assert_ne!(
                    share.commitment, other.commitment,
                    "each share must commit to its own material"
                );
            }
        }
    }
}

#[test]
fn commitment_survives_serialization() {
    let shares = a_split(2, &["Ana", "Bruno", "Carla"]);

    for share in &shares {
        let json = serde_json::to_string(share).unwrap();
        let travelled: Share = serde_json::from_str(&json).unwrap();

        assert_eq!(&travelled, share);
        assert_eq!(travelled.commitment, share.commitment);
        assert_eq!(travelled.split_id, share.split_id);
        verify(&travelled).unwrap();

        assert!(
            json.contains(&share.commitment.to_hex()),
            "the commitment must travel in a form a human can read: {json}"
        );
    }
}

/// The commitment binds only if its input encoding is unambiguous. Without a
/// length prefix per field, `("Ana", "Bruno-x")` and `("AnaBruno", "-x")`
/// absorb the same byte string, so two different shares would share a
/// commitment and the commitment would no longer bind anything.
#[test]
fn framing_prevents_digest_collisions() {
    let split = Digest32::from_bytes([7u8; COMMITMENT_LEN]);

    let boundaries: [(&[u8], &[u8]); 4] = [
        (b"Ana", b"Bruno-material"),
        (b"AnaBruno", b"-material"),
        (b"", b"AnaBruno-material"),
        (b"AnaBruno-material", b""),
    ];
    let commitments: Vec<Digest32> = boundaries
        .iter()
        .map(|(participant, material)| commit(&split, participant, material))
        .collect();

    for (i, a) in commitments.iter().enumerate() {
        for (j, b) in commitments.iter().enumerate() {
            if i != j {
                assert_ne!(
                    a, b,
                    "tuples {:?} and {:?} concatenate to the same bytes and must \
                     still commit differently",
                    boundaries[i], boundaries[j]
                );
            }
        }
    }

    // The same ambiguity one level down: the split id absorbs per-share
    // digests, and the domain label is absorbed as a field too.
    let first: Vec<(&[u8], &[u8])> = vec![(b"A", b"BC")];
    let second: Vec<(&[u8], &[u8])> = vec![(b"AB", b"C")];
    assert_ne!(
        split_id(&first),
        split_id(&second),
        "two different material tuples must not yield the same split id"
    );
}

/// Guards the wiring of the constant-time comparison, not its timing.
///
/// A timing measurement cannot be made stable here: the difference between an
/// early-exit compare over 32 bytes and a constant-time fold is tens of
/// nanoseconds, below the noise of the test environment. The behavioural
/// property rests on `subtle` (ADR 0004). What this test does prove is that
/// the constant-time path has not been refactored away — the regression is
/// someone replacing the hand-written `PartialEq` with a derive, or comparing
/// the digest bytes with `==`.
#[test]
fn constant_time_comparison_is_still_wired() {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/integrity.rs"))
        .expect("the source of the module under guard must be readable");

    let eq_impl = source
        .split("impl PartialEq for Digest32")
        .nth(1)
        .and_then(|rest| rest.split("\n}").next())
        .expect("Digest32 must keep a hand-written `PartialEq` impl");

    assert!(
        eq_impl.contains("ct_eq"),
        "the `PartialEq` impl for Digest32 must compare through `ct_eq`: {eq_impl}"
    );

    let derives: Vec<&str> = source
        .lines()
        .filter(|l| l.trim_start().starts_with("#[derive("))
        .collect();
    for derive in &derives {
        assert!(
            !derive.contains("PartialEq"),
            "`PartialEq` must not be derived anywhere in the module, or the \
             constant-time impl would be bypassed: {derive}"
        );
    }

    for (i, line) in source.lines().enumerate() {
        let code = line.split("//").next().unwrap_or("");
        assert!(
            !(code.contains(".0 ==") || code.contains("== other.0")),
            "line {} compares digest bytes with `==` instead of `ct_eq`: {line}",
            i + 1
        );
    }
}

/// The three commitment contexts absorb overlapping field layouts, so only the
/// domain label keeps a digest computed for one purpose from being a valid
/// digest for another (ADR 0012).
///
/// The sharp case is the material context against the split-id context: a
/// per-share material digest over `(d1, d2)` absorbs exactly the fields a
/// split id absorbs for a two-share set whose per-share digests are `d1` and
/// `d2`. Drop the label and the two become the same value, so a material
/// digest can be presented as the id of a split that was never made.
#[test]
fn domain_labels_separate_the_contexts() {
    let shares: [(&[u8], &[u8]); 2] = [(b"Ana", b"material-one"), (b"Bruno", b"material-two")];

    let d1 = material_digest(shares[0].0, shares[0].1);
    let d2 = material_digest(shares[1].0, shares[1].1);
    let of_two_shares = split_id(&shares);

    assert_ne!(
        material_digest(d1.as_bytes(), d2.as_bytes()),
        of_two_shares,
        "a material digest over two per-share digests absorbs the same fields \
         as the split id of those two shares, and must not equal it"
    );

    // The same overlap one level up: a one-share split id absorbs a single
    // 32-byte field, exactly as a material digest does over an empty
    // participant and a 32-byte material.
    let single: [(&[u8], &[u8]); 1] = [(b"Ana", b"material-one")];
    assert_ne!(
        split_id(&single),
        material_digest(b"", d1.as_bytes()),
        "a one-share split id and a material digest over the same field must \
         not collide"
    );

    // And the share-commitment context against the other two, over the very
    // same bytes.
    let as_split = Digest32::from_bytes(*d1.as_bytes());
    let committed = commit(&as_split, shares[1].0, shares[1].1);
    assert_ne!(
        committed, of_two_shares,
        "a share commitment must not equal a split id"
    );
    assert_ne!(
        committed,
        material_digest(shares[1].0, shares[1].1),
        "a share commitment must not equal the material digest of the same share"
    );
}

/// The split id is derived from the shares in the order they were generated.
/// Without that dependence two different assignments of material to custodians
/// would share an id, and the id would no longer pin down which share belongs
/// where (ADR 0012).
#[test]
fn split_id_depends_on_share_order() {
    let ana: (&[u8], &[u8]) = (b"Ana", b"material-one");
    let bruno: (&[u8], &[u8]) = (b"Bruno", b"material-two");
    let carla: (&[u8], &[u8]) = (b"Carla", b"material-three");

    let forward = split_id(&[ana, bruno, carla]);

    for permuted in [
        [ana, carla, bruno],
        [bruno, ana, carla],
        [bruno, carla, ana],
        [carla, ana, bruno],
        [carla, bruno, ana],
    ] {
        assert_ne!(
            forward,
            split_id(&permuted),
            "a permutation of the same shares must not reproduce the split id"
        );
    }

    // Two shares suffice: a swap of a pair must already change the id.
    assert_ne!(
        split_id(&[ana, bruno]),
        split_id(&[bruno, ana]),
        "swapping two shares must change the split id"
    );
}

/// A commitment digest carries its input: the bytes a caller reads back
/// through `as_bytes` differ for different inputs, and they are the bytes the
/// digest was built from.
///
/// Read through `as_bytes` on purpose. `Digest32`'s equality compares the
/// inner array directly, so a digest that only *renders* as a constant would
/// still compare unequal; what this pins is the accessor every caller uses.
#[test]
fn digest_bytes_vary_with_input() {
    let inputs: [&[u8]; 4] = [b"alpha", b"beta", b"", b"alpha "];
    let digests: Vec<[u8; COMMITMENT_LEN]> = inputs
        .iter()
        .map(|i| *material_digest(&[1], i).as_bytes())
        .collect();

    let mut distinct = digests.clone();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        inputs.len(),
        "four different inputs must yield four different digests"
    );

    for d in &digests {
        assert_ne!(d, &[0u8; COMMITMENT_LEN], "a digest is not the zero array");
        assert_ne!(
            d, &[1u8; COMMITMENT_LEN],
            "a digest is not the all-ones array"
        );
    }

    // The accessor returns the digest's own bytes, not a fresh constant: the
    // hex rendering of the same digest agrees with them byte for byte.
    let one = material_digest(&[1], b"alpha");
    let from_bytes: String = one.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(from_bytes, one.to_hex());
}
