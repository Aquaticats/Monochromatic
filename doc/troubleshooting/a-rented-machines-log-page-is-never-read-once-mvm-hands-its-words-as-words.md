# A rented machine's action log is never read once `mvm exec` hands its words as words

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-02 by the round for issue 6808,
over one `c3-16-flex` machine that round made and destroyed,
with `package/git-policy/cli` 0.6.1-alpha.59 and the toolchain `toolchain.lock.json` pins:
cargo 1.102.0-nightly (39eba940b 2026-11-27),
rustc 1.102.0-nightly (2be539647 2026-11-29).

## Symptom

A `native:rented:check`,
`native:rented:clippy`,
`native:rented:test` or `native:rented:gate` call prints the line that names its machine's log,
and then nothing for the rest of its bound:

```text
git-policy rented machine: preparing '<machine>', whose log of this call is /mnt/shared/rented-prepare-<token>.log
```

The guest is working the whole time:
the same log read by hand ends with `RENTED-MACHINE: prepared` and `DONE=0`.
The call then ends nonzero with

```text
RentedMachineError: rented-prepare-<token>.log: the action wrote no status line inside the bound this call gave it, so this call stopped following it and the machine keeps it; read rented-prepare-<token>.log in the machine's shared folder, or delete the machine
```

Measured on 2026-12-02 on this round's own machine:
the preparation finished inside the machine at about two minutes,
and the call kept asking for the next page of that finished log until the bound the round gave it (33 minutes) passed.
The call's own log held 400 bytes:
four lines,
none of them the guest's.

## Root cause

Two commits that are each right on their own,
in two packages that meet in one call.

`package/mvm/cli` commit `b3116f58f8` (2026-12-01T21:56:22-05:00,
on `main`) changed what `mvm exec` does with the words after its `--`:
the words arrive at the guest as words,
each quoted,
so a word meant as one argument is one argument.
That is the fix for the round's `mvm exec <machine> -- bash -c '<several words>'`,
which the guest's shell used to re-read as several commands.

`package/git-policy/cli/bin/native-rented-machine-command.ts`,
`tailWordsOf`,
builds the one command a call makes to read the next page of an action's log as five words:

```text
tail --lines=+<n> '<log path>' ; printf '%s' '<page end marker>'
```

It relies on the guest's shell reading `;` as a separator,
on `printf` being a command there,
and on the quotes `shellQuote` puts around the log path being stripped by that shell.
Under `b3116f58f8` none of that happens:
the guest's `tail` receives `'/mnt/shared/<log>'`,
`;`,
`printf`,
`'%s'` and `'<marker>'` as file operands,
writes five `tail: cannot open ...` lines to its standard error,
writes nothing to its standard output,
and `native-rented-machine-log-follow.ts`'s `aPageOfTheLog` reads one empty page after another.
The status line the follower waits for is in a log it never sees.

Read against `main` at `57d766a680`:
`tailWordsOf` still returns those five words,
and `package/mvm/cli` still hands them as words.

## Verification

Each command below ran against this round's own standing machine,
whose log had already ended with `DONE=0`.
The first three are the same page,
asked in the shapes that tell the two behaviours apart.

The follower's five words,
through the `mvm` the main checkout holds at `57d766a680`:

```sh
# package/git-policy/cli: the follower's words, as tailWordsOf builds them
/home/user/Monochromatic/node_modules/.bin/mvm --backend ovh exec <machine> -- tail '--lines=+1' "'/mnt/shared/rented-prepare-<token>.log'" ';' printf "'%s'" "'RENTED-MACHINE-PAGE-END'"
# tail: cannot open "'/mnt/shared/rented-prepare-<token>.log'" for reading: No such file or directory
# tail: cannot open ';' for reading: No such file or directory
# tail: cannot open 'printf' for reading: No such file or directory
# tail: cannot open "'%s'" for reading: No such file or directory
# tail: cannot open "'RENTED-MACHINE-PAGE-END'" for reading: No such file or directory
# exit 1
```

The same five words,
through this round's worktree `mvm`,
which is at a commit before `b3116f58f8` and still joins its words:

```sh
# package/git-policy/cli: the same words, through an mvm that joins them
<worktree>/node_modules/.bin/mvm --backend ovh exec <machine> -- tail '--lines=+1' "'/mnt/shared/rented-prepare-<token>.log'" ';' printf "'%s'" "'RENTED-MACHINE-PAGE-END'"
# RENTED-MACHINE: the packages this crate needs are installed
# ... 1,105 bytes in all, ending RENTED-MACHINE: prepared / DONE=0
# exit 0
```

The same page as ONE word,
through the `mvm` the main checkout holds:

```sh
# package/git-policy/cli: one word is what the machine's shell reads
/home/user/Monochromatic/node_modules/.bin/mvm --backend ovh exec <machine> -- "tail --lines=+1 '/mnt/shared/rented-prepare-<token>.log' ; printf '%s' 'RENTED-MACHINE-PAGE-END'"
# RENTED-MACHINE: the packages this crate needs are installed
# ... 1,105 bytes in all, ending DONE=0 / RENTED-MACHINE-PAGE-END
# exit 0
```

So the machine,
the log,
the path and the provider are all answering:
only the number of words the page is passed in decides whether a page comes back.

The call's own log of the failure is 400 bytes and holds no guest line;
the round kept it whole beside its report.

## Verified workarounds

1. Run the call with this branch's own `mvm` first on the search path,
   which is what this round did to get its check,
   Clippy and tests:

   ```sh
   # package/git-policy/cli: the worktree's mvm before the main checkout's, for every rented call of one shell
   export PATH="<worktree>/node_modules/.bin:$PATH"
   ```

   It holds only while the worktree's commit has no `b3116f58f8`,
   so a round that merges `main` after it lands loses the workaround with it.
   The workaround changes nothing about what the call proves:
   the crate built,
   linted and tested is still the worktree's tree,
   and `mvm` only carries the bytes.

2. The fix that belongs to the driver,
   not taken here because this round changes doc comments and sentences only:
   `tailWordsOf` returns ONE word,
   the whole `tail ... ; printf ...` line,
   which the machine's shell reads as the command it is.
   Measured working in the third command above.

## What does not work

- Running the same call again a minute later,
  which is the answer to a provider's 500 (`doc/troubleshooting/`,
  the record of a rented machine's push that reported a step which exited 1):
  the listing answers,
  the machine is up,
  and the second call stands at the same silence.
- Reading the shared log by hand:
  it answers,
  but the call is still waiting for its own page.
- `mvm exec <machine> -- bash -c '<several words>'`,
  which the round of 2026-12-01 was told never to use:
  under `b3116f58f8` the words are words,
  so no shell is reading them and the shape no longer means what it says.

## Upstream filing decision

Nothing is filed upstream.
Both programs are this repository's:
`package/mvm/cli` hands the words,
and `package/git-policy/cli/bin` builds the page.
The fix belongs to `tailWordsOf`,
and the round that changes code rather than documentation makes it.
