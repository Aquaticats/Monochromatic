# The line for a start whose interpreter or loader is missing names the file and what is missing

Recorded 2026-12-06T08:20:00-05:00.
Unapproved and non-final:
the owner declares completion.
This is what issue 6753 changed,
which arm of the choice the issue left this round took,
and what that arm costs.

## The defect

`execve` answers `ENOENT` both for a program that is not there and for a program whose own
first line names an interpreter that is not there.
The kernel names neither,
so the shadow printed the system's sentence as the whole line:

```text
pnpm-shadow: could not start <the script>: No such file or directory (os error 2)
```

for a `pnpm` that is a script of mode 0755 standing in front of the person,
with a working `pnpm` behind it on `PATH`.
Both start paths printed that line and exited 126.
`strace -f -e trace=execve` says `execve("<the script>", ...) = -1 ENOENT (No such file or directory)`
for that same start,
and bash's own search over the same `PATH` names the interpreter instead
(`<the script>: /nonexistent/interpreter: bad interpreter: No such file or directory`).

What the person lost:
the file they can see was reported as one that does not exist,
and the repair (name an interpreter that is there on the first line,
or replace the script) was nowhere on the line.

## What the line says now

The sentence is built in `describe_failed_start` (`src/refused_start.rs`),
and the line keeps its one shape:
`pnpm-shadow: could not start <program>: <what was found and what repairs it>`.

Four states are read,
in this order:

- an error of any kind but `NotFound` keeps the system's own sentence,
  because `Permission denied` and `Exec format error` are true of the file the person is looking at.
- a `NotFound` whose path the file system will not describe,
  or describes as no ordinary file,
  or describes without an execute bit,
  keeps the system's sentence:
  that is a program that is really gone,
  and it must still read as one.
- a `NotFound` whose file is there,
  is executable and whose first line begins `#!` says the file exists and quotes that first line:

  ```text
  pnpm-shadow: could not start <the script>: the file exists and is executable, but the interpreter its first line names is not there: its first line is "#!/nonexistent/interpreter", so name an interpreter that is there on that line, or replace the file with a program this machine can run
  ```

- a `NotFound` whose file is there,
  is executable and holds no such line is a compiled program whose loader is not there:

  ```text
  pnpm-shadow: could not start <the program>: the file exists and is executable, but the loader it was built to need is not there, so the kernel would not start it: use a build of the program made for this machine, or install the loader it was built against
  ```

`{line:?}` writes the first line the way a path beside it is written,
escaped and between quotes,
so a script whose first line holds a control character cannot break the one line.

## The read of the first line, and what its bound cuts

The sentence quotes what it read of the first line,
512 bytes at most,
which keeps a program of any size from being read whole while a person waits.
The bound is short of the longest first line the kernel reads as one,
so a first line of 513 to about 612 bytes is quoted cut at 512 bytes,
with no mark of the cut.
Nobody has met that,
and only the quote's tail is lost:
the interpreter's path stands at the start of the line.
A `#!` line longer than the kernel's own buffer is no interpreter line at all,
and the start answers `Exec format error`.
This section said at first that the bound is past every first line the kernel reads as one;
the merge owner's measurement disproved that before the merge `1baabf00c6`,
and the session corrected it after the merge.

Measured 2026-12-06:
the same script answered `ENOENT` with a first line of 51 bytes naming an interpreter nothing answers on,
and `ENOEXEC` with a first line of 615 bytes.
The merge owner measured `ENOENT` for a missing interpreter with first lines of 512,
560 and 600 bytes.
A first line of 610 bytes naming `/bin/sh` and padded with one argument started normally,
so a long line is no defect of its own.

## The arm this round took: the kind is read, not dropped

The issue offered two arms.
`into_error` (`src/refused_start.rs`) keeps the error's kind for a program the check could not open,
and its doc says so;
this round reads that kind where the line is built rather than dropping it and its doc claim.

Why the kind rather than a look at the file alone:
a start failure reaches the same function from two places,
the system's own error for a start it refused and the check's refusal handed through `into_error`,
and the kind is what tells a file this shadow could not open from a start that ran and was refused.
The kind alone cannot tell the two `ENOENT` causes apart,
so it is the first of two questions:
the second is one `fs::metadata` call,
and its answer is what the sentence rests on.
It also keeps `NotFound` meaningful to a caller,
which `src/shadow_identity_tests.rs` and `src/refused_start_tests.rs` both assert.

It is the narrower change:
`describe_refused_start` keeps its signature and its test,
the check's own refusal keeps printing through it,
and the sentence has one new home instead of a rewritten one.

## What is not covered

A file that exists and carries no execute bit cannot reach the new sentence:
the search passes such an entry over with its own line before a start is tried (issue 6754),
and a `NotFound` for one is a race the sentence does not claim.
It keeps the system's words.

A script whose interpreter exists but whose interpreter's own interpreter is missing is named by the same sentence,
which says "the interpreter its first line names is not there".
The sentence does not claim that the interpreter file is the one missing,
only that it is what the first line names;
the repair in the sentence,
naming an interpreter that is there,
is the one that works in both cases.

## The tests

- `src/refused_start_tests.rs::a_failed_start_of_a_script_whose_interpreter_is_missing_says_the_file_is_there`
  starts the crate's own `run_program` on the fixture and reads the line.
- `src/refused_start_tests.rs::a_program_that_is_really_gone_still_reads_as_a_program_that_is_gone`
  is the control against renaming every failure.
- `tests/the_line_when_the_interpreter_is_missing.rs` holds three controls over the built binary:
  the script,
  a compiled program whose loader path was patched to one nothing answers on,
  and a working stand-in that must print nothing of any of this.
  The first two are red on `b1f1b5c3ff` and green on `2cd2b72acc`.

The loader control patches the loader path a copy of this machine's `/bin/true` was built with.
That path is `/lib64/ld-linux-x86-64.so.2` here.
A machine whose `/bin/true` names another path,
or carries none,
fails the control loudly with
that state named in the failure.
A statically linked `/bin/true` fails it therefore,
rather than skipping it.
A control that quietly skipped would report the loader sentence as covered while no run reached it.
