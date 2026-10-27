---
status: accepted
date: 2026-10-26
deciders: [mangel]
consulted: []
informed: []
---

# Nothing comparable is stored in clear, and the owner sets it from the interface

Amends [ADR 0015](0015-vault-model-and-what-heirs-hold.md) (`### The instance
login`) and corrects clause 7.3 of
[ADR 0023](0023-final-grace-period-and-channel-diversity.md). Neither is
superseded: 0015's vault model and 0023's duress design stand, and only the
storage form of the secrets they name, and the place the owner sets them,
change.

## Context and Problem Statement

The instance's configuration file holds `ownerPassword` as a plain string
today (`crates/server/src/config.rs`), and ADR 0023 clause 7.3 decided to store
`checkInPin` and `duressPin` the same way. The reasoning was that the same file
must also hold provider credentials the instance replays unattended, so whoever
reads the file already holds the instance, and hashing a PIN beside a replayable
credential "would buy nothing and would read as a protection the design does not
have".

**The owner rejected that reasoning on 2026-10-26**, translated as ADR 0022
translates theirs:

> "Not encrypting the PIN or the password does not convince me — why do you not
> use strong hashes like Argon2id? There is no need to store anything in clear."

They are right, and this ADR records why the earlier reasoning was wrong rather
than quietly replacing it, because the distinction it missed is one that will be
got wrong again.

The first draft of this ADR then proposed a `make` target to produce the hash.
**The owner rejected that too**, on the same day:

> "I do not want a command, I want an interface — all of that has to be
> configurable through the interface. Remember it has to be friendly for users
> of every level."

Also right, and for a reason that outranks convenience: ease of use is the
second-heaviest judging criterion, and an owner who needs a shell command to set
a duress PIN is precisely the owner contest rule 3 is about.

### The distinction the earlier reasoning missed: replayed against compared

There are two kinds of secret in that file and they are not interchangeable.

* **A secret that is replayed.** An API key for Resend, an SMTP password. The
  instance has to present the original value, verbatim, to a third party, with
  no human present. A hash cannot be presented; the original is structurally
  required. Nothing can be done about these beyond file permissions.
* **A secret that is compared.** `ownerPassword`, `checkInPin`, `duressPin`,
  and the vault destruction key that ADR 0015 already stores as a verifier. The
  instance never has to reproduce these. It only has to answer one question:
  does what somebody just typed match? A one-way function answers that question
  exactly as well as the original does.

"The file already holds replayable credentials" therefore argues for nothing
except that the replayable ones cannot be helped. It does not license storing a
comparable one in clear beside them. ADR 0015 already applied the correct rule
once — the destruction key is stored only as a verifier — and clause 7.3 of 0023
and `config.rs` applied the wrong one to three other secrets.

### What hashing concretely buys

Whoever obtains a copy of the configuration file — a mislaid backup, an old
disk, a hosting panel, a support ticket with a pasted config — does **not**
thereby obtain the owner's password or their duress PIN. They do obtain the
provider credentials, so they can send mail as the owner's instance. What they
cannot do is log into the instance, open the owner's dashboard, or freeze a
vault.

That is a smaller claim than "the file is safe", and it is the whole claim. It
is also the ordinary reason every system hashes a password: a file leaks more
often than a host is owned, and those two events should not have the same
consequence.

### And a cleartext duress PIN is worse than a cleartext password

This is the part that matters most, because it is the mechanism's entire point.
Clause 7.2 of ADR 0023 designs the duress signal to be **indistinguishable**: a
single link, a single field, a response to a duress code that is byte-identical
to a confirmation, so that a person reading over the owner's shoulder cannot
learn that a second code exists.

A cleartext `duressPin` in the configuration file hands that away to anyone who
reads the file. They learn **that the owner holds the card and what the card
is** — enough to type it themselves, and enough to make the owner's silence
about it the thing they demand. Hashing does not hide that a duress PIN is
configured (see *What this does not fix*), but it does stop a file reader from
learning the value, and the value is what makes the signal usable.

## Decision Drivers

* The owner's two instructions: nothing comparable is stored in clear, and the
  owner sets it from the interface rather than a command
* Contest rule 3 and the published weight of ease of use, second only to privacy
  impact
* Argon2id with `t=3`, 64 MiB, `p=4` already exists in `crates/core`
  (`keys.rs`) and is verified against RFC 9106 vectors (ADR 0004); this needs no
  new primitive and writes no new cryptography
* ADR 0015 already stores a secret as a verifier, so the pattern is established
  in the project rather than imported
* The data directory already holds a file the instance writes and restricts to
  the owner, `state.json` at mode 0600 (`crates/server/src/check_in.rs`)
* The owner's split of 2026-10-24: the engine and the server are this side's
  work, the web pages are David's
* ADR 0011: the claim is held by a test, not by a comment

## Considered Options

For **which secrets** are hashed:

* **S1.** The two PINs only (ADR 0023 clause 7.3), leaving `ownerPassword` in
  clear.
* **S2.** The two PINs and `ownerPassword`.

For **how a value becomes a stored hash**:

* **H1. A `make` target** that prompts for the value and prints a hash to paste.
* **H2. The instance hashes a plaintext written into the configuration file on
  first run and rewrites the file.**
* **H3. A page in the instance, behind the owner's login**, which posts the
  plaintext once over the owner's existing session; the server hashes it and
  persists the hash.
* **H4. An external tool** (`argon2` CLI, a web hasher).

For **where an interface-set hash is persisted**:

* **W1. The configuration file**, rewritten by the instance.
* **W2. A separate file in the data directory**, written only by the instance.

For **where the decision is recorded**:

* **R1.** A clause in ADR 0023 · **R2.** An edit to ADR 0015 · **R3.** Its own
  ADR, amending both.

## Decision Outcome

Chosen: **S2 + H3 + W2 + R3.**

### 1. Every comparable secret is an Argon2id hash

`ownerPassword`, `checkInPin` and `duressPin` are stored as Argon2id PHC
strings — `$argon2id$v=19$m=65536,t=3,p=4$<salt>$<hash>` — produced with the
parameters `crates/core` already uses and verified against RFC 9106. Each
carries its own random salt, so two owners with the same PIN do not share a
hash and the same value in two fields of one instance does not show as two
equal strings.

The instance holds no plaintext of any of them, at rest, ever. A plaintext
exists only inside the request that sets it and inside the request that offers
it for comparison.

**Provider credentials stay in clear, and the documentation says so.** They are
replayed, so there is no alternative. Which fields are protected and which are
not is stated where the owner reads about them, because an owner who believes
the whole file is protected is worse off than one who knows which half is.

**The vault password and the heirs' shares are untouched.** ADR 0015 already
stores neither, in any form. This decision is about the instance's comparable
credentials and nothing else.

### 2. The owner sets them from a page in the instance, behind their login

There is a **settings area** in the owner's interface. From it the owner sets
and changes, with no file editing and no command:

* the login password;
* the check-in PIN and the duress PIN;
* the duress contact and the channel that reaches it (which is Q-033's answer:
  *"the owner of the vault and of the DMS configures it"* — it is the owner's
  configuration, not a separate provider interface);
* `finalGracePeriod` and `duressFreezePeriod`;
* the check-in pipeline itself — the steps, their order, the owner's email and
  phone;
* **the provider credentials** — the Resend key, the SMTP host and password,
  the SMS provider's key. Q-035, answered 2026-10-27.

The credentials are the one group whose inclusion needed an argument, because
hashing them is impossible: they are replayed to the provider, so the instance
needs the original whatever page sets them, and a form that collects them is a
form holding a replayable secret. They are in the interface anyway, for a
reason that has nothing to do with storage: **they are the most error-prone
thing an owner ever pastes, and a page can validate them by sending a test
message**. An owner who mistypes an SMTP password into a TOML file finds out
when their switch fails to reach them; an owner who mistypes it into a page
finds out in five seconds. For a product whose failure mode is silence, that
is worth more than keeping them out of a form costs.

What stays in the configuration file is `dataDirectory`, `publicBaseUrl` and
`language` — three fields, every one a property of **where the instance runs**
rather than of what the owner wants it to do. The owner asked for a platform
that is "100% configurable, simply", which read literally would put these in
the interface too; they settled on leaving them out after one failure was put
to them. A page that can change `dataDirectory` can leave the instance reading
state from somewhere its state is not, and recovering from that needs the
login, which needs the state. The install guide must be honest that a first run
still touches a file, and that the distance from "100%" is those three lines.

The owner said "all of that has to be configurable through the interface", and
the wider reading is taken deliberately: a frequency or a grace period an owner
cannot change without editing TOML is the same usability failure as a PIN they
cannot change. **One reason not to take it even wider is stated and kept:
provider credentials.** They are replayable secrets, they are per-provider, and
a page that collects them is a page that holds a replayable credential in a form
field — so they may also be set from the interface, but they do not gain
anything from it at rest, and nothing in this ADR claims they do.

**The server hashes on receipt.** The plaintext arrives in the request body over
the owner's existing session, is hashed, and is zeroized when the handler
returns. It is never logged — `crates/server/src/lib.rs` already forbids logging
any request body, as a property of the boundary — never echoed back, and never
written anywhere in plaintext form.

**The interface is also how the owner recovers from a lost PIN**, which is the
usability consequence of hashing: nothing can tell them what the old value was,
and the page can set a new one in a few seconds. That is a better answer than
reading it out of a file.

#### What the settings page must not do

Clause 7.2 forbids the *check-in* page from mentioning duress. The settings page
is a different place with a different threat, and treating them the same would
be cargo-culting a rule past the reason for it.

* **The settings page may name the duress PIN plainly, and must.** It is behind
  the login, and its reader is the owner deciding what to configure. A page that
  hides the feature from the person configuring it configures nothing. The
  attacker clause 7.2 defends against is the one watching the owner answer a
  check-in notice, which is not this page.
* **It must never display or return either PIN's value.** Not masked, not
  partially, not "reveal" on a button. The server does not have the value, so
  the honest rendering is "a PIN is set" or "no PIN is set" and a field to set a
  new one. This also means the two threats the correction raised — an attacker
  with the owner's session, and a screenshot pasted into a support request —
  leak the *existence* of a configured PIN and never its value.
* **The duress contact is shown**, because the owner has to be able to check and
  change who gets alerted. That is the same existence-level disclosure and the
  same bound.
* **Changing the duress PIN must not be distinguishable from changing any other
  setting by anything the network sees.** If the duress PIN had its own endpoint
  and the check-in PIN another, a reverse proxy log would say which one was
  changed. One endpoint takes both.

### 3. The hash lives in the data directory, not in the configuration file

An interface-set value is written by the instance; the configuration file is
written by the owner. **Those must not be the same file.**

* Rewriting a TOML file programmatically destroys the comments and the ordering
  the owner put there, which is most of what makes a hand-edited configuration
  readable.
* An owner editing the file while the instance rewrites it loses one of the two
  edits, with no warning.
* It fights a read-only mount, which is a reasonable way to deploy a
  configuration file and an unreasonable way to deploy state.

So the hashes and the interface-set settings live in a file in the data
directory, written only by the instance and restricted to the owner, exactly as
`state.json` already is (mode 0600, `restrict_to_owner`). The configuration file
keeps what the instance never writes: the data directory, the public address,
the language, the provider credentials.

**Which leaves a bootstrap problem, and it has to be named.** The first login
cannot come from a file the owner cannot write. So `ownerPassword` stays
readable from the configuration file **as an initial credential only**: on first
start the instance hashes it into the owner's settings file and from then on
authenticates against the hash. The configuration field is then dead, and the
instance says so — it warns, on every start, while a plaintext `ownerPassword`
remains in the configuration file, naming the file and telling the owner to
delete the field.

This is the one place where H2's failure mode survives, and it is not hidden: a
plaintext initial password exists in the file until the owner removes it, so a
backup taken during setup contains it. It is bounded to the install password,
which the owner is told to change from the settings page, and it is the price of
there being a first login at all. It does **not** extend to the PINs: those have
no bootstrap problem, because nothing has to happen before a logged-in owner can
set them, and so **neither PIN is ever accepted in plaintext from the
configuration file, in any form, at any time.** An instance that finds a
plaintext `checkInPin` or `duressPin` in its configuration refuses to start and
says to set it from the settings page.

### 4. `ownerPassword` moves too, and this is why it is its own ADR

The owner's words cover "the PIN or the password", so both were asked for. But
the password is not ADR 0023's to decide: it follows from ADR 0015's
`### The instance login`, and the cleartext reading was never in an ADR at all —
it was stated in `crates/server/src/config.rs`'s module documentation, which is
where a decision should not have been living.

* **R1 (a clause in 0023) was rejected** because it would put a decision about
  ADR 0015's login, and about the whole settings area, inside an ADR about the
  dead man's switch, where nobody looking for it would find it.
* **R2 (editing 0015) was rejected** because 0015 is `accepted` and the
  cleartext reading grew after it, in code. Editing an accepted ADR in place to
  add something it never said is how the record stops being a record. What 0015
  did decide — one username and password, no accounts, compared in constant
  time — is unchanged and is not rewritten here.
* **R3 is chosen** because the rule is one rule spanning three secrets across
  two ADRs and one source file, plus the settings area that all of them are now
  set from. Written once, it can be cited by all of them.

ADR 0023 clause 7.3 is corrected in place, since 0023 is still `proposed` and
has never been implemented: the clause now stores both PINs as hashes and keeps
the reasoning that was wrong, marked as wrong, for the reason above.

### 5. What the closed-type hardening is still for

Clause 7.3 of ADR 0023 specified four protections for the PIN type. With the
stored value now a hash, they do not all protect the same thing, and carrying
all four across by inertia would misstate what each is doing.

What the type holds changes. There are now two values with different lifetimes:
the **stored hash**, which is not secret in the sense a password is, and the
**offered plaintext**, which arrives in a request body — from the check-in page
when it is compared, from the settings page when it is set — lives for one
operation, and must not outlive it.

| Protection | Applies to | Why, or why not |
|---|---|---|
| **Characters private to the module** | **The offered plaintext. Kept**, with its target moved | This survives most intact. The compiler forbidding `&self.0` outside the module is what stops an accessor being written that hands the typed value to a log line, an error or a response body. The value a person typed is still the owner's secret, and it now also passes through a settings handler, which is one more place an accessor could be added |
| **Constant-time comparison** | **Kept, and its role changes** | Argon2id verification compares the derived tag in constant time inside the `argon2` crate. What the project's own constant-time comparison is still for is every other equality on these values: the `equalPins` rule of clause 7.7, and — load-bearing — clause 7.2's requirement that a duress code be indistinguishable from a confirmation. Not a redundant belt: a different comparison |
| **`Debug` prints a redaction** | **Kept** | The offered plaintext is in scope wherever a handler is, and `{req:?}` is one keystroke. Redacting the hash too costs nothing and avoids a type whose `Debug` is safe in one variant and not the other |
| **Zeroize on drop** | **Kept for the offered plaintext; dropped as a claim about the stored value** | Zeroizing a hash loaded from disk protects nothing: the file is still on the disk, which is the thing the hash is acceptable to leave there. Zeroizing the plaintext a person typed is worth doing, and now matters in two handlers rather than one. The distinction matters because `OwnerPassword` derives `ZeroizeOnDrop` today under a doc comment that justifies it by the password being in clear, and that justification is gone |

Clause 7.2's **byte-identical response** requirement grows a second obligation
under hashing, which clause 7.3 did not have to consider: both PINs are
Argon2id, so both verifications take the same tens of milliseconds, and **both
must run** on every offered code, unconditionally, with no short-circuit. A
confirmation that verifies one hash and a duress code that verifies two are
distinguishable by a stopwatch, which defeats the whole mechanism.

The protection clause 7.3 did **not** name, and which this decision makes
necessary, is a **throttle on the hash computation**. Argon2id at 64 MiB and
`t=3` is roughly 50-100 ms and 64 MiB per verification, and clause 7.2 now
requires two per check-in attempt — about 128 MiB. A route that computes that
per request is a memory-amplification denial of service: a few dozen concurrent
requests exhaust the host, and a frozen instance sends nothing, which is a way to
reach activation. `crates/server/src/throttle.rs` bounds guessing; it now also
has to bound resource use, and no hash may be computed before the throttle has
admitted the request. Whether the existing bounds are tight enough for 128 MiB
per attempt is a **measurement, not an assumption**, and T-069 is to measure it.

### What this does not fix

Hashing the `duressPin` stops a reader of the configuration or the settings file
from learning **what** the duress PIN is. It does not stop them learning **that
one is configured**: the field is present, and its presence is the fact. The
same is true of the settings page, which tells any holder of the owner's session
that a duress PIN exists.

Hiding the existence of the field is a different problem with a different shape
— a settings file where every optional field is always present, or a separate
encrypted blob — and this decision does not attempt it. It is written here so
that nobody later reads "the PIN is hashed" as "the duress signal is hidden from
whoever holds the file". It is not. Clause 7.2 hides the signal from somebody
watching the owner's screen; nothing hides it from somebody holding the owner's
server.

### Consequences

* Good, because a leaked configuration or a copied backup no longer hands over
  the owner's login or their duress PIN. That is the common leak, and it is now
  separated from the rare one.
* Good, because the duress PIN's value survives a file disclosure, so the
  mechanism keeps working against an attacker who got the file but not the
  owner's cooperation. The person under threat keeps the card.
* Good, because the owner sets and changes every one of these from a page,
  **with no command and no file**, which is the one of these changes that a
  judge measuring ease of use can see.
* Good, because a forgotten PIN is now a thirty-second fix from the settings
  page rather than a reinstall — hashing takes away the ability to look the old
  value up, and the interface gives back something better.
* Good, because it needs no new primitive: Argon2id with these parameters is
  already in `crates/core`, already verified against RFC 9106, and already what
  a vault password goes through (ADR 0004).
* Good, because the same salted construction means two identical PINs do not
  appear as two equal strings to anyone reading the file.
* Good, because the settings file is written only by the instance and the
  configuration file only by the owner, so neither can silently overwrite the
  other's work.
* Bad, because the settings area is **work that does not exist yet**: server
  endpoints on this side and pages on David's, for six groups of settings. It is
  the right cost for contest rule 3 and it is still a cost, on the critical path
  to 10 Feb 2027 alongside the SMS provider ADR 0023 already put there.
* Bad, because the **initial** `ownerPassword` is still a plaintext in the
  configuration file until the owner deletes it, so a backup taken during setup
  contains it. The instance warns on every start while it is there; it cannot
  remove it, because the file is the owner's.
* Bad, because each verification costs about 64 MiB and tens of milliseconds, and
  clause 7.2 requires two of them per check-in attempt. The login and check-in
  routes become a resource-amplification target unless the throttle gates the
  hash, and the mitigation has to be measured rather than assumed (T-069).
* Bad, because a forgotten `duressPin` still gives the owner nothing at the
  moment it matters. ADR 0023 clause 7.2 states that cost and it stands; what
  changes is only that the owner can no longer look it up, and can reset it
  easily.
* Bad, because it does not hide **that** a duress PIN is configured, and the
  documentation must keep saying so.
* Bad, because the provider credentials are still in clear and still replayable,
  so a leaked file still lets somebody send mail as the owner's instance. This
  decision narrows the blast radius; it does not remove it.
* Bad, because settings that used to be one TOML file are now split across two
  files, so "where is this configured" has two answers and the install guide has
  to give both.

### Confirmation

Each of these is a test that fails if the property does not hold, not a review:

* A configuration carrying a plaintext `checkInPin` or `duressPin` is
  **rejected at load**, naming the field and the settings page. One test per
  field, so the rejection cannot be enforced on only one of them.
* A settings file whose stored PIN is not a PHC `$argon2id$` encoding is
  rejected, so a hand-edited plaintext cannot become a PIN that nothing matches.
* A plaintext set through the settings endpoint appears **nowhere** in the
  settings file, in the state file or in the instance's log, checked against the
  exact string the test posted.
* The settings endpoint's response body contains no PIN value and no derivative
  of one, and a subsequent read of the settings reports only whether a PIN is
  set.
* A value set through the endpoint then verifies on the check-in route, and a
  different value of the same length does not.
* The hash is produced with `m=65536, t=3, p=4`, asserted by parsing the PHC
  string's parameters, not by grepping the source for the constants.
* Setting the same PIN twice produces two different stored strings (distinct
  salts).
* The `equalPins` rule of ADR 0023 clause 7.7 still rejects two equal PINs,
  which under distinct salts it cannot do by comparing the stored strings.
* Both hash verifications run on every offered code, counted, whether the code
  matched the confirmation PIN, the duress PIN or neither.
* No hash is computed before the throttle admits the request, asserted by
  counting computations under a burst of rejected attempts.
* On first start with a plaintext `ownerPassword`, the instance hashes it into
  the settings file and authenticates against the hash thereafter; and it warns
  on every start while the plaintext field remains.

## Pros and Cons of the Options

### S1. The PINs only, leaving `ownerPassword` in clear

* Good, because it is the smaller change and touches no accepted ADR.
* Bad, because the owner asked for both, in one sentence.
* Bad, because it leaves the file containing exactly one typeable credential,
  and it is the one that opens the dashboard.

### H1. A `make` target that prints a hash to paste

* Good, because it is a few lines of work and needs no interface.
* Good, because the plaintext never touches a file, an argument or the network.
* Bad, because it is a terminal command, which is what the owner ruled out, and
  which contest rule 3 is about: setting a duress PIN cannot require a shell.
* Bad, because pasting a 90-character string into TOML is an error-prone step
  the owner meets during install.

### H2. The instance hashes a plaintext from the configuration and rewrites it

* Good, because the owner types a value into a file, which is one step.
* Bad, because the plaintext exists in the file until the first run, so it is in
  every backup made during setup — the exact leak being closed, at the moment
  the secret is freshest. Only the bootstrap password pays this, deliberately
  and with a warning.
* Bad, because changing a value later reopens the window every time.
* Bad, because the instance becomes a writer of the owner's own file.

### H4. An external tool

* Good, because nothing has to be built.
* Bad, because the owner's password goes to unpinned software, possibly a web
  page.
* Bad, because the parameters become that tool's defaults.

### W1. Persisting interface-set hashes into the configuration file

* Good, because there is one place to look for every setting.
* Bad, because a programmatic rewrite destroys the owner's comments and ordering.
* Bad, because a concurrent hand edit silently loses one of the two changes.
* Bad, because it rules out mounting the configuration read-only.

## More Information

* ADR 0004 — audited primitives only; Argon2id is already verified against
  RFC 9106 in `crates/core/tests/vectors.rs`
* ADR 0015 — the instance login and the destruction key's verifier, which is the
  same rule correctly applied
* ADR 0017 — the frontend, in English and Spanish; the settings pages are part
  of it
* ADR 0022 — Docker is the install path; it is what justified assuming a
  terminal, and it does not extend to the owner's day-to-day settings
* ADR 0023 clause 7.2 — what a cleartext `duressPin` defeated, and the
  byte-identical response the two hash verifications must preserve; clause 7.3
  — corrected by this decision
* Q-034 in `docs/tasks/OPEN-QUESTIONS.md` — accepting this ADR
* `docs/notes/for-david-web-decisions.md` — the settings pages, which are
  David's side of this
* T-065, T-069, T-070, T-071 — the tasks that implement it
