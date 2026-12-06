# The package-repair add-record control loses a record a service takes while it reads

Unapproved and non-final:
the round that measured this wrote it,
and the owner declares completion.
It records one control of the executable's target,
which failed once in a whole run on a rented machine on 2026-12-06,
passed in that target's whole run before it,
and passes alone.

## What the control counts

The control is `package_repair::the_add_writes_the_record_it_hands_over_before_it_returns`,
in `package/git-policy/cli/src/native/binary/binary_package_repair_tests.rs`.
It runs one `git worktree add ../one` through the built wrapper,
with no wait of any kind between the wrapper's answer and its reading,
and it asserts that exactly one record of the repository's queue names the new worktree.

The record is written by the wrapper's own process.
`hand_over_with` (`src/native/repair/package_repair_relink.rs:165`)
writes the item as `pending/<id>` through `enqueue`,
which is `src/native/landing/work_item_enqueue.rs:218`.
That write publishes each record whole through a link from a staging name,
and the wake of the service follows it,
so the add cannot answer before its record exists.
The assertion's `1` is that record,
and the `0` of the 2026-12-06 failure is the record the reading did not count.

## The red before

The whole run of the executable's target on `468821e449` ran 1,534 controls,
and it failed this one:

```text
FAIL [   0.533s] ( 849/1534) monochromatic-git-policy-cli::native_binary package_repair::the_add_writes_the_record_it_hands_over_before_it_returns
assertion `left == right` failed: the add answered with no record of the relink it handed over for <the fixture>/one in <the fixture>/repo/.git/monochromatic-git-policy-cli/work: [("pending", "<the fixture>/repo/.git/monochromatic-git-policy-cli/work/pending/relink-56fbb62f57391e1aa02bab3bec857a614cff2250")]
  left: 0
 right: 1
```

The same target's whole run on `9aef9ddf8c` that day passed 1,534 of 1,534,
and the module alone on `468821e449` passed 17 of 17.
So the add had written the record,
the reading had listed it in `pending`,
and the reading had then counted none of it.

## What another test running beside it can hold or change

Nothing of this control's queue.
The fixture root is one folder per test,
named for the process,
the number of the call and the name the test asked for,
and that name is made by `made_fixture_folder`,
in `src/native/testing/fixture_support_shared_by_both_test_targets.rs`.
So no other control of the target writes this repository's queue,
no other control reads it,
and the service that takes its records is this fixture's own.
What the controls of the target share is the machine.

The record this control reads is moved by the service of its own fixture.
The reading lists a record in `pending` and opens it after listing the folders beside it,
and `take_entry` (`src/native/landing/work_item_claim_taking.rs:315`)
renames the record into `recovering` and then into `claimed` in the window between those two steps.

## The cause

The reading listed every state folder before it opened any record.
A record the claim renamed away in between then opened nothing:
`std::fs::read_to_string` answered `NotFound`,
the record was counted as no record,
and the listing the assertion printed still named it in `pending`,
because a listing holds names and not what a name holds.
A machine under load widens that window rather than making it:
the thread that reads can lose its turn between the listing and the open,
while the claim's two renames run to their end.

## The control that stages the take

The control is `package_repair::a_record_a_claim_takes_while_the_queue_is_read_is_still_counted`,
in the same file.
It queues the record an add writes,
through the producer the add itself calls (`item_of`),
and it takes that record with the step the service itself makes (`claim_next`),
between the moment the reading lists the record and the moment the reading opens it.
No service runs in that control,
because a service takes a real add's record before such a take can be staged on it,
so a control that waited for that moment would be red only now and then.

Before the mend it failed by its own name,
with the state the 2026-12-06 red printed:

```text
FAIL [   0.375s] (1/1) monochromatic-git-policy-cli::native_binary package_repair::a_record_a_claim_takes_while_the_queue_is_read_is_still_counted
assertion `left == right` failed: the reader lost the record a claim took for <the fixture>/one in <the fixture>/repo/.git/monochromatic-git-policy-cli/work: counted [] moved [("pending", "<the fixture>/repo/.git/monochromatic-git-policy-cli/work/pending/relink-cc27df1915619caa1648bbed97effc009998dc4f")]
  left: 0
 right: 1
```

## The mend

`queued_records_holding` reads one folder's records at the moment that folder is listed,
and it reads the folders in the order a claim moves a record through them:
`pending`,
`recovering`,
`claimed`,
`held`,
`blocked`,
`done` and `failed`.
A record taken during the reading therefore lands in a folder the reading has not opened yet.
The step a control installs before each record's line is read is still the one point where a take can be staged,
and the assertion is unchanged:
it counts the records whose line names the worktree,
and it asks the queue for exactly one of them.

A record that moves back into a folder the reading has already opened is not counted.
The moves back are a record a claim could not publish,
a claim recovered once `CLAIM_LEASE` ran out,
and the promotion of a held record,
and every record this reading counts was just written into `pending`,
so no move back can reach one.

## The runs that prove it

Each of these was one call of a task on the rented machine the round made,
and every one of them printed the control's own name with its status.

- The whole executable target,
  `native:rented:test:binary` with no filter at all,
  on the tree before the change,
  whose `main` was `be3c0a7270`:
  `Summary [ 317.047s] 1534 tests run: 1534 passed (6 slow), 4 skipped`,
  and this control `PASS [   0.536s] ( 850/1534)`.
- The control that stages the take,
  alone,
  before the mend:
  `Summary [   0.377s] 1 test run: 0 passed, 1 failed, 1538 skipped`.
- The package-repair module after the mend:
  `Summary [   2.506s] 18 tests run: 18 passed, 1521 skipped`,
  with the staged-take control `PASS [   0.406s] ( 1/18)`
  and the add-record control `PASS [   0.609s] (13/18)`.
- The whole executable target after the mend,
  on the tree of the last merge of `main` this round made:
  `Summary [ 322.563s] 1539 tests run: 1539 passed (5 slow), 4 skipped`,
  this control `PASS [   0.584s] ( 852/1539)`
  and the staged-take control `PASS [   0.454s] ( 840/1539)`,
  with no `FAIL` line in the whole log and 1,539 `PASS` lines in it.
- One whole run just before that,
  on the merge before it:
  `Summary [ 321.397s] 1538 tests run: 1538 passed (4 slow), 4 skipped`.
- An earlier whole run of the same target,
  after the mend and before two later merges of `main`:
  `Summary [ 327.760s] 1536 tests run: 1536 passed (5 slow), 4 skipped`.
- One between those,
  on the commit `ab9e5292d4`:
  `Summary [ 326.262s] 1537 tests run: 1537 passed (5 slow), 4 skipped`.
  Each of the three measured a different tree,
  and the count grows with the controls `main` adds.

The module of the file this page is about is `package_repair` of the executable's target,
and it has 18 controls.
The library has a module of the same word,
`repair::package_repair`,
with 13 controls of its own,
and a filter of `package_repair::` on the library's target reaches those 13 and not these 18.

## The crate's other checks on that commit

- The executable target's `package_repair` module,
  read by its module path on the tree of the merge before that:
  `Summary [   3.256s] 18 tests run: 18 passed, 1523 skipped`,
  with this page's control `PASS [   0.590s] (13/18)`
  and the staged-take control `PASS [   1.222s] ( 1/18)`,
  and 18 `PASS` lines under that module path in the whole run above.
- `native:rented:check` ended with exit 0,
  its line says the one file the merge brought was unpacked,
  and its cargo lines read ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 17.95s``
  for the crate and the same shape with `0.14s` for the fuzz sidecar.
- `native:rented:clippy` ended with exit 0,
  its last cargo line reads ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 29.01s``,
  and no line of its log begins with `warning` or `error`.
- The whole `source_guard` module ended with exit 0,
  read by its module path:
  `Summary [  21.279s] 272 tests run: 272 passed, 12279 skipped`,
  and no `FAIL` line stands in its log.
- The package's `format:rust` task with `-- --check` ended with exit 0,
  and it printed no file it would rewrite.

A later commit of this page changes the page and no source file,
so the runs above stand for the source tree it describes.

## What this page rests on

The whole-run logs of 2026-12-06 kept before this round,
the logs of this round's own calls,
and the crate's own sources at the commit that carries this page.
Every path a log printed is replaced above by `<the fixture>`,
and this page names no machine,
no address and no identifier of one.
