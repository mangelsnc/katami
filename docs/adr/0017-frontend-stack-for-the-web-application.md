---
status: accepted
date: 2026-10-18
deciders: [mangel]
consulted: []
informed: []
---

# Frontend stack for the web application, in English and Spanish

## Context and Problem Statement

Eternia's interface is a set of web pages served by the owner's instance
(ADR 0018, ADR 0019): the owner's login, vault and document screens, the
check-in confirmation page, and the heirs' unlock page. Something has to build
them, test them, and translate them. Both points were decided on 2026-10-18:
the frontend stack is **Vue + TypeScript + Vite**, and the interface ships in
**both English and Spanish**.

This ADR records that choice and the constraints that come with it. The choice
is not cosmetic: the JavaScript dependency tree becomes part of what rule 2
requires to be reproducible, and a page that loads anything from elsewhere
would hand the heirs' shares to whoever serves it.

## Decision Drivers

* The stack and the two languages, fixed above
* Criterion 2 outranks technical quality, and the owner is fluent in web
  frontend
* Rule 2 and criterion 5: a reproducible build and a reviewable dependency tree
* ADR 0003: Node runs in the container like everything else
* ADR 0010: the project is written in English. A Spanish interface is product
  content for users, not project language, and needs a stated boundary
* The unlock page receives shares: nothing on it may come from another origin

## Considered Options

* Vue + TypeScript + Vite (the owner's choice)
* Svelte + TypeScript + Vite
* React + TypeScript + Vite

## Decision Outcome

Chosen option: **Vue 3 + TypeScript + Vite**, with **vue-i18n** for the two
languages and **Vitest** for frontend tests, because the owner chose it and is
fluent in it, which is a criterion 2 argument that outweighs the size
difference with Svelte.

### Constraints

* The frontend lives in `web/` and is built by Vite into static files that the
  server embeds (ADR 0019).
* The lockfile is committed and installs use `npm ci` inside the container.
* **Everything is served from the instance's own origin.** No CDN, no remote
  fonts, no analytics, no request to any other host. The server sends a content
  security policy that allows `'self'` and nothing remote (ADR 0019).
* **Cryptography stays in Rust.** The frontend sends user input to the server
  and shows the results. It never combines shares, derives keys or decrypts.
* The frontend test runner, when asked for one test by name, **fails if no
  test matches**, so a DoD criterion cannot pass on a filter that runs nothing.

### Languages

* Every user-visible string is a translation key. English and Spanish catalogues
  are JSON files under `web/src/locales/`. A test fails if a key exists in one
  catalogue and not the other.
* The language follows the browser's preference, defaults to English, and can be
  switched on every page, including the heirs' unlock page and the check-in
  page, whose visitors are not logged in.
* Messages the instance sends by email or SMS use the configured `language`
  (ADR 0016).
* **This is a scoped exception to ADR 0010.** Spanish is allowed in the Spanish
  catalogue because it is the product speaking to users. Code, comments, tests,
  identifiers and every other file stay English, and `make check-language`
  keeps enforcing that everywhere else.

### Consequences

* Good, because the owner works in a framework they already know, so screen
  work is spent on usability rather than learning.
* Good, because both audiences the contest cares about, Spanish-speaking jurors
  and an international user base, read the interface in their language.
* Good, because the security boundary stays on the Rust side, testable with the
  existing harness.
* Bad, because Vue's runtime and dependency tree are larger than Svelte's, so
  more to keep reproducible and to review.
* Bad, because every string is written twice, and a missing translation is a
  defect a test has to catch.
* Bad, because usability can only be judged by a person (ADR 0014), so every
  screen task carries a manual criterion that waits on the owner.

### Confirmation

* The catalogue parity test fails when a key is removed from either language.
* The server's content security policy test (ADR 0019).
* `make check-language` still fails on Spanish in any file outside the
  catalogues and the exceptions already recorded.

## Pros and Cons of the Options

### Svelte + TypeScript + Vite

* Good, because the smallest runtime of the three.
* Bad, because the owner is not fluent in it.

### React + TypeScript + Vite

* Good, because the largest ecosystem.
* Bad, because the owner chose Vue, and React's tree is no smaller.

## More Information

Related: ADR 0003, ADR 0010, ADR 0015, ADR 0016, ADR 0018, ADR 0019.
