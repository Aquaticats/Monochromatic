# `@monochromatic-dev/environment-launcher`

Computes this repository's environment and runs one program with it,
or prints shell assignments that carry the same environment.

Status:
unapproved and non-final.
Written on branch `feat/environment-launcher-and-neutral-declarations` on 2026-12-19;
updated for the checkout command on branch `fix/environment-launcher-command-starts-without-mise`;
updated to start from the committed bundle on branch `perf/environment-launcher-starts-from-one-bundled-file`.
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

## What it does

The command typed in these recordings is `launcher`,
the name the checkout's `./node_modules/.bin/launcher` shim puts on `PATH`.
The recordings run in the throwaway recording container,
whose staged command folder `/recording/input/bin` is on `PATH`.
The recorder places the invented repository and its declaration files under `~/Projects/demo` before the first prompt,
and every path and value in them is invented.

Show the checkout declarations,
then run a program with the environment they compute:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/environment/launcher/asset/readme/run-with-checkout-environment.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/run-with-checkout-environment-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/run-with-checkout-environment-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/run-with-checkout-environment-still-light.svg">
<img src="asset/readme/run-with-checkout-environment-animated-light.svg" width="1024" height="530" alt="Terminal recording: environment-launcher shows the repository declaration and tool environment files with cat, then launcher exec runs printenv and prints the resolved variables and PATH.">
</picture>
</a>

Both files set `MODE`:
the value from the tool environment file,
`.cache/chromapm.env.json`,
is the one the program gets.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

Print the computed environment as shell assignments and load it into your shell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/environment/launcher/asset/readme/shell-assignments-for-checkout.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/shell-assignments-for-checkout-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/shell-assignments-for-checkout-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/shell-assignments-for-checkout-still-light.svg">
<img src="asset/readme/shell-assignments-for-checkout-animated-light.svg" width="1024" height="640" alt="Terminal recording: environment-launcher shows the repository declaration and tool environment files with cat, then launcher shell --shell bash prints the assignments, eval loads them, and printenv shows the loaded values.">
</picture>
</a>

**Known issue**:
the line that starts with `logger file sink:` in both recordings is an internal notice.
It appears at each launcher run in a folder with no `node_modules` in it or above it,
and nothing is wrong when you see it
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

## Use

From the checkout root,
a person runs the environment launcher through the pnpm shim the documented install writes:

```sh
./node_modules/.bin/launcher exec -- node --version
```

That shim exists because the root `package.json` depends on this package.
This package's `bin` names the committed bundle `bundle/node/bin.mjs`,
built from `src/bin/launcher.ts`,
so a checkout runs one bundled file without building first.
The package build writes that bundle from its source,
and the `plugin-bundles` push check rebuilds it and compares it with the commit.
A packed archive carries the same file through `publishConfig.bin`,
and `dist/final/node/index.mjs` remains the package's module entry.

A shell with `node_modules/.bin` and `.cache/chromapm-bin` on `PATH` runs the same command as:

```sh
export PATH="$PWD/node_modules/.bin:$PWD/.cache/chromapm-bin:$PATH"
launcher exec -- node --version
```

A systemd user unit needs no shell `PATH` or `node_modules/.bin` entry:
set `WorkingDirectory` to the checkout and start the committed bundle with `node` by name,
which systemd resolves in its fixed search path.

```ini
[Service]
WorkingDirectory=/path/to/Monochromatic
ExecStart=node /path/to/Monochromatic/package/environment/launcher/bundle/node/bin.mjs exec -- pants --version
```

`launcher exec -- node --version` from a shell in the checkout root works when `node_modules/.bin` is on `PATH`;
from any other directory,
name the checkout's absolute shim or committed bundle.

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
  its `shellPathPrepend` array names declaration entries that file-enforcer's
  `shell-path` rule puts ahead of the inherited shell `PATH` for agent shells only
  ([the `shell-path` kind](../../file-enforcer/cli/README.md#the-shell-path-kind)
  lists the markers it checks and the files the rule writes);
  for a person's shell those folders stand behind the inherited `PATH`,
  as on `main`;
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
