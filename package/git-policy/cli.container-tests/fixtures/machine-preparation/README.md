# Machine preparation reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit;
open:
the Rust port and its test binding.

## Boundary and revision

These fixtures freeze the deterministic TypeScript behavior of the rented machine preparation,
worktree snapshot,
gate snapshot,
gate scripts,
gate preparation,
gate image bounds and PID-namespace control words at commit `2d62fe86f14607f7458401a242d814985ab8f450`.

The captured source files are listed with their SHA-256 digests in `index.json`.
They are:

- `package/git-policy/cli/bin/native-rented-machine-preparation-downloaded-releases.ts`
- `package/git-policy/cli/bin/native-rented-machine-prepare.ts`
- `package/git-policy/cli/bin/native-rented-machine-worktree-snapshot.ts`
- `package/git-policy/cli/bin/native-rented-gate-prepare.ts`
- `package/git-policy/cli/bin/native-rented-gate-images.ts`
- `package/git-policy/cli/bin/native-rented-gate-snapshot.ts`
- `package/git-policy/cli/bin/native-rented-gate-script.ts`
- `package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls.ts`
- `package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls-the-control-words.ts`

The test files whose terms this corpus covers are listed under `unitSources` in `index.json`.
Every dependency input is listed under `dependencyInputs`.

## Fixture groups

- `scripts.json`:
  exported preparation and gate constants,
  every downloaded-release line builder,
  `prepareScriptOf`,
  `gatePreparationScriptOf`,
  account and check-name helpers,
  including the sidecar type check names,
  and `gateTreeLinesOf`,
  `gateScriptOf` and `checksScriptOf` with an archive and with a fetched commit,
  including an archive path holding a single quote.
- `snapshot.json`:
  `repositoryRootEntries` on disposable roots with both,
  current-only,
  earlier-only and no settings file,
  `sidecarEntriesOf`,
  `snapshotEntryNames` including entries outside the worktree,
  `snapshotTarWordsOf`,
  `rentedSnapshotEntries` and its names,
  `trackedNamesOf` on a disposable Git checkout and on a folder that is no checkout,
  and `pushTheWorktreeSnapshot` and `pushTheGateSnapshot` with disposable stand-in `tar` and `mvm` programs.
- `pid-namespace-controls.json`:
  the four control rows and marks,
  `theCallsOwnReason`,
  `outcomeOf`,
  `controlsRanLineOf`,
  `controlsRanCountOf`,
  `stepEnvironmentWords`,
  `controlProgramWordsOf` with and without root,
  and the summary readers over a gate log.
- `gate-images.json`:
  `gateBoundsForThisRun` and `containerBoundsOf` with disk weight kept,
  dropped by the flag and switched off by `CONTAINER_LIMIT_DISK_WEIGHT`.

## Reproduction

Run the generator on Node `v26.15.1` from the repository top level twice into separate
disposable folders under `${HOME}/temp/agent` and compare them with `diff -r`.
The generator imported the TypeScript modules by `file://` URL and wrote each JSON file with
two-space indentation and one trailing newline.
The generator is not committed.

The disposable Git runs used a disposable `HOME` and `XDG_RUNTIME_DIR`,
`GIT_CONFIG_GLOBAL=/dev/null`,
`GIT_CONFIG_NOSYSTEM=1` and no `DBUS_SESSION_BUS_ADDRESS`.
The stand-in `tar` and `mvm` programs were disposable Node programs recording their argument arrays,
and no real archive,
guest,
provider,
container or network was reached.
Both capture runs were byte-identical.

See `REPRODUCE.md` for the pure-text recheck and the disposable filesystem layout.

## The check list without `lint.oxlint`

On 2026-12-22 the package `package/git-policy/cli` held no TypeScript any more,
so its task `lint.oxlint` was removed.
`scripts.json` was edited over its parsed JSON,
not recaptured:
`constants.gateScript.RENTED_GATE_CHECK_TASKS` lost its third task,
the expected scripts in `gateScriptCases` lost the `lint.oxlint` subshell line,
and the expected scripts in `checksScriptCases` lost that line and its `CHECKS-END: lint.oxlint` grep.
The remaining `test.unit` and `lint.types` lines are unchanged.

On the same day the first run on a rented machine showed that the Rust checks need crates the machine did not hold.
Both kinds of expected script got a line with Cargo settings and four `cargo fetch` lines after the launcher build,
put in by a script over the parsed JSON.

## The dev-tools image marker

On 2026-12-23 the recorded scripts were edited over the parsed JSON,
not recaptured.
`scripts.json` now carries the marker lookup,
per-tool link-or-install branches and the one log line naming what was found,
used from the image and installed for the rented
prepare and gate preparation scripts and the downloaded release line builders.
The marker requires a 39-character `digest=<hex>` first line and unique `name=value` lines,
and a tool uses the image only when its `name=release` line names the wanted release.
The recorded preparation script uses `/opt/mvm-dev-tools/rustup` for the shared Rust
toolchain while each account keeps its own Cargo home,
and package installation checks `dpkg` and installs only missing packages.
`tests/dev_tools_marker_shell_tests.rs` runs the generated shell in a scratch root
with a stand-in marker and stand-in programs,
covering an intact matching marker,
an absent marker,
a damaged marker,
another release for each tool and missing packages.

## Normalizations and limits

- Disposable case and log folders are recorded as `<case>`;
  the repository root is recorded as `<repo>`.
- File modes are recorded as `stat.mode & 0o777`;
  `0600` is the decimal number `384`.
- The snapshot list text is recorded as written and the stand-in `tar` creates no archive.
  The logs created by the two host steps are recorded as empty files with mode `384`.
- `trackedNamesOf` on a folder outside a repository records Git's own refusal message from this host's Git.
- The disk-weight cases record both the host's default answer and the answer with `CONTAINER_LIMIT_DISK_WEIGHT=off`.
  The Rust replay injects the shared engine's disk-weight options instead of reading the host's cgroup state.
- `runningAsRoot` is process-dependent and is not recorded.
- Live provider,
  machine creation,
  image pulls,
  image builds,
  build-context copying and generation,
  and starting `cargo nextest` for the four controls were not captured.
  Their deterministic inputs and generated text are covered;
  side effects are covered by Rust tests with disposable files and typed stand-ins.

## The controls' own fixture folder

On 2026-12-24 the recorded program words of `pid-namespace-controls.json` were edited as text,
not recaptured:
each `CLI_GIT_TEST_ROOT` names the folder `pid-namespace-controls` below the rented btrfs root,
because the controls came to run while the suite's container,
which mounts that root,
is running.
The expected summary line of the four passed controls no longer ends by saying that they passed
before the suite's container started.

## Steps side by side

On 2026-12-24 `scripts.json` was edited over its parsed JSON,
with the text the Rust builders write,
not recaptured:
`gatePreparationScript` times and names each of its steps and no longer installs Pants or the launcher,
and every case of `gateScriptCases` and `checksScriptCases` times its steps,
fetches the crates beside `pnpm install`
and no longer empties the timeline,
which the preparation does.
`prepareScript` is unchanged.
The preparation of a gate or checks call is not recorded here:
`tests/rented_machine_step_order_shell_tests.rs` runs it with stand-ins and watches the order of its steps.

## The checks as one Pants command each

On 2026-12-25 the check lines of `scripts.json` were edited over the parsed JSON,
not recaptured:
the gate no longer starts `test.unit`,
whose one Pants command canceled the other suites when one failed,
and starts `format.rust.check`,
the `test` task of `cli.container-tests`,
of `cli.e2e` and of `cli.mutation`,
each as a check of its own beside `lint.types`.

## The sidecar type checks

On 2026-12-26 the recorded check list and check lines of ``scripts.json`` were edited over the parsed JSON,
not recaptured:
the gate also starts `//package/git-policy/cli.fuzz:lint.types` and `//package/git-policy/cli.bench:lint.types`,
each as a check of its own beside `lint.types`,
because both sidecar packages use public items of the wrapper,
and a moved constant broke the fuzz package in a release the gate had passed.
The checks and gate scripts also fetch the crates of those two sidecars with the other check crates.

## Without the environment launcher

On 2026-12-27 `scripts.json` was written anew from the package's Rust builders over its parsed JSON,
not recaptured:
the launcher lines and constants and path program are gone,
`CHECK_PROGRAM_WORDS` runs `pants` directly,
the gate script's `launcher-build` step is now `build-context-folder` with only its folder line,
the checks script has no such step,
and each check line sets only `PATH` with the repository's `node_modules/.bin` first.
`gateScriptCases` and `checksScriptCases` follow those builders.

## Without the OpenSSH build

On 2027-01-02 `scripts.json` and `pid-namespace-controls.json` were edited over the parsed JSON,
not recaptured:
the OpenSSH release constants and lines and the `CLI_GIT_OPENSSH_DIRECTORY` environment word are gone,
and `index.json` carries the new digests and lengths.
The preparation and the four terminal controls use the machine's own `sshd`,
which asks whether it reads `PerSourcePenalties` before writing the keyword.
