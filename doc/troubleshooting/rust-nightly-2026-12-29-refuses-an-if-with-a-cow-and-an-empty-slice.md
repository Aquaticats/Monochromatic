# Rust nightly 2026-12-29 refuses an `if` whose branches are a borrowed `Cow` and an empty slice, so `asn1-rs` 0.7.2 does not compile

**Written by Claude**,
2026-12-29.
No owner statement on this page.

## Symptom

The daily update moved the repository from `nightly-2026-12-28` to `nightly-2026-12-29` (`28c35fad64a`).
The next run of `main` was red in "Rust Clippy and rustfmt" and "closure rule check"
(GitHub run `52466309506`),
both for `package/secret-store/cli`,
which takes `asn1-rs` 0.7.2 through `rcgen` and `x509-parser`:

```text
# asn1-rs-0.7.2/src/asn1_types/oid.rs:255 to 261
error[E0308]: `if` and `else` have incompatible types
258 |             &[]
    |             ^^^ expected `&Cow<'_, [u8]>`, found `&[_; 0]`
```

Neither the crate nor our lock of it had changed:
0.7.2 is of 2026-05-18.

## What was measured

The same lines without the crate,
compiled by each compiler:

```rust
// probe.rs
use std::borrow::Cow;
pub struct Oid<'a> { pub asn1: Cow<'a, [u8]>, pub relative: bool }
impl<'a> Oid<'a> {
    pub fn count(&self) -> usize {
        let bytes = if self.relative { &self.asn1 } else if self.asn1.is_empty() { &[] } else { &self.asn1[1..] };
        return bytes.len();
    }
}
```

```sh
# in the folder of probe.rs; <date> is the nightly to ask
"$HOME/.rustup/toolchains/nightly-<date>-x86_64-unknown-linux-gnu/bin/rustc" --edition 2021 --crate-type lib --emit metadata probe.rs
```

- `nightly-2026-12-28` (`69d1f356e`):
  exit 0.
- `nightly-2026-12-29` (`543beefeb`):
  exit 1 with the error of the crate.

Between the two commits `rust-lang/rust` merged
[#147484](https://github.com/rust-lang/rust/pull/147484),
"Fix check_expr_if to point to a more accurate location of the compilation error in some cases",
which changes the check this error comes from.
That it is the cause is not shown:
no compiler was built with and without it.

## Workaround

No workaround remains.
`chromapm.plan.jsonc` asks for `rust@nightly` again,
and `pants --no-pantsd run //:chromapm.update -- rust` wrote `chromapm.lock.json` with `nightly-2026-12-29`.
`package/linter/monochromatic-lint-closure/rust-toolchain.toml` already named that nightly,
so the closure rule check reads the same compiler.

`package/secret-store/cli` no longer asks `rcgen` for the feature `x509-parser`.
`src/certificates_for_sites/the_authority.rs` builds the authority from its name,
key usages and key,
where it used to read its certificate back with `Issuer::from_ca_cert_pem`.
`cargo tree --edges normal` for that package no longer lists `x509-parser` or `asn1-rs`.
`Cargo.lock` keeps both entries because `rcgen` 0.14.12 declares `x509-parser` as an optional dependency,
and Cargo lists optional dependencies in its lock even when the feature is off;
a fresh `cargo generate-lockfile --offline` for a package that asks only for `aws_lc_rs`,
`crypto` and `pem` writes the same entries.
The build selects neither package.

An authority file written before the change keeps working:
`SiteCertificates::from_text` parses the certificate and checks its public key against the key beside it,
then signs with the same authority name and key identifier the certificate carries.
A damaged or foreign certificate file is refused with `CertificateProblem::Making(CouldNotParseCertificate)` or `CertificateProblem::Foreign`.

## What does not help

- A newer crate:
  0.7.2 is the newest stable release of `asn1-rs` (crates.io,
  2026-12-29).
- Leaving the crate out:
  `the_authority.rs` of the secret store reads its own certificate with `Issuer::from_ca_cert_pem`,
  which `rcgen` offers only with its feature `x509-parser`.

## Upstream filing decision

Not decided on this page yet.
A search of the issues of `rust-lang/rust` for `asn1-rs` and for the words of the error found no report of this on 2026-12-29.
