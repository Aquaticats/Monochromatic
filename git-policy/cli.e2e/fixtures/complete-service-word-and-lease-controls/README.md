# Service word and lease contract reference

## Status

Unapproved and non-final reference capture for issue 6360.
It records the current TypeScript behavior before the Rust integration controls replace it.
The owner has not accepted these fixtures or the Rust port.

## Boundary

The corpus is the durable oracle for the remaining coverage gaps of these TypeScript tests:

- `package/git-policy/cli/e2e/service-kill-lease.unit.test.ts`
- `package/git-policy/cli/e2e/service-launch.unit.test.ts`
- `package/git-policy/cli/e2e/service-mode-words.unit.test.ts`

It records the lease values and the changed-lease control,
the service instance vector and rewritten-path control,
the socket path of every catalog scenario plus one byte past the limit,
the launcher and Rust-parsed mode words,
the changed-word control,
and the malformed-element refusal message.
It defines no Rust names,
crate layout,
task bindings or production rollout.

No real service,
VM,
container,
Git repository,
network or host state was used during capture.
The closed inert `PATH` held no programs.

## Captured revision

Captured from the worktree at commit `950d8f712f51c6169a13efc4af46a913f14fc39c`.
The document records the last commit touching each captured TypeScript and Rust source.
The capture imports the current TypeScript fixtures and private test functions directly with Node `v26.15.1`.

The three TypeScript test files passed unchanged at that revision with an inert `PATH`,
disposable `HOME` and `XDG_RUNTIME_DIR`,
and no `DBUS_SESSION_BUS_ADDRESS`.

## File

- `service_contract_cases.json`:
  - `lease`:
    `CLAIM_LEASE_MS`,
    the lease parsed by the TypeScript test,
    the recovery budget,
    the scenario timeout,
    and a changed-lease control that outlasts the bounded lease but fails equality.
  - `launch`:
    the instance vector,
    the rewritten-path instance,
    every `SCENARIO_CATALOG` scenario's `/work/2.55.0/<name>` root,
    runtime directory,
    socket path and byte length,
    the longest length,
    the socket limit,
    and a control path of limit plus one bytes.
  - `serviceModeWords`:
    the TypeScript launcher words,
    the words parsed from the current Rust declaration,
    the changed-word control replacing `run` with `serve`,
    and the malformed-element refusal replacing `service` with `SERVICE_NOUN`.

## Covered TypeScript tests

- `service-kill-lease.unit.test.ts`:
  `equals the lease the service gives a claim`,
  `outlasts the lease and fits in the scenario timeout`.
- `service-launch.unit.test.ts`:
  `names a worktree the way the wrapper does`,
  `keeps the socket of every scenario within the length a socket path may have`.
- `service-mode-words.unit.test.ts`:
  `the TypeScript launchers use the words the Rust dispatch uses`,
  `a changed Rust word is a difference`,
  `an element the guard does not read is refused, never guessed`.

## Reproduction

1. Create a disposable capture directory with an empty executable search directory,
   a fresh `HOME` and a fresh `XDG_RUNTIME_DIR`,
   and start Node with `env -i` so no session bus variable is inherited.
2. Import the current TypeScript fixtures with Node type stripping.
3. Extract the private parser functions from the current TypeScript test files into the capture directory,
   changing only module specifiers and `import.meta.dirname` to point at the checkout,
   then call them on the current Rust sources and the planted replacements.
4. Compute each scenario's runtime directory with `scenarioRuntimeDirectory`,
   join the socket directory and the `instanceOf('/nonexistent/instance-vector')` name,
   and measure the bytes with `Buffer.byteLength`.
5. Serialize with two-space JSON indentation and a trailing newline.
6. Run the capture twice into separate directories and compare the files with `cmp`.
   Both captures matched byte for byte.

## Normalization limits

- No field is normalized.
- The source revisions and per-file last-change commits are metadata from Git.
- The overlong control root is derived so its socket path is exactly one byte past the limit.
- The TypeScript test pass output carries a timestamp and duration;
  those are log context and are not stored in the fixture.

## Limitations

- The fixture records pure TypeScript computations over source text and catalog metadata.
  It starts no service and sends no socket traffic.
- The socket length check uses the vector instance name every scenario launch uses.
  It does not enumerate all possible instance names.
- The malformed-element refusal exists only in the TypeScript source-text parser.
  The Rust replacement is a compiled constant and dispatch proof,
  not a parser.
