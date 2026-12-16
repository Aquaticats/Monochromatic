# A rented machine's action log is never read once `mvm exec` hands its words as words

Note 2026-12-15T18:55:05-05:00:
`toolchain.lock.json` is now `chromapm.lock.json`,
renamed on 2026-12-14 in `f6f0e0ef8b` (`doc/decision/chromapm-adoption.md`).
This record keeps the names of its time.

Unapproved and non-final:
the owner declares completion.
Written on 2026-12-02 by the round for issue 6808,
over one `c3-16-flex` machine that round made and destroyed,
with `package/git-policy/cli` 0.6.1-alpha.59 and the toolchain `toolchain.lock.json` pins:
cargo 1.102.0-nightly (39eba940b 2026-11-27),
rustc 1.102.0-nightly (2be539647 2026-11-29).

Brought up to date at 2026-12-02T04:25:46-05:00 by the coordinating session:
the defect is mended on `main`,
and the section "The mend" says by which commits,
what else the same rule had broken,
and what was run.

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
(Counted exactly,
the function returned seven words,
of which the last five reached `tail` as file operands.
`tailWordsOf` is `tailLineOf` since 2026-12-02,
commit `f2e05db225`,
and returns one line.)

### A second place the same rule broke

`samplesReadWordsOf`,
in the same file,
built the read of the machine's memory samples as two words:
`cat` and a path that `shellQuote` had already quoted.
`mvm exec` quoted that word a second time,
so `cat` was asked for a file whose name began and ended with a quote.
The real words through `mvm`'s own `shellLineFromWords`,
run under one `sh -c` on a fixture on 2026-12-02:

```text
line mvm builds: 'cat' ''\''<machine root>/meminfo-used-mib'\'''
status 1 | stderr: cat: "'<fixture>/meminfo-used-mib'": No such file or directory
```

`captureHostCommand` answers with the command's standard output whatever its status
(`package/git-policy/cli/bin/mvm-guest-step-command.ts`),
so this read would not have failed a call:
it would have reported that the machine answered no memory reading.
No real call had got that far,
because each stood at its follower first.
`samplesReadWordsOf` is `samplesReadLineOf` since 2026-12-02,
commit `f2e05db225`.

Every other `mvm exec` of `package/git-policy/cli/bin` was read on 2026-12-02 and hands either plain words,
which `mvm` quotes rightly,
or one line already
(`guestCommandLine`).
The search was for the verb in both spellings the folder uses,
the word `'exec'` and the constant `EXEC_SUBCOMMAND`.
The guest steps under `package/git-policy/cli/e2e`
and the machine recipe under `package/zfs/request-to-openzfs-kernel-device/e2e` were read the same day:
each of their calls hands one line,
or plain words
(`rm --force <log>`,
and the backend's own words that make the folder pushed files land in).

### Why no test saw it

The unit test of `tailWordsOf` pinned the array of words itself,
so it stayed green.
The one stand-in for `mvm` that really runs what it is handed,
`package/git-policy/cli/bin/stand-in-mvm-that-runs-in-a-folder-for-tests.ts`,
joined the words after `--` with spaces,
which is what `mvm` did before `b3116f58f8`.
So the two controls that drive a real follower through it passed on words the real `mvm` ran none of.

## Verification

Each command in section `Verification` ran against this round's own standing machine,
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

   A worktree that has merged `main` at `f2e05db225` or later needs no workaround,
   and takes the older `mvm` off its search path again:
   that `mvm` lacks the fix of issue 6861.

## The mend

Two commits on `main`,
both of 2026-12-02.

`e984765fbb` makes the stand-in follow `mvm`'s own rule
(`package/mvm/cli/src/exec-shell.ts`,
`shellLineFromWords`):
one word is the whole line,
and each of several words is quoted.
With that and the old words,
"two calls of one machine" and "a log another call left beside this call's"
in `package/git-policy/cli/bin/native-rented-machine-log-names.unit.test.ts`
failed after their 60 second bound with an empty answer,
which is what a real call did.
The rule is written out in the stand-in a second time,
because this package does not depend on `mvm`'s source,
so a later change of `mvm`'s rule has to be carried there by hand.

`f2e05db225` makes both places hand `mvm exec` one line:
`tailLineOf` returns `tail --lines=+<n> '<log>' ; printf '%s' '<marker>'` as one string,
and `samplesReadLineOf` returns `cat '<samples file>'` as one string,
so a caller cannot hand either on as several words.
After it the two controls pass,
two new controls run each line under one `sh -c` on a fixture and read the file's text and the marker back,
`test:unit` on the two files exits 0,
`lint:types` exits 0,
and the same probe through `shellLineFromWords` answers:

```text
line mvm builds: cat '<machine root>/meminfo-used-mib'
status 0 | stdout "SAMPLE-ONE\nSAMPLE-TWO\n"
line mvm builds: tail --lines=+2 '/mnt/shared/a.log' ; printf '%s' 'RENTED-MACHINE-PAGE-END'
status 0 | stdout "second line\nthird line\nRENTED-MACHINE-PAGE-END"
```

One real call from `main` at `f2e05db225`,
run by the coordinating session on 2026-12-02 on one `c3-16-flex` machine it made and destroyed:
`mise run //package/git-policy/cli:native:rented:check -- <machine>` exited 0 within eight minutes.
The call printed the machine's own lines as they were written,
274 `Checking` and `Compiling` lines among them,
and ended with `Finished` and with the memory the samples read brought back
(`5737 MiB in use at its highest`),
so both places answered on a real machine.
`native:rented:destroy` exited 0,
and the provider's listing held no machine of that prefix afterwards.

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
It was made on 2026-12-02 in `f2e05db225`,
by the coordinating session and not by a round.
