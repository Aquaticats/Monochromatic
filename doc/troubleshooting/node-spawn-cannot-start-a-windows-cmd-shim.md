# Node 26 `child_process.spawn` cannot start the `task-run.cmd` shim on a Windows runner, so `semantic-bridge-windows` ends `spawn task-run ENOENT`

Status:
unapproved and non-final,
written by the round of 2026-12-18,
citing no owner acceptance and no review by another vendor.

## Symptom

The daily whole-tree run of `.github/workflows/push-checks.yml` on `main`,
run 50276460644,
job `readonly semantic bridge host evidence (windows)` (`155072785560`),
ended its step `run the readonly semantic bridge host evidence on windows` red with three identical lines
and all three tasks of the check unstarted:

```text
# gh run view 50276460644 --log --job 155072785560
##[error]The program task-run could not be started (Error: spawn task-run ENOENT). Install it on the runner or put it on PATH before this step; the step ends with status 127, as a shell does for a missing command.
##[error]//package/oxlint-plugin/prefer-readonly-parameter-type:build:js:node failed
##[error]//package/oxlint-plugin/prefer-readonly-parameter-type:test:semantic-bridge-host failed
##[error]//package/oxlint-plugin/prefer-readonly-parameter-type:test:external-consumer-host failed
3 of this check's 3 tasks failed.
```

The day before,
run `50036503356` (2026-12-17) job `154248672573` ended its Windows job with the same three `spawn task-run ENOENT`
lines,
and run `49831440193` (2026-12-16) job `153559411428` stopped in its checkout on a path length before reaching the step.
Every earlier Windows job of this check from run `48630289346` (2026-12-10) job `149454003011` back to
run `48367001424` (2026-12-09) job `148530570958` ended `failure`;
not every one of those logs was read.
The Linux job `host-evidence-linux` and the macOS job `semantic-bridge-macos` of the same runs passed the same three tasks.

The log shows the launcher present before the step ran.
The step before it,
`Expose task-run` of `.github/actions/task-cli-setup`
(`.github/actions/task-cli-setup/action.yml:127-138`),
runs these lines on every runner,
printed by the run's own log:

```sh
# .github/actions/task-cli-setup/action.yml, the step "Expose task-run"
bin_dir="$RUNNER_TEMP/task-cli-bin"
run_ts="${GITHUB_WORKSPACE//\\//}/package/monorepo-task/cli/src/run.ts"
printf '#!/usr/bin/env bash\nexec node "%s" "$@"\n' "$run_ts" > "$bin_dir/task-run"
printf '@echo off\r\nnode "%s" %%*\r\n' "$run_ts" > "$bin_dir/task-run.cmd"
echo "$bin_dir" >> "$GITHUB_PATH"
```

It writes one POSIX shell script named `task-run` and one batch file named `task-run.cmd`,
and writes no `.exe` or `.com`.

## Root cause

Three facts in a row.

First,
the Windows step does not run `task-run` through a shell.
`.github/workflows/push-checks.yml:948` runs `node package/monorepo-task/core-exec/src/ci-push-checks-check-tasks.ts`,
which is a Node program run by `pwsh` because the step names no `shell:`.
That program starts each task line through `runProgram` of
`package/github-actions-step/core/src/github-actions-step-support-program.ts`,
which called `spawn(file, args, options)` with `file: 'task-run'` and no `shell` option.
The same program starts the `task-run` steps of the Linux and macOS jobs.

Second,
Node's `child_process.spawn` without `shell` cannot start a `.cmd` or `.bat` file on Windows.
Node's own documentation states the boundary under [Spawning `.bat` and `.cmd` files on Windows][node-bat-docs]:
".bat and .cmd files are not executable on their own without a terminal,
and therefore cannot be launched using child_process.execFile()",
and lists the ways that do work:
`spawn` with `shell: true`,
`exec`,
or spawning `cmd.exe` with the batch file as an argument.
The rule holds for a batch file named by `PATH` too:
`spawn` without `shell` searches only for the bare name and for a Portable Executable image,
and a `.cmd` candidate is never one.
Windows starts a `.cmd` file through its file association,
which only `cmd.exe` reads;
`CreateProcess` and so `spawn` without `shell` reaches only a Portable Executable image,
and the start ends `ENOENT`,
as it does for any file it cannot start.

Third,
the shim `.github/actions/task-cli-setup` writes is a batch file on Windows and nothing else.
The `GITHUB_PATH` entry puts `task-cli-bin` on `PATH`,
so a shell step that typed `task-run` would be completed to `task-run.cmd` by `cmd.exe`,
and the `bash` shell steps find the bash script `task-run`.
Neither is what the step does.
The step is Node,
and Node's lookup of a bare name without `shell` looks for the name itself and,
in Windows' own `CreateProcess` search order,
a `.exe` variant,
never a `.cmd` one.

So the check has been red on Windows since the workflow that runs task lines as one Node step was put on `main`
on 2026-12-06 (`9a0ae23e0fb`),
and the three tasks it names have not started there.

The same Node rule is met by every other program the step support starts on Windows:
`package/github-actions-step/core/src/github-actions-step-support-program.ts` is the one `runProgram` all of
`src/music-player-*-action*.ts`,
`src/repo-tools-setup*.ts`,
`src/ci-push-checks-*.ts` and `src/forbidden-strings-cli-*.ts` call.
The `music-player-windows-tests` action,
which runs its steps as `shell: bash` and starts `cargo` and the built program by path,
had already been exercised on a Windows runner,
so this is the first place the boundary was met.

## Verification

The failing side is a real Windows runner,
quoted in the section "Symptom".
What the local host can run stops at the Windows lookup itself,
because this host is Linux:

- `package/github-actions-step/core/src/github-actions-step-support-windows-program.unit.test.ts`
  drives `windowsProgramLaunch` with `platform: 'win32'` and a disposable folder holding a `task-run.CMD` file,
  and asserts that the call hands `spawn` the shell form (`shell: true`,
  the escaped batch path and the escaped
  argument words joined into one command line) instead of the bare name that fails.
  It also asserts that a `.EXE` beside it is started directly,
  that `PATHEXT` order decides which of a `.CMD` and an `.EXE` of one name wins,
  that a missing name is left to the direct spawn so the step still reports status 127,
  and that a `PATH` folder holding a space is found and its escaped path carries carets.
  The POSIX path is asserted unchanged.
- The same file asserts the argument and path quoting in `package/github-actions-step/core/src/github-actions-step-support-windows-quoting.ts`
  against hostile words:
  a space,
  `%`,
  `%PATH%`,
  embedded quotes,
  a trailing backslash,
  `&` and `|`,
  an empty word,
  a tab,
  and non-ASCII text.
  The quoting is the batch-file rule of Rust's `std::process::Command` (`append_bat_arg`,
  the CVE-2024-24576 fix),
  read from the installed nano-spawn 3.0.0 at `node_modules/nano-spawn/source/windows.js:60-85`
  and from `node_modules/nano-spawn/source/windows.js:7-18` for the force-shell decision that carries it.
- The red guard was shown failing before the fix passed:
  with the batch-suffix branch of `windowsProgramLaunch` taken away,
  the cases for a batch shim,
  for `PATHEXT` order and for the path-qualified shim fail with `key "shell": actual false and expected true`,
  and with the guard restored they pass.
- The three tasks themselves passed through the fixed `runProgram` on a rented Linux machine at the round's commit,
  in a checkout of that pushed commit prepared by `mvm --backend beam run-commit`:
  `build:js:node`,
  `test:semantic-bridge-host` and `test:external-consumer-host` each passed
  and `ci-push-checks-check-tasks.ts` ended 0.
  That exercises the resolve-then-spawn path end to end on a POSIX host;
  it does not take the Windows branch.

A Windows runner run of the fixed branch was not made:
a branch push starts no push-checks job (the workflow runs on pushes to `main`,
pull requests,
merge queues,
its daily schedule and a manual dispatch),
and this round publishes nothing on GitHub.
The first Windows run is the daily or push run after this branch merges.

## Verified workarounds

The repository's own mend,
in `package/github-actions-step/core/src/github-actions-step-support-windows-program.ts`:

- `windowsProgramLaunch` takes the program name,
  its arguments,
  the working folder,
  the environment and the platform.
  Off Windows it returns the request unchanged.
- On Windows a name that already ends in `.exe` or `.com` goes straight to `spawn`.
  Any other name is looked up along the working folder and `PATH` for each `PATHEXT` extension
  (the conventional `.COM;.EXE;.BAT;.CMD` when `PATHEXT` is unset),
  with a `PATH` word's surrounding quotes removed,
  as Windows writes them.
  A file found under `.exe` or `.com` is started directly.
  A file found under `.bat` or `.cmd`,
  or a name carrying a folder or drive,
  is started through the shell:
  the batch path and each argument are escaped and joined into one command line,
  and `shell: true` is set.
  A name that resolves to nothing is passed through to the direct `spawn`,
  so the step keeps its status-127 line that names the missing program.
- `runProgram` then uses that answer for its one `spawn` call,
  so every step program of the workflow inherits the fix.

The tradeoffs:

- A batch shim's arguments are no longer a literal argv vector on Windows:
  they travel as one `cmd.exe` command line and are quoted by the batch-file rule.
  `task-run.cmd` forwards its arguments with `%*`.
  A batch file that forwards its arguments with `%*` reads each word
  after `cmd.exe`'s own dollar expansion once.
  The quoting keeps every word intact,
  including a word that holds a `%`.
  The same holds for a quote and for a space.
- The lookup stats `PATH` entries on every Windows start instead of letting `CreateProcess` search.
  That is one `stat` per candidate,
  bounded by the `PATH` folders and by the `PATHEXT` extensions.
  The common first candidate (`C:\...\node_modules\.bin` or `task-cli-bin`) is hit by the first few.
- A name that resolves to a batch shim now starts `cmd.exe`.
  That was not the old behaviour:
  the old behaviour was a failed start.

## What does not work

- Setting `shell: true` for every `spawn` on every platform.
  A shell between the step and the program changes the quoting rules of every argument on Linux and macOS too,
  where the same program started `task-run` and `monochromatic-lint` directly with literal arguments.
- Giving the shim an `.exe` name.
  Node cannot make an `.exe` without a compiler on the runner,
  and `.github/actions/task-cli-setup` already writes a batch file that `cmd.exe` and `pwsh` run.
- Running the Windows step as a `bash` step.
  The step is one `node` command because a new workflow file may hold no shell construct
  (`.github/workflows/push-checks.yml` header),
  and the program it runs is shared with the Linux and macOS jobs.
- Making `task-run` a directory name or adding `task-run` without an extension.
  Windows lookup still finds no Portable Executable under that name.

## Upstream filing decision

Nothing to file.
Node documents the boundary and lists the supported ways to start a batch file.
The step support's model of a Windows start was the incomplete one.

[node-bat-docs]: https://nodejs.org/api/child_process.html#:~:text=.bat%20and%20.cmd%20files%20are%20not%20executable%20on%20their%20own
