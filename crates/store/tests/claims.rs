//! What the engine says about itself, checked by computing it.
//!
//! The engine's doc comments state entropy figures. No human reads them in the
//! course of using the product, so this test reads them instead and resolves
//! each figure against the constant that produces it (ADR 0021).
//!
//! A figure the test cannot tie to the constant behind it is a failure, not a
//! skip: the defect this guards against survived a human reading because the
//! reader could not resolve the claim and believed it anyway.

use std::path::{Path, PathBuf};

fn engine_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the store crate must sit under crates/")
        .to_path_buf()
}

/// Every module of the engine whose doc comments are under inspection.
fn engine_sources() -> Vec<(String, String)> {
    let mut sources = Vec::new();
    for crate_dir in ["core", "store"] {
        let src = engine_root().join(crate_dir).join("src");
        let mut entries: Vec<PathBuf> = walk(&src);
        entries.sort();
        for path in entries {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{} must be readable: {e}", path.display()));
            sources.push((format!("{crate_dir}/src/{}", file_name(&path)), text));
        }
    }
    assert!(
        sources.len() >= 2,
        "the engine sources must be reachable from the store crate's tests"
    );
    sources
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let entries = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{} must be readable: {e}", dir.display()));
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    out
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default()
        .to_string()
}

/// A line of documentation: `//!` or `///`, with its file and 1-based number.
struct DocLine {
    file: String,
    number: usize,
    text: String,
}

fn doc_lines(sources: &[(String, String)]) -> Vec<DocLine> {
    let mut out = Vec::new();
    for (file, text) in sources {
        for (i, line) in text.lines().enumerate() {
            let trimmed = line.trim_start();
            let body = trimmed
                .strip_prefix("//!")
                .or_else(|| trimmed.strip_prefix("///"));
            if let Some(body) = body {
                out.push(DocLine {
                    file: file.clone(),
                    number: i + 1,
                    text: body.trim().to_string(),
                });
            }
        }
    }
    out
}

// ── Entropy claims ──────────────────────────────────────────────────────────

/// A quantity the engine's code fixes, from which a bit figure can be derived.
struct Budget {
    /// Module the budget belongs to; a claim is only resolved against budgets
    /// declared in its own file.
    file: &'static str,
    /// What the figure is about, as the prose names it. A claim must mention
    /// one of these words to be attributed to this budget.
    subject: &'static [&'static str],
    bits: usize,
    /// How the figure was obtained, reported when a claim does not match.
    derivation: String,
}

/// The line declaring a constant, whether or not it is public.
fn declaration<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let needle = format!("const {name}:");
    text.lines().find(|l| {
        let t = l.trim_start();
        t.starts_with(&needle) || t.starts_with(&format!("pub {needle}"))
    })
}

/// Reads `const NAME: TYPE = VALUE;` out of a module, the integer only.
fn constant(sources: &[(String, String)], file: &str, name: &str) -> usize {
    let text = &sources
        .iter()
        .find(|(f, _)| f == file)
        .unwrap_or_else(|| panic!("{file} must be among the engine sources"))
        .1;
    let line = declaration(text, name)
        .unwrap_or_else(|| panic!("{file} must declare `{name}`, the constant a claim rests on"));
    let value = line
        .split('=')
        .nth(1)
        .unwrap_or_else(|| panic!("`{name}` in {file} must be an assignment"));
    value
        .trim()
        .trim_end_matches(';')
        .replace('_', "")
        .parse()
        .unwrap_or_else(|e| panic!("`{name}` in {file} must be an integer constant: {e}"))
}

/// Reads the byte-string literal a constant is assigned, for alphabet sizes.
fn byte_string_constant(sources: &[(String, String)], file: &str, name: &str) -> String {
    let text = &sources
        .iter()
        .find(|(f, _)| f == file)
        .unwrap_or_else(|| panic!("{file} must be among the engine sources"))
        .1;
    let line = declaration(text, name).unwrap_or_else(|| panic!("{file} must declare `{name}`"));
    line.split_once("b\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(lit, _)| lit.to_string())
        .unwrap_or_else(|| panic!("`{name}` in {file} must be a byte-string literal"))
}

/// The entropy every bit figure in the engine must be measured against.
///
/// Each entry turns a constant the code actually uses into a number of bits.
/// A claim that matches none of them fails: an unresolvable figure is exactly
/// the shape of the defect this test exists for.
fn budgets(sources: &[(String, String)]) -> Vec<Budget> {
    let secret_chars = constant(sources, "store/src/secret.rs", "SECRET_CHARS");
    let alphabet = byte_string_constant(sources, "store/src/secret.rs", "ALPHABET");
    let alphabet_len = alphabet.len();
    assert!(
        alphabet_len.is_power_of_two(),
        "the alphabet has {alphabet_len} symbols, which is not a power of two, \
         so a character does not carry a whole number of bits and the claims \
         in secret.rs cannot be derived as written"
    );
    let bits_per_char = alphabet_len.trailing_zeros() as usize;

    vec![
        Budget {
            file: "store/src/secret.rs",
            subject: &["character", "secret"],
            bits: secret_chars * bits_per_char,
            derivation: format!(
                "SECRET_CHARS = {secret_chars} characters over an alphabet of \
                 {alphabet_len} symbols = {bits_per_char} bits each"
            ),
        },
        Budget {
            file: "store/src/secret.rs",
            subject: &["character"],
            bits: bits_per_char,
            derivation: format!("an alphabet of {alphabet_len} symbols"),
        },
        Budget {
            file: "store/src/vault.rs",
            subject: &["id"],
            bits: constant(sources, "store/src/vault.rs", "ID_BYTES") * 8,
            derivation: "ID_BYTES bytes".into(),
        },
        Budget {
            file: "core/src/keys.rs",
            subject: &["key"],
            bits: constant(sources, "core/src/keys.rs", "KEY_LEN") * 8,
            derivation: "KEY_LEN bytes".into(),
        },
        Budget {
            file: "core/src/keys.rs",
            subject: &["salt"],
            bits: constant(sources, "core/src/keys.rs", "SALT_LEN") * 8,
            derivation: "SALT_LEN bytes".into(),
        },
        Budget {
            file: "core/src/vault.rs",
            subject: &["nonce"],
            bits: constant(sources, "core/src/vault.rs", "NONCE_LEN") * 8,
            derivation: "NONCE_LEN bytes".into(),
        },
    ]
}

/// Words that qualify a figure instead of stating it, with the negations that
/// reverse them.
///
/// The scan does not read these: it refuses the figure they introduce. Three
/// rounds of review showed that deciding what an English comparative asserts
/// is not something this test can do — `not more than 160` was read as a
/// floor, and `a minimum of 160` was rejected while true. Refusing by name is
/// the honest answer. The engine states no qualified figure today; a claim
/// that reintroduces one is refused here rather than guessed at.
const QUALIFIERS: &[&str] = &[
    "above",
    "more",
    "over",
    "beyond",
    "least",
    "exceeds",
    "greater",
    "below",
    "fewer",
    "less",
    "under",
    "most",
    "within",
    "minimum",
    "maximum",
    "upwards",
    "not",
    "no",
    "roughly",
    "approximately",
    "around",
    "nearly",
    "almost",
    "about",
];

/// Filler a qualifier may hide behind: `more than the 160`, `at least a 128`.
const FILLER: &[&str] = &["the", "than", "a", "an", "of", "some"];

/// A number stated in prose, with the qualifier in front of it if there is one.
struct Figure {
    value: usize,
    qualifier: Option<String>,
}

/// Splits prose on everything but letters, digits, `_` and `=`, so that the
/// `=` of an arithmetic claim survives as a token of its own.
fn words(line: &str) -> Vec<String> {
    line.to_lowercase()
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '=' || c == '_' || c == '^'))
        .filter(|t| !t.is_empty())
        .map(|t| t.to_string())
        .collect()
}

fn number(token: &str) -> Option<usize> {
    token.replace('_', "").parse().ok()
}

/// The exponent of a figure written as a power of two, which states the same
/// entropy as the exponent states in bits.
///
/// `2^128` and `2^999` are counts of possibilities, not counts of bits, so a
/// scan that only recognised `N bits` would read them as absent and pass. A
/// claim the scan cannot see is the defect this file exists to rule out.
fn power_of_two_exponent(token: &str) -> Option<usize> {
    let (base, exponent) = token.split_once('^')?;
    (base == "2").then(|| number(exponent))?
}

/// The qualifier standing in front of the figure at `at`, if any.
///
/// The walk back crosses only filler, so it cannot reach past the phrase the
/// figure belongs to, and it keeps walking after the first qualifier it finds
/// so that the negation in `not more than` is seen rather than hidden behind
/// the comparative it reverses. All of them are reported.
fn qualifier_before(tokens: &[String], at: usize) -> Option<String> {
    let mut found: Vec<&str> = Vec::new();
    let mut p = at;
    while p > 0 {
        p -= 1;
        let word = tokens[p].as_str();
        if QUALIFIERS.contains(&word) {
            found.push(word);
            continue;
        }
        if !FILLER.contains(&word) {
            break;
        }
    }
    if found.is_empty() {
        return None;
    }
    found.reverse();
    Some(found.join(" "))
}

/// Every figure in a line of prose that is presented as a count of bits.
///
/// A figure is a bit claim when the word `bits` follows it, directly or across
/// an adjective ("160 random bits"), when it is written as a power of two, or
/// when a qualifier introduces it in a line already talking about bits
/// ("above the 128 that ADR 0015 requires"). `A x B = C bits` is the same
/// claim stated with its working shown, so the product is checked here and
/// only `C` is carried out: `A` and `B` are not themselves bit counts.
fn bit_figures(line: &str) -> Vec<Figure> {
    let tokens = words(line);
    let mentions_bits = line.to_lowercase().contains("bit");
    if !mentions_bits && !tokens.iter().any(|t| power_of_two_exponent(t).is_some()) {
        return Vec::new();
    }
    let mut figures = Vec::new();
    let mut i = 0;

    while i < tokens.len() {
        if let Some(exponent) = power_of_two_exponent(&tokens[i]) {
            figures.push(Figure {
                value: exponent,
                qualifier: qualifier_before(&tokens, i),
            });
            i += 1;
            continue;
        }
        let Some(value) = number(&tokens[i]) else {
            i += 1;
            continue;
        };

        // `A x B = C bits`
        if let (Some("x"), Some(b), Some("="), Some(c)) = (
            tokens.get(i + 1).map(String::as_str),
            tokens.get(i + 2).and_then(|t| number(t)),
            tokens.get(i + 3).map(String::as_str),
            tokens.get(i + 4).and_then(|t| number(t)),
        ) {
            assert_eq!(
                value * b,
                c,
                "the arithmetic shown in a doc comment is wrong: \
                 {value} x {b} is {}, not {c}: {line}",
                value * b
            );
            figures.push(Figure {
                value: c,
                qualifier: qualifier_before(&tokens, i + 4),
            });
            i += 5;
            continue;
        }

        let states_bits =
            (1..=2).any(|offset| tokens.get(i + offset).is_some_and(|t| t.starts_with("bit")));
        let qualifier = qualifier_before(&tokens, i);

        // A unit stated once carries forward: "35 x 5 = 175 bits, above the
        // 128 that ADR 0015 requires" claims something about 128 bits just as
        // plainly as if it had repeated the word.
        if states_bits || (qualifier.is_some() && mentions_bits) {
            figures.push(Figure { value, qualifier });
        }
        i += 1;
    }
    figures
}

/// Bit claims the engine's doc comments state as plain figures, and there are
/// no others: `secret.rs:12`, `store/vault.rs:20`, both in `core/keys.rs` and
/// `core/vault.rs:13`. The comparison against the 128-bit floor that
/// `secret.rs` once stated inline now lives in ADR 0015, which is why there
/// is one figure here and not two.
const CLAIMS_IN_THE_ENGINE: usize = 5;

#[test]
fn every_entropy_claim_matches_the_constant_behind_it() {
    let sources = engine_sources();
    let budgets = budgets(&sources);
    let mut checked = 0usize;

    for doc in doc_lines(&sources) {
        for figure in bit_figures(&doc.text) {
            assert!(
                figure.qualifier.is_none(),
                "{}:{} qualifies {} bits with `{}`, and this test does not read \
                 comparatives: it checks a figure for equality against the \
                 constant that produces it. Rather than guess which direction \
                 `{}` asserts, it refuses the claim. A qualified figure is \
                 prose: state it as a plain figure here, or as a sentence the \
                 ADR owns. If a new plain figure is wanted here, state it \
                 without a qualifier: {}",
                doc.file,
                doc.number,
                figure.value,
                figure.qualifier.clone().unwrap_or_default(),
                figure.qualifier.clone().unwrap_or_default(),
                doc.text
            );

            let candidates: Vec<&Budget> = budgets
                .iter()
                .filter(|b| {
                    b.file == doc.file
                        && b.subject
                            .iter()
                            .any(|word| doc.text.to_lowercase().contains(word))
                })
                .collect();
            assert!(
                !candidates.is_empty(),
                "{}:{} claims {} bits, and no constant in that module derives a \
                 figure for it. Either the claim names no subject the engine \
                 fixes, or a new constant needs adding to `budgets`. An \
                 unresolvable claim fails rather than passing unnoticed: {}",
                doc.file,
                doc.number,
                figure.value,
                doc.text
            );

            let resolved = candidates.iter().find(|b| figure.value == b.bits);
            assert!(
                resolved.is_some(),
                "{}:{} claims {} bits, but the code produces {}. Derived from {}: {}",
                doc.file,
                doc.number,
                figure.value,
                candidates
                    .iter()
                    .map(|b| b.bits.to_string())
                    .collect::<Vec<_>>()
                    .join(" or "),
                candidates
                    .iter()
                    .map(|b| b.derivation.clone())
                    .collect::<Vec<_>>()
                    .join("; "),
                doc.text
            );

            let resolved = resolved.expect("the assertion above rejects an unresolved figure");
            println!(
                "{}:{} claims {} bits -> {} ({} bits)",
                doc.file, doc.number, figure.value, resolved.derivation, resolved.bits
            );
            checked += 1;
        }
    }

    // A scan that stops recognising claims would pass vacuously, which is the
    // failure mode this whole test exists to rule out. The count is pinned
    // exactly: slack above the real number lets a claim be deleted, or the
    // scan lose sight of one, without anything going red. Adding or removing
    // a claim is meant to land here and be acknowledged.
    assert_eq!(
        checked, CLAIMS_IN_THE_ENGINE,
        "the engine states {CLAIMS_IN_THE_ENGINE} plain bit figures and \
         {checked} were resolved. If a figure was added or removed on purpose, \
         update `CLAIMS_IN_THE_ENGINE`; otherwise the scan has stopped \
         recognising one"
    );
}
