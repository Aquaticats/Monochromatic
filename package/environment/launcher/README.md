# `@monochromatic-dev/environment-launcher`

Computes this repository's environment and runs one program with it,
or prints shell assignments that carry the same environment.

Status:
unapproved and non-final.
Written on branch `feat/environment-launcher-and-neutral-declarations` on 2026-12-19;
updated for the checkout command on branch `fix/environment-launcher-command-starts-without-mise`.
Checked:
its unit suite,
its lint tasks,
a clean clone without Mise runs `./node_modules/.bin/launcher exec -- node --version` and
`./node_modules/.bin/launcher exec -- pants --version`,
and the repository command guard passes.
Open:
the callers named in
[`doc/planning/the-end-of-mise.md`](../../../doc/planning/the-end-of-mise.md)
keep their own steps.

## Use

From the checkout root,
a person runs the environment launcher through the pnpm shim the documented install writes:

```sh
./node_modules/.bin/launcher exec -- node --version
```

That shim exists because the root `package.json` depends on this package.
This package's `bin` names the TypeScript source `src/bin/launcher.ts`.
The package build also writes `dist/final/node/bin.mjs` as a launcher for that source beside the build,
and `dist/final/node/bin.published.mjs` as the bundled program a packed archive carries through `publishConfig.bin`.

A shell with `node_modules/.bin` and `.cache/chromapm-bin` on `PATH` runs the same command as:

```sh
export PATH="$PWD/node_modules/.bin:$PWD/.cache/chromapm-bin:$PATH"
launcher exec -- node --version
```

A systemd user unit uses absolute paths and needs no shell `PATH` or `node_modules/.bin` entry:
set `WorkingDirectory` to the checkout and start the checkout's locked Node on the source entry.

```ini
[Service]
WorkingDirectory=/path/to/Monochromatic
ExecStart=/path/to/Monochromatic/.cache/chromapm-bin/node /path/to/Monochromatic/package/environment/launcher/src/bin/launcher.ts exec -- pants --version
```

`launcher exec -- node --version` from a shell in the checkout root works when `node_modules/.bin` is on `PATH`;
from any other directory,
name the checkout's absolute shim or source entry.

The command requires `--` after `exec` and then one program name followed by its
arguments.
It starts the program with the computed environment and inherits
standard input,
standard output and standard error.
It exits with the child's
status,
`128` plus the signal number when the child died by a signal,
`127` when the program cannot be found,
and `126` for another start failure.

Print shell assignments for the current shell instead:

```sh
eval "$(./node_modules/.bin/launcher shell --shell bash)"
./node_modules/.bin/launcher shell --shell fish | source
```

The owner chose an explicit command only,
with no directory hook,
so entering a
checkout changes no shell state.

Run the Slint language server through the launcher so it receives the repository's Slint LSP variables,
including from an editor plugin that configures only a program and its arguments:

```sh
./node_modules/.bin/launcher exec -- slint-lsp
```

## What it reads

The launcher finds the checkout root through the nearest Git repository marker,
or uses the root a library caller passes explicitly,
then reads three declarations from that root.
Every declaration is owned by the
current user and must carry no group or other write permission;
a file owned by
another user or writable by group or others is refused with a diagnostic naming
it.

- `package/environment/launcher/repository-declaration.json` is committed with
  this package.
  Its `pathEntries` are checkout-relative directories placed at
  the front of `PATH`;
  they include the checkout's `.cache/chromapm-bin` tool links;
  its `variables` are the repository's Slint LSP variables,
  with `{{root}}` replaced by the checkout root and `{{home}}` by the canonical home directory.
  `PNPM_CONFIG_STORE_DIR` and `FORBIDDEN_STRINGS_RULES` are not declared here:
  `pnpm-shadow` and the forbidden-strings scanner own them since their programs read their own configuration.
- `.cache/package-bin-dirs.json` is written by `file-enforcer` and lists the
  checkout-relative package bin directories pnpm created.
  It is absent on a
  fresh checkout and then contributes no entries.
- `.cache/chromapm.env.json` is written by `chromapm install` and maps the
  repository tool variables to their resolved values.
  It is absent before the
  first install and then contributes no variables.

The final `PATH` is the fixed repository path entries,
then the package bin
directories,
then the `PATH` the caller already holds.
Declared variables override inherited variables of the same name,
and tool variables override the
repository declaration when both name one variable.

The launcher does not read `.env.local.json` or decrypt secrets;
[`@monochromatic-dev/env-local-json-core`](../../env-local-json/core/README.md)
owns secrets for children that ask for named keys.

## Checks

```sh
pants --no-pantsd export-codegen //package/environment/launcher:build
pants --no-pantsd export-codegen //package/environment/launcher:test.unit
pants --no-pantsd export-codegen //package/environment/launcher:lint
```
