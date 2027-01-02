# Install the Rust mvm from main

## Purpose

Put a Rust `mvm` built from `main` in front of `mvm` in this checkout,
and take it back with one command.
Nothing is released for this,
and no `chromapm` program changes.
Where nothing is installed,
the folder below is absent,
and `node_modules/.bin/mvm` runs the TypeScript program as today.

## Install

Build the program somewhere else,
then hand the built file to the install target:

```sh
# doc/runbook/install-the-rust-mvm-from-main.md
pants --no-pantsd export-codegen //package/mvm/cli-rust:build
pants --no-pantsd run //package/mvm/cli-rust:install -- --program package/mvm/cli-rust/target/release/mvm --commit <hash>
```

The target asks the handed-in program for `--version` and `--help` first,
and switches nothing when `--help` does not answer.
Neither this program nor the TypeScript program answers `--version`,
so a refusal of `--version` in the program's own words passes.
The program that runs is `~/.local/share/mvm/program/current/mvm`,
in the data folder mvm itself uses:
the same path for every build,
replaced by one atomic rename.
A firewall that allows programs by their path,
such as OpenSnitch,
asks about it once and not again with each build.
A copy of each build stays at `~/.local/share/mvm/program/<hash>/mvm`,
of which the last two are kept.
`.cache/mvm-bin/mvm` in the checkout becomes a link to `~/.local/share/mvm/program/current/mvm`,
and `.cache/mvm-bin` stands in `chromapm.plan.jsonc` under `environment.folders` before `node_modules/.bin`.
The command prints what runs now and the command to go back.

## Check

From the checkout root:

```sh
# doc/runbook/install-the-rust-mvm-from-main.md
PATH="$PWD/.cache/mvm-bin:$PATH" mvm --help
PATH="$PWD/.cache/mvm-bin:$PATH" mvm --version
```

`--help` prints the Rust program's clap help.
`--version` is refused by the Rust program.
From the checkout's folder,
a subfolder,
a worktree and `/`,
`mvm` runs the Rust program,
and a call it does not answer itself hands over to the TypeScript program of the checkout one stands in.
From `/` that is the main checkout whose `.cache/mvm-bin` link started it,
else the checkout it was built in.

## Go back

```sh
# doc/runbook/install-the-rust-mvm-from-main.md
pants --no-pantsd run //package/mvm/cli-rust:install -- --back
```

`--back` removes only `.cache/mvm-bin/mvm` in the checkout it runs in;
there `mvm` is the TypeScript program again,
and the installed folders stay unused under `~/.local/share/mvm/program`.
A worktree holding a copy of the link keeps running the installed program
until its own link goes.

## Worktrees

A new worktree copies ignored folders of the main checkout,
so it holds the same `.cache/mvm-bin/mvm` link and runs the same program.
A worktree made before the install has no link and runs `node_modules/.bin/mvm` as before;
install from the main checkout,
or copy the link to that worktree.
