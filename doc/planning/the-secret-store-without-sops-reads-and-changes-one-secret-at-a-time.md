# The secret store without sops reads and changes one secret at a time

## Status

Under discussion since 2026-12-24.
Nothing here is accepted,
and no code,
dependency or store has changed.
The accepted design is still
[`doc/decision/env-local-json-store-loading.md`](../decision/env-local-json-store-loading.md).
The research and the leanings on this page are **Written by Claude**.

## What the owner asked for

- Remove sops,
  because `sops --version` contacts the network by default.
- Read one secret without retrieving all of them.
- Remove or update one secret without seeing the others,
  and without the old value of that secret being shown.
- Whatever replaces sops meets all of these.
- Look deeper into whether an existing tool does this,
  because the owner doubts the claim that one has to be written.

The first round of questions,
answered 2026-12-24,
also asked about readable secret names,
other tools that contact the network,
and silencing the check meanwhile.
The owner answered "N/A" to those three,
so they are undecided and nothing follows from them.

## What sops does today

Measured on 2026-12-24 with sops 3.13.3,
a throwaway key and a throwaway store,
inside `unshare --net`,
with `strace --trace=connect` counting connection attempts.

- `sops --version` tried `github.com` and then `api.github.com`.
  `SOPS_DISABLE_VERSION_CHECK=true` or `--disable-version-check` stops it.
  Its own warning says a future version will stop checking by default.
- `sops --decrypt` and `sops set` opened no connection,
  and neither did `age --version`.
- `sops decrypt --extract '["A"]'` printed only that value.
- `sops set --value-stdin` replaced one value and printed nothing.
- `sops unset` removed one value and printed nothing.
- With another entry damaged,
  `--extract` failed,
  so sops decrypts every entry to return one.

The all-at-once experience therefore comes from `env-local-json`:
its command line offers `edit`,
`exec` and `migrate-age-identity`,
and `edit` opens the whole decrypted store
(`package/env-local-json/core/src/cli-arguments.ts`).

Two places in the repository still ask for the version without switching the check off:
the `sops` `system_binary` in the root `BUILD`,
and the terminal recorder
(`package/terminal-recording/recorder/Containerfile`,
`package/terminal-recording/recorder/src/container-package-and-module-checks.ts`).

## Tools read so far

These came from memory and repository records,
not from a full search.
Only sops and age were run;
the others were read in source on 2026-12-24.

### fnox 1.54.0

- Encrypts each value separately with age,
  in `fnox.toml`,
  with the names readable.
- `fnox get NAME`,
  `fnox set NAME` (hidden prompt or stdin) and `fnox remove NAME` exist.
- Its age provider decrypts the requested value,
  plus any secret that one refers to.
- `fnox version` only prints.
  Whether other commands connect was not run.
- Without a provider,
  `fnox set` stores the value as plain text.
- It is large:
  it also carries cloud providers,
  a proxy,
  a daemon that is off by default,
  and an MCP server.
- [`doc/philosophy/secrets.md`](../philosophy/secrets.md) turned it down over its mise integration.
  mise has left this repository,
  so that reason no longer holds.

### passage

- A Bash script over the age program,
  with one encrypted file per secret.
- `show`,
  `insert` and `rm` act on one secret.
- Its source calls no network program.
- Its last commit is from 2024-08-30.

### gopass

- Handles secrets one at a time,
  with an age backend its docs call experimental.
- `gopass version` checks for updates by default (`updater.check`),
  the behavior sops is being removed for.

### dotenvx

- `dotenvx get NAME` and `dotenvx set NAME` act on one value.
- Sends anonymous telemetry unless switched off,
  so it fails the same requirement.

### age-encryption, the age library for JavaScript

- Encrypts and decrypts inside our own reader,
  with no program to start.
- Used on the whole store,
  it does not give access to one secret at a time.
  The first round recommended that,
  and the recommendation is withdrawn.
- One encrypted value per secret would work,
  with a file format and commands of our own.

## Open

- Whether sops still goes,
  now that it is known to act on one secret.
- Whether "one at a time" means only one is shown,
  or only one is decrypted.
- Who runs the wider search for tools.
- After those:
  the tool,
  readable names,
  what the Pi driver reads names from,
  moving the present store,
  and what happens to `edit`.
