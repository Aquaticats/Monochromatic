# The three parts of a refused start name the repair and the status

Recorded 2026-12-06T10:20:00-05:00.
Unapproved and non-final:
the owner declares completion.
This is what issue 6755 changed,
which arms it gave a message of their own,
and what each arm still cannot say.

## The defect

Every refused start printed one line carrying the system's words and nothing else:

```text
pnpm-shadow: could not start <the program>: Permission denied (os error 13)
pnpm-shadow: could not start <the program>: Text file busy (os error 26)
pnpm-shadow: could not start <the script>: No such file or directory (os error 2)
```

The last is the state issue 6753 answered,
and after that round the sentence named the file and a repair inside the same line,
still with no word about the status a caller reads and no part a reader could act on.
`AGENTS.md` tag `DGT` wants every valid remediation path named,
and `mpm-shadow` prints `mpm-shadow: what to do: ...` for the same event
(`package/mpm-shadow/cli/src/toolchain/launcher/starting_it.rs`),
so the shape was in this repository already.

## The state this round found

On the base,
`describe_refused_start` (`src/refused_start.rs`) took a cause string and chose no arm by kind,
and `describe_failed_start` chose only the `NotFound` causes.
The three call sites were `src/shim.rs`'s check refusal and its two start sites,
each printing one `eprintln!` line,
and `src/shadow_identity/vetted_program.rs` kept the check's error kind whole for a message arm no caller chose.
The check's own refusal also lost its kind at the exec site:
it was printed through `describe_refused_start(&program, &refusal.to_string())`,
so a program that is or leads to a shadow would have reached the same words as a program fault.

## What it says now

Three parts,
each on its own line,
built once in `the_message` (`src/refused_start.rs`):

```text
pnpm-shadow: could not start <the program>: <what happened>
pnpm-shadow: what to do: <the repair true of that state>
pnpm-shadow: exit status: pnpm-shadow exits with 126, the shell convention for a program that was found but could not be started; the command you ran therefore reports 126, not an exit status of pnpm's own, and nothing of pnpm ran
```

The second part's shape is `mpm-shadow`'s,
and the third borrows its words from `mpm-shadow`'s longer refusal
(`package/mpm-shadow/cli/src/start_failure.rs`,
`  exit status: mpm-shadow exits with ...`).
`the_message` is only for the status `EXEC_FAILED_EXIT_CODE`,
which every arm of these two functions ends with;
an arm with another status needs a function of its own,
which the doc of `the_message` says.

The arms are chosen twice,
because a start is refused in two shapes:

- `describe_refused_start` reads the check's refusal,
  which is now passed whole:
  a file that is or leads to a shadow has its own repair,
  and a file the system would not open is read by the open's kind
  (`NotFound`,
  `PermissionDenied`,
  or the answer no arm names).
- `describe_failed_start` reads the kernel's own answer by kind:
  `NotFound` is worked out from the file's bytes,
  `ExecutableFileBusy` is a write that ends,
  `PermissionDenied` is a mode or a folder or an interpreter or a `noexec` mount,
  and every other kind keeps the system's words with a repair that names them.

A refusal the check answered now travels as its own type inside the error a start hands back
(`AStartTheCheckRefused`,
read by `the_checks_refusal`),
so the caller prints the check's message by the type a start carried and never by reading the text back.
`into_error` takes the program to build that message.

## Each arm, the state that reaches it, and its control

A control of the built binary lives in `tests/what_a_refused_start_says.rs`,
in a world with its own `HOME`,
`XDG_RUNTIME_DIR` and `PATH`,
and reads the printed bytes and the status at both start sites.
The two arms issue 6753 answered are controlled in `tests/the_line_when_the_interpreter_is_missing.rs`.
The unit tests in `src/refused_start_tests.rs` check each sentence directly.

- A program that is or leads to a shadow normally drops out of the search.
  The Linux command test holds an unlinked copy open and points `pnpm` at its descriptor.
  The start check reads the shadow's identity after the search fails to resolve the original name.
  Both start sites must print the cause,
  repair and exit status and return 126.
- a program that went between the search and the check:
  a race no fixture holds open;
  the unit control stands in for it.
- a script whose first line names an interpreter that is not there:
  a fixture,
  both start sites.
- a compiled program whose loader is not there:
  a fixture,
  both start sites.
- a program the shadow may not read,
  so it cannot name what the program needs:
  a fixture:
  a compiled program whose loader was patched away,
  with mode `0111`.
- a program another process holds open for writing (`Text file busy`):
  a fixture:
  the test process itself holds the file open for writing.
- a start this account may not make (`Permission denied`):
  a fixture:
  a script whose first line names an interpreter of mode `0644`.
  The issue's own mode `0010` case no longer reaches a start:
  the search passes such a candidate over (issue 6752),
  and the line a person reads is the passed-over block,
  at status `127`.
- a file the check may not open,
  even by path alone:
  no fixture reaches it,
  because the search cannot reach a candidate behind a folder that denies it;
  the unit control stands in for it.
- an answer this crate has no arm for,
  such as a descriptor shortage or an input/output error:
  the issue names it as unreachable from a fixture;
  the unit control reads it at both the check's open and the start.

## The repairs, each checked against a run of its state

- the write that holds the file open:
  the control ends its own write and the same command then runs the stand-in,
  at status `9` (`a_pnpm_held_open_for_writing_is_told_to_let_the_write_end_and_that_the_start_never_ran`).
- the interpreter a script's first line names:
  `chmod u+x` on that interpreter,
  the repair the second part names,
  makes the same command run it,
  at status `0`,
  at both start sites
  (`a_pnpm_whose_interpreter_this_account_may_not_run_is_told_what_to_check_and_the_repair_works`).
- the mode of a program the shadow may not read:
  `chmod u+r` on it,
  the first repair the second part names,
  makes the next line name the loader that is missing
  (`a_pnpm_this_shadow_may_not_read_is_told_how_the_next_line_names_what_is_missing`).
  The second repair in that arm,
  installing the real `pnpm` again,
  is the one that repairs the start itself,
  and the sentence says so rather than offering `chmod u+r` as the whole repair.
- the interpreter that is not there and the loader that is not there:
  their repairs are a first line that names a program the machine has,
  and a build or loader for this machine;
  no fixture can supply either without building a program,
  so those two are checked as text only.

Measured 2026-12-06T10:02:50-05:00 and 2026-12-06T10:03:20-05:00 against the release binary built from this branch,
in a folder of the round's own with a `HOME` and a `PATH` of its own:
each reachable arm printed its three parts and ended `126`,
and the two repaired runs above ended `9` and `0`.

## What is not covered

When this round ran,
two states never reached a refused-start message at all:

- a file the kernel does not recognise as a program (`Exec format error`):
  `std::process::Command` reaches the kernel through `execvp`,
  which runs such a file through `/bin/sh` instead of answering `ENOEXEC`
  (`doc/troubleshooting/execvp-runs-a-file-with-no-recognised-format-through-bin-sh.md`).
  Measured 2026-12-06T10:02:50-05:00:
  a text file named `pnpm` of mode `0755` was run by `/bin/sh`,
  which printed its own error and ended `127`.
  The shadow's own line was not printed,
  and the arm for it stayed with the sentence no arm names.
  Current value (issue 6759 of 2026-12-11):
  the start site that replaces the shadow with pnpm calls `execve` itself,
  so the kernel's answer returns to the shadow and this start prints the same three parts the child site already
  printed,
  ending `126` (`package/pnpm-shadow/cli/src/shim.rs`).
- a script of mode `0111`:
  the kernel starts `/bin/sh` with the script as its argument,
  and the shell cannot read it;
  the shell prints `Permission denied` and ends `126`.
  Measured the same minute in the same folder.

Neither was a defect this round introduced:
both are what a shell does over the same `PATH`,
and both replace the shadow's process before it could print anything.
A shadow that wanted to speak about either would have had to read the file's first bytes before the start,
which is what the `NotFound` arms already do,
and this round did not add that.
Issue 6759 answered the first of the two by keeping the kernel's own answer instead,
which needs no read of the file.

A `/bin/sh` fallback also meant the shadow's line for `Exec format error` could not be reached through either
start site on this platform when this round ran,
so that arm had no control of its own:
it was covered by the arm for an answer no arm names,
whose unit control reads a descriptor shortage.
Current value (issue 6759 of 2026-12-11):
both start sites reach that arm,
and `tests/what_a_refused_start_says.rs` holds one control per site.

## The tests

Red on `f3f5e49a40` and green on the commit that adds the arms:

- `tests/what_a_refused_start_says.rs`,
  three controls,
  each failing on the base at `the refused start did not print its three parts` (one line,
  not three).
- `tests/the_line_when_the_interpreter_is_missing.rs`,
  the two issue-6753 controls,
  each failing on the base because the message carried no `what to do` part.
- `src/refused_start_tests.rs`,
  five controls over the arms a fixture cannot hold,
  each failing on the base.
- `the_refusal_a_start_carries_is_the_message_built_for_it` was added with the change,
  because the type that carries the check's message is new;
  it has no red on the base,
  where the type does not exist.

The whole package suite runs 199 tests and passes.
`README.md`'s "Exit codes" section names the three parts under `126`,
and a section "The three parts of a refused start" lists every arm's repair.

## What this round did not settle

- The reason a `pnpm` of mode `0010` no longer reaches a refused start is issue 6752's work,
  and its own line is the passed-over block,
  not these three parts.
  A person reading that block is told what to do,
  and the status `127` the search ends with is not explained in a part of its own;
  `README.md`'s `127` bullet is what a reader has.
- The third part is the same text for every arm,
  because every arm ends with the same status.
  An arm that ever ends with another status needs its own function,
  and its own sentence.
