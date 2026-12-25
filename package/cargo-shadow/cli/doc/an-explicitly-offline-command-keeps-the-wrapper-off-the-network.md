# An explicitly offline command keeps the wrapper off the network

**Unapproved and non-final.**
Written by the implementation writer of branch `fix/chromapm-cargo-1214`.
What was done and checked is below;
what is open is the worker build,
the worker tests and the lint,
which this worktree did not run.

## The report this answers

The installed wrapper contacted crates.io while the user's own cargo command carried `--offline`.
The owner saw the request during a change that added the `sha1` crate,
and asked that an explicitly offline command make no request for the release-age check,
the trust history or the wrapper's own metadata and update calls.
This record marks none of that report unverified:
it is the reason the change exists,
not a measurement this round took.

## What the command line or environment says offline

`src/options.rs` reads three spellings,
all before a literal `--`,
so an option meant for the program cargo runs is not read:

- `--offline`;
- `--frozen`,
  which cargo documents as `--locked` and `--offline` together;
- `CARGO_NET_OFFLINE=true`,
  which is cargo's own configuration variable and is read as its boolean spelling.

`--locked` alone is not offline.
The shadow's `prepare` turns that answer into two decisions:

- `prepared.offline` is true,
  so the wrapper's own `cargo update` and `cargo metadata` calls keep `--offline` even in CI.
  Before this change a CI run whose command said `--offline` still dropped `--offline` from those calls.
- The `CratesIo` registry is built with the network forbidden.

The catalog commands (`cargo-shadow install`,
`cargo-shadow update`) keep their documented behavior:
`--frozen-lockfile` is a lock assertion,
not a request for offline,
and their policy checks may still fetch the history a lockfile needs.
The request this change answers is about a cargo command line that the installed wrapper runs around.

## What an offline registry answers

`src/registry/crates_io.rs` keeps the network-forbidden flag,
and `src/registry/crates_io_offline.rs` builds the refusal text.
Each refusal names the crate,
what is missing,
and the remedy that is true for that lookup.
- `prefetch` opens no database dump and does nothing.
- `history` reads `.cache/cargo-shadow/crates-io/<name>.json`.
  A cache that lists every version the lockfile holds answers as before,
  so a refusal already visible in the local history is still reported.
  A missing cache,
  or one that lacks a version the lockfile holds,
  returns a registry failure naming the crate and every version,
  and makes no request.
  The partial cache is never answered as if it were complete.
- `pubtimes` refuses.
  This tool keeps no copy of cargo's sparse index,
  so it has no publish time to read;
  a guessed time could pass a young release or refuse an old one.
- `yanked` answers the empty set.
  A yanked flag is not cached,
  and cargo itself refuses a yanked release when it resolves a `--precise` candidate.
- `owners` answers the empty set.
  The owner list is not cached.
  A listed owner can only raise a release's trust level,
  so the ownerless evaluation is the fail-closed one and it cannot let a refused release pass.

The recorded rule of 2026-11-03 still decides what a registry failure does:
the install step prints a warning and runs the user's command with `--locked` added when the user did not ask for `--locked` or `--frozen`.
So a missing cache entry is not a pass;
it is a reported operational failure,
not a silent skip.
Two commands differ since issue 7213,
and a later build is stopped instead of run with `--locked` while what they wrote is unchecked:
the package README's section "Commands that run as typed after a failed step".
When the release-age check fails and the trust check finds a refusal from cached history,
the refusal is still reported and still stops the command.

## Limits

- No yanked flag and no owner list is cached,
  so an offline command cannot tell a yanked release from a current one,
  or a listed owner from an unknown publisher.
  The owner answer is the fail-closed ownerless evaluation;
  the yanked answer relies on cargo refusing a yanked `--precise` candidate.
- An offline command cannot check the release age at all.
  Every lockfile the step has to check is reported as a registry failure and the command runs with `--locked`.
- A crate whose history was cached before a newer release was published can answer `history` for the versions the lockfile holds,
  because the trust rule reads only those versions and the earlier releases.
  `pubtimes` still refuses,
  so the age check is not answered from that cache.
- The refusal is a `RegistryError`,
  so the recorded operational-failure rule applies to it.
  Changing that to a policy refusal would contradict the owner decision of 2026-11-03 that `README.md` quotes;
  no owner decision was found that asks for a different outcome here.

## What the tests pin

- `src/options_tests.rs`:
  `--offline` and `--frozen` before `--` are read,
  `--locked` is not,
  a word after `--` is not read,
  and only `true` in `CARGO_NET_OFFLINE` asks for offline.
- `src/shadow_step_tests.rs`:
  an explicit offline request keeps the wrapper's own cargo calls offline in CI.
- `src/registry/crates_io_tests.rs`:
  each lookup makes zero requests with the network forbidden,
  the counts come from a fake that does record the same calls when the network is allowed (the positive control),
  a complete cached history is still served,
  and a missing or partial cache is refused with the crate and versions named.

## The commands the worker runs

Run these in `package/cargo-shadow/cli` on a machine with the toolchain and the registry cache:

```sh
mise run //package/cargo-shadow/cli:lint
mise run //package/cargo-shadow/cli:lint:clippy
mise run //package/cargo-shadow/cli:test
```

A single module can be run first with nextest's filter,
for example:

```sh
mise exec -- cargo nextest run --release crates_io_tests
mise exec -- cargo nextest run --release options_tests
mise exec -- cargo nextest run --release shadow_step_tests
```

`rustfmt` was run on every changed Rust file.
No build,
no `cargo` command and no test ran in this worktree.
