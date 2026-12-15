# The band above the smallest address-space limit a commit lands under, and where a thread's start ends the wrapper

Status:
unapproved and non-final;
the owner declares completion (rule `SGO`).
Issue 6884 was closed as a stated limit on 2026-12-02,
so this branch was never merged:
`main` holds none of the change this page describes.
The page stood uncommitted until 2026-12-15.
This page says what was measured, on which machine and by which command,
what the wrapper does about it now,
and what no code of the wrapper can reach.

Issue 6884,
branch `fix/git-policy-cli-issue-6884-just-above-the-smallest-memory-limit-a-commit-lands-under-the-wrapper-reports-where-it-aborted`.
Every measurement below was made on a rented machine this branch had to itself,
by the package's own tasks,
and the machine was destroyed at the end of the round.

## What a limit just above the boundary does, measured

One address-space limit (`RLIMIT_AS`, `setrlimit` between `fork` and `exec`, no privilege)
on the wrapper process, no other limit anywhere,
and the same commit (`git commit --quiet --message=x -- a.txt` in a fixture with `a.txt` staged):

- one case per mebibyte from 58 to 116 MiB:
  the smallest limit at which a commit landed was 58 MiB,
  the commit at 59 MiB ended in `SIGABRT` with no commit landed,
  at 60 MiB it landed,
  at 61 MiB it ended in `SIGABRT` with no commit landed,
  and from 62 MiB it landed;
- one case per 32 KiB from 60,817,408 to 63,963,136 bytes:
  59,392 to 60,288 KiB landed;
  **60,320 KiB** ended with exit 1 and no signal (the wrapper reported);
  **60,352, 60,384 and 60,416 KiB** ended in `SIGABRT`,
  the last line of each `memory allocation of 3435 bytes failed`;
  60,448 to 62,432 KiB landed;
  **62,464 KiB** (61 MiB) ended in `SIGABRT`
  with the two lines the issue quotes.

So the band is not one interval,
it holds two different deaths,
and the case 32 KiB under the first of them already reports.

## The death the issue quotes, from the standard library's own source

At 61 MiB the wrapper's standard error is a `[childWatch] ... has no watcher: the system refused a thread for it`
line for each child step it started,
then

```console
monochromatic-git-policy-cli: internal error at /rustc/2be539647feed020b47ddbf897b8533d2d8d4c46/library/std/src/sys/pal/unix/stack_overflow/handler_signal.rs:189:9; its message is not shown because it may contain repository content. ...
fatal runtime error: failed to initiate panic, error 5, aborting
```

Read against the toolchain this package builds with
(`nightly-2026-11-30`, `rustc 1.102.0-nightly (2be539647 2026-11-29)`,
the hash the wrapper's own line carries),
that is:

- `library/std/src/sys/thread/unix.rs:118`, `extern "C" fn thread_start`,
  which every thread the standard library makes runs first;
- line 126 of that file, `let _handler = sys::stack_overflow::Handler::new();`:
  the thread's alternate signal stack is mapped here,
  before the closure it was made for is called at line 128;
- `library/std/src/sys/pal/unix/stack_overflow/mod.rs:56`, `Handler::new`,
  which calls `imp::make_handler()` at line 63;
- `library/std/src/sys/pal/unix/stack_overflow/handler_signal.rs:150`, `make_handler`,
  which calls `install_sigaltstack()` at line 159,
  and line 215 of that file, `let stack = get_stack();`;
- `handler_signal.rs:185-189`, whose `mmap64` of `sigstack_size() + PAGE_SIZE` fails with `ENOMEM`
  under the exhausted address space,
  and whose `if stackp == MAP_FAILED` then runs
  `panic!("failed to allocate an alternative stack: ...")` at line 189.
  The `189:9` of the wrapper's line is that `panic!`;
- the panic runs the wrapper's hook first, which prints the location and never the message
  (`src/native/invocation/panic_notice.rs`, `payload_free_panic_hook`);
- then the unwinding fails: `library/std/src/panicking.rs:882`, `rust_panic`,
  calls `__rust_start_panic` (line 883),
  which is `library/panic_unwind/src/gcc.rs:73`,
  `_Unwind_RaiseException`,
  and answers `_URC_END_OF_STACK` = 5 (`library/unwind/src/types.rs:11`)
  because the panic is raised inside `thread_start` *before* line 128 calls the closure,
  and the closure is the only frame that holds the `catch_unwind` the thread was made with;
- line 884 of `panicking.rs` then prints `failed to initiate panic, error 5, aborting` and aborts.

Nothing of that is reachable from the wrapper's own code:
the failed mapping is the standard library's,
the thread it happens in never ran the closure the wrapper gave it,
the panic carries no handler, and no error value or `catch_unwind` in this crate can see any of it.
What the wrapper can do is not ask for a thread it cannot get.

## What the wrapper does about it

`src/native/foundation/the_room_a_thread_start_needs.rs` holds the one question every thread start asks:
the bytes left under the process's own address-space limit,
and whether they hold `runtime_plan::THREAD_VIRTUAL_BYTES`,
the size one start takes (2 MiB of stack and 64 KiB of guard page, thread-local storage and signal stack,
measured for the runtime plan's own threads).
Where the answer is no:

- the process stops asking for threads for the rest of its life
  (the room does not come back: the limit is fixed and the mappings only grow);
- the memory the module set aside at its first question (256 KiB) is given back,
  so that the sentence about to be written can be allocated;
- the start answers `EAGAIN`, which is exactly what the kernel answers a refused start,
  so every site keeps the words and the recovery it already had for a refusal;
- a watched step is not started at all:
  the wrapper starts threads for a step's watch, its notices and its blocking reads,
  and a command that cannot get one under its limit says so and ends instead of starting work it cannot watch.

The sentence a refused start writes once,
and a refused step writes as its failure, is

```text
no thread could be started to <what>: the address-space limit (`ulimit -v`) is <limit> KiB and this process maps <mapped> KiB of it, which leaves <room> KiB, less than the <need> KiB one thread's stack and its alternate signal stack take. A thread whose stack the kernel accepts and whose signal stack does not fit ends this process inside the standard library, so it was not asked for. Hint: raise or remove the address-space limit (`ulimit -v`), close other programs, and run the command again
```

The figures are the limit the person set (`ulimit -v` counts kibibytes),
what of it this process has mapped now, what is left of it,
and the size one start takes.

## What no guard of the wrapper can reach

An allocation that fails still ends a Rust program with an abort:
`memory allocation of N bytes failed` is the allocator's own report,
printed where no unwinding happens at all
(`library/std/src/alloc.rs`, `__rust_alloc_error_handler`),
and three cases of the sweep above end that way
(60,352, 60,384 and 60,416 KiB, an allocation of 3,435 bytes each).
The wrapper's reserve makes the *sentence* affordable,
and every step start is refused while the room is under a thread's start,
but a process whose address space is gone can still die on the next allocation of any size,
and the wrapper has no way to catch it.
That is the one part of this band that is the runtime's and not the wrapper's,
and `README.md` states it where the fault controls are described.

## How the controls hold it

`fault_limits::a_commit_above_the_smallest_landing_reports_and_never_aborts`
finds the smallest limit at which a commit lands by running it,
then runs the same commit at every mebibyte from that limit to twice it,
and requires of each case that did not land:

- that the wrapper ended by itself, with no signal;
- that its standard error names the limit it could not get a thread under;
- that the branch holds the commits it held before the case,
  so no commit half landed;
- that the repository's Git directory holds no lock file and no staging file
  a later command could trip over;
- that the next ordinary command succeeds and a further commit lands.

It is red on the tree before this change (the cases at 59 and 61 MiB end in `SIGABRT`)
and green after it.
