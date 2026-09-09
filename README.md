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
safeguards:

- **Quorum:** enough custodians have to concur.
- **Enforced delay:** time passes between the request and the reconstruction.
- **Veto window:** during that time you can cancel it from any device that
  holds your key.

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

## What is not protected yet

**Threshold sharing does not authenticate shares.** Shamir sharing has no
integrity check of its own, so a share that has been altered — by accident or
by a custodian acting in bad faith — is not detected. Combining it with the
others succeeds and returns a *wrong* secret, silently, with no error. There is
currently no way to tell a valid share from a tampered one before using it.

Closing this gap needs verifiable secret sharing (VSS), which lets a share be
checked without reconstructing the secret. It is planned, not implemented.

Together with the absence of an external audit, this is the reason the status
above says what it says: do not put real secrets in this yet.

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
