# cargo-shadow 0.1.5-alpha.65 and earlier add `--locked` to `cargo fetch`, so the advised fetch of an uncached crate fails

The source mends this ([issue 7213](https://github.com/Aquaticats/Monochromatic/issues/7213)).
No release holds the mend yet,
so an installed `cargo-shadow` of these versions still needs the workaround.

## Symptom

A lockfile does not match its manifest and needs a crate the Cargo cache does not hold.
The offline install step fails,
and the `cargo fetch` its message advises fails too:

```text
# stderr from cargo fetch in package/nested-wayland-session/cli, cargo-shadow 0.1.5-alpha.61
error: failed to download `tungstenite v0.30.0`
Caused by:
  attempting to make an HTTP request, but --offline was specified
cargo-shadow: warning: the install step did not complete, so `--locked` is added to your cargo command
error: cannot update the lock file .../Cargo.lock because --locked was passed to prevent it
```

`cargo metadata --offline`,
which `monochromatic-lint` names for a lockfile that no longer matches its manifest,
got the same added `--locked`.

## Root cause

After a failed install step `package/cargo-shadow/cli/src/shim.rs` added `--locked` to every command,
so that Cargo could not rewrite a lockfile the policy had not judged and then build from it.
`cargo fetch` is run to download,
and writes the lockfile first where it has to,
so the added option forbade what the command is for.

## What holds in the source

- The install step in front of `cargo fetch` may use the network,
  unless the command asked Cargo to stay offline
  (`src/shadow_step.rs`,
  `prepare`),
  so the new crate is resolved,
  judged by the policy and downloaded before the fetch.
- `cargo fetch` and `cargo metadata --offline` get no added `--locked`
  (`src/verb.rs`,
  `runs_without_added_lock`).
- A lockfile one of them writes while the policy cannot be checked is not built
  until the check passes or the earlier lockfile is back
  (`src/lockfile_written_without_a_check.rs`).
- `cargo metadata --offline` still cannot download:
  where the cache lacks a crate,
  run `cargo fetch` first.

The package README's section "Commands that run as typed after a failed step" says the same for a user.

## Verification

`package/cargo-shadow/cli/tests/fetch_through_a_local_registry.rs` runs the built shadow against the real Cargo,
with a sparse registry on the loopback address and a Cargo home of its own:

```sh
# in package/cargo-shadow/cli
cargo nextest run --release --locked --test fetch_through_a_local_registry
```

With the mend absent,
the case `the_fetch_the_error_advises_works_for_a_stale_lock_naming_an_uncached_crate`
fails with the lock error of "Symptom" (Cargo `1.102.0-nightly (39eba940b 2026-11-27)`).

## Verified workaround for 0.1.5-alpha.65 and earlier

Run the Cargo binary beside the `cargo-shadow` launcher once for the fetch:

```sh
# in the crate whose lockfile needs the new crate
"$(dirname "$(command -v cargo-shadow)")/cargo" fetch
```

Then run the shadowed command again.
The direct fetch writes the lockfile before the release-age and trust policy has judged it,
so require the next shadowed command to pass before building or publishing,
and revert the lockfile if the policy refuses it.

## What does not work

- On those versions,
  `cargo fetch` and `cargo metadata --offline` through the shadow both end in the added `--locked`.

## Upstream filing decision

Nothing to file upstream:
`cargo-shadow` is this repository's own package,
so none of the upstream-filing constraints arises.
