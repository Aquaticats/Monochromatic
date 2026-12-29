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

`chromapm.plan.jsonc` asks for `rust@nightly-2026-12-28` in place of `rust@nightly`.
The cost:
the repository gets no newer compiler until somebody takes the pin away,
and the daily update does not say when that is possible.
Take it away when the probe exits with 0 under a later nightly.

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
