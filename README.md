# Eternia

Split a secret among people you trust, so that none of them can read it alone
and a large enough group can recover it when it is needed.

Eternia is a **web application you host yourself**. You run one instance, on a
machine you control; it keeps your documents encrypted, it checks on you
periodically, and if you stop answering it gives your heirs a page where they
can put their shares together and get the documents back. Nobody else runs
anything: there is no service to sign up to and no address shipped with the
software. Your heirs install nothing — they need a browser and a link.

> **Status: in development.** The cryptographic engine, the storage layer and
> the instance's login exist. The vault interface, the dead man's switch and
> the unlock page do not. Do not use it for real secrets yet. It has not been
> audited by third parties.

## The problem

Some secrets have to survive the loss of a device, or of its owner: a wallet
recovery phrase, the master password of a password manager, signing keys,
documents, instructions.

Today the options are bad. Trust a company, which can shut down, be acquired,
or be compelled to hand over what it holds. Or print a sheet of paper and hide
it, where it gets lost, burns, or is found by the wrong person.

## How it works

You install the instance with Docker and open it in your browser
([ADR 0022](docs/adr/0022-docker-as-the-install-path.md)). You log in with the
username and password you wrote in its configuration file; there are no
accounts, and no registration.

For each vault you create, the instance generates a data key, encrypts the
documents under it, and splits that key among the heirs you name
([ADR 0015](docs/adr/0015-vault-model-and-what-heirs-hold.md)). *k* of *n*
shares are needed to put the key back together: a single share reveals
nothing. The shares are handed to you once, at creation, and are never stored
on the instance.

The instance then sends you a check-in link periodically. While you keep
answering, nothing happens. When you stop answering for long enough, it emails
your heirs a link to the unlock page
([ADR 0016](docs/adr/0016-check-in-pipeline-for-the-dead-mans-switch.md)).
There, *k* of them type in their shares, the instance reassembles the key and
returns the documents as a download.

**This part is designed, not built.** Today the instance has a login and a
storage layer; it has no vault interface, no check-in pipeline and no unlock
page. See *Status* below for exactly what exists.

## Trust model: what your instance can see

ADR 0018 is explicit about this, and so is this README: **the instance is
trusted, and it is trusted with a lot.** "You host it yourself" changes who
the operator is. It does not make the operator harmless.

**At unlock, your instance sees everything.** The heirs type their shares into
a page it serves. It combines them, derives the data key, decrypts the
documents and builds the download. For that moment the shares, the key and the
plaintext are all in its memory. Whoever controls the instance's code controls
that page, and a modified instance can record every one of them.

**It stores in clear what it needs to run unattended**: your heirs' names,
email addresses and phone numbers, your vault names and thresholds, the
schedule of the dead man's switch, and the credentials of whatever mail
provider you configure. None of that is encrypted, because the instance has to
use it while you are not there.

**It decides when the switch fires.** That gate is enforced by the instance's
code, not by cryptography. Whoever controls the instance can activate it early,
or never.

**It observes your heirs.** Every request to it carries a source IP and a TLS
fingerprint, which for an heir who is not behind Tor or a VPN identifies them
regardless of which address they were contacted at. The instance also sees who
polled and who did not, when, how often, and with what errors — and silence on
a known address is itself a signal. All of it is visible to whoever holds the
machine. ADR 0018 requires that no request body ever reaches a log, because an
unlock request carries shares; the instance logs no request today, and the test
that will hold that rule once there is request logging has not been written.

**Whoever carries your mail sees who your heirs are.** The instance does not
deliver mail itself. It hands each notice to a provider, and two are planned:
**Resend**, a vendor you sign up with, and **generic SMTP**, where you supply
your own mail account. Either way that carrier holds your heirs' email
addresses, the subject and body of every notice, and the timing — so it
learns, at the moment it matters most, that your switch has fired and who is
being told. The notices carry no share, no vault password and no destruction
key (a test holds that), but the fact of an activation and the list of people
it reached is not something self-hosting hides from them.

The difference between the two is who that carrier is. With Resend it is a
company you must open an account with before the switch can reach anybody,
including yourself. With SMTP it is whoever already runs your mail — your
provider, your employer, your own server if you have one. Only the last of
those removes the third party, and this project does not run a mail server
for you.

**The SMS vendor sees your phone number and the rhythm of your check-ins.**
Every pipeline must name at least two kinds of channel
([ADR 0023](docs/adr/0023-final-grace-period-and-channel-diversity.md)), so an
instance that runs at all sends text messages, and the vendor for those is
**seven.io**, a company you open an account with. Each check-in request hands
it your phone number and the link it is asked to deliver, which is enough for
it to know when you are reminded, how often, and — from the gaps — when you
stop answering. It is not told your heirs, your vaults or anything inside
them: the heirs are notified by mail and never by text message
([ADR 0016](docs/adr/0016-check-in-pipeline-for-the-dead-mans-switch.md)).
Your API key for it sits in clear in your configuration file, like every other
provider credential.

**It is a single point of failure.** If the instance is down, lost, or its disk
is gone on the day it is needed, your heirs' shares open nothing. Keeping the
data directory backed up is your job, and nobody else's.

**It needs to be reachable.** You click check-in links from your mail client
and your heirs open the unlock link from theirs, so the instance needs a public
address and HTTPS. That is a real self-hosting burden and the project has not
solved it; `localhost` works end to end for everything except the links.

### What still holds

Two things, stated narrowly because they are narrow:

- **Nobody you did not choose is in the path.** There is no instance run by the
  author, no shared service, and no third party accumulating many users'
  traffic in one place.
- **A copy of the disk, taken on its own, yields ciphertext.** The documents
  are encrypted under a per-vault key that is not on the disk in usable form
  (ADR 0015). That is a claim about data at rest. It says nothing about a
  running instance, and seizing the machine itself removes it: a seized host
  yields the heirs' contacts, the switch's schedule and a server whose next
  unlock can be recorded.

What this is **not**, and what earlier versions of this project claimed: it
does not work without a network, and it is not true that no operator can read
what you store. Your own instance can, at unlock.
See [ADR 0018](docs/adr/0018-self-hosted-web-application.md) for the full
accounting of what that decision cost.

## Cryptography

No cryptography is invented here. Audited primitives are orchestrated:

| For | We use |
|---|---|
| Password → key | Argon2id (t=3, 64 MiB, p=4) |
| Deriving subkeys | HKDF-SHA256 |
| Encrypting each item | AES-256-GCM |
| Splitting a key | Shamir over GF(256), via `vsss-rs` |

Each item is encrypted with its own nonce and bound to its context through
authenticated data, so it cannot be relocated into another package.

The correctness of the primitives is checked against official test vectors
(RFC 5869 for HKDF, RFC 9106 for Argon2id, NIST CAVP for AES-GCM), not only
against themselves: a system can be perfectly self-consistent and still be
wrong.

## Checking a share without reconstructing the secret

Shamir sharing has no integrity check of its own: combining an altered share
succeeds and returns a *wrong* secret, silently. That is the failure that kills
long-term custody, because nobody finds out until the day the secret is needed.

Each share therefore carries a keyless SHA-256 commitment over its own
material. An heir can check their share **alone** — no group, no quorum, no
reconstruction — and learn whether it is still intact and still belongs to this
split. Checking reveals nothing about the secret.

### What that is not

It is **not** verifiable secret sharing, and this project will not call it
that. Precisely:

- It detects a share that has been **corrupted or swapped**, and a share left
  over from an **earlier split**.
- It does **not** prove that the whole set of shares is mutually consistent.
- It does **not** defend against a dishonest dealer — someone who commits
  honestly to the wrong secret from the start. That is deliberately out of
  scope: here the dealer is the owner's own instance, splitting the owner's own
  key.
- Someone holding **both** a share and its commitment can replace both
  coherently. The split id bounds this; it does not eliminate it.

See [ADR 0012](docs/adr/0012-share-integrity-without-vss.md) for the full
reasoning and the rejected alternatives.

## The engine is a component, not an internal detail

`crates/core` is the cryptographic engine: the vault, the threshold split and
the per-share commitments. It has a boundary of its own and keeps it:

- It depends on no other crate in this repository. `eternia-store` depends on
  it; it depends on neither the store nor the server.
- **It cannot acquire a network dependency.** `make check-no-network` fails if
  any crate but the server gains one, so the separation is structural rather
  than a promise.
- **Its claim boundary is held by a test.** `crates/core/tests/claim_boundary.rs`
  fails if any engine source describes the scheme as verifiable secret sharing
  or as a defence against a dishonest dealer, with the sanctioned denials
  pinned as literal sentences.

That makes it usable outside Eternia. Nothing about distributing it has been
decided — there is no published crate and no promise of a stable API. The
options and their costs are in
[`docs/notes/reusing-the-engine.md`](docs/notes/reusing-the-engine.md).

## Status: what exists and what does not

| | |
|---|---|
| **In code** | The engine (Argon2id → HKDF → AES-256-GCM, threshold splitting and recombination over GF(256), per-share commitments checkable alone); the storage layer (vault records, wrapped data keys, destruction-key verifiers, documents); the instance's login, session and security headers; the owner's screens in English and Spanish -- log in, list vaults, create one, and read its secrets once -- embedded in the binary. 111 Rust tests and 12 frontend tests, including official vectors from RFC 5869, RFC 9106 and NIST CAVP |
| **Designed, not built** | The vault interface the owner uses; the check-in pipeline and the dead man's switch ([ADR 0016](docs/adr/0016-check-in-pipeline-for-the-dead-mans-switch.md)); the heirs' unlock page ([ADR 0015](docs/adr/0015-vault-model-and-what-heirs-hold.md)) |
| **Not started** | The owner's install guide, backup guidance, and how an instance is reached over HTTPS from outside |

Anything this README describes in the present tense and this table does not
list as *in code* is a design, not a feature.

## The HTTP surface today

The instance serves five endpoints and the embedded frontend: the session
lifecycle, and the owner's vaults. No endpoint opens or unlocks a vault yet.

| Method | Path | What it does |
|---|---|---|
| `GET` | `/health` | Answers `{"message":"ok"}` with no session |
| `POST` | `/api/login` | Takes `{username, password}`, sets an `HttpOnly` session cookie |
| `POST` | `/api/logout` | Closes the session and clears the cookie |
| `GET` | `/api/owner/session` | Says whether the caller's session is open |
| `GET` `POST` | `/api/owner/vaults` | Lists the owner's vaults, or creates one. Both refuse without a session |

Creating a vault is the one request that answers with secrets: the vault
password, the destruction key and one share per heir, returned once. Nothing
stores them and no later request returns them.

A login failure always answers the same way, whether the username was wrong,
the password was wrong, or the attempt was throttled: an attacker learns
nothing about which half they already hold. Everything else is served from the
embedded frontend under a `'self'`-only content security policy.

A full API reference waits until the vault and unlock endpoints exist; four
endpoints of session handling do not need one, and a document written now
would describe a surface that is about to change shape.

## How this is verified

- `make check` — formatting, clippy with warnings as errors, the Rust and
  frontend suites, the task harness and the schema checks. It must be green
  before any work is submitted.
- **Official test vectors**, not only self-consistency: RFC 5869, RFC 9106 and
  NIST SP 800-38D.
- **The build is reproducible, and proved by rebuilding.** `make verify-repro`
  builds twice from a clean state and compares the two SHA-256 hashes.
- **Claims are held by tests where they can be.** The ADR 0012 boundary is
  enforced over the engine sources, and every entropy figure written in an
  engine doc comment is resolved against the constant that produces it rather
  than taken on trust.

**Mutation testing of the engine is required but not yet wired up.**
[ADR 0020](docs/adr/0020-mutation-testing-for-the-engine.md) decided it, for a
reason already demonstrated here: a hand-mutated store survived its whole
suite four times over, once by comparing only the first byte of a destruction
key. Until the gate exists, a green suite over `crates/core` and
`crates/store` is weaker evidence than it looks.

There has been **no external audit**. Without one, this project claims no
strong guarantees, and the interfaces above are still moving.

## Running an instance

You need a container runtime, `make` and `git`. Nothing else lands on your
machine — no Rust toolchain, no Node, no database.

```sh
make install    # build your instance image
make run        # start it, and wait until it answers
make stop       # stop it
```

`make run` ends by printing the address to open. Your data stays in
`deploy/data`, and backing it up is your responsibility.

## Development

Everything happens in containers. You do not need Rust or Node installed.

```sh
make setup      # build the development image
make check      # format, lint, tests, harness, schema
make test       # the Rust suites
make web-test   # the frontend suite
```

The toolchain is fixed in `rust-toolchain.toml`. It is pinned on purpose:
reproducible binaries require a deterministic compiler.

The decisions behind all of this are in [`docs/adr/`](docs/adr/README.md);
`make adr` lists them with their status.

## License

MIT. See [LICENSE](LICENSE).
