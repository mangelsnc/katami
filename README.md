# Katami

Split a secret among people you trust, so that none of them can read it alone
and a large enough group can recover it when it is needed.

Katami is a **web application you host yourself**. You run one instance, on a
machine you control; it keeps your documents encrypted, it checks on you
periodically, and if you stop answering it gives your heirs a page where they
can put their shares together and get the documents back. Nobody else runs
anything: there is no service to sign up to and no address shipped with the
software. Your heirs install nothing — they need a browser and a link.

> **Status: in development. Do not use it for real secrets yet**, and it has
> not been audited by third parties. The whole path is in the code: vaults and
> their documents, the check-ins, the dead man's switch and the heirs' unlock
> page. **But no message reaches anybody yet.** Check-in links and the heirs'
> notices are written to files on the instance's own disk, because no mail
> provider is built, and text messages cannot arrive either. *Status* below
> says exactly what exists.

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
username and password you wrote in its configuration file, `deploy/katami.toml`;
there are no accounts, and no registration.

For each vault you create, the instance generates a data key, encrypts the
documents under it, and splits that key among the heirs you name
([ADR 0015](docs/adr/0015-vault-model-and-what-heirs-hold.md)). *k* of *n*
shares are needed to put the key back together: a single share reveals
nothing. The shares are handed to you once, at creation, and are never stored
on the instance. So are a vault password, which you need to add, read or delete
documents, and a destruction key, without which the application cannot destroy
the vault. A document is a title and plain text; there are no file attachments.

The instance then asks you to check in periodically, through a pipeline of steps
that hand over to one another
([ADR 0023](docs/adr/0023-final-grace-period-and-channel-diversity.md)). **It
does so only once you configure that pipeline**: the shipped
`deploy/katami.toml` has it commented out, and without it the switch never
fires. Each step sends you a link; opening it shows a confirmation page, and
only the button on that page checks you in. You can also check in from the
dashboard, and either one starts the cycle again.

If the last step runs out unanswered, a final grace period begins: 7 days unless
you configure another length. If that runs out too, the switch activates. The
instance addresses a notice to every heir with a link to the unlock page of
their vault, and those pages open. There, *k* of the heirs enter their shares
together, in one request, and the instance reassembles the key and returns the
documents as a zip, which is not encrypted.

A check-in after activation closes every vault again, whenever it arrives
([ADR 0027](docs/adr/0027-an-opened-vault-does-not-stay-open.md)). It cannot
take back what the heirs have already downloaded.

**No message in this section is delivered today.** The only mail provider type
is `outbox`, which writes each message to a file under the data directory
instead of sending it. Writing that file counts as an accepted send, so a
configured switch still runs to activation, and opens the unlock pages, without
you or your heirs having received anything.

## Trust model: what your instance can see

ADR 0018 is explicit about this, and so is this README: **the instance is
trusted, and it is trusted with a lot.** "You host it yourself" changes who
the operator is. It does not make the operator harmless.

**At unlock, your instance sees everything.** The heirs type their shares into
a page it serves. It combines them, derives the data key, decrypts the
documents and builds the download. For that moment the shares, the key and the
plaintext are all in its memory. Whoever controls the instance's code controls
that page, and a modified instance can record every one of them.

**It also holds the key of a vault you open.** When you enter a vault password,
the vault's data key stays in the instance's memory for that session, so that
you can work on its documents, until you log out or 15 minutes pass without a
request for them. After those 15 minutes the key is refused, but it is erased
only the next time the instance touches its open vaults: nothing sweeps it at
the moment it expires.

**It stores in clear what it needs to run unattended**: your heirs' names,
email addresses and phone numbers, your vault names and thresholds, the
schedule of the dead man's switch and its current check-in token, your login, and
the credentials of whatever provider you configure. The messages `outbox` writes
are in clear too, links included. None of that is encrypted, because the
instance has to use it while you are not there. Whoever reads the current token
can check in as you, and so keep the switch from firing.

**It decides when the switch fires.** That gate is enforced by the instance's
code, not by cryptography. Whoever controls the instance can activate it early,
or never.

**It observes your heirs.** Every request to it carries a source IP and, over
HTTPS, a TLS fingerprint, which for an heir who is not behind Tor or a VPN
identifies them regardless of which address they were contacted at. Whoever
holds the machine, or the proxy in front of it, can see who opened an unlock
page, when, how often and with what errors, and silence is itself a signal.

The instance's own log is narrower, but it is not empty. It records the switch's
events, the outcome of each heir's notice by vault id and heir id, and that an
unlock succeeded or was refused. It does not log requests, and no request body
is to reach a log, because an unlock request carries shares. Two tests hold that
at the most verbose level, `request_bodies_never_reach_the_log` for the login
and `unlock_inputs_never_reach_the_log` for the unlock.

**Whoever carries your mail will see who your heirs are.** Today nobody carries
it: `outbox` keeps every message on your disk. Two real providers are planned
and neither is built: **Resend**, a vendor you sign up with, and **generic
SMTP**, where you supply your own mail account. Either way that carrier will
hold your heirs' email addresses, the subject and body of every notice, and the
timing — so it will learn, at the moment it matters most, that your switch has
fired and who is being told. The notices carry no share, no vault password and
no destruction key (a test holds that), but the fact of an activation and the
list of people it reached is not something self-hosting hides from them.

The difference between the two is who that carrier is. With Resend it is a
company you must open an account with. With SMTP it is whoever already runs your
mail — your provider, your employer, your own server if you have one. Only the
last of those removes the third party, and this project does not run a mail
server for you.

**An SMS vendor sees the rhythm of your check-ins.** Every pipeline must name at
least two kinds of channel, mail and SMS
([ADR 0023](docs/adr/0023-final-grace-period-and-channel-diversity.md)). An SMS
step can use `outbox`, or **seven.io**, a company you open an account with. The
client for seven.io exists, but it has only been run against a stub, never
against the live service, and **a text message cannot arrive today**: the
instance addresses every check-in message to your email address, SMS steps
included, so seven.io is handed that address where the phone number should be.

Each request also hands the vendor the check-in link itself, which is enough for
it to know when you are reminded, how often, and — from the gaps — when you stop
answering. Once the recipient is corrected, it will hold your phone number too.
The heirs' notices go only through the providers you declare for mail, never
through those you declare for SMS. Your API key sits in clear in your
configuration file, like every other provider credential.

**It is a single point of failure.** If the instance is down, lost, or its disk
is gone on the day it is needed, your heirs' shares open nothing. Keeping the
data directory backed up is your job, and nobody else's.

**It needs to be reachable.** Check-in and unlock links are meant to be opened
from a mail client on another device, so the instance needs a public address and
HTTPS. It serves plain HTTP itself and expects you to put a proxy in front. That
is a real self-hosting burden and the project has not solved it; on `localhost`
the links open only on the machine that runs the instance.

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
what you store. Your own instance can, at unlock and whenever you open a vault.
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
material. That lets a share be checked **alone** — no group, no quorum, no
reconstruction — to learn whether it is still intact and still belongs to its
split. Checking reveals nothing about the secret.

**The check exists in the engine only** (`threshold::verify`): no page or command
offers it to an heir yet. The unlock runs it on every share entered and leaves
out those that fail, but when a vault does not open it says only that, never
which share was wrong.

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

- It depends on no other crate in this repository. `katami-store` depends on
  it; it depends on neither the store nor the server.
- **It declares no network dependency.** `make check-no-network` reads the direct
  dependencies in the manifest of every crate but the server, and fails on any
  that is in a fixed list of network crates. It does not look at transitive
  dependencies, nor at a network crate missing from that list.
- **Its claim boundary is held by a test.** `crates/core/tests/claim_boundary.rs`
  fails if any engine source describes the scheme as verifiable secret sharing
  or as a defence against a dishonest dealer, with the sanctioned denials
  pinned as literal sentences.

That makes it usable outside Katami. Nothing about distributing it has been
decided — there is no published crate and no promise of a stable API. The
options and their costs are in
[`docs/notes/reusing-the-engine.md`](docs/notes/reusing-the-engine.md).

## Status: what exists and what does not

| | |
|---|---|
| **In code** | The engine: Argon2id → HKDF → AES-256-GCM, threshold splitting and recombination over GF(256), per-share commitments. The storage layer. The login. Creating a vault, opening it with its password, adding, reading and deleting its documents, and destroying it with its destruction key. The check-in pipeline, its confirmation page and its dashboard panel, the final grace period and activation. The heirs' unlock page, which returns a zip. All the screens, in English and Spanish, embedded in the binary |
| **In code, but reaching nobody** | Check-in messages and heirs' notices, which `outbox` writes to files. The seven.io client, run only against a stub and handed an email address instead of a phone number |
| **Not built** | A mail provider (Resend and SMTP are planned). The duress PIN and the freeze it triggers, and the warning through every channel when the final grace period begins ([ADR 0023](docs/adr/0023-final-grace-period-and-channel-diversity.md)); today only the dashboard shows that it has begun. A way for an heir to check their share. The owner's install guide, backup guidance, and guidance on reaching an instance over HTTPS |
| **Not done** | An external audit |

If this README seems to promise something this table does not list as *in code*,
the table is right.

## The HTTP surface today

Besides the embedded frontend, the instance serves these endpoints. Each one
under `/api/owner/` answers 401 without a session.

| Method | Path | What it does |
|---|---|---|
| `GET` | `/health` | Answers `{"message":"ok"}` with no session |
| `POST` | `/api/login` | Takes `{username, password}`, sets an `HttpOnly` session cookie |
| `POST` | `/api/logout` | Closes the session, drops the vault keys it held and clears the cookie |
| `GET` | `/api/owner/session` | Says whether the caller's session is open |
| `GET` `POST` | `/api/owner/vaults` | Lists the owner's vaults, or creates one |
| `POST` | `/api/owner/vaults/{id}/open` | Takes the vault password and opens the vault for this session |
| `POST` | `/api/owner/vaults/{id}/destroy` | Takes the destruction key and deletes the vault and its documents |
| `GET` `POST` | `/api/owner/vaults/{id}/documents` | Lists the documents of an open vault, or adds one |
| `GET` `DELETE` | `/api/owner/vaults/{id}/documents/{document}` | Reads or deletes one document of an open vault |
| `POST` | `/api/owner/check-in` | Checks the owner in from the dashboard |
| `GET` | `/api/owner/switch` | The state of the dead man's switch, for the dashboard |
| `GET` `POST` | `/api/check-in/{token}` | `GET` says whether the link is still usable and changes nothing; `POST` checks in. The token is the proof, with no session |
| `GET` `POST` | `/api/unlock/{id}` | `GET` says how many shares were handed out; `POST` takes the heirs' shares and answers with the zip. No session. Until the switch activates, both answer 404, as for an unknown vault |

Creating a vault is the one request that answers with its secrets: the vault
password, the destruction key and one share per heir, returned once. Nothing
stores them and no later request returns them.

A wrong username and a wrong password get the same 401, so an attacker does not
learn which half they already hold. After 5 failed logins within 15 minutes,
every attempt gets a 429 until those 15 minutes have passed, even with the right
password. Both refusals carry the limit and the window. Everything else is served
from the embedded frontend, and every response carries a `'self'`-only content
security policy.

## How this is verified

- `make check` — formatting, clippy with warnings as errors, the Rust and
  frontend suites, the task harness, the schema checks and the repository's own
  consistency checks. It must be green before any work is submitted.
- **Official test vectors**, not only self-consistency: RFC 5869 for HKDF, RFC 9106
  for Argon2id and NIST CAVP for AES-GCM.
- **The build is reproducible, and proved by rebuilding.** `make verify-repro`
  builds twice from a clean state and compares the two SHA-256 hashes.
- **Claims are held by tests where they can be.** The ADR 0012 boundary is
  enforced over the engine sources, and every entropy figure written in an
  engine doc comment is resolved against the constant that produces it rather
  than taken on trust.

**The engine is also mutation-tested, on its own cadence.** `make mutants-gate`
mutates `crates/core` and `crates/store` and fails on any mutant that survives
the suite, unless it is accepted with a reason in
[`docs/mutants-accepted.txt`](docs/mutants-accepted.txt).
[ADR 0020](docs/adr/0020-mutation-testing-for-the-engine.md) requires it for a
reason already demonstrated here: a hand-mutated store survived its whole suite
four times over, once by comparing only the first byte of a destruction key. The
gate is not part of `make check` and nothing enforces when it runs, so between
two runs its result is an assumption
([`docs/mutants-report.md`](docs/mutants-report.md)).

There has been **no external audit**. Without one, this project claims no
strong guarantees, and the interfaces above are still moving.

## Running an instance

You need Docker with Compose, `make`, `git` and `curl`. Nothing else lands on your
machine — no Rust toolchain, no Node, no database.

```sh
make install    # build your instance image
make run        # start it, and wait until it answers
make stop       # stop it
```

`make run` ends by printing the address to open. Your data stays in
`deploy/data`, and backing it up is your responsibility.

## Development

Rust and Node run in containers, so you do not need either installed. `make check`
also runs scripts with the Python 3 on your machine.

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
