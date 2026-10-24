# Open web decisions, for David

The owner's split of 2026-10-24: the engine and the server are this side's
work, the web portals are David's. These are the decisions left open on the
web side, with what is already true so none of them starts from nothing.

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
