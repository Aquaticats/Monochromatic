# Decision: synchronous reads of the control-group hierarchy

Records why `package/container-limit/core/src/index.ts` reads the control-group hierarchy synchronously,
and how the repository's Node synchronous API ban is scoped to those reads.

## Context

`diskWeightArguments()` and `containerLimitArguments()` return their arguments synchronously.
Every `mise.toml` task and every node runner spreads their result into a `podman run` argument array before
starting the process,
and `mise.toml` shell scripts import the package by relative path so Node can strip its types.

Deciding whether the machine can carry the disk weight needs the existing control-group files at `/sys/fs/cgroup`.
The decision therefore has to finish before those synchronous calls return,
which an asynchronous read cannot do without changing every caller.

## Why configuration cannot express this

The repository bans Node synchronous APIs through `no-restricted-syntax/no-sync`
(`package/config/oxlint/src/rule/restriction.ts:153`,
implemented in `package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.ts`,
with its provenance matcher in `package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.provenance.ts`
and its builtin source matcher in `package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.node-builtin-source.ts`).
The rule's metadata carries no schema and no allow-list options,
so neither config nor a per-call option can exempt these reads.
A file-scoped override in `package/config/oxlint/src/overrides.ts` would silence the rule for every call in the file
without saying why,
and `AGENTS.md` rule `LN7` forbids loosening lint rules without prior approval.
Each synchronous call therefore carries its own `oxlint-disable-next-line` comment naming this document.

## Decision

The inspection reads only existing control-group files with `readFileSync`,
`statSync` and `readdirSync`,
each call one suppression naming this record.
The read starts no container and writes nothing.

## Rejected alternatives

- Making the exported helpers asynchronous.
  Every caller builds its `podman` argument list synchronously in a task or node script,
  and a `mise.toml` shell task cannot await a promise.
- A file-scoped override for `src/index.ts`.
  It would hide any future synchronous call and loosen the rule without the owner's approval.
- Probing with `podman info` or a throwaway container.
  The brief asks for an inspection without starting a container,
  and a container start costs a runtime and is the failure this change removes.
