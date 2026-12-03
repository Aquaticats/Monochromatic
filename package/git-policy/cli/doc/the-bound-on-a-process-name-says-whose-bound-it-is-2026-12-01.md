# The bound on a process's name says whose bound it is

Unapproved and non-final.
Written 2026-12-01T13:55:21-05:00 by the round for issue 6828;
the owner declares completion.

## What the finding was

Issue 6828,
which holds one point of finding L5 of the two reads of `0.6.1-alpha.59`
(`package/git-policy/cli/doc/where-each-low-finding-of-the-two-reads-of-0.6.1-alpha.59-went.md`,
the section `### L5 at line 150`).
The read of a process's name in `src/native/worktree/worktree_process_inside.rs`
passed a bound to the text reader of `foundation/plain_file.rs`,
and the constant that held it was `THE_KERNEL_S_COMM_LIMIT`,
which is 64 bytes,
four times the 16 the kernel keeps a name in
(`TASK_COMM_LEN`,
the kernel's own `include/linux/sched.h`).
Its doc said in the same breath that the number was this program's bound,
so a reader took the name for the kernel's own limit and the doc for a contradiction.

Nothing a run does shows a reader's misreading,
so this is a defect of a name and of the words beside it,
and the mend is those two.

## What the branch does

The constant is `PROCESS_NAME_FILE_LIMIT`,
named for the file it bounds,
`/proc/<pid>/comm`,
and the doc beside it says which of the two limits is which:

- the kernel keeps a process's name in `TASK_COMM_LEN`,
  which is 16 bytes including its end,
  so the name it keeps is 15 bytes and the newline after it makes the file 16 bytes at most;
- the 64 is this program's own bound on the read,
  stated rather than derived from the kernel's constant,
  because a name is another program's text and a bound is all this read needs;
- it sits above the kernel's own limit so the kernel's truncation,
  never this read,
  decides where a name ends,
  and no name the kernel writes is refused here;
- a file past the bound is refused rather than shortened,
  and a refused read leaves the process with no name at all.

No workload measurement and no owner's decision stand beside this value,
because the kernel's own `TASK_COMM_LEN` makes the file 16 bytes at most,
so no read of it reaches the bound it sets.

Nothing the tool refuses,
ends,
destroys,
deletes or sends moves:
the number stays 64,
the read is the same read of the same file,
and no line a person reads changes.
`SPEC.md` and `README.md` say nothing about this bound,
so neither needed a sentence corrected.

The number is not derived from the kernel's 16.
`AGENTS.md`'s rule `OLR` says a limit someone else owns is read from its owner,
at build or run time or learned from its refusal,
and never typed as a number.
This program reads the kernel's constant nowhere:
not at build time,
and at run time only by renaming its own process to watch the kernel truncate that name.
The kernel states the number nowhere and refuses nothing,
so no refusal reveals it either.
Deriving 64 from 16 would type the kernel's number into this crate,
and the number the crate kept would then be the kernel's,
not this program's.

## The control

`worktree::worktree_process_inside::tests::the_name_read_bound_is_named_for_the_file_this_program_reads`
reads the module's own source,
because a name is a fact no invocation shows wrong,
and asks four things of it:
the declaration reads `const PROCESS_NAME_FILE_LIMIT: u64 = ...`;
no name of the bound reads as the kernel's;
the doc block above the declaration names `/proc/<pid>/comm` and `TASK_COMM_LEN`;
and that doc says whose bound the number is.

Red before the mend,
on a rented machine of this round's own:
`1 test run: 0 passed, 1 failed`,
and the failure is the declaration the control looks for.
Green after the mend,
in the same words on the same machine.

The crate was not compiled on the workstation that holds the checkout.
Every check and every test run in this branch ran on a rented machine,
and so did its clippy.

## What this round did not verify

- That a reader of the old name was misled:
  the finding is a reading of the source,
  and no run measures a misreading.
- That the read ever meets a name of 16 bytes:
  the controls of `worktree_process_inside_tests.rs` plant a name of their own,
  and the kernel's truncation was not measured here.
- The executable's own target of the crate and the whole library:
  the round ran the module and the `source_guard` module of the library,
  the crate's check and its clippy,
  and no more.
