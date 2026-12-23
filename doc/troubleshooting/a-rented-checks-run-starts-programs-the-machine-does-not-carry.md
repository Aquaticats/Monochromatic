# A rented checks run starts programs the machine does not carry

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-10 by the round for the post-split rented checks run,
over the `gr-check-1` machine this round made and destroyed,
with `package/git-policy/cli` at `0.6.1-alpha.67` and the toolchain `toolchain.lock.json` pins.

Note 2026-12-15T18:54:01-05:00:
`toolchain.lock.json` is today `chromapm.lock.json` (renamed 2026-12-14 in `f6f0e0ef8b`).
This record keeps the name of its time.

## Symptom

Three groups of the package's TypeScript unit test files failed on a rented machine while they pass on this workstation.

The two source-move suites failed inside their own fixture:

```text
Error: git rev-parse HEAD exited 127: env: 'node': No such file or directory
```

Each of those suites writes a stand-in `git` whose first line is `#!/usr/bin/env node`,
and the fixture hands every `git` call a search path of its own.

Every `the-crate-split-rounds-left-*.unit.test.ts` reading failed at the linter:

```text
spawn monochromatic-lint ENOENT
```

Once those two were answered the same suites met a third missing program,
because `moveSourceFolder` formats the files a move wrote and refuses the move when the formatter fails:

```text
the formatter 'rustfmt --edition 2024 --config skip_children=true src/native/lib.rs ...' exited 1 after the move
wrote its files and before the check command:
error: 'rustfmt' is not installed for the toolchain 'nightly-2026-12-10-x86_64-unknown-linux-gnu'.
help: run `rustup component add rustfmt` to install it
```

Seventy-two cases of `moveSourceFolder`,
and the same refusal in `moveSourceFiles`,
were that one missing component.

Once the component was installed,
three cases of `native-move-every-source-folder` still stopped,
now on a formatter that exited 1 and wrote nothing at all:

```text
native-move-every-source-folder: stopped at 'native/first_folder': the formatter 'rustfmt --edition 2024 --config
skip_children=true src/native/first_target/first_module.rs src/native/lib.rs' exited 1 after the move wrote its files
and before the check command:
```

That empty answer is what the mover prints for a formatter it could not start:
`execFile` answers `ENOENT` with a string code,
and the mover's message names such a failure as `exited 1`.

## Root cause

Every program named by a bare name,
resolved through something only this workstation fills.
The machine carries the release each one needs;
what it did not carry was the search path or the component that puts it there.

**The fixtures' `node`.**
The three TypeScript move suites of that round each wrote their
stand-in's search path as the stand-in's own folder,
then `/usr/bin:/bin`.
The Rust move tests replay the same captured cases with native stand-ins under
`package/git-policy/cli.container-tests/tests/source_move_*.rs`
and `source_placement_*.rs`, and start no `node`.
Here `/usr/bin/node` answers,
so `env node` starts the image's own Node and the suites pass.
A rented machine keeps the pinned release under `~/git-policy-cli-rented/node`
(`RENTED_NODE_PREFIX`) with a link at `/usr/local/bin/node`,
and neither folder was on that path,
so `env node` found nothing at all and the stand-in never ran.

**The linter.**
`package/git-policy/cli/bin/the-crate-split-rounds-left-linter-reading.ts` starts the repository linter
by the name `monochromatic-lint`,
which `roundTwo`'s own default names,
and many of the round-reading suites run it without naming a path.
Here the name resolves through the gitignored `.cache/toolchain-bin` directory that this repository's mise environment
puts first on the search path (`.config/mise/conf.d/20-env.toml`,
`_.path`),
which `pants --no-pantsd run //:chromapm.install` fills.
That directory is gitignored,
so the worktree snapshot a rented machine receives does not carry it,
and a stock Ubuntu image has no `monochromatic-lint` package:
nothing on the machine answered to the name.

**The formatter,
in two parts.**
The mover formats every Rust file a move wrote with `rustfmt`,
started by name (`package/git-policy/cli.container-tests/src/source_move_apply_format.rs`,
`format_rewritten_rust`).
The shared preparation installed the pinned toolchain with
`rustup toolchain install <pin> --profile minimal --component clippy`,
so the machine held `clippy` and no `rustfmt` in it,
and a stock Ubuntu image ships no `rustfmt` of its own.
With the component installed the fixture still could not find it:
the move fixtures handed their command a search path of the stand-in folder,
the test's Node folder and `/usr/bin:/bin`.
Here `/usr/bin/rustfmt` is a rustup proxy that answers;
a rented machine keeps the program at `~/.cargo/bin/rustfmt` and nothing at `/usr/bin`.

Each failure is the same class as the root-owned folder of
`doc/troubleshooting/a-root-run-gate-program-creates-a-folder-the-accounts-checks-cannot-write.md`:
a rented machine's environment is not this workstation's,
and a test that borrows this workstation's shape fails there.

## Verification

The readings that prove the fixes,
without a rented machine:

```bash
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- source_move
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- source_placement
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- fresh_build
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- remote_prepare
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- remote_machine
```

The Rust move controls replay the captured cases with native stand-ins.
The preparation controls in
`package/git-policy/cli.container-tests/tests/remote_prepare_script_terms_tests.rs`
hold the script's linter download, its pinned row and the search path holding `/usr/local/bin`,
and the formatter component `rustfmt` in the toolchain the shared preparation installs.

The gate-preparation cases hold the script's lock linter download with that archive's digest
and its link at `/usr/local/bin/monochromatic-lint`,
the pin reading returning exactly the lock's row,
and both of the gate's scripts handing their checks a search path that holds `/usr/local/bin`.
The machine-preparation case holds `--component rustfmt` in the toolchain it installs.

The rented-machine reading is this round's third `gr-check-1` checks run,
after the three preparation and fixture changes:
`moveSourceFolder` passed whole,
`moveSourceFiles` and `native-move-every-source-folder` failed only the two cases that fail in this worktree at the
round's base commit,
every `the-crate-split-rounds-left-*.unit.test.ts` file passed,
and the checks' log holds no `spawn monochromatic-lint`,
no `rustfmt' is not installed` and no `env: 'node': No such file or directory`.
The round's report records that log beside this doc's commit.

## What does not work

- **Adding `~/git-policy-cli-rented/node/bin` to the fixtures' paths by hand.**
  It names one machine's folder in a test,
  and the test would then fail on any other machine.
  `dirname(process.execPath)` is the runtime the test itself runs under,
  so it is right everywhere.
  The machine's own `/usr/local/bin/node` link is not enough either:
  a fixture may run under a different Node than the one that link names,
  and nothing proves they are the same release.
- **Letting each round-reading file install the linter itself.**
  A reading is a reader of the tree and writes nothing;
  an install inside one would run three times in one checks run,
  beside the gate's own containers.
- **`pants --no-pantsd run //:chromapm.install` on the machine.**
  `mpm-shadow install` converges **every** locked tool the host applies to (its own help says so),
  which for this repository is hundreds of archives and several gigabytes.
  The gate's preparation needs one program,
  and the lock's `cargo:monochromatic-lint` archive row is where the version
  and digest for it already stand (`AGENTS.md` rule `CM7`).
- **Putting the linter in the pushed tree's `.cache/toolchain-bin`.**
  The tree is replaced whole at the start of every call,
  so the install would run again on each call,
  and the folder would be the account's copy of a machine-wide tool.
- **Installing `rustfmt` in the gate's own preparation rather than the shared one.**
  It is a component of the toolchain the shared preparation installs,
  and the shared preparation converges the components on every call,
  so the second call is all a machine needs.
- **Installing the component alone.**
  The move fixtures hand their own search path to the command they start,
  so a component standing where that path does not look is a program the move cannot start,
  and the refusal names a formatter that exited 1 rather than a program that was not found.

## Upstream filing decision

Nothing to file.
Every file named here is this repository's own,
and the behaviour each one has is the behaviour it was written for.
This doc is the durable record.
