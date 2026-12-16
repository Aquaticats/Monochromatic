# Git recommends reinstalling after a refused process start or a lost result

## Symptom

At 2026-12-13T04:58:09+00:00 Codex reproduced this with the published
`monochromatic-git-policy-cli 0.6.1-alpha.89` and system Git `2.56.1`.
This record is open for owner review.

When the system could not create a process,
the last line of `git --version` said to reinstall Git or the wrapper.
When the wrapper could not collect a Git it had started,
the same line ended with `no Git command ran`.
System Git had written its version to standard output.
The trace showed that child exit successfully.

## Root cause

In `entry_run_forwarded_actions.rs` the caller interpreted every error from `run_real_git` as a failed start.
`run_real_git_naming` could return an error from either `spawn_retrying` or `wait`.
The same advice appeared after an unsuccessful process replacement
and an unsuccessful command sent through the SSH relay.
The file and executable checks did not address the operating system's process limit.

## Verification at 2026-12-13T05:00:36+00:00

Codex ran the installed x86-64 binary in a private home outside a repository.
The normal version query started system Git once and printed both versions.
`strace` injected `EAGAIN` only into process creation in a separate run.
After 15 refusals the wrapper exited 2 without a Git child.
The [budget check][start-plan] distinguishes a thread start from the child starts.
Another run injected `ECHILD` into the wrapper's first `wait4`.
The wrapper exited 2 and the child exited 0.

The two built binary controls at `a6e8a99d08` reached the intended operation and failed on the advice.
`a_version_start_refused_for_lack_of_processes_names_the_limit` saw the reinstall suggestion.
`a_version_wait_failure_keeps_the_output_and_never_denies_the_start` saw the denial after the output.
The conditions were injected in disposable fixtures.
These checks do not measure the frequency of either error in real work.

## Command checks at 2026-12-13T05:17:05+00:00

Codex repeated the two failing controls after `5b2ccc8f3c`.
The wrapper now reports whether Git started.
An injected wait failure kept the version line,
reported the missing result and advised checking the effect before retrying.
The bounded command still reported a timeout.
All three built command controls passed with the time checks at `effe4f4d4e`.

At `ea342b9f7c` the check for a per-process open file limit still saw installation advice.
The remedy in `b569b340fc` distinguishes that limit from a system-wide shortage of file descriptors.
The debug binary gave separate advice for `EMFILE`,
`ENFILE`,
`ENOMEM`,
`E2BIG`,
`ETXTBSY` and `EACCES` on the direct `git version` path.
An injected `EIO` kept the system error.
An absent program kept the path and installation checks in both launch paths.

With `ENOEXEC` injected at the start of system Git,
`git --version` reported the executable format error and returned 2.
The direct `git version` trace instead showed `execve("/bin/sh", ...)` and exit 126.
Here Rust calls `libc::execvp` in `library/std/src/sys/process/unix/unix.rs`.
The installed `exec(3)` manual describes its fallback to the shell.
The replacement owns that diagnostic once it has taken over the process.
This control changed the result of a system call in a fixture.
It left the system Git executable intact.

## Released commands at 2026-12-13T05:29:43+00:00

Codex repeated 16 checks on the installed x86-64 `0.6.1-alpha.90` with a disposable home.
The results still await owner review.
Both `git --version` and `git version` returned zero with unmodified system calls.
A lost child result (`ECHILD`) and a missing program (`ENOENT` in either route)
selected distinct messages and returned 2.
Both repeated start refusals (`EAGAIN`) counted 15 refusals and 4,630 ms of requested pauses.
The displayed elapsed readings were 4,634 ms for the child route and 4,635 ms for direct execution.
The control added the requested pauses in the trace independently of the reported elapsed value.

For `EMFILE`,
`ENFILE`,
`ENOMEM`,
`E2BIG`,
`ETXTBSY`,
`EACCES` and `EIO`,
the direct command selected its corresponding advice and returned 2.
With `ENOEXEC`,
the child route reported the format error and returned 2.
Direct execution reached the shell,
which returned 126.
The tests changed system call results in the traced disposable processes only.

## Verified workarounds

For a refused process start,
check the user,
service and container task limits.
The [record of a real refusal][task-limit] shows how to identify the scope.
When the limit no longer blocks process creation,
the version query can run again.

If the process started and the result was lost,
check whether it is still running and inspect the affected files or remote before repeating a command.

## What does not work

Reinstalling an executable cannot recover the status of a child that already ran.
A failed wait alone gives no evidence that a mutating command had no effect.

## Inspecting the path at 2026-12-13T08:53:58+00:00

Codex checked the startup advice in Git `0.6.1-alpha.91`.
The check is unapproved.
The shared formatter now ends the options with `ls -l --` before the quoted executable.
The direct control passed it `-git's tool;run`.
GNU `ls` 9.12 returned 2 without the terminator and listed that file with it.
Both regression tests failed on `4068cd4958` and passed on `b89d2b96be`.
The source check no longer carries the exceptions for the two old locations of this advice.

The ordinary launcher joins each relative `PATH` folder to its current directory.
The executable name it gave the formatter was absolute.
Codex forced one `ENOENT` with `strace` on the call to real Git under a folder named `-git's tool;run`.
With that fixture as the only real Git candidate,
both `.90` and `.91` exited 2.
Replaying the printed `ls` in `/bin/sh` listed exactly the intended file in both runs.
The source control protects a relative operand.
It does not show an option-parsing failure in the ordinary launcher's output.

## Upstream filing artifact

The message comes from this repository.
No external report was filed.

[start-plan]: ../planning/cli-git-spawn-and-sync-reduction.md
[task-limit]: ./run-wrapper-pids-max-refuses-fork-and-threads.md
