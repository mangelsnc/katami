---
status: accepted
date: 2026-11-07
deciders: [mangel]
consulted: []
informed: []
---

# The owner's design artifacts are the visual authority, and the design system's tokens are the only source of styling

## Context and Problem Statement

ADR 0017 fixes the frontend's stack and its two languages. It says nothing
about how the interface looks, and the screens built so far (T-026, T-028)
carry a hand-written stylesheet, `web/src/style.css`, whose colours, sizes and
fonts were chosen by whoever wrote it.

The owner has since produced three design artifacts and wants the frontend to
follow them:

* a **design system** named "Eternia": a brand book with content rules, four
  colour themes, a type scale, spacing, radii, sizes and fourteen components
  written as framework-agnostic CSS classes (`et-` prefix);
* an **owner console canvas** with eight artboards: log in, the dashboard
  (vaults and the dead man's switch panel), create a vault, the one-time
  secrets, a vault's sealed documents, adding a document, the destroy dialog
  and the check-in page;
* a **heir pages canvas** with four artboards of the unlock page: empty, keys
  that do not open the vault, opened with the download, and Spanish on a phone
  in the dark theme.

None of them is registered in the repository. They live as artifacts in the
owner's account, they change by publishing a new version, and the two canvases
were drawn against an earlier version of the design system than the current
one. Without a decision, each screen task would pick its own reading of which
version, which file and which of two disagreeing sources to follow, and
"matches the design" would be unverifiable.

Reading them also shows that they disagree in places with each other, with
accepted ADRs and with what the server can provide. Those disagreements are
listed below; settling the ones that change the product is the owner's.

## Decision Drivers

* Criterion 2 (ease of use) outranks technical quality. A coherent, deliberate
  interface is where that criterion is judged.
* ADR 0017 and ADR 0019: everything is served from the instance's own origin
  under a content security policy that allows `'self'` and nothing remote.
* ADR 0001: what is committed is published irrevocably, so what is copied into
  the repository is decided, not incidental.
* ADR 0014 and ADR 0021: whether a screen looks like its artboard is a human
  judgement and belongs to the owner; what can be decided by a command must be.
* ADR 0011: a property held only by convention ages silently. "Use the tokens"
  needs a check, not a comment.

## Considered Options

* **A. The artifacts are the authority, pinned by version; the design system's
  token and component CSS is copied verbatim into `web/` and is the only source
  of styling, enforced by a check.**
* **B. The artifacts are inspiration; each screen task restyles by hand.**
* **C. The artifacts are the authority, and their values are re-typed into a
  stylesheet of our own.**

## Decision Outcome

Chosen option: **A**, because it is the only one under which "this screen
follows the design" has a fixed referent (a version id), and "no value was
invented" can be decided by a command.

### 1. The pins

Each artifact is pinned by its version id. The pinned version is the authority;
a newer version becomes authoritative only when the pin is moved.

| Key | Artifact | Address | Pinned version |
|---|---|---|---|
| `design-system` | Design system "Eternia" | shared as `https://claude.ai/artifact/Y8KjMijXWpeozie3AH3dKo`; the canvases reference it as `https://claude.ai/code/artifact/fc110c3c-f97e-4fd1-8a35-98d9e2943942` | `1794044288-b54c` |
| `owner-console` | Owner console canvas | `https://claude.ai/code/artifact/5c34aa34-fba6-4b19-b69c-e58e28bfc63e` | `1794044222-bc98` |
| `heir-pages` | Heir pages canvas | `https://claude.ai/code/artifact/94e7bde9-bf84-4b20-b390-3873466fe1d6` | `1794044284-eb8e` |

The artboards, by key, as each canvas's own index lists them:

* `owner-console`: `Main.dc.html` (log in), `Dashboard.dc.html` (your vaults and
  the switch), `CreateVault.dc.html`, `Secrets.dc.html` (one-time secrets),
  `Vault.dc.html` (sealed documents), `AddDocument.dc.html`,
  `DestroyDialog.dc.html`, `CheckIn.dc.html` (the page from the email link).
* `heir-pages`: `Main.dc.html` (unlock, empty), `Unlock-failed.dc.html`,
  `Unlock-download.dc.html`, `Unlock-es-phone.dc.html`.

The pins, the artboard names and the token names are recorded as data in
`docs/design/pins.json`, which the task validator reads (see Confirmation).
**That file alone holds the pins** (amended 2026-11-07, see section 9): the
table above records the versions this ADR was accepted with, and nothing checks
it against the file. Moving a pin is a change to `pins.json` that says in its
message what changed between the versions. The artifacts are in
the owner's account and not public, so the pin records **which** version is
meant; it does not make the version available to a reader of the repository.

**The design system the canvases were drawn against.** Both canvases record
the design system at version `1792946897-cda4`, not the pinned
`1794044288-b54c`. That drift was measured on 2026-11-07 and does not matter
for tokens:

* every colour and shadow the owner canvas declares inline (24 per theme, light
  and dark, four of them under shortened names: `raised`, `sunken`, `muted`,
  `shadow`) is equal to the current design system's owner theme value of the same token.
  The one token it omits, `focus`, equals `ink` in both owner themes, and the
  canvas draws its focus ring in `ink`;
* every `et-` class and every custom property the heir canvas uses exists in the
  current `bundle.css` and `tokens.css`;
* every font size and line height either canvas uses is a step of the current
  type scale, except one heading on the phone artboard (below).

The older version itself was not available to compare, so what was shown is
that nothing the canvases use is missing from, or valued differently in, the
current one. The current version is the pin for tokens and components.

### 2. Which source wins

From strongest to weakest:

1. **An accepted ADR.** A board that contradicts one is not followed on that
   point. The disagreement is listed below and put to the owner, who either
   changes the board or supersedes the ADR.
2. **The design system**: its tokens, its component CSS and the rules in its
   brand book and component pages (voice, vocabulary, accessibility, what each
   component must and must not do).
3. **The canvas artboards**: layout, which components appear on which screen,
   the flow between screens, and the English copy.

Where a board's styling disagrees with the design system, the design system
wins. Measured cases: the owner canvas pads buttons by 20px and small buttons
by 14px (off the 4px scale; the design system uses `space-5` and `space-4`),
dims disabled buttons by opacity (the design system recolours them to
`surface-sunken` and `ink-muted`), uses a `btn-danger-outline` class the design
system does not define, styles the pressed language button differently, and
sets one heading at 34px on the phone artboard, which is not a step of the
scale. Each of these follows the design system.

**Copy.** A board's English text is the target for the screen it draws, unless
it states something an accepted ADR or the running code makes false. Spanish
is written to the design system's content rules and vocabulary table, in the
Spanish catalogue only (ADR 0017's scoped exception to ADR 0010). Where a task
changes a string, the change is to the catalogue key, in both languages.

### 3. What is copied into the repository, and what is not

Copied, into `web/src/design/`, byte for byte from the pinned design system:

* `tokens.json`, the source the design system generates its CSS from;
* `components/bundle.css`, as `bundle.css`;
* `tokens.css`, **without its four `@font-face` rules** until the fonts are
  settled (section 5). Without them, every family falls through to the system
  fonts already named in the token's own stack.

These files are never edited in place. A change to them is a new export of a
new pinned version. Layout the design system does not provide (page widths,
the header's arrangement, a screen's grid) is written in the application's own
stylesheet, and only with `var(--…)` tokens and the type classes.

Recorded, not copied: `docs/design/pins.json` (section 1).

**Not copied**: the brand book, the component pages, the previews, the canvases
and their artboards, and the font files. Everything in that list is published
irrevocably the moment it is committed (ADR 0001), and none of it is needed to
build or to verify the application. Whether the brand book and the canvases
should be published as documentation was the owner's call (Q-046, answered
2026-11-07): the brand book and the component pages are to go under
`docs/design/` once the owner has re-read them as a published document; the
canvases are not published. Until then the conservative default holds, because
a file can be added later and never withdrawn.

### 4. No styling value is invented

Outside `web/src/design/`, no stylesheet or component under `web/src/`, and not
`web/index.html`, may contain:

* a colour literal: a hex colour, a colour function (`rgb()`, `hsl()` and the
  rest), or a named colour in a colour-bearing property;
* a length with an absolute or font-relative unit (`px`, `rem`, `em`, `ch` and
  the like) other than zero;
* a `font-family`, `font-size`, `line-height`, `letter-spacing` or `font`
  declaration whose value is anything but a `var(--…)` token or `inherit`. Type
  is set with the design system's type classes (`display`, `title-1` … `secret-sm`);
* an inline `style` attribute, static or bound. The content security policy
  allows no inline style, and a style attribute is where invented values hide.

Test files are excluded. The rule is enforced by `make check-design-tokens`,
part of `make check`.

### 5. Fonts

The design system names three families, all self-hosted: Source Serif 4 for
headings, Atkinson Hyperlegible Next for everything read and pressed, and
Atkinson Hyperlegible Mono for secrets, chosen so a share copied by hand does
not confuse 0 with O or 1 with l. Its brand book says all four files are under
the SIL Open Font License.

That is the artifact's claim, and it was not verified. The files' provenance
is unknown: their names (`SourceSerif4-Variable.woff2` and so on) are not the
names the upstream projects release under, so they may have been converted or
subset. The Open Font License requires its text to travel with the fonts, and a
modified font may not keep a Reserved Font Name; Source Serif's licence is
reported to reserve the name "Source". A modified file shipped under that name
would be a licence breach published irrevocably.

So, as the owner decided (Q-045, 2026-11-07; repositories and releases
confirmed 2026-11-08, see the amendment below):

* the artifact's font files are **not** committed;
* until fonts are vendored, the system fonts in each token's stack are used;
* fonts are vendored unmodified from their upstream sources -- Adobe's
  `adobe-fonts/source-serif` release `4.005R`, and the Google Fonts
  repositories `googlefonts/atkinson-hyperlegible-next` and
  `googlefonts/atkinson-hyperlegible-next-mono` at pinned commits -- each
  beside its licence text, each pinned by SHA-256 in `docs/design/pins.json`
  with a command that re-downloads and compares, and served from the
  instance's own origin (T-092). Giving a file the name the design system's
  `tokens.css` expects is not modifying the font: its bytes and its internal
  font name are unchanged.

*Amendment, 2026-11-08:* as accepted, this section named the Mono family's
repository `atkinson-hyperlegible-mono`. No such repository exists; the
family is published from `googlefonts/atkinson-hyperlegible-next-mono`. The
owner confirmed that repository, the two pinned commits, the Source Serif
release and the exact files under Q-045. The decision itself is unchanged,
which is why this is an amendment and the ADR stays `accepted`. The files,
URLs and hashes live in `docs/design/pins.json` and T-092, not here.

### 6. No remote origin, whatever a board loads

Every owner canvas artboard loads its fonts from `fonts.googleapis.com`. That
is a property of the mockup, not of the application. The policy of ADR 0017
and ADR 0019 stands unchanged: nothing is fetched from another origin, the
server's content security policy names only `'self'`, and T-054's test fails on
any served asset that reaches elsewhere. The design system's own brand book
says the same ("never link Google Fonts").

### 7. Icons

The design system names no icon set. Until one is chosen by a further
decision, icons are inline SVG in the bundle, drawn with `currentColor`,
`aria-hidden`, and always beside a word: the callout marks are single glyphs,
and the vault row's lock is the outline the owner canvas draws inline. No icon
library becomes a dependency without its own decision, since ADR 0017 counts
every runtime dependency against reproducibility.

### 8. Themes

`data-theme` on `<html>` selects the scheme, following `prefers-color-scheme`:
`owner-light` or `owner-dark` on every owner screen **including the check-in
page**, which belongs to the owner although it is reachable without login;
`heir-light` or `heir-dark` on the unlock page and nowhere else.

### 9. How a task names its design

A task that builds or changes a screen names, in a `design` field, the
artboards it implements (as `key/board`), the tokens it uses, and any state it
must build that no artboard draws, each with the open question that covers it.
A task under ADR 0017 with no screen says so in the same field. Judging the
result against the artboard is a manual criterion that names the board and
what to compare; the owner closes it (ADR 0014).

The validator checks the field against two sources only: the boards and tokens
registered in `docs/design/pins.json`, and, for a gap, that its question id has
a `### Q-NNN` heading in `docs/tasks/OPEN-QUESTIONS.md`. It does not read this
ADR, and the pinned version ids need not appear in its text.

#### Amendment, 2026-11-07: the registry is not cross-checked against this ADR

As accepted, this ADR had `make validate-tasks` also reject a registry whose
version ids are not the ones in the pin table of section 1, so the table and
`pins.json` could not drift apart. That check matched identifiers, not what
the prose says, but it made the validator open this ADR, and Q-040's standing
rule is that checks do not test the documentation. Asked under
Q-044, the owner chose to drop it ("B", 2026-11-07): `pins.json` alone holds
the pins, and the question-id check on gaps stays, since it matches an
identifier and not what a question says. The cost is accepted knowingly: the
table in section 1 can fall behind the file, and when it does the file is
right. The decision itself -- the artifacts pinned by version, tokens copied
verbatim, enforced by command -- is unchanged, which is why this is an
amendment and the ADR stays `accepted`.

### Where the artifacts disagree with an accepted ADR or with the code

| # | Board | What it shows | What holds today | Resolution |
|---|---|---|---|---|
| 1 | `owner-console/Vault.dc.html`, `AddDocument.dc.html` | A vault opens without its password and lists document titles and seal dates; documents can be deleted without the password; "nobody can read it here, not even you"; the vault password is asked once per added document | ADR 0015: titles are sealed with their bodies, and adding, listing, reading and deleting all need the vault password, which also lets the owner read. The design system's VaultList page agrees with ADR 0015 ("Open leads to the vault password prompt") | ADR 0015 holds; the owner confirmed it (Q-047, 2026-11-07) |
| 2 | `owner-console/Dashboard.dc.html`, `DestroyDialog.dc.html` | Each vault row and the destroy dialog give a document count | The vault list returns id, name, k and n. Under ADR 0015 the count of a vault's documents is not offered without its password | Not shown outside the opened vault (Q-047, 2026-11-07) |
| 3 | `owner-console/Dashboard.dc.html`, activated state | Hides "Check in now"; "checking in now does not take that message back" | ADR 0023 clause 5: a check-in cancels an activation until a vault is opened. The design system's SwitchStatus page agrees ("checking in now closes the unlock pages again") | ADR 0023 holds; the board's activated state is not followed |
| 4 | `owner-console/Dashboard.dc.html`, undelivered state | "Check the provider settings in your configuration file" | Q-035 (answered 2026-10-27): the provider credentials move to the interface | The copy points at the settings, not the file, once T-071 and its pages exist; until then the file is where they are, and the copy may say so |
| 5 | `owner-console/Main.dc.html` | "Use the username and password written in your instance's configuration file"; "Forgot it? Open the configuration file" | True today. After T-070 (ADR 0024) the file holds only an initial credential, replaced by a hash at first login | Followed now; T-070 owns revising it |
| 6 | `owner-console/CheckIn.dc.html` | No code field | ADR 0023 clause 7 and ADR 0024: the check-in page takes the check-in PIN when one is configured | The field is T-067's; it is drawn by nobody (Q-049) |
| 7 | `owner-console/CheckIn.dc.html` | "Last check-in …" on the confirmation; "your next request goes out on …" after it | The token read returns only whether the link is usable; the confirmation returns no date | The next-request date needs a server change (T-090). The last check-in is not shown to whoever holds the link (Q-048, 2026-11-07) |
| 8 | `owner-console/CheckIn.dc.html` against the design system's CheckIn page | Spent link: "This link has already been used"; the design system says "This link has expired. Log in to check in from your dashboard." and names the token's expiry | The server answers every unusable token the same way and has no expiry date to give | The board's wording wins over the component page (section 2); no expiry is shown |
| 9 | `owner-console/Secrets.dc.html` | One confirmation checkbox | The current screen also asks for a tick beside every secret before the confirmation | The board is followed (Q-051, 2026-11-07) |
| 10 | `owner-console/Secrets.dc.html` | A share is titled with the heir's name only | T-055: two heirs may share a name; the heading carries a short identifier and the download name the whole one. The design system's SecretValue and HeirRow pages keep the identifier | The identifier stays |
| 11 | `heir-pages/*` | The placeholder `et1-…` and sample keys of dashed groups | A share is the compact JSON the server encodes; the vault password and destruction key have their own format (ADR 0015) | No placeholder implies a format a share does not have |
| 12 | `heir-pages/Unlock-es-phone.dc.html` | Spanish addressed to the heirs in the plural familiar form | Not decided before Q-050 | The heirs are addressed as "ustedes" (Q-050, 2026-11-07) |
| 13 | none | The final grace period, the duress freeze, the settings pages, the check-in code field, and what an heir sees after a cancellation are not drawn | ADR 0023, ADR 0024, Q-035 require them | Built in the design system's vocabulary and judged by the owner; redrawn later if the owner dislikes them (Q-049, 2026-11-07) |

### Consequences

* Good, because "follows the design" has a referent a reviewer can name: an
  artboard of a pinned version, and a token list a command checks.
* Good, because the colours, the type scale and the accessibility rules the
  design system carries (4.5:1 text, a 2px focus ring in `ink`, 44px controls,
  status never by colour alone) reach every screen at once, instead of being
  re-derived per screen.
* Good, because the content rules ("never threshold", "say k of n as a
  sentence", "share" to the owner and "key" to the heir) give the copy a
  standard both languages are written to.
* Bad, because the authority lives in an account the public cannot open. A
  juror or contributor reading the repository sees the tokens and the pins,
  not the boards, unless Q-046 publishes them.
* Bad, because the canvases already disagree with three accepted ADRs (rows 1,
  3 and 6), so following "the design" is not mechanical: each screen task
  carries its row of the table above, and T-029 matches its boards only as
  ADR 0015 reads them (Q-047).
* Bad, because until the fonts are vendored the screens use system fonts, and
  the mono family that keeps 0 apart from O in a hand-copied share is the one
  most likely to fall back to something less clear.
* Bad, because a verbatim copy that may not be edited means a design system
  defect (the danger button's hover is a `filter`, and `bundle.css` itself
  contains literal sizes) is fixed upstream and re-exported, not patched here.

### Confirmation

* `make check-design-tokens` fails on any colour, length or font literal, or
  any inline style, in `web/index.html` or under `web/src/` outside
  `web/src/design/` (T-087).
* The SHA-256 of each file in `web/src/design/` equals the value recorded for
  it in `docs/design/pins.json` (T-087).
* `make validate-tasks` rejects an open task under ADR 0017 without a `design`
  field, a `design` that names an artboard or a token the registry does not
  list, or a gap that cites no existing open question (T-086). It does not
  compare the registry with this ADR (section 9, amended 2026-11-07).
* T-054's served-asset test keeps failing on any request to another origin.
* Each screen task ends with a manual criterion naming its artboards and what
  to compare; the owner closes it.

## Pros and Cons of the Options

### A. Authority pinned by version, tokens copied verbatim, enforced

* Good, because both properties that matter, "from the design" and "not
  invented", are decided by commands.
* Bad, because it adds a registry, a check and a validator rule to maintain.

### B. Inspiration only

* Good, because it costs nothing now.
* Bad, because nothing can be checked, and every screen drifts on its own.

### C. Authority, values re-typed

* Good, because the stylesheet stays in one file of our own.
* Bad, because a re-typed value is an invented value that happens to match
  today; the first upstream change makes it wrong silently.

## More Information

* ADR 0001 — irrevocable publication, which bounds what is copied
* ADR 0010, ADR 0017 — English everywhere, with the Spanish catalogue as the
  scoped exception; the board copy follows it
* ADR 0014, ADR 0021 — the manual comparison against an artboard is the owner's
* ADR 0015, ADR 0023, ADR 0024 — the accepted decisions some boards contradict
* ADR 0019 — the content security policy
* Q-044 to Q-051 in `docs/tasks/OPEN-QUESTIONS.md`
* T-086 (registry and validator rule), T-087 (tokens into `web/`, the literal
  check), T-088 and T-089 (the owner screens T-028 built), T-090 (the
  next-request date), T-091 (the check-in page), T-092 (fonts); T-029, T-034,
  T-037, T-064, T-067, T-068 and T-071 carry the `design` field
