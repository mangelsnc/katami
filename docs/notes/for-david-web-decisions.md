# Open web decisions, for David

The owner's split of 2026-10-24: the engine and the server are this side's
work, the web portals are David's. These are the decisions left open on the
web side, with what is already true so none of them starts from nothing.

## First thing to do: read the secrets screen cold

The owner closed T-028's manual criterion on his own reading, and then asked
for yours, which is the right instinct. The criterion is whether a person
understands the screen **unaided** — and he has watched it being designed, so
he cannot un-know what each secret is for. Only a reader who has not seen the
project can answer it.

Run `make install && make run`, log in at `http://localhost:5000` as `owner`
with the password in `deploy/eternia.toml`, create a vault with three heirs
and a threshold of two, and read the screen that follows as if you had never
heard of Eternia. Three questions, judged separately:

* Is it clear the vault password is the owner's alone, and that the shares go
  one per heir?
* Is it clear the destruction key is the only way to delete the vault, and
  that losing it is final?
* Does "shown once, never again" land **before** you have scrolled past it,
  or only after it is too late?

Then switch to Spanish and do it again with a second vault. Parity of keys is
checked by a test; whether the wording reads as native Spanish rather than
translated English is not, and it is unjudged today.

Getting this wrong is the mistake that loses a vault or leaves the heirs
unable to recover it, which is why it is the first thing here.

## A finding the secrets screen should answer

**The screen never says how many shares are needed.** Neither language
mentions it. Each share reads "One piece of the key that opens the vault
after you are gone. On its own it reveals nothing at all" — true, but a
reader cannot tell whether two of the three shares reconstruct the secret or
all three. That is arguably the most important fact about the scheme, and
the owner must act on it: he decides who gets a share knowing how many of
them have to agree.

Found by the T-028 verifier after the owner had already judged the screen, so
his reading did not account for it.

## The check-in page, and the one rule it must not break

T-032 built the server half of the dead man's switch's check-in and left the
page for you. The contract is small and one line of it is load-bearing.

**Mail gateways and link scanners fetch URLs on their own.** If opening the
link counted as proof the owner is alive, a spam filter would keep the switch
disarmed forever while the owner was dead. The server makes that impossible
from its side: `GET /api/check-in/{token}` is inert — it answers and changes
nothing — and only `POST` checks in. **A page that posts on mount reopens the
hole from the other side.**

So:

1. On mount it may call `readCheckIn(token)` and nothing else.
2. `confirmCheckIn(token)` is called from the button's click handler only —
   not from a watcher, not from a prefetch hint, not from a retry on mount.
3. The route is `/check-in/:token`; the SPA fallback already serves it and it
   is reachable without login, which it must be — the owner clicks it from an
   email.
4. The copy is already in both catalogues under `checkIn`: `title`, `lead`,
   `why`, `confirm`, `confirmed`, `spent`, `failed`.
5. `readCheckIn` returns `'spent'` rather than throwing on a dead link, so
   that is a render branch and not an error boundary.

`web/src/api.ts` has the three functions with five tests of their own. The
missing piece is the component and a test named
`check_in_page_posts_only_on_button`, which T-032's criterion 7 names and
which is now recorded as yours.

## The unlock page, and the address that must stay silent

T-033 built the server half of activation: when the dead man's switch fires,
every heir of every vault is emailed a link to `/unlock/{vaultId}`, and the
API behind that route starts answering. The page itself is T-034 and is
yours.

The contract:

* `GET /api/unlock/{id}` → `404` with `{"message":"not found"}` while the
  switch has not fired, **and the same `404` for an id no vault has**. After
  activation a real id answers `200` with `{"total": n}`.
* `total` is how many inputs to draw, one per heir. **`threshold` is not in
  the response and must not be shown.** ADR 0015 decided the page does not
  display k. It is presentation only — every share carries k in clear — but
  the page is not what hands it over.
* The heirs paste their shares and submit **once**, in one sitting. T-034
  defines the submit endpoint and the zip it returns; it does not exist yet.

Two rules carry over from the server side and are easy to break from the
page:

1. **The 404 must stay indistinguishable.** The server makes a real closed
   vault and an unknown id byte-identical — same status, same headers, same
   body — because a vault id that answered differently would tell a scanner
   that a vault exists and that its owner has stopped answering.
   `unlock_address_hidden_until_activation` pins that. A page that renders
   "this vault is not open yet" for one and "no such vault" for the other
   reopens the hole from the client side: the distinction has to be invisible
   to the person probing, which means one message for both.
2. **A check-in reopens the gate.** ADR 0016's assumption 5: if the owner
   reappears after activation, the unlock addresses close again and a page
   that was open starts getting `404`. Treat that as a normal render branch,
   not an error — the owner is alive, which is the good outcome.

### The open question

**What does an heir see on a `404`?** The server cannot decide this, because
the whole point is that the two cases are identical to it. Whatever single
message the page shows has to work for an heir who arrived too early, an heir
whose owner has just checked in, and a stranger typing ids — without telling
the third one which of the three they are. Writing a sentence that is honest
to the first two and uninformative to the third is a copy problem, and it is
the one this task could not settle from the server side.

Both catalogues already carry the heirs' notice wording in
`crates/server/notices/en.json` and `es.json`, which is the tone to match: it
is what the heir read in the email just before clicking.

## Structure

The frontend is `web/`, entirely separate from the Rust in `crates/`. It can
be worked on without touching Rust.

**One Vue project or two?** Today there is one. The heirs' portal will need
its own pages, and the question is whether they live in this project or in a
second one (`web/owner`, `web/heirs`). One project is simpler and matches
ADR 0019's single embedded bundle; two keeps the heirs' bundle free of
everything the owner's screens pull in, which matters because an heir may be
on a phone on a bad connection. Cheap to decide now, expensive once screens
exist.

## Constraints that are not negotiable

These come from decisions already accepted, not from preference:

* **The heirs install nothing** (ADR 0022). No software, no download, no
  sign-up between an heir and their unlock page. The self-selection argument
  that justifies asking the owner for Docker applies to the owner and only to
  the owner.
* **The served page must satisfy the instance's own content security policy**:
  no inline script, no inline style, no remote origin, no `data:` URI, no
  `eval`. `crates/server/tests/assets.rs` fetches the page and checks it
  against the policy in its own response. T-054 widens that check to the
  stylesheet and the JS bundle, which it does not yet cover.
* **English and Spanish at parity**, enforced by a test in both directions.
  ADR 0017 records the Spanish catalogue as a scoped exception to ADR 0010;
  no Spanish outside it, and `make check-language` inspects `.vue` and `.ts`.
* **The language follows `navigator.languages`**, defaults to English, and is
  switchable on every page including the unlock page (ADR 0017). Not the
  owner's configured language: an heir has configured nothing and has no
  relationship to the owner's preference.

## Design findings, recorded rather than acted on

A design hook flagged `web/src/style.css` twice, both for a thick coloured
border on one side of a card — a recognisable tell of generated interfaces:

* `.warning` (around line 144)
* `.item` (around line 180), where the border colour distinguishes the
  secrets the owner keeps from the shares they hand out

They were left standing deliberately. On the secrets screen that border is
doing work rather than decoration — it separates what the owner keeps from
what they give away, and confusing the two is the mistake that loses a vault.
It is not carried by colour alone: each group also has its own background, so
it survives colour blindness. The finding is real as a pattern; whether a
subtler treatment reads as clearly is a judgement for whoever owns the design.

## What exists today

T-028 built the owner's login, the vault list, the create form and the
one-time secrets screen, with catalogues in both languages. It is verified
on the automated side; the owner judged it usable in English.

The contract the screens use, from `crates/server/src/vaults.rs`:

* `GET /api/owner/vaults` → `[{id, name, threshold, total}]`, or `401`
* `POST /api/owner/vaults` with `{name, threshold, heirs:[{name,email,phone}]}`
  → `201` with `{vault, password, destruction_key, shares:[{heir, share}]}`,
  `400` on an invalid vault, `401` without a session

The three secrets in that response exist exactly once. Nothing stores them and
no later read returns them, which is the property the create screen's design
has to make legible.

## The settings pages, and one rule on them that is load-bearing

**Added 2026-10-26.** This is new work and it is yours. It can be read on its
own; nothing below assumes you followed the discussion that produced it.

The owner asked for it in these words, translated: *"I do not want a command, I
want an interface — all of that has to be configurable through the interface.
Remember it has to be friendly for users of every level."* He said that after
being shown a design where the owner would have set a security code by running
a terminal command. He was right to refuse it: ease of use is the
second-heaviest judging criterion in the contest, behind privacy impact only.

So there is a **settings area**, behind the owner's existing login, from which
they set and change: the login password, two security codes, an emergency
contact and the channel that reaches them, and two waiting periods. The server
side is specified in `docs/adr/0024-comparable-secrets-are-hashed.md` and is
being built as T-071; the pages are yours.

### What the instance holds, so the pages do not promise otherwise

Every one of those credentials is stored as a one-way hash. **The server does
not know what the owner's password or either code is.** It can only answer
whether a value somebody just typed matches.

That decides the shape of the pages, and it is not negotiable:

* There is **no "show" button, no masked preview, no partial reveal** for any
  of them. There is nothing to reveal — the value does not exist on the server.
* The honest rendering of an existing credential is **"set" or "not set"**, plus
  a field to replace it. The read endpoint returns exactly that and nothing
  more.
* **Forgetting a code is normal and the page should make replacing one feel
  routine**, because looking the old one up is impossible. A page that treats a
  change as an alarming operation pushes owners toward codes they will not
  forget for the wrong reason — writing them down beside the server.

### The one rule that is load-bearing

One of the two codes is a **duress code**: the owner types it instead of their
normal code when they are being coerced, and the instance quietly stops the
dead man's switch and alerts their emergency contact, while the screen shows an
ordinary success. The whole mechanism depends on an observer not learning that
a second code exists.

That rule applies to **the check-in page** — the page the owner lands on from
the notice, which is the one somebody may be reading over their shoulder. It is
specified in `docs/adr/0023-final-grace-period-and-channel-diversity.md`, clause
7.2, and it is absolute: no second button, no "being coerced? use this code
instead", no hint in either language's copy. That page shows one field and one
button.

**The settings page is the opposite case and should say it plainly.** Its
reader is the owner deciding what to configure, with a session, at their own
screen. A settings page that hides the feature from the person setting it
configures nothing. So: name it, explain what it does, explain that it freezes
the switch and alerts the contact, and explain that it looks like a normal
confirmation to anyone watching. That explanation is the thing that makes the
owner remember the code when it matters.

Two things it still must not do:

* Never display either code's value. See above — it does not have it.
* Never make the duress code's own field look different in a way that would
  show up in a screenshot of the page pasted into a support request. The
  existence of the field is already visible to anyone with the owner's session;
  that is a limit the design accepts, and it is written down in ADR 0024 as
  something hashing does *not* fix.

### Open questions that are partly yours

* **Q-035 — how far the settings area goes.** Whether the provider credentials
  (the mail and SMS API keys) and the deployment settings (data directory,
  public address, language) also move into the interface, or stay in the
  configuration file. The recommendation is that the credentials move and the
  deployment settings do not, but it is open. It decides how many pages this is.
* **How a non-technical owner is meant to choose a waiting period.** Two of
  these settings are durations — how long after the last missed check-in the
  switch waits before firing, and how long a duress freeze lasts. The defaults
  are seven days and thirty days. A free-text duration field invites `7` with
  no unit; a dropdown of sensible spans probably reads better, but the owner's
  own scenario was escaping a situation, and only they know how long that takes.
  This is a usability judgement and it is unowned today.

### What exists today

Nothing. No settings route, no page, no catalogue entries. The server endpoints
are T-071 and they are not built yet either, so the contract above is what
ADR 0024 specifies rather than what you can call.
