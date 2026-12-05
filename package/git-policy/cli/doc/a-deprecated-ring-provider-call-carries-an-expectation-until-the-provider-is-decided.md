# A deprecated ring provider call carries an expectation until the provider is decided

UNAPPROVED AND NON-FINAL:
the owner declares completion.

Two calls in this crate ask `rustls` for its ring provider,
and `rustls` 0.23.48 deprecated the function that hands that provider out.
The crate's clippy line turns every warning into an error
(`mise.toml`,
the task `native:clippy`:
`cargo clippy --locked --offline --all-targets -- -D warnings`),
so from the daily update's lock move to 0.23.48 (`7ebbcd4efe`,
2026-12-04) until the merge `0568321ed2` (2026-12-04T22:28:12-05:00) both calls stopped clippy on `main`.
Since that merge each call carries its own `#[expect(deprecated, reason = "...")]`,
on the one statement,
until the project decides which provider this crate uses.

## The release's own words

The release notes of `rustls` 0.23.48 say,
under "Deprecation":

> `rustls::crypto::ring::default_provider()` is now deprecated,
> because *ring* does not support post-quantum algorithms.

The address is <https://github.com/rustls/rustls/releases/tag/v/0.23.48>.
The sentence is quoted as the release notes write it.
The attribute behind the warning is this one,
on `rustls::crypto::ring::default_provider`:
`#[deprecated(since = "0.23.48", note = "no support for post-quantum algorithms")]`,
at `src/crypto/ring/mod.rs:32` of the locked release's own source
(`rustls-0.23.48` in `~/.cargo/registry/src`,
the version `Cargo.lock` holds).

## The two calls

- `src/native/standards_review/standards_review_client.rs`,
  `client_config`:
  the provider the standards review's `ClientConfig` is built with.
- `src/native/standards_review/standards_review_client_tests.rs`,
  `serve_tls`:
  the provider the loopback TLS server of the module's controls is built with.

Both are asked for on purpose:
`Cargo.toml` gives `rustls` the features `ring`,
`std` and `tls12` with no default features,
and `hyper-rustls` the feature `ring`.
Moving to the provider `rustls` now prefers is a dependency choice,
and it would bring a C library and its build tools into every build of this wrapper.
That choice is the owner's and it is open,
and this page is where the two expectations record it.

## Why no configuration carries one call

Three places could have silenced the warning instead of a line of source,
and none can say "this one call":

- The manifest's lint tables.
  `[lints.rust]` and `[lints.clippy]` are keyed by the lint's name,
  and an entry holds a `level` and a `priority` and nothing else
  (the Cargo book,
  "The `[lints]` section").
  A `deprecated` level there therefore covers the whole crate,
  and the red run that opened this task proves the crate holds exactly two deprecation sites today,
  so one such entry would silence both and every later one with them.
- The crate's Clippy configuration.
  `clippy.toml` has a list that names calls,
  `disallowed-methods`,
  one path and one reason per row,
  and every row adds a ban;
  no row and no other key of that file lifts a rustc deprecation warning.
- The Clippy task's own flags.
  `-D warnings` is written there,
  and the level flags it accepts (`-A deprecated`,
  `-W deprecated`) name a lint and never a call.

What is left is an attribute in the source,
and the narrowest place an attribute can stand is the one statement.
An `allow` there would silence the same warning and would keep silencing it in silence:
`expect` reports `unfulfilled_lint_expectations` the day the call stops being deprecated,
so a suppression cannot outlive its reason (`AGENTS.md` rule `LN3`,
and the same argument this package's `doc/closure-lint-suppressions.md` makes for the closure lint).

## What each expectation gives up

The build now fails on an upstream change that harms nothing:
a `rustls` that stops deprecating this function leaves the expectation unfulfilled,
which is an error under `-D warnings`,
and the two attributes go in one commit when that happens.
In exchange the opposite change is a signal instead of a silent loss:
a `rustls` that removes the function fails the build at both call sites,
which is the moment the provider decision has to be made.

## What the lint-attribute pin asks

`src/native/source_guard/lint_attribute_tests.rs` holds every attribute in the release code that can set a lint level
to a reviewed set,
as the file and the squeezed attribute text with each `reason = ...` left out.
So the release call site's attribute takes one line in `LINT_LEVELS`,
`standards_review/standards_review_client.rs` with `#[expect(deprecated)]`,
and the attribute's reason text can be reworded without re-pinning it.
The test file's attribute takes no line there,
because that pin reads the release sources only:
`release_sources_in` drops every file that is reached only through a `#[cfg(test)]` module,
and `standards_review_client_tests.rs` is one
(`standards_review_client.rs`,
`#[cfg(test)] #[path = "standards_review_client_tests.rs"] mod tests;`).
The client is a service-only module,
and `src/native/source_guard/standards_review_boundary_tests.rs` refuses a file that names one,
so that pin file stands in the boundary guard's own list of files that name those modules and reach none of them.

## When both expectations come out

Both come out on the project's decision on the provider,
which is not this page's to make:
the day the crate stops calling `rustls::crypto::ring::default_provider`,
either by building its configuration with the provider `rustls` now prefers
or by letting `rustls` choose,
both calls and both attributes are deleted in that one commit.
A decision that keeps the ring provider leaves both calls,
and then both expectations stay until `rustls` stops deprecating the function,
which the unfulfilled expectation reports as a build error at both sites.
