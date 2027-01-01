# `@monochromatic-dev/env-local-json-core`

Read requested keys from the repository's sops/age-encrypted `.env.local.json`
without loading the whole secret set and without mutating `process.env`.
The package also runs a child process with only named store keys and masks
their values in the child's output and failure messages.

The reader and child launcher never log or throw a secret value.
They return only the keys the caller asked for,
treat the store as encrypted-only,
and resolve the age identity from sops's variables and the monochromatic-dev configuration directory,
with a fallback to the legacy mise directory.

## What it does

Run a command with keys read from the sops/age-encrypted `.env.local.json`,
with their values masked in the child's output:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/run-with-store-keys-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-with-store-keys-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-with-store-keys-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-with-store-keys-in-zsh-still-light.svg">
<img src="asset/readme/run-with-store-keys-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: env-local-json shows the identity&#39;s mode, the encrypted store header and the child program, then runs the child with two requested store keys masked and leaves the unrequested key unset.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/run-with-store-keys-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-with-store-keys-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-with-store-keys-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-with-store-keys-in-bash-still-light.svg">
<img src="asset/readme/run-with-store-keys-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: env-local-json shows the identity&#39;s mode, the encrypted store header and the child program, then runs the child with two requested store keys masked and leaves the unrequested key unset.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/run-with-store-keys-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-with-store-keys-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-with-store-keys-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-with-store-keys-in-fish-still-light.svg">
<img src="asset/readme/run-with-store-keys-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: env-local-json shows the identity&#39;s mode, the encrypted store header and the child program, then runs the child with two requested store keys masked and leaves the unrequested key unset.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/run-with-store-keys-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-with-store-keys-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-with-store-keys-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-with-store-keys-in-pwsh-still-light.svg">
<img src="asset/readme/run-with-store-keys-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: env-local-json shows the identity&#39;s mode, the encrypted store header and the child program, then runs the child with two requested store keys masked and leaves the unrequested key unset.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.
The recordings use an invented project folder and values made up for this README.
Before each recording's first prompt,
the scenario's `.bashrc` sample creates a new age identity with `age-keygen`
and encrypts a new store for its public key with `sops`,
so the key and the store are made anew for each recording
and no key appears in a cast or a picture.

Change a value in the encrypted store through your editor.
The recording runs a second child script without showing its source,
which prints only how many characters the stored `LINKUP_API_KEY` value has,
never the value:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/edit-the-store-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/edit-the-store-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/edit-the-store-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/edit-the-store-in-zsh-still-light.svg">
<img src="asset/readme/edit-the-store-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: env-local-json shows the encrypted store header and the scripted editor, prints the stored key length as 19, edits the store through the editor, and prints the length as 42.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/edit-the-store-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/edit-the-store-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/edit-the-store-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/edit-the-store-in-bash-still-light.svg">
<img src="asset/readme/edit-the-store-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: env-local-json shows the encrypted store header and the scripted editor, prints the stored key length as 19, edits the store through the editor, and prints the length as 42.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/edit-the-store-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/edit-the-store-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/edit-the-store-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/edit-the-store-in-fish-still-light.svg">
<img src="asset/readme/edit-the-store-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: env-local-json shows the encrypted store header and the scripted editor, prints the stored key length as 19, edits the store through the editor, and prints the length as 42.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/edit-the-store-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/edit-the-store-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/edit-the-store-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/edit-the-store-in-pwsh-still-light.svg">
<img src="asset/readme/edit-the-store-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: env-local-json shows the encrypted store header and the scripted editor, prints the stored key length as 19, edits the store through the editor, and prints the length as 42.">
</picture>
</a>

</details>

Move an age identity from the legacy mise folder to the monochromatic-dev folder:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/migrate-age-identity-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/migrate-age-identity-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/migrate-age-identity-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/migrate-age-identity-in-zsh-still-light.svg">
<img src="asset/readme/migrate-age-identity-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: env-local-json shows the legacy mise age identity&#39;s mode, copies it into the monochromatic-dev folder with mode 600 on both files, and reports on a second run that the identity is already there.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/migrate-age-identity-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/migrate-age-identity-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/migrate-age-identity-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/migrate-age-identity-in-bash-still-light.svg">
<img src="asset/readme/migrate-age-identity-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: env-local-json shows the legacy mise age identity&#39;s mode, copies it into the monochromatic-dev folder with mode 600 on both files, and reports on a second run that the identity is already there.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/migrate-age-identity-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/migrate-age-identity-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/migrate-age-identity-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/migrate-age-identity-in-fish-still-light.svg">
<img src="asset/readme/migrate-age-identity-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: env-local-json shows the legacy mise age identity&#39;s mode, copies it into the monochromatic-dev folder with mode 600 on both files, and reports on a second run that the identity is already there.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/env-local-json/core/asset/readme/migrate-age-identity-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/migrate-age-identity-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/migrate-age-identity-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/migrate-age-identity-in-pwsh-still-light.svg">
<img src="asset/readme/migrate-age-identity-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: env-local-json shows the legacy mise age identity&#39;s mode, copies it into the monochromatic-dev folder with mode 600 on both files, and reports on a second run that the identity is already there.">
</picture>
</a>

</details>

## Install

The package is workspace-private for now.
Workspace consumers declare:

```json
{
  "dependencies": {
    "@monochromatic-dev/env-local-json-core": "workspace:*"
  }
}
```

`sops` must be on `PATH` at call time.
`age-keygen` is needed only by tests
and fixture tooling.

## Use

```ts
import { readEnvLocalJson, } from '@monochromatic-dev/env-local-json-core';

const { values, loaded, path, } = await readEnvLocalJson({
  keys: ['EXA_API_KEY', 'LINKUP_API_KEY'],
  env: process.env,
});

if (loaded)
  console.log(`read fill-ins from ${path}`);
```

Merge with the environment while preserving its precedence:

```ts
const resolvedEnvironment = { ...env, ...values, };
```

`values` contains only requested keys that were absent or blank in the passed environment and present in the store.
Callers therefore never need to decide
which source wins.

## Semantics

- Only requested keys can appear in the result.
- `process.env` is never mutated.
  Pass `env` to read a different environment.
- When every requested key already has a non-blank environment value,
  the store is not discovered,
  read,
  or decrypted;
  the result is `{ values: {}, loaded: false }`.
- No store means the same absent result,
  with no error.
- A blank value in the environment counts as absent.
- `loaded: true` means the store was decrypted and validated;
  `path` is its canonical real path.
- The module caches nothing,
  hydrates nothing,
  and reloads nothing.

## Discovery

An explicit `path` option is authoritative,
and when it is absent a non-blank `env.ENV_LOCAL_JSON_PATH` supplies the same authoritative path,
resolved against `cwd`.
Neither falls through to discovery,
and a missing,
unreadable,
unresolvable,
or non-file explicit path is a hard `EnvLocalJsonPathError`.

Without `path`,
discovery runs in this order:

1. The nearest repository root,
   either a Git repository or a pnpm workspace,
   that contains `.env.local.json`.
   Outer repository roots are checked when the nearest one has no store.
2. A bounded upward walk from `realpath(cwd)` that stops at the nearest of:
   the repository root when `cwd` is inside one,
   `realpath(home)` when `cwd` is under home,
   or the filesystem root.

A store found by the bounded walk outside any repository root logs a warning naming its path.
A store in a repository subdirectory is still accepted.

## Identity resolution

The decryption identity is resolved in this order:

1. `SOPS_AGE_KEY_FILE`,
   when the named file exists.
2. `SOPS_AGE_KEY`,
   inline key material.
3. `${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/age.txt`.
4. `${XDG_CONFIG_HOME:-$HOME/.config}/mise/age.txt`,
   read as the fallback when the new file is missing.

The retired mise-prefixed identity environment variable fallbacks are not read.
A missing identity raises `EnvLocalJsonMissingIdentityError`,
whose `candidates` list names every option consulted and why it was skipped.
Key material never appears in that message.

Only a curated environment reaches the sops child process:
`PATH`,
`HOME`,
`XDG_CONFIG_HOME`,
`TMPDIR`,
locale names,
and the resolved identity variable.
Unrelated credentials in the parent environment are not forwarded.

## Encryption and validation

The reader rejects a store before resolving an identity or running sops when the file is not valid JSON,
has no top-level `sops` metadata object,
lacks a version or MAC,
or has no supported key group.

After decryption it requires a JSON object whose every top-level value is:

- a string,
- non-blank after trimming,
- not still prefixed with `ENC[`.

Those failures are `EnvLocalJsonShapeError`.
Decrypted content and sops output are never included in an error or log.
The decrypted and selected value records are built with `nullRecord` from `@monochromatic-dev/null-record-core`,
so a key such as `__proto__` stays an ordinary own property.

## CLI

The package ships an editing entry point,
a child launcher and an age identity migration:

```bash
env-local-json edit .env.local.json
env-local-json exec --keys EXA_API_KEY,LINKUP_API_KEY -- node script.mjs
env-local-json migrate-age-identity
```

`edit` resolves the identity with the same precedence as the reader,
then runs `sops edit` with inherited stdio and the curated child environment,
keeping the user's `EDITOR` and `VISUAL`.
The sops exit status is passed through.
Malformed usage exits with status 2.

`migrate-age-identity` copies the legacy mise directory's `age.txt`
to the monochromatic-dev configuration directory's `age.txt`.
It preserves the file mode,
leaves the old copy in place for rollback,
and never overwrites a file already at the new path.
It prints paths only,
never key material.

This replaces hardcoding `SOPS_AGE_KEY_FILE` in a `secrets:edit` task.

### Running a child with requested keys

```bash
env-local-json exec --keys EXA_API_KEY,LINKUP_API_KEY -- node script.mjs
```

`exec --keys <names> -- <program> [<arguments>...]` resolves the requested
keys through the same reader and starts `<program>` without a shell.
Key names after one `--keys` may be comma-separated or separate words before `--`;
`--keys` may also repeat.

- The child inherits the caller's environment and receives only the requested keys that the encrypted store supplies.
  An environment value already non-blank for a requested key takes precedence over the store,
  and the parent environment is never mutated.
- The child's standard input is inherited.
  Its standard output and standard error pass through a streaming redactor,
  so values split across chunk boundaries are still masked.
- Each resolved requested value is replaced with
  `[masked secret value of <KEY>]` (or a position alias when the key name
  itself holds another secret value) in standard output,
  standard error,
  and the launcher's own failure diagnostics.
- The child's exit status passes through.
  When a signal terminates the child,
  or a signal reaches the launcher,
  the signal is forwarded and then passed through to the launcher's caller after redacted output is flushed.
- Missing identity,
  missing `sops`,
  a plaintext store,
  and spawn failures exit `1` before or without running the child.
  Malformed usage exits `2`.
  The launcher creates no plaintext file;
  the only files read are the store
  and the identity.

## Internal capabilities

`src/identity.ts`,
`src/write.ts`,
and the CLI are internal modules.
They are reachable through `@monochromatic-dev/env-local-json-core/testing` for tests and migration tooling,
not from the public index:

- `resolveSopsIdentity({ env, home, })` returns the resolved identity.
- `defaultAgeIdentityLocations({ env, home, })` returns the preferred and legacy identity paths with their sources.
- `migrateAgeIdentity({ env, home, })` copies the legacy identity with its mode and leaves the old file in place.
- `buildSopsChildEnv({ env, home, identity, interactive, })` returns the curated child environment.
- `writeEnvLocalJsonValues({ path, values, env, home, })` requires an existing encrypted store,
  copies it to a same-directory temporary file at mode 0600,
  applies each value with `sops set --value-stdin`,
  and renames the temporary file over the store atomically.
  A failure removes the temporary file and leaves the store untouched.

## Errors

- `EnvLocalJsonPathError` - explicit path missing,
  unreadable,
  unresolvable,
  or not a file;
  also an unusable discovery directory.
- `EnvLocalJsonReadError` - a discovered store existed but could not be read.
- `EnvLocalJsonPlaintextError` - the store is not a sops envelope.
- `EnvLocalJsonMissingIdentityError` - no identity candidate is usable.
- `EnvLocalJsonSopsMissingError` - `sops` is not on the curated `PATH`.
- `EnvLocalJsonDecryptError` - sops failed,
  timed out,
  was aborted,
  or exceeded the output bound;
  `kind` and `exitCode` describe the failure without sops output.
- `EnvLocalJsonShapeError` - decrypted content failed validation.

The `exec` command uses the same reader errors and exits `1` after printing their redacted message.
Internally,
spawn failures use `EnvLocalJsonExecError`,
and malformed arguments use `EnvLocalJsonUsageError` before any secret value is resolved.

## Test fixtures

Workspace tests,
including the subagent driver,
can import `@monochromatic-dev/env-local-json-core/ts/fixture.ts` without building this package.
This is a test-only module,
not a built entry point.

- `createSopsFixture` creates a disposable,
  encrypted store with a fresh age identity.
  Use it with `await using` so the test removes its files.
- `encryptJson`,
  `decryptStore`,
  and `createIdentityFile` work with that throwaway store and identity.
- `createTempRoot` and `createRepositoryOnGoneDrive` provide disposable directories and a simulated missing drive.
  `readerEnvironment` prepares an environment for the reader with a test home.
- `runCommand` runs one executable without a shell and returns its complete standard output after both output streams
  close.
  It inherits the caller's environment with any `extraEnv` overrides;
  `readerEnvironment` does not change this.

Every tool call is bounded by a window of silence and a ceiling.
The window is 60 seconds and the ceiling is twice it.
A call whose tool prints nothing is stopped after the window.
A look that finds the tool waiting for a processor or the disk keeps it alive.
A working tool that is merely slow under host load is therefore not failed.
A tool that keeps printing past its window is stopped at the ceiling,
so no test waits forever behind one.
A hang costs a minute.
A tool that prints without end costs two.
The reason beside each figure is the comment above `FIXTURE_COMMAND_QUIET_MS` in `src/fixture.ts`.
Tests can override either with `runCommand`'s `quietMilliseconds` and `ceilingMilliseconds` options.
On expiry the runner closes its ends of the output streams and signals the tool's whole process group.
The tool runs in a group of its own,
so a helper it left behind is stopped with it;
a helper that moved itself into another group survives the bound.
A helper that keeps a stream open past the window causes failure,
not a partial result.
Because the group is separate,
a terminal signal sent to the test run's group does not reach the tool,
which leaves an interrupted run to the window.
`FixtureCommandError` identifies the executable and arguments,
explains the failure,
and includes up to 4 KiB of the start of standard error,
marked if cut short.
It never includes captured standard output.
Two options exist for tests alone:
`spawnTool` starts the child instead of `spawn`,
and `signalGroup` signals the group instead of `process.kill`,
so a test can raise a failed pipe read or a refused group signal that no real tool produces on demand.
Only use these helpers with disposable inputs,
not credentials or real stores.

## Testing

Unit tests generate real age identities and sops ciphertext in `mktemp`
directories and cannot pass without `sops` and `age-keygen`;
a missing tool fails with a remediation naming `sops` and `age`.
The repository's own store is never read or written.
A container matrix test exercises the built artifact under Ubuntu as root and as a non-root user;
it also checks that the mounted checkout is read-only and a tracked source file cannot be opened for writing.

Run,
from the repository root:

```bash
pants --no-pantsd export-codegen //package/env-local-json/core:build
pants --no-pantsd export-codegen //package/env-local-json/core:lint.types
pants --no-pantsd export-codegen //package/env-local-json/core:lint.oxlint
pants --no-pantsd export-codegen //package/env-local-json/core:test.unit
pants --no-pantsd export-codegen //package/env-local-json/core:test.container
```
