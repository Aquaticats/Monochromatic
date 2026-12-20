# Pants 2.33.2 ignores `timeout` on `adhoc_tool` targets, so a long workspace build outruns its stated bound

Status:
unapproved and non-final.
The Pants source trace and the probe measurements were checked on 2026-12-19.
The fix was applied to the two fuzz packages' build steps,
and both full instrumented builds were rerun and passed.
The repository moved to Pants 2.34.0 on 2026-12-20;
`adhoc_tool.py` at `release_2.34.0` still passes `timeout=None` at line 127,
so the behavior holds and the BUILD comments now name 2.34.0.
Open work is named at the end.

## Symptom

In a clean checkout's `//:prepareAndBuild` on 2026-12-19,
`//package/linter/monochromatic-lint.fuzz:build` ran 22m48.8s
and `//package/git-policy/cli.fuzz:build` ran 29m12.1s.
Both build chains carry `timeout=900` on their targets.
Pants reported each process as completed normally,
with no timeout warning and exit status 0.

The same happened on one target of `package/git-policy/cli.fuzz` with a planted timeout.
`//package/git-policy/cli.fuzz:lint.oxlint` has `timeout=1` planted instead of 900.
This command ran the target with no cache:

```sh
# run from the worktree root
pants --no-pantsd --no-local-cache --level=info export-codegen //package/git-policy/cli.fuzz:lint.oxlint
```

Pants started the `adhoc_tool` at `package/git-policy/cli.fuzz:lint.oxlint`,
completed it after 3.7 seconds,
and exited 0.
A `shell_command` target with the same 1-second timeout on the same host
failed after 1.1 seconds with the timeout message in "Verification".

## Root cause

The `timeout` field exists on `adhoc_tool` and is documented as "Command execution timeout (in seconds)."
The field is `AdhocToolTimeoutField` at `src/python/pants/backend/adhoc/target_types.py:185-189`
in Pants release 2.33.2
([source][adt-target-types]):

```python
# src/python/pants/backend/adhoc/target_types.py (release_2.33.2, lines 185-189)
class AdhocToolTimeoutField(IntField):
    alias: ClassVar[str] = "timeout"
    default = 30
    help = "Command execution timeout (in seconds)."
    valid_numbers = ValidNumbers.positive_only
```

Pants does not read that field when it runs an `adhoc_tool`.
`run_in_sandbox_request` builds its process request with `timeout=None` at
`src/python/pants/backend/adhoc/adhoc_tool.py:121-127`
([source][adt-tool]):

```python
# src/python/pants/backend/adhoc/adhoc_tool.py (release_2.33.2, lines 121-127)
    process_request = AdhocProcessRequest(
        description=description,
        address=target.address,
        working_directory=working_directory,
        root_output_directory=root_output_directory,
        argv=tool_runner.args,
        timeout=None,
```

The request reaches `prepare_adhoc_process`,
which copies `request.timeout` into `Process(timeout_seconds=timeout)`.
The copy is at `src/python/pants/core/util_rules/adhoc_process_support.py:774`
and its use is at `:800-807`
([source][adhoc-process-support]):

```python
# src/python/pants/core/util_rules/adhoc_process_support.py (release_2.33.2, lines 774, 800-807)
    timeout: int | None = request.timeout
    # ...
    process = Process(
        argv=argv,
        description=f"Running {description}",
        env=command_env,
        input_digest=input_digest,
        output_directories=output_directories,
        output_files=output_files,
        timeout_seconds=timeout,
```

Because the request value is `None`,
`Process` normalizes it to `-1` at `src/python/pants/engine/process.py:193-198`
([source][engine-process]),
and the engine reads every negative value as no timeout at `src/rust/engine/src/nodes/execute_process.rs:95-101`
([source][execute-process]).
The field is therefore a no-op on every `adhoc_tool`.

`shell_command` takes a different path for the same field family.
`ShellCommandTimeoutField` inherits `AdhocToolTimeoutField` at `src/python/pants/backend/shell/target_types.py:345-346`
([source][shell-target-types-timeout]),
and `prepare_process_request_from_target` passes its value into the request at
`src/python/pants/backend/shell/util_rules/shell_command.py:192-198`
([source][shell-command]):

```python
# src/python/pants/backend/shell/util_rules/shell_command.py (release_2.33.2, lines 192-198)
    return AdhocProcessRequest(
        description=description,
        address=shell_command.address,
        working_directory=working_directory,
        root_output_directory=shell_command.get(ShellCommandOutputRootDirField).value or "",
        argv=(bash.path, "-c", command, shell_command.address.spec),
        timeout=shell_command.get(ShellCommandTimeoutField).value,
```

The workspace environment itself enforces a `Process` timeout that is set.
`workspace::CommandRunner::run` calls `run_and_capture_workdir` at
`src/rust/process_execution/src/workspace.rs:112-120`
([source][workspace-runner]),
and `CapturedWorkdir::run_and_capture_workdir` wraps the exit future in
`tokio::time::timeout(req_timeout, exit_code_future)` at `src/rust/process_execution/src/local.rs:447-454`
([source][local-runner]).
It then returns the timeout error and a SIGTERM result at `local.rs:502-504`.
So the missing timeout is in `adhoc_tool`'s Python rule,
not in the workspace runner.

Earlier reading that the 900-second field should be enforced by Pants on these targets was wrong for this reason.
The `run_shell_command` target kind is not an alternative either:
its `core_fields` do not include a timeout field at `src/python/pants/backend/shell/target_types.py:484-493`
([source][shell-target-types-run]).

## Verification

Version under test:
Pants 2.33.2,
pinned at `pants.toml:4`,
whose release tag `release_2.33.2` points to commit `d8a3214603f98ff9685f0d34eeb0625ad9543584` ("Prepare 2.33.2").
`pants --version` printed `2.33.2`.
The probe ran on 2026-12-19 inside `systemd-run --user --scope` with the shell's `PATH` and `HOME`.

A minimal `BUILD` file carrying one `adhoc_tool` and one `shell_command`
with the same 1-second timeout and a 5-second command:

```python
# timeout-probe/BUILD
adhoc_tool(
    name="adhoc-sleep",
    runnable="//:node",
    args=["-e", "console.log('adhoc started'); setTimeout(() => {}, 5000); console.log('adhoc ended')"],
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=1,
    log_output=True,
)

shell_command(
    name="shell-sleep",
    command="node -e \"console.log('shell started'); setTimeout(() => console.log('shell ended'), 5000)\"",
    execution_dependencies=["//:gitignore"],
    workdir=".",
    environment="workspace",
    cache_scope="session",
    outputs_match_mode="allow_empty",
    extra_env_vars=["PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME"],
    timeout=1,
    log_output=True,
)
```

Patterns that fail to bound the command:

```sh
# run from the worktree root
pants --no-pantsd --no-local-cache --level=info export-codegen //timeout-probe:adhoc-sleep
```

Pants printed `Completed: Running the adhoc_tool at timeout-probe:adhoc-sleep (5.0s)`,
printed both `adhoc started` and `adhoc ended`,
and exited 0.
The planted timeout was not enforced.

The pattern that bounds the command:

```sh
# run from the worktree root
pants --no-pantsd --no-local-cache --level=info export-codegen //timeout-probe:shell-sleep
```

Pants printed `Completed: Running the shell_command at timeout-probe:shell-sleep (1.1s)`,
printed `shell started`,
and then printed:

```text
# Pants output from the shell_command timeout probe
Exceeded timeout of 1.0 seconds when executing local process: Running the `shell_command` at `timeout-probe:shell-sleep`

ProcessExecutionFailure: Process 'the `shell_command` at `timeout-probe:shell-sleep`' failed with exit code -15.
```

The process exited 1,
and the command did not print `shell ended`.

The same check on the real package before the fix:
`//package/git-policy/cli.fuzz:lint.oxlint` with `timeout=1`
was reported as `Completed: Running the adhoc_tool at package/git-policy/cli.fuzz:lint.oxlint (3.7s)`
and exited 0.

After the change,
the two package builds ran in this worktree with no cache.
`//package/git-policy/cli.fuzz:build` exited 0 after 1476.2 s,
and its `_build_step_1` completed in 24m31.8s.
`//package/linter/monochromatic-lint.fuzz:build` exited 0 after 1087.6 s on a retry,
and its `_build_step_1` completed in 18m4.4s.
The first monochromatic run completed `_build_step_1` in 19m50.5s,
then failed in the unchanged `build` wrapper with
`Missing digest: An error occurred when attempting to materialize a working directory ... Was not present in the local store`.
A retry with its own `--local-store-dir` under the run's scratch folder passed.

## Verified workarounds

At our boundary,
change the target that performs the long work from `adhoc_tool` to `shell_command`.
The target's `timeout` then reaches `Process(timeout_seconds=...)`,
and the workspace runner enforces it.

The change applied in this repository:

- `package/linter/monochromatic-lint.fuzz/BUILD` `_build_step_0` and `_build_step_1` are `shell_command` targets.
- `package/git-policy/cli.fuzz/BUILD` `_build_step_0` and `_build_step_1` are `shell_command` targets.
- Both `_build_step_1` targets use `timeout=3600`:
  a clean checkout's `//:prepareAndBuild` built the packages in 22m48.8s and 29m12.1s on 2026-12-19,
  and 60 minutes is above both measured times.
- Both `_build_step_0` targets use `timeout=900`.
- Their commands use `runnable_dependencies` for `//:node`,
  `//:cargo-shadow` and `//:podman`,
  so the shell commands find the same tools.
- The package `build` target remains an `adhoc_tool` because other repository readers expect its `build` block there;
  its own command is `node -e ""`
  and the bounded work is in the two `shell_command` steps.
  A comment in each `BUILD` file says that Pants 2.33.2 ignores its `timeout`.

Tradeoffs:

- Every `adhoc_tool` target outside these two build chains still has a `timeout` field that Pants 2.33.2 ignores.
- The shell command is run by `bash -c` with `exec`,
  so the command text must be shell quoted;
  these two commands are plain paths and arguments.
- On timeout,
  Pants returns SIGTERM for the process,
  as the real package probe showed:
  `_build_step_1` with a planted `timeout=1` failed after 1.1 seconds
  with `Exceeded timeout of 1.0 seconds` and exit code -15.
- A killed `shell_command` step ends Pants' process group;
  the podman service's container cleanup was not measured here.

## What does not work

- Keeping `timeout=900` on an `adhoc_tool` target and expecting Pants to stop the command after 900 seconds:
  the rule passes `timeout=None`,
  so no timeout is sent to the engine.
- Using `run_shell_command` for a timeout:
  that target kind has no timeout field.
- Changing only the `timeout` number on an `adhoc_tool`:
  the value is never read.

## Upstream filing decision

Searches run on 2026-12-19 against `pantsbuild/pants`:

- `gh search issues 'adhoc_tool timeout'` returned no matching issue.
- `gh search issues 'timeout adhoc repo:pantsbuild/pants'` returned unrelated issues.
- `gh search prs 'adhoc timeout repo:pantsbuild/pants'` returned no matching PR.
- The `release_2.33.2` and current `main` source still pass `timeout=None` in `adhoc_tool.py`.
- No `.out-of-scope/` exemption exists in the Pants repository (the path returned HTTP 404).

The six constraints:

1. Is it upstream's fault:
   yes,
   the `adhoc_tool` field exists and is documented,
   while its rule passes a hardcoded `None` instead of the field value.
2. Can upstream fix it:
   yes,
   the rule can pass `target.get(AdhocToolTimeoutField).value` instead of `None`.
3. Are they supporting this use case:
   the field is declared on the `adhoc_tool` target,
   and the workspace environment is a supported environment.
4. Would the repo welcome our contribution:
   its contribution guide at `docs/docs/contributions/index.mdx:48`
   ([source][contributions-llm]) says "All community interactions,
   including comments,
   discussion,
   issues,
   PR titles,
   and descriptions must be composed by a human."
   AI-assisted code contributions are welcome with disclosure,
   but an agent cannot compose the issue or PR description for this one.
   The run brief also forbids posting anything on GitHub.
5. Will they likely fix it:
   no existing issue or PR was found,
   and no won't-fix statement was found;
   the answer is unknown.
6. Prototyped minimal fix:
   not done,
   because constraint 4 fails for an agent-composed issue or PR;
   no upstream clone was edited.

Decision:
do not file or post anything.
No draft is proposed for an agent to post;
a human who wants to report it must compose the issue and mention the source trace,
reproduction and consumer-side workaround above.

[adt-target-types]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/backend/adhoc/target_types.py#L185-L189
[adt-tool]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/backend/adhoc/adhoc_tool.py#L121-L127
[adhoc-process-support]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/core/util_rules/adhoc_process_support.py#L774
[engine-process]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/engine/process.py#L193-L198
[execute-process]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/rust/engine/src/nodes/execute_process.rs#L95-L101
[shell-target-types-timeout]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/backend/shell/target_types.py#L345-L346
[shell-command]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/backend/shell/util_rules/shell_command.py#L192-L198
[workspace-runner]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/rust/process_execution/src/workspace.rs#L112-L120
[local-runner]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/rust/process_execution/src/local.rs#L447-L454
[shell-target-types-run]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/src/python/pants/backend/shell/target_types.py#L484-L493
[contributions-llm]:
https://github.com/pantsbuild/pants/blob/d8a3214603f98ff9685f0d34eeb0625ad9543584/docs/docs/contributions/index.mdx#L48
