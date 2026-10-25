use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use eternia_core::integrity::commit;
use eternia_core::{combine, split, Share, SplitParams, MAX_CUSTODIANS};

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

/// A symmetric key: the real use case.
fn secret() -> Vec<u8> {
    (0u8..32).collect()
}

/// Every group of exactly the threshold size reconstructs, whichever
/// custodians it is made of.
#[test]
fn any_k_reconstructs() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let shares = split(&secret(), &params("inheritance", &people, 3)).unwrap();
    assert_eq!(shares.len(), 5);

    let mut tried = 0;
    for i in 0..5 {
        for j in (i + 1)..5 {
            for k in (j + 1)..5 {
                let group = vec![shares[i].clone(), shares[j].clone(), shares[k].clone()];
                let recovered = combine(&group).unwrap_or_else(|e| {
                    panic!("group {i},{j},{k} should reconstruct, and it failed: {e}")
                });
                assert_eq!(recovered, secret(), "group {i},{j},{k}");
                tried += 1;
            }
        }
    }
    assert_eq!(tried, 10, "all 10 combinations of 3 out of 5 must be tried");
}

#[test]
fn more_than_k_shares_also_reconstruct_the_secret() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego"]);
    let shares = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    assert_eq!(combine(&shares).unwrap(), secret());
}

#[test]
fn k_minus_one_shares_reveal_nothing() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let shares = split(&secret(), &params("inheritance", &people, 3)).unwrap();

    for i in 0..5 {
        for j in (i + 1)..5 {
            let group = vec![shares[i].clone(), shares[j].clone()];
            match combine(&group) {
                Err(_) => {}
                Ok(v) => panic!("group {i},{j} has k-1 shares and returned something: {v:?}"),
            }
        }
    }
}

#[test]
fn a_single_share_does_not_reveal_the_secret() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    for s in &shares {
        assert!(combine(std::slice::from_ref(s)).is_err());

        use base64::engine::general_purpose::STANDARD as B64;
        use base64::Engine;
        let raw = B64.decode(&s.data).unwrap();
        assert!(
            !raw.windows(secret().len())
                .any(|w| w == secret().as_slice()),
            "the share held by {} contains the secret in the clear",
            s.custodian
        );
    }
}

#[test]
fn a_share_survives_the_json_round_trip_to_its_custodian() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    let travelled: Vec<Share> = shares
        .iter()
        .map(|s| serde_json::from_str(&serde_json::to_string(s).unwrap()).unwrap())
        .collect();

    assert_eq!(travelled, shares);
    assert_eq!(combine(&travelled[..2]).unwrap(), secret());
}

#[test]
fn every_share_carries_its_metadata() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("btc-wallet", &people, 2)).unwrap();

    for (s, name) in shares.iter().zip(&people) {
        assert_eq!(s.custodian, *name);
        assert_eq!(s.package, "btc-wallet");
        assert_eq!(s.threshold, 2);
        assert_eq!(s.total, 3);
        assert_eq!(s.created, CREATED);
        assert_eq!(s.v, 2);
    }
}

#[test]
fn the_shares_of_one_split_differ_from_each_other() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    for i in 0..shares.len() {
        for j in (i + 1)..shares.len() {
            assert_ne!(shares[i].data, shares[j].data);
        }
    }
}

#[test]
fn two_splits_of_the_same_secret_produce_different_shares() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let a = split(&secret(), &params("inheritance", &people, 2)).unwrap();
    let b = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    assert_ne!(a[0].data, b[0].data, "each split must use fresh randomness");
    assert_eq!(combine(&a[..2]).unwrap(), combine(&b[..2]).unwrap());
}

#[test]
fn shares_from_different_packages_are_not_mixed() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let a = split(&secret(), &params("wallet", &people, 2)).unwrap();
    let b = split(&secret(), &params("documents", &people, 2)).unwrap();

    let mixed = vec![a[0].clone(), b[1].clone()];
    let err = combine(&mixed).unwrap_err().to_string();
    assert!(err.contains("different packages"), "unclear message: {err}");
}

#[test]
fn duplicate_shares_are_rejected() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    let repeated = vec![shares[0].clone(), shares[0].clone()];
    let err = combine(&repeated).unwrap_err().to_string();
    assert!(err.contains("duplicate shares"), "unclear message: {err}");
}

#[test]
fn a_threshold_of_one_is_rejected() {
    let people = custodians(&["Ana", "Bruno"]);
    let err = split(&secret(), &params("inheritance", &people, 1))
        .unwrap_err()
        .to_string();
    assert!(err.contains("threshold of 1"), "unclear message: {err}");
}

#[test]
fn a_threshold_greater_than_the_number_of_custodians_is_rejected() {
    let people = custodians(&["Ana", "Bruno"]);
    let err = split(&secret(), &params("inheritance", &people, 3))
        .unwrap_err()
        .to_string();
    assert!(err.contains("unrecoverable"), "unclear message: {err}");
}

#[test]
fn a_single_custodian_is_rejected() {
    let people = custodians(&["Ana"]);
    assert!(split(&secret(), &params("inheritance", &people, 2)).is_err());
}

#[test]
fn an_empty_secret_is_rejected() {
    let people = custodians(&["Ana", "Bruno"]);
    assert!(split(&[], &params("inheritance", &people, 2)).is_err());
}

#[test]
fn combining_no_shares_is_rejected() {
    assert!(combine(&[]).is_err());
}

#[test]
fn an_altered_share_does_not_yield_the_secret() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let mut shares = split(&secret(), &params("inheritance", &people, 2)).unwrap();

    // Shamir does not authenticate, so `combine` cannot tell an altered share
    // from a good one: it returns a wrong secret. Detecting it before recovery
    // day is what the per-share commitment is for (`eternia_core::verify`).
    use base64::engine::general_purpose::STANDARD as B64;
    use base64::Engine;
    let mut raw = B64.decode(&shares[0].data).unwrap();
    raw[3] ^= 0xFF;
    shares[0].data = B64.encode(&raw);

    let recovered = combine(&shares[..2]).unwrap();
    assert_ne!(
        recovered,
        secret(),
        "an altered share cannot yield the right secret"
    );
}

#[test]
fn secrets_of_different_sizes_are_supported() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    for len in [1usize, 16, 32, 64, 1024] {
        let s: Vec<u8> = (0..len).map(|i| (i % 251) as u8).collect();
        let shares = split(&s, &params("inheritance", &people, 2)).unwrap();
        assert_eq!(combine(&shares[..2]).unwrap(), s, "size {len}");
    }
}

#[test]
fn a_threshold_equal_to_the_total_is_supported() {
    let people = custodians(&["Ana", "Bruno", "Carla"]);
    let shares = split(&secret(), &params("inheritance", &people, 3)).unwrap();

    assert_eq!(combine(&shares).unwrap(), secret());
    assert!(combine(&shares[..2]).is_err());
}

#[test]
fn many_custodians_are_supported() {
    let people: Vec<String> = (1..=20).map(|i| format!("Custodian {i}")).collect();
    let shares = split(&secret(), &params("inheritance", &people, 12)).unwrap();

    assert_eq!(shares.len(), 20);
    assert_eq!(combine(&shares[..12]).unwrap(), secret());
    assert!(combine(&shares[..11]).is_err());
}

/// `k_minus_one_shares_reveal_nothing` passes because `combine` validates the
/// threshold before interpolating, which is a good defence but does not prove
/// the cryptographic property. This one forges the metadata to slip k-1 shares
/// past the validation, and confirms interpolation does not recover the secret
/// either.
#[test]
fn k_minus_one_shares_reveal_nothing_even_bypassing_the_validation() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let shares = split(&secret(), &params("inheritance", &people, 3)).unwrap();

    let mut forged: Vec<Share> = shares[..2].to_vec();
    for s in &mut forged {
        s.threshold = 2;
    }

    match combine(&forged) {
        Err(_) => {}
        Ok(v) => assert_ne!(
            v,
            secret(),
            "with k-1 shares interpolation cannot yield the secret"
        ),
    }
}

/// `MAX_CUSTODIANS` is an upper bound, not a forbidden value: the split that
/// asks for one more than it is rejected, and the split that asks for exactly
/// it is accepted.
#[test]
fn split_rejects_more_than_max_custodians() {
    let over: Vec<String> = (0..=(MAX_CUSTODIANS as usize))
        .map(|i| format!("Custodian {i}"))
        .collect();
    assert_eq!(over.len(), MAX_CUSTODIANS as usize + 1);
    assert!(
        split(&secret(), &params("inheritance", &over, 3)).is_err(),
        "a split of {} custodians is above the bound and must be rejected",
        over.len()
    );

    let at_bound: Vec<String> = (0..(MAX_CUSTODIANS as usize))
        .map(|i| format!("Custodian {i}"))
        .collect();
    split(&secret(), &params("inheritance", &at_bound, 3))
        .expect("exactly MAX_CUSTODIANS custodians is within the bound");
}

/// Each share's commitment binds the participant identifier carried in the
/// first byte of its material, recomputed here through the public
/// `integrity::commit` rather than through the same extraction `split` used.
///
/// Two custodians of one split therefore commit to different values, and a
/// commitment computed over another custodian's identifier does not match.
#[test]
fn participant_identity_changes_the_commitment() {
    let people = custodians(&["Ana", "Bruno", "Carla", "Diego", "Elena"]);
    let shares = split(&secret(), &params("inheritance", &people, 3)).unwrap();

    let material: Vec<Vec<u8>> = shares
        .iter()
        .map(|s| B64.decode(&s.data).unwrap())
        .collect();

    let mut identifiers: Vec<u8> = material.iter().map(|d| d[0]).collect();
    identifiers.sort_unstable();
    identifiers.dedup();
    assert_eq!(
        identifiers.len(),
        shares.len(),
        "each custodian must carry a distinct participant identifier"
    );

    for (share, data) in shares.iter().zip(&material) {
        assert_eq!(
            commit(&share.split_id, &data[..1], data),
            share.commitment,
            "the stored commitment must absorb the identifier in the first byte of the material"
        );
        for other in &material {
            if other[0] == data[0] {
                continue;
            }
            assert_ne!(
                commit(&share.split_id, &other[..1], data),
                share.commitment,
                "a commitment computed over another custodian's identifier must not match"
            );
        }
    }

    let mut seen: Vec<String> = shares.iter().map(|s| s.commitment.to_hex()).collect();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), shares.len());
}
