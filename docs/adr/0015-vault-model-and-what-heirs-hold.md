---
status: accepted
date: 2026-10-18
deciders: [mangel]
consulted: []
informed: []
---

# Vault model: what the instance stores, what the owner keeps, what heirs hold

## Context and Problem Statement

The owner's "Vault" card covers creating named vaults, putting text documents in
them, choosing how many heirs (n) there are and how many (k) are needed,
recording each heir's email and phone, a generated password, and a destruction
key required for deletion, all behind a configured user and password. The "App
de desbloqueo" card covers how heirs open a vault: a link, one input per heir,
and a zip of the decrypted files at the end.

Under ADR 0018 (proposed) this all lives on a web application each owner hosts.
The questions an earlier version of this ADR left open were settled on
2026-10-18, and the answers are the fixed points below:

* **The generated vault password is shown once**, when the vault is created,
  and is stored nowhere in the application. Keeping it is the owner's
  responsibility.
* **Heirs each keep their own copy of a key.** They must come together and
  enter their keys; once enough keys are in, the vault is decrypted.
* **The decrypted result is a download**, delivered when the keys are entered.
  It is not emailed.
* **There are no accounts.** The owner reaches the vault website with the one
  user and password set in the configuration.
* **If the destruction key is lost, the vault cannot be destroyed.**

What remains to decide is the key structure that makes those statements true at
once, and what each party ends up holding.

## Decision Drivers

* The fixed points above
* ADR 0009: the secret that is split is a 32-byte symmetric key
* ADR 0012: each share carries a public commitment and a `split_id`
* ADR 0004: only the primitives already in `crates/core`
* A copy of the instance's disk alone must not reveal any document (ADR 0018,
  the confidentiality claim that remains)
* Criterion 2: heirs are non-technical and act years after they were given
  their share

## Considered Options

For what the generated per-vault password does, given that the owner already
logs in with the configured credentials:

* **P1. It is the owner's key to that vault's contents.** It wraps the vault's
  data key. The owner types it to add, read or delete documents.
* **P2. It is a second login step** in front of the vault, checked against a
  stored verifier, with no cryptographic role.
* **P3. It is something heirs need besides their shares.**

## Decision Outcome

Chosen option: **P1**. It is the only reading under which "not stored anywhere
in the app" is literally true and the password still does something the
instance can check: an authenticated decryption either succeeds or it does not,
so no verifier is needed. P2 needs a stored verifier, which is a stored
derivative of the password. P3 contradicts the owner's description of unlock,
in which the heirs' keys are what open the vault.

**This is the planner's reading of an ambiguous point, recorded as an
assumption for the owner to confirm.** See *Assumptions* below.

### The instance login

* One username and one password, written by the owner in the instance's
  configuration file. There is no registration, no second user, no account
  table.
* It gates the owner's interface: listing, creating and destroying vaults, the
  switch's status. **It opens no vault by itself.** Someone who has the login
  sees vault names, thresholds and heir contacts, and cannot read a document.
* It is compared in constant time. A wrong username and a wrong password get the
  same response. Repeated failures are rate limited.

### A vault

Created from: a name, a threshold k, and n heirs (name, email, phone), with
2 <= k <= n <= 255.

At creation the instance generates three secrets and **shows each one once**:

| Secret | What it is | Stored on the instance as |
|---|---|---|
| **Data key** | 32 bytes from the operating system's CSPRNG. Every document of the vault is sealed under it | Never stored in clear. Kept only wrapped under the vault password, below |
| **Vault password** | At least 128 random bits, shown as groups of characters a person can copy. The card's "generated password" | **Nothing.** The data key is wrapped under a key derived from it through the existing chain (Argon2id, HKDF, `VaultKey`), with the vault id as associated data. The wrapped key and its salt are stored; the password is not |
| **Destruction key** | At least 128 random bits | Only its SHA-256 verifier, compared in constant time. A plain hash is enough because the key is random, not a human password |

Both the vault password and the destruction key are drawn as 35 characters
from a 32-symbol alphabet, 5 bits each: 175 random bits, which satisfies the
128-bit requirement above with margin. That margin is what makes the SHA-256
verifier acceptable for the destruction key where it would not be for a
password a person chose: there is no dictionary to run against a value drawn
uniformly from 2^175, so the slow KDF a human password needs buys nothing
here.

And it splits the **data key** among the n heirs with `threshold::split`
(`package` = vault id), producing n shares. **No share is stored.** Each one is
shown once, as a line of text and as a downloadable file, for the owner to hand
to that heir. The instance keeps only the vault's current `split_id`, so it can
recognise a share of this split at unlock.

The creation screen cannot be left until the owner confirms they have stored
the vault password, the destruction key and every heir's share. After that,
none of them can be shown again.

### Documents

* Text, with a title. Each document is sealed with `vault::seal` under the data
  key, with associated data binding the vault id and the document id through the
  length-prefixed framing already in `crates/core/src/integrity.rs`. A document
  moved to another vault, or swapped with another document, fails
  authentication.
* Adding, listing, reading and deleting documents all require the vault
  password, which unwraps the data key. The unwrapped key is held in memory for
  the owner's session only and dropped on logout or after inactivity.
* Document titles are sealed with their bodies. Vault names are not: the owner's
  list needs them without a password.

### Destroying a vault

* Requires the login and the destruction key. It removes the vault's ciphertext,
  wrapped key and metadata from the instance's data directory.
* Because heirs hold only shares of the data key, a destroyed vault's shares
  open nothing **on this instance**. A backup of the data directory taken
  earlier is not reached by deletion; the interface says so at the moment of
  deletion.
* **A lost destruction key is unrecoverable, and then the vault cannot be
  destroyed through the application** (the owner's decision). Anyone with access
  to the host can still delete the data directory by hand. The destruction key
  guards deliberate intent in the interface, so that someone who obtained the
  login cannot erase an inheritance; it is not a guard against the host.

### Losing the vault password

The owner can no longer add, read or delete that vault's documents. Nothing
else changes: the heirs' shares still open it after activation, and the
destruction key still destroys it. The application offers no recovery of the
password, because there is nothing stored to recover it from.

### Unlock

* Each vault has an unlock page at an address containing its random id. **Until
  the dead man's switch has activated, that address answers exactly as an
  unknown id does** (ADR 0016). This gate is enforced by the instance's code;
  it is not a cryptographic property.
* After activation, the page shows n inputs (n is known to the instance) and
  does not display k. The heirs, together, paste their shares and submit once.
* The instance keeps the inputs that parse as a share, pass `threshold::verify`,
  and carry this vault's id and current `split_id`. Judging each input on its
  own is what keeps one bad entry — a blank, a share of an older split, a
  line damaged in transcription — from failing an unlock that has enough good
  shares. The commitment of ADR 0012 is what makes it possible: `verify` takes
  one share and nothing else. **Subsets must never be tried until one
  decrypts**; that is combinatorial and it bypasses the check this rests on.
  Duplicates count once. With
  k or more it combines them, unwraps nothing (the combined secret **is** the
  data key), opens every document and returns them as a zip download. **Nothing
  is emailed and nothing is written to the instance's disk.**
* Any failure produces one message that names no input and states no threshold.
  An heir told that three of their five inputs were good learns k by
  bisection, so the count of usable inputs is never reported either.
* Before the download, the page warns that the zip holds the documents
  unencrypted on the heir's device.

### Consequences

* Good, because a copy of the instance's disk holds ciphertext, wrapped keys and
  verifiers, and nothing that opens a document without either the vault
  password or k shares.
* Good, because documents can be added at any time without re-splitting: shares
  stay valid while the data key does not change.
* Good, because destroying a vault is effective against shares already handed
  out, which the desktop model could not offer.
* Bad, because **the owner must store three secrets per vault** plus hand out n
  shares, at one sitting, with no way to see them again. That is the owner's
  decision and it is the main usability risk of the product. The creation
  screen is where criterion 2 is won or lost.
* Bad, because **the vault password alone opens the vault, with no quorum**. That
  is intended (it is the owner's own vault), but whoever obtains it and the
  login, or a copy of the disk, reads everything.
* Bad, because during unlock the instance holds the shares, the data key and the
  plaintext in memory (ADR 0018). A modified instance can record them.
* Bad, because the threshold is not secret. Every share carries `threshold` and
  `total` in clear (ADR 0012), so not displaying k is presentation only.
* Bad, because heir contacts and vault names are stored in clear, because the
  instance must use them unattended. They are exposed to anyone with the disk
  or the login.

### Confirmation

* A test that any k shares recover every document and k-1 do not.
* A test that the vault password unwraps the data key and a wrong one fails with
  the same error as a tampered wrapped key.
* A test that, after creation, neither the vault password, the destruction key
  nor any share appears anywhere in the data directory.
* A test that destroying without the right destruction key leaves the vault
  intact.
* A test that unlock ignores inputs that fail `verify` or belong to another
  split, and still succeeds with k good ones.
* A test that the unlock address of a vault whose switch has not activated
  answers identically to an unknown id.

## Pros and Cons of the Options

### P2. A second login step

* Good, because the owner could reset it.
* Bad, because it needs a stored verifier, so it would be stored in the app,
  against the rule above that nothing of the kind is stored in the
  application, and it would protect nothing the login does not.

### P3. A secret heirs need besides their shares

* Good, because a stolen set of k shares would not be enough.
* Bad, because heirs unlock with their keys alone, by the model above, and
  it would make the owner the single point of failure of every recovery.

## More Information

### Assumptions for the owner to confirm

Indexed in `docs/tasks/OPEN-QUESTIONS.md` as Q-006 to Q-008.

1. **The vault password is the owner's key to that vault's contents** (P1): it
   is needed to add, read and delete documents, and the login alone opens no
   vault.
2. **Shares reach heirs by the owner's hand.** They are shown and downloadable
   once at creation and the owner gives them to each heir. The instance never
   sends a share by email or SMS.
3. **Heirs unlock in one sitting.** All shares are entered on one page and
   submitted together, matching "get together to put their keys".
   *Confirmed by the owner on 2026-11-27 (Q-008, Q-032): shares are never
   accumulated across sittings.*

Related: ADR 0004, ADR 0009, ADR 0012, ADR 0016 (when unlock opens),
ADR 0017 (the interface), ADR 0018 (the trust model).
