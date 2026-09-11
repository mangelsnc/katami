# Eternia

Split a secret among people you trust, so that none of them can read it alone
and a large enough group can recover it when it is needed.

It works with no network and no accounts. No operator — not even whoever wrote
it — can read what you store.

> **Status: in development.** Right now only the cryptographic core exists.
> Do not use it for real secrets yet. It has not been audited by third parties.

## The problem

Some secrets have to survive the loss of a device, or of its owner: a wallet
recovery phrase, the master password of a password manager, signing keys,
documents, instructions.

Today the options are bad. Trust a company, which can shut down, be acquired,
or be compelled to hand over what it holds. Or print a sheet of paper and hide
it, where it gets lost, burns, or is found by the wrong person.

## How it works

The secret is encrypted and split into shares distributed among custodians —
the people you choose. *k* of *n* are needed to reconstruct it: a single share
reveals nothing.

When somebody needs to recover the secret, a ceremony opens with three
safeguards. **These are designed, not built** — see Status below:

- **Quorum:** enough custodians have to concur.
- **Enforced delay:** time passes between the request and the reconstruction.
- **Veto window:** during that time you can cancel it from any device that
  holds your key.

Today only the splitting and the share checking exist in code. The ceremony
that would enforce these three is specified in
[ADR 0005](docs/adr/0005-two-activation-mechanisms.md) and has no
implementation yet.

## Cryptography

No cryptography is invented here. Audited primitives are orchestrated:

| For | We use |
|---|---|
| Password → key | Argon2id (t=3, 64 MiB, p=4) |
| Deriving subkeys | HKDF-SHA256 |
| Encrypting each item | AES-256-GCM |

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
material. A custodian can check their share **alone** — no group, no quorum, no
reconstruction, no network — and learn whether it is still intact and still
belongs to this split. Checking reveals nothing about the secret.

### What that is not

It is **not** verifiable secret sharing, and this project will not call it
that. Precisely:

- It detects a share that has been **corrupted or swapped**, and a share left
  over from an **earlier split**.
- It does **not** prove that the whole set of shares is mutually consistent.
- It does **not** defend against a dishonest dealer — someone who commits
  honestly to the wrong secret from the start. That is deliberately out of
  scope: here the dealer is the secret's owner, splitting their own secret on
  their own machine.
- Someone holding **both** a share and its commitment can replace both
  coherently. The owner's split id bounds this; it does not eliminate it.

See [ADR 0012](docs/adr/0012-share-integrity-without-vss.md) for the full
reasoning and the rejected alternatives.

## Status: what exists and what does not

| | |
|---|---|
| **In code** | The vault (Argon2id → HKDF → AES-256-GCM), threshold splitting and recombination over GF(256), per-share commitments a custodian can check alone. 46 tests, including official vectors from RFC 5869, RFC 9106 and NIST CAVP |
| **Designed, not built** | The recovery ceremony and its three safeguards ([ADR 0005](docs/adr/0005-two-activation-mechanisms.md)); the self-hosted companion ([ADR 0008](docs/adr/0008-self-hosted-companion.md)) |
| **Not started** | Any user interface, the printable paper kit, cross-platform binaries |

There is no application to run. `make test` exercises the library; there is
nothing to open. Anything this README describes in the present tense and this
table does not list as *in code* is a design, not a feature.

## What is not protected yet

There has been **no external audit**, and the interfaces described above are
still moving. That is why the status at the top says what it says: do not put
real secrets in this yet.

## Development

Everything happens in containers. You do not need Rust installed on your
machine.

```sh
docker compose build dev
docker compose run --rm dev cargo test
docker compose run --rm dev cargo clippy --all-targets -- -D warnings
```

The toolchain is fixed in `rust-toolchain.toml`. It is pinned on purpose:
reproducible binaries require a deterministic compiler.

## License

MIT. See [LICENSE](LICENSE).
