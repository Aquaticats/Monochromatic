# `execvp` runs a file with no recognised format through `/bin/sh`, so a text file named `pnpm` never reaches the shadow's refused-start message

Recorded 2026-12-06T10:25:00-05:00.
Unapproved and non-final:
the owner declares completion.

Current value (issue 6759 of 2026-12-11):
`pnpm-shadow` no longer reaches the kernel through `execvp` at either start site,
so the symptom below no longer happens for it;
the paragraph is what the release of 2026-12-06 did and what `execvp` still does for any caller that uses it.
The section "The refusal issue 6759 built" at the end of this record holds the measurements of the change.

## Symptom

A file named `pnpm` on `PATH` that is an executable text file carrying no `#!` line
is not refused by `pnpm-shadow` with its own message.
The shadow disappears,
`/bin/sh` runs the file,
and the person reads the shell's error instead:

```text
$ pnpm run task
/home/<user>/temp/agent/<a folder>/entry/pnpm: line 1: this: command not found
$ echo $?
127
```

Nothing of the shadow's three parts appears,
and the status is the shell's `127`,
not the `126` the shadow answers for a start it could not make.
The case first surfaced while giving every refused start its own sentence (issue 6755):
the arm for `Exec format error` had no state a fixture could reach.

## Root cause

`std::process::Command` does not call `execve` on the path it is given.
It calls `libc::execvp`,
in this toolchain's own source:

```rust
// ~/.rustup/toolchains/nightly-2026-12-06-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/process/unix/unix.rs:413
        libc::execvp(self.get_program_cstr().as_ptr(), self.get_argv().as_ptr());
        Err(io::Error::last_os_error())
```

`execvp` is documented on this machine as running the file through the shell when the kernel answers `ENOEXEC`
(the manual page's line breaks and its hyphenation are joined here,
and no word is changed):

```text
$ man 3 execvp
     If the header of a file isn't recognized (the attempted  execve(2)	 failed
     with  the error ENOEXEC), these functions will execute the shell (/bin/sh)
     with the path of the file as its first argument.  (If this attempt	 fails,
     no further searching is done.)
```

`man 2 execve` names the error the kernel answers for the same file
(the same joining):

```text
     ENOEXEC
	    An	executable  is not in a recognized format, is for the wrong ar‐
	    chitecture, or has some other format error that means it cannot  be
	    executed.
```

So the call chain is:

1. `pnpm-shadow` calls `Command::exec()` (or `.status()`,
   which forks first) on the path the search chose.
2. `std` reaches `execvp`.
3. `execvp` calls `execve`,
   which answers `ENOEXEC` because the file begins with neither a program header nor `#!`.
4. `execvp` does not return that error;
   it calls `execve("/bin/sh", ["/bin/sh", <the path>, ...])`.
5. The shell starts,
   fails to parse `this is not a program` as a command,
   prints its own line,
   and ends `127`.
6. The shadow's process was replaced at step 4,
   so no code of it is left to print anything.

An earlier reading of this round was that the shadow would print the system's `Exec format error`.
The run in section `Root cause` disproved it:
the shell's own line appears and the shadow's line does not,
and the same file run through a call that reaches `execve` directly (Python's `posix_spawn`)
answers `OSError: [Errno 8] Exec format error: './not.a.program'` instead.

## Verification

- Toolchain under test:
  `nightly-2026-12-06-x86_64-unknown-linux-gnu`,
  the `libc::execvp` call quoted in section `Verification` at `library/std/src/sys/process/unix/unix.rs:413`.
- `pnpm-shadow` `0.1.3-alpha.4`,
  the release binary built from the branch of issue 6755.
- Harness:
  a folder with its own `HOME`,
  `XDG_RUNTIME_DIR` and `PATH`,
  the shadow linked as `pnpm` in the first `PATH` folder,
  and one file named `pnpm` in the second.

Patterns that reach `/bin/sh` and never the shadow's message:

- a text file with mode `0755` and no `#!` line:
  `/bin/sh` runs it and answers its own error,
  status `127`.
- a script of mode `0111`:
  the kernel starts `/bin/sh` with the script as its argument,
  and the shell cannot read it;
  the shell prints `<the script>: Permission denied`,
  status `126`,
  and the shadow is gone.
- the same script with the interpreter made runnable (`chmod 0755`):
  the interpreter runs,
  status `0`;
  this is not a failure but the control that the fixture works.

Patterns that keep the shadow's own message:

- a script whose first line names an interpreter that is not there:
  `ENOENT` returns to the shadow,
  status `126`.
- a script whose interpreter exists and this account may not run:
  `EACCES` returns to the shadow,
  status `126`.
- a program another process holds open for writing:
  `ETXTBSY` returns to the shadow,
  status `126`.

## Verified workarounds

None was needed for this round:
the repository's own choice is that a file the kernel will not recognise stays outside the arms that
speak about a program's bytes,
and the sentence for an answer no arm names covers the error if it ever arrives.

The consumer-side option,
if a shadow ever has to speak about this state,
is to read the file's first bytes before starting it,
which is what the `NotFound` arms already do,
and to refuse the start with its own sentence.
It was not built here,
and its tradeoff is the same one those arms pay:
one bounded read of the file before every start that reaches it.

Issue 6759 met the state at both start sites and chose neither of those:
see section `The refusal issue 6759 built`.

## The refusal issue 6759 built

The owner's answer of 2026-12-11T11:27:44-05:00 (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`):
refuse a `pnpm` file that lacks an executable format on both start sites,
with exit `126`,
and document it in `package/pnpm-shadow/cli/README.md`.
The start site that replaces the shadow with pnpm now calls `libc::execve` itself
(`package/pnpm-shadow/cli/src/shim.rs`),
so the kernel's own `ENOEXEC` returns to the shadow and a person reads the three parts every refused start prints.
No read of the file is added:
the kernel's own answer is the evidence,
and a file that a `binfmt_misc` handler on this machine can start (a format whose first bytes name no interpreter
line) is not refused by a guess about its bytes.
`SIGPIPE` is put back to its default before the call,
which is what `Command::exec` does for the same start.

Which call disagreed,
measured 2026-12-11T11:54:20-05:00 on this machine
with one C program (compiled with `cc`) that gives one empty file named `an-empty-pnpm` of mode `0755` to both of the
C library's routes,
`posix_spawnp` and,
in a child of its own,
`execvp`:

```text
posix_spawnp: errno 8 (Exec format error)
execvp route: child status 0
```

So the two start sites differed because of the call each one used,
not because of the kernel:
`Command::status` reaches `posix_spawnp`,
which returns `ENOEXEC`,
while `Command::exec` reaches `execvp`,
which runs the file with `/bin/sh` and ends `0`.
`strace --follow-forks --trace=clone,clone3,execve` on the release binary of this change shows the same split:
the child site makes the process with `clone3({flags=CLONE_VM|CLONE_VFORK|CLONE_CLEAR_SIGHAND, ...})`,
the shape `posix_spawn` uses,
and the exec site replaces its own process with no clone at all.

The same run,
before and after,
in a folder with its own `HOME`,
`XDG_RUNTIME_DIR` and `PATH`,
the shadow linked as `pnpm` in the first entry and an empty file named `pnpm` of mode `0755` in the second:

```text
$ pnpm list            # before: 2026-12-11T11:43:33-05:00
$ echo $?
0
$ pnpm list            # after: 2026-12-11T11:53:45-05:00
pnpm-shadow: could not start <the empty file>: Exec format error (os error 8)
pnpm-shadow: what to do: read the system's answer above: ...
pnpm-shadow: exit status: pnpm-shadow exits with 126, ...
$ echo $?
126
```

`list`,
`install`,
`--version` and `--help` print the same three parts and end `126`
after the change,
where `--version` and `--help` already ended `126` before it.
The controls are `tests/shim.rs`
(`a_pnpm_the_kernel_will_not_start_is_refused_on_every_word`)
and the two per-site controls in `tests/what_a_refused_start_says.rs`.

## What does not work

- Reading the error from `Command::exec()` and choosing a sentence by it:
  the error never arrives,
  because `execvp` replaces the process first.
- Testing through a shell's own search:
  `/bin/sh -c './not.a.program'` shows the same shell error,
  so it cannot separate the shell's fallback from `execvp`'s.
- Expecting the same answer from any caller of `Command`:
  a program started through a path whose file is a valid program never reaches this state,
  and a program started through a call that reaches `execve` directly (Python's `posix_spawn`)
  does answer `Exec format error`,
  so the fallback belongs to `execvp`,
  not to the kernel.

## Upstream filing decision

Nothing to file,
on the walk of the six constraints:

1. It is really upstream's fault:
   no.
   `execvp`'s shell fallback is documented behaviour of POSIX and glibc,
   written in the manual page quoted in section `Upstream filing decision`.
2. Can upstream fix it:
   no.
   It is the documented contract of `execvp`,
   and changing it is not a defect repair.
3. Are they supporting this use case:
   not applicable;
   the behaviour is the one the contract names,
   and a caller that wants `execve`'s answer has `execv`.
4. Would the repo welcome our contribution:
   not reached,
   because 1 and 2 fail.
5. Will they likely fix it:
   no,
   by the same reason.
6. Have we prototyped a minimal fix:
   not reached;
   there is no defect to fix,
   and the consumer-side option in section `Upstream filing decision` is this repository's own decision,
   not upstream's.

`.out-of-scope/` and the tracker were not searched,
because the decision is "nothing to add" for a documented contract,
and a filing would be a publicity incident with no content.
