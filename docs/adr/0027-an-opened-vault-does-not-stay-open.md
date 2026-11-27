---
status: accepted
date: 2026-11-27
deciders: [mangel]
consulted: []
informed: []
---

# An opened vault does not stay open: every unlock needs the heirs' keys, and the instance keeps no record of one

Accepted 2026-11-27 (Q-056), option O2.

Corrects clause 5 of
[ADR 0023](0023-final-grace-period-and-channel-diversity.md) (`### 5. Late
cancellation, until the vault opens`) and the paragraph of its `### Confirmation`
that tests it. ADR 0023 is not superseded: its final grace period, channel
minimum, notice rule, duress signal and the rest of clause 5 stand. Only the
**end** of late cancellation, and what a completed unlock leaves behind, change.

## Context and Problem Statement

ADR 0023 clause 5 decided that a check-in after activation cancels it "up to the
moment a vault is opened", and that "an unlock already completed cannot be
undone": a vault whose unlock has completed stays open across a later check-in,
while the vaults not yet opened close.

That rule needs the instance to **remember that a vault was opened**, from the
moment of the unlock until the next check-in, across restarts. The only place an
instance keeps anything across restarts is its data directory. T-098 criterion 6
requires that a successful unlock leaves every file of the data directory
byte-identical and adds none, so the two could not both hold.

**The owner decided on 2026-11-27: an opened vault does not stay open.** Every
unlock needs the heirs' keys again, and the instance keeps no record that a vault
was opened — not on disk and not in memory. T-098 criterion 6 stands unchanged.

What remains is to state what that does to late cancellation, which clause 5
defined by reference to the record that no longer exists.

## Decision Drivers

* The owner's decision of 2026-11-27, above
* ADR 0018: the instance sees the shares and the plaintext at unlock; the less
  it retains about an unlock afterwards, the less a later copy of its disk shows
* ADR 0015: a copy of the instance's disk alone must reveal no document, and an
  unlock is one request that holds nothing between requests (assumption 3,
  confirmed 2026-11-27, Q-008 and Q-032)
* ADR 0023's choice of **C2** over C1: the owner's veto is meant to outlast the
  activation event, because a false positive is the worst failure of the product
  (ADR 0005)

## Considered Options

* **O1. Keep clause 5 as written**, persisting an opened flag per vault — the
  collision with T-098 criterion 6, and the record the owner has ruled out
* **O2. A late check-in closes every vault, whenever it arrives** — with no
  record, the instance cannot tell an opened vault from an unopened one, so it
  treats them alike
* **O3. A check-in after activation cancels nothing** — ADR 0023's C1, which is
  also consistent with keeping no record

## Decision Outcome

Chosen: **O2**. It is what the owner's decision means once clause 5 is read
without the record: a vault "does not stay open" only if something closes it,
and the one event that closes unlock addresses is a check-in. O3 would satisfy
"no record" by withdrawing the late veto the owner chose in ADR 0023 (C2), which
the decision of 2026-11-27 did not touch.

Clause 5 of ADR 0023 now reads, in substance:

* **A check-in after activation cancels it, at any time, for every vault.** It
  closes every vault's unlock address again — those heirs have already unlocked
  included — and starts a fresh cycle from the first step. The window has no end
  defined by an unlock, because the instance does not know whether one happened.
* **What was downloaded cannot be undone, and nothing pretends otherwise.**
  A zip the heirs have taken is theirs; the cancellation only stops the instance
  from releasing the contents again.
* **An unlock leaves nothing behind.** No flag, no timestamp, no counter, no
  session or cookie that opens the vault without the inputs. A second unlock of
  the same vault, before any check-in, needs the heirs' inputs again and succeeds
  with them.
* Unchanged from ADR 0023: no share survives a cancellation (under the
  one-sitting unlock none is ever held between requests), heirs are not told of
  a cancellation, and an heir who opens their link afterwards gets the answer an
  unknown id gets.

### Consequences

* Good, because the unlock writes nothing anywhere, so T-098 criterion 6 holds
  without an exception, and a copy of the disk taken after an unlock is
  indistinguishable from one taken before.
* Good, because the owner's veto now lasts as long as the activation does, which
  only ever moves the switch in the safe direction ADR 0023's consequences
  require: nothing here makes a vault open sooner.
* Bad, because **the owner cannot learn whether heirs downloaded a vault.** After
  a late check-in the instance knows the switch had activated and the heirs were
  notified, and nothing more. The dashboard can say that the contents may have
  been downloaded; it cannot say whether they were. An owner who needs to know
  has to ask the heirs.
* Bad, because heirs who unlock and then lose the zip can unlock again only while
  the activation stands. After a late check-in they cannot, until the switch
  activates again — which is the point of a check-in from a living owner.
* Neutral, because a vault stays unlockable from activation until a check-in, as
  many times as the heirs submit k valid inputs. Each unlock is the same
  exposure ADR 0018 already accepts: the instance sees the shares and the
  plaintext for the length of the request.

### Confirmation

Replaces the corresponding paragraph of ADR 0023's `### Confirmation`.

Tests that a check-in after activation and before any unlock closes every
unlock address; that a check-in after a **successful** unlock closes that
vault's address too, so that the same inputs which unlocked it then get the
closed answer; that an unlock leaves nothing behind that opens the vault without
the inputs, while the same inputs unlock it again; and that no share survives a
cancellation. T-062 holds these. T-098 criterion 6 holds that the unlock writes
nothing to the data directory.

## Pros and Cons of the Options

### O1. Keep clause 5, persist an opened flag

* Good, because a released vault stays reachable for heirs who lose the zip.
* Bad, because it writes to the data directory during unlock, which T-098
  criterion 6 forbids, and leaves a record on disk of when the estate was
  opened.
* Bad, because the owner has ruled out the record.

### O2. A late check-in closes every vault

* Good, because it needs no record and keeps the late veto.
* Bad, because the owner is not told whether anything was downloaded.

### O3. A check-in after activation cancels nothing

* Good, because it needs no record and is a single instant.
* Bad, because it withdraws the late veto ADR 0023 chose, which the owner's
  decision of 2026-11-27 did not ask for.

## More Information

* **Q-056** — answered 2026-11-27: accepted, O2.
* Related: ADR 0015, ADR 0018, ADR 0023; T-062, T-098.
