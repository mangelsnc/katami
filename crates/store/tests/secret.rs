//! The generated secret's alphabet, which is what its entropy claim rests on
//! (ADR 0015).

use std::collections::BTreeSet;

use eternia_store::GeneratedSecret;

/// Characters the alphabet is supposed to have, written out rather than read
/// from the code under test. A guard that recomputes both sides of its own
/// comparison is defeated by degenerating both: a mutation of the index
/// expression leaves `ALPHABET` intact, so `ALPHABET.len()` would still read
/// 32 while only eight characters were ever produced.
const ALPHABET_SIZE: usize = 32;

/// The alphabet, written out for the same reason, in the sorted order a
/// `BTreeSet` of the observed characters yields.
const EXPECTED_SORTED: &str = "23456789ABCDEFGHJKLMNPQRSTUVWXYZ";

/// Over enough draws, every one of the 32 alphabet characters appears.
///
/// 400 secrets are 14,000 characters. A given character is missed with
/// probability (31/32)^14000, which is below 2^-600: a false failure here is
/// not a flake, it is a defect.
#[test]
fn generated_secret_uses_the_whole_alphabet() {
    let mut seen: BTreeSet<char> = BTreeSet::new();
    for _ in 0..400 {
        for c in GeneratedSecret::generate().as_str().chars() {
            if c != '-' {
                seen.insert(c);
            }
        }
    }

    let observed: String = seen.iter().collect();
    assert_eq!(
        seen.len(),
        ALPHABET_SIZE,
        "a secret must draw on all {ALPHABET_SIZE} characters; {} were observed: {observed}",
        seen.len()
    );
    assert_eq!(
        observed, EXPECTED_SORTED,
        "the characters observed must be exactly the unambiguous alphabet"
    );
}
