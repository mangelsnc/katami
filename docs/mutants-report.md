# Mutation survivor map of the engine crates

`cargo-mutants` over `crates/core` and `crates/store`, produced under ADR
0020. Every surviving mutant below carries a verdict: **close with a test**
or **accept, because ...** (it is recorded in `docs/mutants-accepted.txt`).

Reproduce with `make mutants P=core` and `make mutants P=store`. The enforced
gate is `make mutants-gate`.

## When the gate runs, and what holds between runs

`make mutants-gate` is expected to run on two occasions:

* **when an engine crate is closed** — any task that changes `crates/core` or
  `crates/store`, as the last thing before submitting;
* **periodically**, independently of whether anyone touched the engine, so
  that a survivor introduced by a dependency bump or a toolchain change is
  found rather than waited for.

**Nothing enforces either occasion.** The gate is deliberately not part of
`make check` (ADR 0020 keeps the cadence decision separate from the
requirement), it is not scheduled in CI, and no hook runs it. Between two
runs the engine's mutation coverage is an assumption, not a measured fact:
the map below is true on the day it was produced and says nothing about the
day after. Whoever reads a green gate should also read its date.

Running it costs about nine minutes over both crates, which is the reason it
is not in the inner loop and the reason forgetting it is cheap to correct.

## The state after T-043

T-043 closed the nine survivors whose survival meant a security property was
unheld, plus the two `DataKey` `Debug` redactions that ADR 0020 rule 3's
enumeration refuses to accept. The engine went from **30 survivors to 17**,
all of which are now recorded in `docs/mutants-accepted.txt` with a reason.

| Crate | Mutants | Caught | Survivors | Unviable | Timeouts | Wall clock |
|---|---|---|---|---|---|---|
| `crates/core` | 115 | 83 | 9 | 23 | 0 | 4m36s |
| `crates/store` | 69 | 39 | 8 | 22 | 0 | 2m37s |

What was closed, and by which test:

| Survivor | Property | Test |
|---|---|---|
| `threshold.rs:86` `>` to `==`/`>=` | A split above `MAX_CUSTODIANS` is rejected, and exactly `MAX_CUSTODIANS` is accepted | `core/tests/threshold.rs::split_rejects_more_than_max_custodians` |
| `participant_of` (three mutants) | The participant identifier in the first byte of the material is absorbed into the commitment | `core/tests/threshold.rs::participant_identity_changes_the_commitment` |
| `integrity.rs:37` (two constants) | `Digest32::as_bytes` returns the digest's own bytes, not a constant | `core/tests/integrity.rs::digest_bytes_vary_with_input` |
| `integrity.rs:41` `to_hex` | Caught by the same test, which pins `to_hex` against `as_bytes` | as above |
| `vault.rs:78` (two constants) | Each vault is sealed under its own data key | `store/tests/vault.rs::distinct_vaults_use_distinct_data_keys` |
| `secret.rs:42` `%` to `/` | The generated secret draws on all 32 alphabet characters | `store/tests/secret.rs::generated_secret_uses_the_whole_alphabet` |
| `bundle.rs:67`, `vault.rs:90` `Debug` | A data key renders only as `DataKey(redacted)` | `a_data_key_renders_only_as_redacted` in each crate |

The two commitment tests read through `as_bytes` deliberately: `Digest32`'s
equality compares the inner array directly, so a digest that only rendered as
a constant would still compare unequal and the mutant would survive a test
written the obvious way.

`generated_secret_uses_the_whole_alphabet` counts distinct characters over
400 secrets against the **literal 32**, not against `ALPHABET.len()`. The
mutation changes the index expression and leaves `ALPHABET` intact, so a
comparison against it would pass with eight characters ever produced.

The remaining 17 survivors are the rendering impls, the `Bundle` document
operations and the `secret.rs:39` separator cluster. They belong to T-059,
which closes or re-accepts them one at a time.

What may never join them is enforced rather than described: ADR 0020 rule 3's
enumeration lives in `scripts/check_mutants_accepted.py` and is held by `make
check-mutants-accepted`. It refuses data-key handling, secret reconstruction,
the vault id that doubles as the unlock-page address and the Argon2id salt
parse — the last two are not survivors today, and are listed so they cannot
become accepted ones. The separator cluster's exemption from that
rule is an exact list of its seven mutants, line and column included, because
nothing weaker separates them from what sits beside them: `replace % with /
in GeneratedSecret::generate` is the harmless hyphen placement at column 27
and the 175-to-105-bit alphabet collapse at column 43. Anything not on the
list is refused, so an edit that moves another operation onto line 39 turns
the gate red rather than exempting it.

## The first run, for the record

What follows is the map as first produced, before those closures.

## What the run cost

| Crate | Mutants | Caught | Survivors | Unviable | Wall clock |
|---|---|---|---|---|---|
| `crates/core` | 115 | 74 | 18 | 23 | 4m03s |
| `crates/store` | 69 | 35 | 12 | 22 | 4m50s |

Both crates together are under ten minutes, which is what ADR 0020 assumed
when it kept the run out of `make check`.

### The configuration is part of the result

The engine's tests derive keys with Argon2id at 64 MiB and 4 lanes. Built
unoptimised, the `crates/store` suite takes about 32s; a mutation run pays
that once per mutant, and at three parallel jobs it pushes past any workable
timeout. A first configuration without an optimised profile reported **22
timeouts and zero survivors** for `crates/store` — not a clean result but a
blind one, because a mutant resolved by a timeout is never judged.

`[profile.mutants]` in `Cargo.toml` restores the optimisation while keeping
`panic = "unwind"`, which the test harness needs. The same crate then runs in
under five minutes with **no timeouts at all**. Anyone changing
`MUTANTS_JOBS`, `MUTANTS_TIMEOUT` or the profile should re-check that
`timeout.txt` is still empty: timeouts silently convert findings into
nothing.

That profile is not only a speed change. `[profile.mutants]` inherits from
`release`, so the measurement runs with **`debug-assertions = false` and
`overflow-checks = false`**, where the profile the test suite normally uses
has both on. A mutant that a `debug_assert!` or an integer-overflow panic
would have killed is therefore *not* killed here, and appears as a survivor.

The bias runs in the safe direction: disabling these checks **over-reports**
survivors, so the map errs towards listing too much rather than too little.
The engine has one `debug_assert!` today — `crates/store/src/secret.rs:36`,
`debug_assert_eq!(256 % ALPHABET.len(), 0)` — and it would not have caught
the line-42 survivor either way, because that mutation changes the index
expression and not the alphabet length the assertion reads. So nothing is
lost today. Anyone adding a `debug_assert!` to the engine should know it does
not participate in this measurement, and anyone who switches the profile's
flags on should expect the survivor set to shrink for reasons that are not
new tests.

### The mutant set is stable; the line order of the output is not

`crates/store` was run three times. All three produced the **same set** of
survivors and the same set of unviable mutants — 12 survivors, 22 unviable,
identical once sorted. The survivor count is therefore a number rather than a
floor, which is what matters for T-043: an enforced gate is only meaningful
over a stable set.

**The line order inside `missed.txt` and `unviable.txt` is not stable.** Those
files are written in completion order under `--jobs 3` (`MUTANTS_JOBS`), so
which mutant finishes first moves with machine load. `unviable.txt` differed
in line order between two consecutive runs on the same idle machine, with the
same 22 entries throughout.

The consequence for T-043 is concrete: **its gate must compare sets, not
files.** A gate that diffs `missed.txt` against a stored baseline would go red
on ordering alone, and the predictable response to a gate that cries wolf is
to stop running it.

Stability also depends on the timeouts being gone. While mutants were timing
out, *which* ones timed out moved with machine load, and a timing-dependent
unviable or timeout set would make any count a floor rather than a number.

What three runs establish is stability on one machine under one load profile.
They say nothing about a different core count or a loaded machine, and the
set has never been compared across machines.

## `crates/core` — 18 survivors

| # | Mutant | Verdict |
|---|---|---|
| 1 | `crates/core/src/bundle.rs:67:9: replace <impl std::fmt::Debug for DataKey>::fmt -> std::fmt::Result with Ok(Default::default())` | close with a test — the `Debug` impl exists to keep a data key out of logs and panic messages; emptying it is exactly the failure it guards against |
| 2 | `crates/core/src/bundle.rs:169:9: replace Bundle::put -> Result<()> with Ok(())` | close with a test — storing nothing while reporting success loses the document silently |
| 3 | `crates/core/src/bundle.rs:174:55: replace == with != in Bundle::put` | close with a test — inverts which document an overwrite replaces |
| 4 | `crates/core/src/bundle.rs:190:28: replace == with != in Bundle::open_one` | close with a test — selects a document by id; inverted, it opens the wrong one |
| 5 | `crates/core/src/bundle.rs:198:9: replace Bundle::open_all -> Result<Vec<Document>> with Ok(vec![])` | close with a test — returning no documents where documents exist reads as an empty vault |
| 6 | `crates/core/src/bundle.rs:206:9: replace Bundle::remove -> bool with true` | close with a test — claims a removal that did not happen |
| 7 | `crates/core/src/bundle.rs:206:9: replace Bundle::remove -> bool with false` | close with a test — denies a removal that did happen |
| 8 | `crates/core/src/bundle.rs:207:40: replace != with == in Bundle::remove` | close with a test — inverted, `retain` drops every document but the named one |
| 9 | `crates/core/src/bundle.rs:208:30: replace != with == in Bundle::remove` | close with a test — inverts the reported outcome of the removal |
| 10 | `crates/core/src/integrity.rs:37:9: replace Digest32::as_bytes -> &[u8; COMMITMENT_LEN] with Box::leak(Box::new([0; COMMITMENT_LEN]))` | close with a test — a commitment that reads as a constant makes distinct shares indistinguishable |
| 11 | `crates/core/src/integrity.rs:37:9: replace Digest32::as_bytes -> &[u8; COMMITMENT_LEN] with Box::leak(Box::new([1; COMMITMENT_LEN]))` | close with a test — same property as #10 |
| 12 | `crates/core/src/integrity.rs:41:9: replace Digest32::to_hex -> String with String::new()` | close with a test — a commitment rendered as the empty string collapses every split id to the same value |
| 13 | `crates/core/src/recovery.rs:62:9: replace <impl std::fmt::Display for UnlockFailed>::fmt -> std::fmt::Result with Ok(Default::default())` | close with a test — this is the message an heir reads when an unlock fails, and it is the whole of what they are told |
| 14 | `crates/core/src/threshold.rs:86:14: replace > with == in split` | close with a test — the guard then rejects only exactly `MAX_CUSTODIANS` and admits any larger count |
| 15 | `crates/core/src/threshold.rs:86:14: replace > with >= in split` | close with a test — off by one in a validation bound: rejects a legitimate `MAX_CUSTODIANS` split |
| 16 | `crates/core/src/threshold.rs:174:5: replace participant_of -> &[u8] with Vec::leak(Vec::new())` | close with a test — the participant byte is what distinguishes one custodian's share from another inside the commitment |
| 17 | `crates/core/src/threshold.rs:174:5: replace participant_of -> &[u8] with Vec::leak(vec![0])` | close with a test — same property as #16, with a constant identifier |
| 18 | `crates/core/src/threshold.rs:174:5: replace participant_of -> &[u8] with Vec::leak(vec![1])` | close with a test — same property as #16 |

## `crates/store` — 12 survivors

| # | Mutant | Verdict |
|---|---|---|
| 1 | `crates/store/src/error.rs:28:9: replace <impl fmt::Display for Error>::fmt -> fmt::Result with Ok(Default::default())` | accept, because it renders an error for a human to read; no caller branches on the text, and the variant a caller matches on is unchanged by it |
| 2 | `crates/store/src/secret.rs:39:22: replace && with \|\| in GeneratedSecret::generate` | close with a test — governs where the group separator falls in the rendered secret |
| 3 | `crates/store/src/secret.rs:39:18: replace > with == in GeneratedSecret::generate` | close with a test — same separator condition as #2 |
| 4 | `crates/store/src/secret.rs:39:18: replace > with < in GeneratedSecret::generate` | close with a test — same separator condition as #2 |
| 5 | `crates/store/src/secret.rs:39:18: replace > with >= in GeneratedSecret::generate` | close with a test — same separator condition as #2 |
| 6 | `crates/store/src/secret.rs:39:35: replace == with != in GeneratedSecret::generate` | close with a test — same separator condition as #2 |
| 7 | `crates/store/src/secret.rs:39:27: replace % with / in GeneratedSecret::generate` | close with a test — same separator condition as #2 |
| 8 | `crates/store/src/secret.rs:39:27: replace % with + in GeneratedSecret::generate` | close with a test — same separator condition as #2 |
| 9 | `crates/store/src/secret.rs:42:43: replace % with / in GeneratedSecret::generate` | close with a test — **the worst survivor in either crate**, see below |
| 10 | `crates/store/src/vault.rs:78:9: replace DataKey::as_bytes -> &[u8; KEY_LEN] with Box::leak(Box::new([0; KEY_LEN]))` | close with a test — every vault would be sealed under the same all-zero data key |
| 11 | `crates/store/src/vault.rs:78:9: replace DataKey::as_bytes -> &[u8; KEY_LEN] with Box::leak(Box::new([1; KEY_LEN]))` | close with a test — same property as #10 |
| 12 | `crates/store/src/vault.rs:90:9: replace <impl std::fmt::Debug for DataKey>::fmt -> std::fmt::Result with Ok(Default::default())` | close with a test — the redaction that keeps a data key out of logs and panic messages |

### The worst one: `secret.rs:42:43`, `%` replaced by `/`

The generated secret maps each random byte onto a 32-character alphabet with
`ALPHABET[*b as usize % ALPHABET.len()]`. Replaced by `/`, the index becomes
`b / 32`, which for a byte takes only the eight values `0..=7`: the alphabet
collapses from 32 characters to 8.

Over the 35 characters of a secret that is 35 × log2(8) = **105 bits instead
of the 175 bits ADR 0015 claims**, and the whole suite stayed green. This is
the case ADR 0020 was written for: the property is stated in a doc comment and
nothing held it.

Note that items #2-#8 sit on the adjacent separator condition and are
comparatively harmless — they move hyphens. Item #9 is a different line with a
different consequence, and should not be triaged alongside them.

## Not in this map

* The four survivors the T-023 verifier found by hand belong to T-042, which
  writes those criteria independently of this run.
* `crates/server` and the frontend are outside ADR 0020's scope.
* Unviable mutants (23 in `core`, 22 in `store`) are not survivors: they fail
  to compile, so no test could have caught them. They are listed in each
  crate's `mutants-out/<crate>/mutants.out/unviable.txt`.
