//! What the engine says about itself, checked by computing it.
//!
//! The engine's doc comments state entropy figures, deny a guarantee the
//! project must never claim (ADR 0012), and carry a caveat a reader has to be
//! given. No human reads them in the course of using the product, so these
//! tests read them instead (ADR 0021).
//!
//! A figure these tests cannot tie to the constant behind it is a failure, not
//! a skip: the defect this guards against survived a human reading because the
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
/// the shape of the defect these tests exist for.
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

/// A number stated in prose, with the words that qualify it.
struct Figure {
    value: usize,
    /// True when the prose frames the figure as a floor the real value clears
    /// ("above the 128", "more than 160 random bits") rather than as the value
    /// itself.
    is_lower_bound: bool,
}

/// Words that turn the figure after them into a floor rather than the value.
const LOWER_BOUND_WORDS: &[&str] = &["above", "more", "over", "beyond", "least", "than"];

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

/// Every figure in a line of prose that is presented as a count of bits.
///
/// A figure is a bit claim when the word `bits` follows it, directly or across
/// an adjective ("160 random bits"), when it is written as a power of two, or
/// when a bound word introduces it in a line already talking about bits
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
                is_lower_bound: false,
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
                is_lower_bound: false,
            });
            i += 5;
            continue;
        }

        let states_bits =
            (1..=2).any(|offset| tokens.get(i + offset).is_some_and(|t| t.starts_with("bit")));
        let qualifier = i
            .checked_sub(1)
            .and_then(|p| tokens.get(p))
            .map(String::as_str);
        let qualifier = match qualifier {
            Some("the") => i
                .checked_sub(2)
                .and_then(|p| tokens.get(p))
                .map(String::as_str),
            other => other,
        };
        let is_lower_bound = qualifier.is_some_and(|q| LOWER_BOUND_WORDS.contains(&q));

        // A bound stated once carries the unit forward: "35 x 5 = 175 bits,
        // above the 128 that ADR 0015 requires" claims the code clears 128
        // bits just as plainly as if it had repeated the word.
        if states_bits || (is_lower_bound && mentions_bits) {
            figures.push(Figure {
                value,
                is_lower_bound,
            });
        }
        i += 1;
    }
    figures
}

/// Bit claims the engine's doc comments state: two in `secret.rs:13`, the
/// floor it compares them against, `secret.rs:64`, `store/vault.rs:20`, both
/// in `core/keys.rs` and `core/vault.rs:13`.
const CLAIMS_IN_THE_ENGINE: usize = 8;

#[test]
fn every_entropy_claim_matches_the_constant_behind_it() {
    let sources = engine_sources();
    let budgets = budgets(&sources);
    let mut checked = 0usize;

    for doc in doc_lines(&sources) {
        for figure in bit_figures(&doc.text) {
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

            let resolved = candidates.iter().find(|b| {
                if figure.is_lower_bound {
                    figure.value < b.bits
                } else {
                    figure.value == b.bits
                }
            });
            assert!(
                resolved.is_some(),
                "{}:{} claims {} bits{}, but the code produces {}. Derived from {}: {}",
                doc.file,
                doc.number,
                figure.value,
                if figure.is_lower_bound {
                    " as a floor the secret clears"
                } else {
                    ""
                },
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
        "the engine states {CLAIMS_IN_THE_ENGINE} bit claims and {checked} were \
         resolved. If a claim was added or removed on purpose, update \
         `CLAIMS_IN_THE_ENGINE`; otherwise the scan has stopped recognising one"
    );
}

// ── The claim boundary of ADR 0012 ──────────────────────────────────────────

/// Words that would overstate what the share integrity scheme provides.
const FORBIDDEN_CLAIMS: &[&str] = &[
    "verifiable secret sharing",
    "vss",
    "dishonest dealer",
    "malicious dealer",
];

/// Negations that, placed in front of a forbidden claim, turn it into a denial.
const NEGATIONS: &[&str] = &[
    "not", "never", "no", "neither", "nor", "without", "declines",
];

/// Punctuation that closes the clause a negation can reach across.
///
/// A negation binds only within its own clause. `It is not yet audited: this
/// is verifiable secret sharing` carries a negation eight words before the
/// claim, but the colon ends the clause the negation governs, so the claim
/// that follows stands undenied. A comma is a boundary too, and the engine's
/// denial in `threshold.rs` sits on the claim's own side of it (`..., not /
/// verifiable secret sharing`), so bounding at the comma keeps that denial.
const CLAUSE_BOUNDARIES: &[char] = &['.', ':', ';', ',', '(', ')', '—', '–', '?', '!'];

/// Normalises prose so a forbidden claim cannot hide inside punctuation.
///
/// Two separate confusions have to be removed before matching:
///
/// - `vsss-rs` is the dependency (ADR 0009), not a claim about what the engine
///   provides, and its name contains the forbidden abbreviation `vss`. Every
///   spelling of the name has three `s`, so stripping `vsss` leaves a genuine
///   `vss` intact.
/// - An abbreviation spelled with stops (`V.S.S.`) is the same claim as `VSS`.
///   Dots between single letters are dropped so both spellings reach the
///   matcher as one word, while the dots that end sentences survive.
fn normalise(text: &str) -> String {
    let lowered = text.to_lowercase().replace("vsss", "");
    let bytes: Vec<char> = lowered.chars().collect();
    let mut out = String::with_capacity(lowered.len());
    for (i, c) in bytes.iter().enumerate() {
        let joins_letters = *c == '.'
            && i > 0
            && bytes[i - 1].is_ascii_alphabetic()
            && (i < 2 || !bytes[i - 2].is_ascii_alphanumeric());
        if !joins_letters {
            out.push(*c);
        }
    }
    out
}

/// Whether a negation governs the claim beginning at `claim_start`.
///
/// The search runs backwards from the claim and stops at the first clause
/// boundary. A negation outside that clause governs a different assertion, so
/// it does not turn this one into a denial.
fn is_denied(text: &str, claim_start: usize) -> bool {
    let clause = match text[..claim_start].rfind(CLAUSE_BOUNDARIES) {
        Some(at) => &text[at + text[at..].chars().next().map_or(1, char::len_utf8)..claim_start],
        None => &text[..claim_start],
    };
    clause
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|w| !w.is_empty())
        .any(|w| NEGATIONS.contains(&w))
}

/// Every forbidden claim found in the engine's documentation, with the line it
/// sits on and whether a negation governs it.
fn forbidden_claim_sites(sources: &[(String, String)]) -> Vec<(String, usize, &'static str, bool)> {
    let docs = doc_lines(sources);
    let mut sites = Vec::new();

    for (i, doc) in docs.iter().enumerate() {
        // The sentence may start on the previous doc line of the same file.
        let preceding = i
            .checked_sub(1)
            .map(|p| &docs[p])
            .filter(|p| p.file == doc.file && p.number + 1 == doc.number)
            .map(|p| p.text.as_str())
            .unwrap_or("");
        let prefix = normalise(preceding);
        let line = normalise(&doc.text);
        let context = format!("{prefix} {line}");
        let offset = prefix.len() + 1;

        for claim in FORBIDDEN_CLAIMS {
            let mut from = 0;
            while let Some(at) = line[from..].find(claim) {
                let at = from + at;
                sites.push((
                    doc.file.clone(),
                    doc.number,
                    *claim,
                    is_denied(&context, offset + at),
                ));
                from = at + claim.len();
            }
        }
    }
    sites
}

#[test]
fn the_engine_never_claims_vss_or_dealer_protection() {
    let sources = engine_sources();
    let sites = forbidden_claim_sites(&sources);

    for (file, number, claim, denied) in &sites {
        assert!(
            denied,
            "{file}:{number} states \"{claim}\" with no negation governing it. \
             ADR 0012 forbids the engine from claiming verifiable secret sharing \
             or a defence against a dishonest dealer; mentioning either is only \
             allowed in order to deny it"
        );
    }

    let denied_in: std::collections::BTreeSet<&str> =
        sites.iter().map(|(f, _, _, _)| f.as_str()).collect();
    for module in ["core/src/integrity.rs", "core/src/threshold.rs"] {
        assert!(
            denied_in.contains(module),
            "{module} must still state what the scheme is not; ADR 0012 requires \
             the boundary to be said in the same breath as the scheme is shipped, \
             and only these denials were found: {denied_in:?}"
        );
    }
}

// ── The material_digest caveat ──────────────────────────────────────────────

/// The rustdoc block immediately preceding an item, as prose.
fn rustdoc_of(source: &str, item: &str) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.trim_start().starts_with(item))
        .unwrap_or_else(|| panic!("`{item}` must still be declared"));
    let mut block: Vec<&str> = Vec::new();
    for line in lines[..at].iter().rev() {
        let trimmed = line.trim_start();
        match trimmed.strip_prefix("///") {
            Some(body) => block.push(body.trim()),
            None => break,
        }
    }
    block.reverse();
    assert!(
        !block.is_empty(),
        "`{item}` must carry a rustdoc block stating what it is not"
    );
    block.join(" ")
}

#[test]
fn material_digest_rustdoc_states_its_limits() {
    let source = std::fs::read_to_string(engine_root().join("core/src/integrity.rs"))
        .expect("the integrity module must be readable");
    let doc = rustdoc_of(&source, "pub fn material_digest(");
    let lower = doc.to_lowercase();

    assert!(
        lower.contains("not a commitment"),
        "the `material_digest` rustdoc must warn that the digest is not a \
         commitment, the caveat that keeps a caller from using it as one \
         (ADR 0012): {doc}"
    );
    assert!(
        lower.contains("must not be used as one")
            || lower.contains("must not be used as a commitment"),
        "the `material_digest` rustdoc must say the digest must not be used as \
         a commitment, not merely that it is not one: {doc}"
    );
    assert!(
        lower.contains("split id") || lower.contains("split_id"),
        "the `material_digest` rustdoc must name the split-id context, the one \
         pair its domain label alone keeps apart: {doc}"
    );
    assert!(
        lower.contains("domain label") || lower.contains("label"),
        "the `material_digest` rustdoc must say it is the domain label that \
         separates this digest from the split-id context: {doc}"
    );
    assert!(
        lower.contains("one pair") || lower.contains("that is the one pair"),
        "the `material_digest` rustdoc must name the split-id context as the \
         one pair the label protects, so a reader knows the separation is not \
         structural there: {doc}"
    );
}
