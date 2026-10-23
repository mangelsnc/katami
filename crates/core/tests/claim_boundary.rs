//! The engine never claims verifiable secret sharing, nor protection against
//! a dishonest dealer (ADR 0012).
//!
//! The check is deliberately dumb. It holds the sentences that deny the claim
//! as exact literals and requires the forbidden phrases to appear nowhere
//! else. It reads no grammar: three rounds of attempting that showed that
//! deciding whether a negation governs a claim is not something a scan can
//! do, and `The scheme is not audited / and this is verifiable secret
//! sharing` passes every clause-scoped version of it.
//!
//! So a new mention fails even when it is legitimate, and a person adds it to
//! `SANCTIONED` on purpose. That cost is the point: the claim boundary is
//! what ADR 0004 forbids getting wrong, and a human weighing one sentence is
//! the intended way through.

use std::path::{Path, PathBuf};

/// What ADR 0012 forbids the repository from saying about this scheme.
const FORBIDDEN: &[&str] = &["verifiable secret sharing", "dishonest dealer"];

/// Every sentence allowed to contain a forbidden phrase, matched exactly.
///
/// Each one denies the claim it names. A line of engine source containing a
/// forbidden phrase passes only by being one of these, verbatim.
const SANCTIONED: &[(&str, &str)] = &[
    (
        "core/src/integrity.rs",
        "//! This is not verifiable secret sharing and it is not a defence against a",
    ),
    (
        "core/src/integrity.rs",
        "//! dishonest dealer. ADR 0012 records what it does not prove.",
    ),
    (
        "core/src/threshold.rs",
        "//! verifiable secret sharing — see ADR 0012 for what it does not prove.",
    ),
];

fn engine_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the core crate must sit under crates/")
        .to_path_buf()
}

fn sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for krate in ["core", "store"] {
        let dir = engine_root().join(krate).join("src");
        let mut paths = walk(&dir);
        paths.sort();
        for path in paths {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{} must be readable: {e}", path.display()));
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .expect("a source file has a name");
            out.push((format!("{krate}/src/{name}"), text));
        }
    }
    assert!(
        out.len() >= 2,
        "the engine sources must be reachable from the core crate's tests"
    );
    out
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

#[test]
fn no_engine_file_claims_vss_or_dishonest_dealer_protection() {
    for (file, text) in sources() {
        for (number, line) in text.lines().enumerate() {
            let lowered = line.to_lowercase();
            let Some(phrase) = FORBIDDEN.iter().find(|p| lowered.contains(**p)) else {
                continue;
            };
            assert!(
                SANCTIONED
                    .iter()
                    .any(|(f, s)| *f == file && *s == line.trim_end()),
                "{}:{} contains `{phrase}`, and ADR 0012 forbids this scheme being \
                 described as verifiable secret sharing or as protecting against a \
                 dishonest dealer. This test reads no grammar, so even a mention that \
                 denies the claim fails until a person adds it to `SANCTIONED` \
                 verbatim, having judged that it denies rather than asserts:\n  {line}",
                file,
                number + 1,
            );
        }
    }
}

#[test]
fn every_sanctioned_denial_is_still_in_place() {
    let sources = sources();
    for (file, sentence) in SANCTIONED {
        let text = &sources
            .iter()
            .find(|(f, _)| f == file)
            .unwrap_or_else(|| panic!("{file} must be among the engine sources"))
            .1;
        assert!(
            text.lines().any(|l| l.trim_end() == *sentence),
            "{file} no longer carries the sentence that denies the claim ADR 0012 \
             forbids. Removing a denial is how the boundary erodes: either put it \
             back or drop it from `SANCTIONED` deliberately:\n  {sentence}"
        );
    }
}
