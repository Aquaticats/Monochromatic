# A control's child inherits no chain record another test made

Recorded 2026-12-02 on the branch for issue 6665.
Unapproved and non-final:
the owner declares completion.

## What met it

On 2026-11-28 two of two threaded runs of the `invocation::` module failed
`a_wrapper_whose_git_cannot_start_ends_with_status_two_and_its_words`
(issue 6665).
The guard against a wrapper started as Git said why,
instead of the failed start saying its own words:
once that a wrapper had started this program as Git to read the repository itself,
and once that this was a child of the wrapper
and waited for its answer.

## The cause

A child of the test binary inherits every descriptor its parent holds,
and the chain record is one of them:
a memory file made at the first question about the chain
(`invocation/chain_starts_record.rs`).
`this_chain` makes it through `create_descriptor`,
with no close-on-exec flag.
Its marker names the process that started a Git.
`record_continues` in `invocation/started_as_git.rs` accepts that marker for any live process above the reader,
and `started_as_git` refuses a read of the repository outright.
So the control's child read a sibling test's start
as the start of the very command it was running.

`main` fails the same way:
the module on one thread passes that control,
and a threaded run leaves the record to whichever test starts a Git first.

## The mend

The body the control's child runs closes every chain record it inherited before it asks the entry anything.
That is the repair `invocation/started_as_git_tests.rs` makes for issue 6514,
and the guide's paragraph on the inherited records says so beside it.

A second control `a_child_of_this_test_reads_no_chain_record_another_test_made` plants each of the two markers on purpose,
in a child of the running test's own.
So the state is the same on every run,
instead of one that depends on which sibling test ran first.

The module's own run on a rented machine of the recipe's own image:

```sh
# package/git-policy/cli, on the rented machine
cargo test --locked --offline --lib --features test-only-switches invocation:: -- --skip guest --skip _arm_tests
```

- before the mend at default threads:
  `484 passed; 3 failed`,
  naming that control
  and the new one
  and the stale expectation below;
- before the mend on one thread:
  `485 passed; 2 failed`,
  the control passing
  and the new one red as written;
- after the mend at default threads and on one thread:
  `486 passed; 1 failed`,
  both controls of the failed-start file `ok`,
  and the one failure the stale expectation below.

## One state met on the way, not mended here

`invocation::entry::slot_refusal_spellings::a_bound_slots_removal_with_a_record_that_cannot_be_read_is_refused`
asks the text for `restore it from a copy`.
The clause it reads now opens a sentence,
and `src/native/worktree_copying/a_bound_slots_removal_sentences.rs` prints
"Restore it from a copy if that is not what you mean".
`cc077f8eff` (2026-11-28T19:07:53-05:00) moved the bound slot's refusal sentences into their own file
and wrote that one as a sentence.
The expectation kept the mid-sentence spelling,
so it fails alone and threaded.
It is no part of issue 6665:
one text expectation the crate's text has left behind,
like the six the guide lists.
Which side is right is not decided here.
The sentence as it prints reads correctly where it stands,
so the expectation is the side that looks stale,
and a round that owns that area settles it.

## The checks on the merged tree

The branch's last merge of `main` is `1a3383d7f5`,
and these ran on that tree on a rented machine of the recipe's own image:

- `native:rented:check`:
  exit 0,
  with `Finished dev profile in 2m 12s`;
- `native:rented:clippy`:
  exit 0,
  with `Finished dev profile in 1m 43s`;
- `native:rented:test` with the failed-start filter:
  exit 0,
  3 tests run and 3 passed;
- the module at default threads and on one thread:
  `486 passed; 1 failed` each,
  the one failure the stale expectation above;
- the `source_guard` module:
  `267 passed; 0 failed`.

`mise run //package/git-policy/cli:format:rust -- --check` exits 0,
and `monochromatic-lint` answers no finding on a line this branch wrote.

## What the round on issue 6904 measured of that control

Recorded 2026-12-02T23:49:59-05:00.

The control this page calls a stale expectation is green on `main`,
and its words were satisfied by a sentence it never named.
The removal's refusal quotes the record reader's message inside `({reason})`,
and every `RecordRefusal::message` ends with the same way forward:
a person reads the file,
compares it with the record the add wrote,
restores it from a copy,
or deletes it and runs the command again.
So the lowercase phrase reached the standard error through that quotation,
not through the removal's own advice.

The sentence did not change at `cc077f8eff`.
That commit moved five sentence builders into a new file,
`a_bound_slots_removal_sentences.rs`,
with their text unchanged.
The sentence changed at `c71f8e51dd` (2026-11-27T09:51:35-05:00),
which wrote the clause as a sentence of its own:
"Restore it from a copy if that is not what you mean,
then run the removal again."

Both controls that asked for the mid-sentence spelling now assert a constant:
`THE_WAY_FORWARD_FOR_A_RECORD_THAT_CANNOT_BE_READ`,
the text that sentence prints.
So the words are typed once,
and the sentence cannot lose its advice unguarded.
The arm that shows the guard works is kept in a log of the round's own:
`rented-test-red-both-controls-with-the-advice-taken-out.log`.
With that clause taken out of the sentence both controls fail,
and the printed refusal still holds the old phrase through the quotation.
