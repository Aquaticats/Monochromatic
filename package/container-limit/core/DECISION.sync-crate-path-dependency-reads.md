# Decision: synchronous reads of crate path dependencies

Records why `package/container-limit/core/src/crate-path-dependency-repository.ts` reads manifests and sources
synchronously,
and how the repository's Node synchronous API ban is scoped to those reads.

## Context

`pathDependencyVolumeArguments()` and the readers it calls return their answers synchronously.
Container tasks in `BUILD` files spread the returned `--volume` arguments into a synchronous `execFileSync` argument
list before starting the container,
and `boundedArguments()` in `package/ide/app/bin/run-bounded.ts` is a pure synchronous argv builder its tests call
directly.
Reading path dependencies before that argument list exists therefore has to finish before those synchronous calls
return.

## Why configuration cannot express this

The repository bans Node synchronous APIs through `no-restricted-syntax/no-sync`
(`package/config/oxlint/src/rule/restriction.ts`,
implemented in `package/oxlint-plugin/no-restricted-syntax/src/rule/no-sync.ts`).
The rule's metadata carries no schema and no allow-list options,
so neither config nor a per-call option can exempt these reads.
A file-scoped override in `package/config/oxlint/src/overrides.ts` would silence the rule for every call in the file
without saying why,
and `AGENTS.md` rule `LN7` forbids loosening lint rules without prior approval.
The synchronous reads therefore sit inside one file-scoped disable that names this record.

## Decision

The reader uses `existsSync`,
`readFileSync` and `readdirSync` to read manifests and Rust sources of the crate it is
asked about.
The reads start no container and write nothing.

## Rejected alternatives

- Making the exported helpers asynchronous.
  Container tasks build their argument arrays synchronously in `BUILD` scripts and tests call `boundedArguments()`
  without awaiting a promise.
- A file-scoped override for the whole rule.
  It would hide any future synchronous call in every file of the package and loosen the rule without the owner's
  approval.
