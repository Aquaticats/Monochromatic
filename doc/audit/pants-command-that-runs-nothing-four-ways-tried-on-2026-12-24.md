# A Pants command that runs nothing: four ways tried on 2026-12-24

A record of 2026-12-24,
kept as the investigating agent wrote it.
Written by a Pi run on the writer pool,
asked for by the Claude Code session "CI setup coverage and rule enforcement".
What was decided from it stands in
[the decision](../decision/a-pants-command-that-would-run-nothing-is-refused.md).
Files it names under `keep/` are gone.

## A Pants command that runs nothing must fail: which way works

Status:
prototype on branch `proto/monorepo-task-a-pants-command-that-runs-nothing-fails`,
commit `2143ae83e14` (`feat(*): refuse a Pants goal that runs nothing`),
pushed as its own remote branch,
not merged.
Recorded 2026-12-24.
The scratch folder keeps the measurements and logs cited here under `keep/`.

## The defect, measured

`pants --no-pantsd export-codegen //package/monorepo-task/core-exec:lint.oxlint` exits 0 and runs nothing
(`keep/raw-commands.log`):

```text
## keep/raw-commands.log
18:13:10.55 [INFO] Using sandboxer socket path /run/user/1000/pants/516a019bbb0c5d89/sandboxer-1510107.sock
18:13:10.90 [WARN] No codegen files/targets matched. All codegen target types: adhoc_tool, experimental_wrap_as_resources, file, package_shell_command, resource, shell_command, test_shell_command
18:13:10.91 [INFO] Waiting for shutdown of: ["pants_run_2026_12_24_18_13_10_401_93f022019adf4730a8d216473e33df3b", "streaming_workunit_handler_session"]
18:13:10.91 [INFO] Shutdown completed: "pants_run_2026_12_24_18_13_10_401_93f022019adf4730a8d216473e33df3b"
18:13:10.91 [INFO] Shutdown completed: "streaming_workunit_handler_session"
EXIT=0
```

The count of declared target kinds in tracked `BUILD` files (`keep/target-counts.txt`):
4704 `adhoc_tool`,
781 `files`,
233 `run_shell_command`,
95 `system_binary`,
4 `shell_command`,
1 `experimental_workspace_environment`.
The 233 `run_shell_command` declarations are the ones the defect names.

Where the warning and exit status come from,
read at the locked Pants 2.34.0 source
(`~/.cache/pex/installed_wheels/3/fdf0e407e1942eb7956a4beacd8e6f9c2a5f23146ff8e3002a65f8a26782939c/pantsbuild_pants-2.34.0-cp314-cp314t-linux_x86_64.whl/pants/backend/codegen/export_codegen_goal.py`):

- lines 54 to 60 skip every target without a `SourcesField` and collect only targets whose sources field is an input to
  an exportable `GenerateSourcesRequest`;
- lines 62 to 79 log the warning and `return ExportCodegen(exit_code=0)` when that list is empty;
- `ExportCodegenSubsystem` (lines 25 to 31) declares no option at all,
  and `pants help-advanced export-codegen` prints `None available.`;
- `run_shell_command` has no `SourcesField` (`pants/backend/shell/target_types.py:338-342` and `:484-492`);
  `shell_command` and `test_shell_command` do have `ShellCommandSourcesField`,
  and `adhoc_tool` has
  `AdhocToolSourcesField`;
- `run` has a passthrough `ArgsListOption` (`pants/core/goals/run.py:193-200`) and calls
  `run_interactive_process(..., run_in_workspace=True)` (`run.py:278-286`),
  whereas `export-codegen` uses
  `hydrate_sources(..., enable_codegen=True)` (`export_codegen_goal.py:81-91`).

A plugin cannot replace the built-in goal:
`pants/init/engine_initializer.py:176-198` raises `GoalMappingError` when two rules claim the same goal name,
and `BuildConfiguration.Builder.register_rules` (`pants/build_graph/build_configuration.py:233-256`) only adds rules.
A plugin can add another goal,
which is way 4,
not a fix for `export-codegen`.

## The four ways

### 1. A Pants option or plugin that turns the warning into an error

What it stores or changes for good:
nothing working.
Pants 2.34.0 exposes no option,
and a plugin with a second `export-codegen` goal is refused by the
scheduler.
A fork of the locked Pants binary,
or an unsupported Python monkeypatch loaded as a source backend,
would be
needed;
either is Python-adjacent work the repository otherwise avoids,
and the locked binary would no longer be the
locked binary.

What it adds to the time of a call:
no supported configuration exists to time.
A plugin would also pay Pants plugin distribution resolution and loading,
and still could not make the existing goal fail.

What it breaks:
the duplicate goal name stops Pants at scheduler setup;
a fork breaks the lock,
the archive checksum and upgrades.

What a person sees after a wrong command:
exactly today's output quoted at the top:
`[WARN] No codegen files/targets matched. ...` and `EXIT=0`.

### 2. Change the targets to a kind `export-codegen` runs, or make the plugin see them

What it stores or changes for good:
changing the generator and all 233 `run_shell_command` declarations to `shell_command` or `adhoc_tool`.
`adhoc_tool` is not accepted by `run`;
Pants answers (`keep/raw-commands.log`):

```text
## keep/raw-commands.log, pants --no-pantsd run //:chromapm.rust-toolchain-file
NoApplicableTargetsException: No applicable files or targets matched. The `run` goal works with these target types:

  * package_shell_command
  * run_shell_command
  * shell_command
  * system_binary
  * test_shell_command
```

`shell_command` is accepted by both goals,
but the two goals are not interchangeable:
`export-codegen` has no passthrough arguments,
and it runs codegen through `GenerateSourcesRequest` rather than the
interactive `run` process.
Running an adhoc-tool task with a forwarded word shows the passthrough word is ignored:

```text
## keep/raw-commands.log, pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file -- extra
18:08:07.61 [INFO] Starting: Running the `adhoc_tool` at //:chromapm.rust-toolchain-file
18:08:07.84 [INFO] Completed: Running the `adhoc_tool` at //:chromapm.rust-toolchain-file (0.2s)
18:08:07.85 [INFO] chromapm:rust-toolchain-file: unchanged package/linter/monochromatic-lint-closure/rust-toolchain.toml (channel nightly-2026-12-24)
18:08:07.85 [INFO] Writing generated files to dist/codegen
EXIT=0
```

`extra` never reached the task.
`run` forwards words and runs the interactive process in the workspace;
`export-codegen` does neither.
Terminal input and signal forwarding also live in the interactive `run` path,
not the
codegen path.
`shell_command` also requires explicit `tools` and a sandbox command model unlike `run_shell_command`'s
workspace `PATH`.

What it adds to the time of a call:
no wrapper process;
the call is still Pants with the same startup,
so there is nothing new to time.
The added cost is the semantic breakage above.

What it breaks:
forwarded words after `--`,
interactive terminal behaviour,
signal handling,
workspace execution side effects and
`pants run` for any target converted to `adhoc_tool`;
233 declarations plus their generator change for good.

What a person sees after a wrong command:
if a target becomes `shell_command`,
the previously wrong `export-codegen` command now runs the command through the
codegen path with its forwarded words ignored (the `-- extra` output above) and writes to `dist/codegen`,
rather than
refusing;
if it becomes `adhoc_tool`,
`pants run` fails with the `NoApplicableTargetsException` above.

### 3. A launcher in front of the locked binary that reads target kinds and refuses or picks the goal

What it stores or changes for good:
the prototype commit adds:

- `package/monorepo-task/core-exec/src/pants-command-goal-guard.ts`,
  the `pants` bin entry.
  It refuses a command with exit code 2 and the working `run` command when an `export-codegen` command names a
  concrete target whose committed `BUILD` kind is not one `export-codegen` accepts,
  otherwise it forwards arguments,
  streams and exit status to the real Pants binary.
- `package/monorepo-task/core-exec/src/pants-goal-refusal.ts`,
  the command-line check and refusal text.
- `package/monorepo-task/core-exec/src/pants-target-kind-of-build.ts`,
  the shared committed-`BUILD` kind reader;
  `pants-task-invocation.ts` now uses it too.
- `package/monorepo-task/core-exec/src/pants-command-goal-guard.unit.test.ts`,
  the controls named in the result section.
- `package.json` bin and `publishConfig.bin` entries for `pants`,
  the build input in `rolldown.node.config.ts`,
  and testing-seam exports in `testing.ts`.
- `package/environment/launcher/repository-declaration.json` moves `node_modules/.bin` ahead of `.cache/chromapm-bin`
  so the workspace `pants` bin is found before the locked binary.
  No names collide between those directories today.

The launcher resolves the real Pants binary in this order:
`PANTS_REAL_PROGRAM`,
then
`<repositoryRoot>/.cache/chromapm-bin/pants`,
then `pants` on `PATH` after skipping `node_modules/.bin` entries.
It imports only `node:` modules,
because a CI job's first `pants` call can run before any dependency install.

How it reaches people,
agents and CI:
people and agents on a checkout get the changed `repository-declaration.json` PATH order and the workspace `pants`
bin created by a normal install,
so their `pants` command becomes the launcher.
CI is not reached by this commit alone:
`.github/actions/pants-setup/action.yml` downloads the locked binary directly
to `$install_dir/pants` and puts `$install_dir` and `$GITHUB_WORKSPACE/node_modules/.bin` on `GITHUB_PATH`.
Jobs that run `pants-setup` with `install-dependencies: false` or a filtered install may have no root
`node_modules/.bin/pants` shim.
To reach every CI job,
`pants-setup` must expose the launcher in front of the
downloaded binary and set `PANTS_REAL_PROGRAM` (or install a launcher shim beside the binary).
That action edit is deliberately left out of this prototype.

What it adds to the time of a call:
taking turns in one round with the same locked binary (`keep/measurements.log`,
`keep/measurements.json`):

- ordinary `export-codegen //:chromapm.rust-toolchain-file` task,
  6 pairs:
  plain median 3844.7 ms,
  launcher median 3504.9 ms,
  ratio median 1.028,
  range 0.497 to 1.726.
- startup-only `--no-pantsd --version`,
  6 pairs:
  plain median 4873.8 ms,
  launcher median 4293.4 ms,
  ratio median 1.020,
  range 0.522 to 1.174.
- wrong `export-codegen //package/monorepo-task/core-exec:lint.oxlint`,
  5 pairs:
  plain median 2956.9 ms with status 0,
  launcher median 60.8 ms with status 2,
  ratio median 0.023,
  range 0.014 to 0.043 (the refusal happens before Pants starts).
- launcher's own work against a stand-in Pants program,
  20 pairs (`keep/wrapper-overhead.log`):
  direct median 54.0 ms,
  launcher median 94.4 ms,
  added median 40.6 ms,
  added range 25.7 to 58.7 ms,
  ratio median 1.764,
  range 1.413 to 2.213.

The host varied the control arm from 1.96 s to 6.06 s on the same ordinary task;
the paired real-call ratios reflect
that spread (NQH:
measured under the host as found,
no quiet-host wait).

What it breaks and its limits:
the launcher parses only an exact `export-codegen` goal before `--` and concrete `//...:...` addresses;
globs,
overrides,
package specs without a concrete target and unknown target kinds pass through to Pants unchanged.
It adds one Node process and a synchronous `BUILD` read per call,
about 41 ms median here.
`PANTS_REAL_PROGRAM` is needed if the locked binary is not in the exposure folder or on `PATH` outside
`node_modules/.bin`.
The CI action still needs the wiring described above.

What a person sees after a wrong command (`keep/raw-commands.log`):

```text
## keep/raw-commands.log, launcher: pants --no-pantsd export-codegen //package/monorepo-task/core-exec:lint.oxlint
pants: `export-codegen` would run nothing for //package/monorepo-task/core-exec:lint.oxlint: its BUILD kind is `run_shell_command`, which has no codegen source, so Pants would print "[WARN] No codegen files/targets matched." and exit 0.
Run it with: pants --no-pantsd run //package/monorepo-task/core-exec:lint.oxlint
EXIT=2
```

An ordinary task through the launcher is unchanged (`keep/raw-commands.log`):

```text
## keep/raw-commands.log, launcher: pants --no-pantsd export-codegen //:chromapm.rust-toolchain-file
18:13:18.05 [INFO] Starting: Running the `adhoc_tool` at //:chromapm.rust-toolchain-file
18:13:18.38 [INFO] Completed: Running the `adhoc_tool` at //:chromapm.rust-toolchain-file (0.3s)
18:13:18.39 [INFO] chromapm:rust-toolchain-file: unchanged package/linter/monochromatic-lint-closure/rust-toolchain.toml (channel nightly-2026-12-24)
18:13:18.39 [INFO] Writing generated files to dist/codegen
EXIT=0
```

### 4. One command of our own that picks the goal for a task

What it stores or changes for good:
a new command (working name `task-run`) plus its bin exposure,
rule wording and every call site in pages,
CI
workflows and agent instructions.
The scratch stand-in `keep/own-run-task.ts` reads a task reference,
finds its `BUILD`
kind and runs `pants --no-pantsd run <target>` for `run_shell_command`/`system_binary`,
otherwise
`pants --no-pantsd export-codegen <target>`.

What it adds to the time of a call:
taking turns against `pants --no-pantsd run //:chromapm.lock.check`,
a `run_shell_command` task,
6 pairs
(`keep/measurements.log`,
`keep/measurements.json`):
control median 2583.1 ms,
own-command median 2686.0 ms,
ratio median 1.048,
range 0.839 to 1.251.
It has the same shape as way 3:
one extra Node process,
one `BUILD` read,
one child Pants process (the wrapper-only
cost of way 3 measured about 41 ms median against a stand-in).

What it breaks:
it does not intercept the `pants` command at all.
Existing wrong `pants --no-pantsd export-codegen ...` lines,
including the 233 targets and historical instructions,
keep warning and exiting 0 for anyone who has not switched.
It needs rule,
doc,
workflow and agent adoption first,
which is exactly what fails when people paste old commands.

What a person sees after a wrong command:
the same plain warning and `EXIT=0` quoted at the top;
the new command has no wrong-goal failure because it picks the
goal itself,
but only callers who know and use it get that.

## Ranking

Ranking by how well each stops the silent success for people,
agents and CI,
not by the size of the change:

1. Way 3,
   a launcher in front of the locked binary.
2. Way 4,
   one command of our own that picks the goal.
3. Way 2,
   change the targets to a kind `export-codegen` runs.
4. Way 1,
   a Pants option or plugin.

Reasons for each neighbouring pair:

- 3 over 4:
  both read the same kind and add the same one-process cost,
  but 3 catches the exact command people,
  agents
  and CI already type,
  including old pages and pasted commands,
  without waiting for every caller to learn a new
  command;
  4 leaves the wrong `pants` command silent for anyone who has not switched.
- 4 over 2:
  4 keeps forwarded words,
  terminal use,
  signals and workspace execution intact and refuses nothing that
  works;
  2 actually runs the wrong command on converted targets,
  silently drops forwarded words (the `-- extra` output
  above) and loses interactive `run` semantics,
  while changing 233 targets plus their generator.
- 2 over 1:
  2 at least changes behaviour in the locked Pants 2.34.0 with no new process;
  1 has no supported option,
  a duplicate goal fails scheduler setup,
  and a Python plugin can only add a new goal,
  which is way 4 rather than a
  fix for the existing `export-codegen` command.

## The prototype and its tests

Branch `proto/monorepo-task-a-pants-command-that-runs-nothing-fails`,
commit `2143ae83e14`.
Files changed are listed under way 3.

The test was run through the repository task,
not a raw runner:

```bash
pants --no-pantsd run //:test -- package/monorepo-task/core-exec/src/pants-command-goal-guard.unit.test.ts package/monorepo-task/core-exec/src/pants-task-invocation.unit.test.ts
```

Exit 0;
`keep/test-final.log` holds both suites:
`[pantsCommandRefusalOf] [PASS] refuses export-codegen for the run_shell_command lint.oxlint task and names the run command, refuses export-codegen for a system_binary target too, leaves an ordinary adhoc_tool export-codegen command for Pants, leaves a correct run command and a glob target for Pants, carries forwarded words into the suggested run command`
and
`[the launcher command] [PASS] fails the command that exits 0 and runs nothing today, passes an ordinary task command to the real program unchanged, keeps the real program exit status`.

The test uses a stand-in Pants program for the pass-through cases so it does not start a nested Pants process inside a
parallel test suite;
the real ordinary-task run and the real wrong-command refusal were also run by hand and are in
`keep/raw-commands.log`.

Also run:

- `pants --no-pantsd export-codegen //package/monorepo-task/core-exec:build`:
  exit 0 (`keep/build-final.log`).
- `pants --no-pantsd export-codegen //package/monorepo-task/core-exec:lint.types`:
  exit 0 (`keep/lint-types-final.log`).
- `pants --no-pantsd run //package/monorepo-task/core-exec:lint.oxlint`:
  0 warnings,
  0 errors on 514 files
  (`keep/lint-core-exec.log`).
- The existing guard `pants-goal-target-compatibility.unit.test.ts` still passes;
  it checks commands written in files,
  not typed commands.

## Exact new wording for `CM3` and `CM5`

These fit the `AGENTS.md` limits:
`CM3` has 28 words and 193 grapheme clusters;
`CM5` has 23 words and
196 grapheme clusters (`keep/rule-counts.txt`;
the old wording was 199 and 193,
so adding the `run_shell_command`
distinction required trimming).

`CM3`:

```text
CM3:
Run tasks with `pants --no-pantsd export-codegen <target>`;
`run_shell_command` uses `pants --no-pantsd run`.
Never `pnpm exec` or raw tools (`tsc`).
Add one if none fits;
tests may use `node`.
```

`CM5`:

```text
CM5:
Find tasks in `BUILD` files.
Use `pants --no-pantsd export-codegen //package/<path>:<target>` (`a:b` is `a.b`);
`run_shell_command` uses `run`.
Never change directory or run `//:test` reflexively.
```

What changed to stay within 200 grapheme clusters:
`CM3` no longer spells `//package/<path>:<target>` and `//:<target>`;
the package address form stays in `CM5`,
and the root `//:<target>` form is no longer in either rule.
`CM5` says `//:test` where the old rule said
`the test aggregate`.
`AGENTS.md` itself was not edited;
the owner decides the wording.

## Files kept in this scratch folder

- `report.md` this report.
- `raw-commands.log` plain and launcher outputs,
  including the ordinary task and wrong command.
- `measurements.log`,
  `measurements.json` paired real-call measurements.
- `wrapper-overhead.log`,
  `wrapper-overhead.json` launcher work against the stand-in Pants program.
- `measure-pants-ways.ts`,
  `measure-wrapper-overhead.ts`,
  `own-run-task.ts`,
  `stand-in-pants.ts` measurement scripts.
- `target-counts.txt`,
  `rule-counts.txt` counts cited in the report.
- `build-final.log`,
  `lint-types-final.log`,
  `lint-core-exec.log`,
  `test-final.log` verification logs.
