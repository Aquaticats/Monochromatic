# The forced act's guest arm: what the weighing does for a holder that holds nothing through a path

Unapproved and non-final:
the owner declares completion.
This is the report of round B3 of
`doc/planning/cli-git-zfs-the-build-of-the-read-before-the-first-unmount-laid-out-in-rounds.md`,
which mends finding M6 of
`package/git-policy/cli/doc/second-pass-read-of-0.6.1-alpha.59-of-2026-12-01-the-removal-and-what-ends-processes.md`.

What the round builds:
the third of the three guest arms that type a person's words,
`zfs_removal_force_guest_a_holders_namespaces_arm`,
required that the act end the one task of a mount namespace of its own,
that the command exit 0 and that the clone be gone.
That was true of the wrapper of `012c437ae4`,
which the arm's record was taken at.
The weighing `420f1a8050` marks such a task `DoesNotHold` and refuses the whole act instead
(source,
`src/native/worktree_clone_forced_removal/the_tasks_the_act_weighs.rs:295` and `:368-378`),
so the arm asserted behaviour the build no longer has.
The arm is rewritten to assert what the weighing does,
the reading of the act's own line is corrected to the clause the sentence prints now,
and the record of the arm's result is taken again from a run of its own.

What this report does not do:
it declares nothing complete,
it decides none of the four points the owner's answer left open,
and it changes no release source under `src/native/worktree_clone_forced_removal/`.

How to read a claim about behaviour here:
"run" means a command of this round printed it,
with the command named beside it,
"source" means the file and line named beside it,
and a stand-in is named where it stands in for a program's output.

## Step 0: the base, and the commits the work rests on

- The worktree was made from `main` at `19f9c00ee0` (`2026-12-01T07:37:52-05:00`).
- `origin/main` was fetched at `2026-12-01T07:59:11-05:00` and was at `05d0f779c3`
  (`2026-12-01T07:55:04-05:00`),
  and it was merged before the first check of the source.
- A second merge was taken after the arm's first commit,
  when `origin/main` was at `886e90d792`
  (`2026-12-01T08:58:48-05:00`).
  Its merge commit is `20c90565c4` (`2026-12-01T09:01:53-05:00`).
  It moved no file of this round's subject and no file of the removal's source:
  `git diff HEAD 886e90d792 -- package/git-policy/cli/src/native/binary
  package/git-policy/cli/e2e` printed nothing but this round's own file.
- A third merge was the last thing before the work ended:
  `origin/main` was at `49c1ca2e05` (`2026-12-01T09:55:02-05:00`),
  and the merge commit is `48c61b155f` (`2026-12-01T09:55:48-05:00`).
  It brought one round's change to `src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs`
  and its tests,
  which this round neither changes nor asserts anything about,
  and the four calls of step 7 were made again on it.
- A fourth merge closed the work:
  `origin/main` was at `ec8ee8b054` (`2026-12-01T10:08:54-05:00`),
  and the merge commit is `0ea8d3186b` (`2026-12-01T10:13:07-05:00`).
  It moved 28 files and none of them is this crate's:
  `git diff 49c1ca2e05 ec8ee8b054 -- package/git-policy/cli` printed no line,
  so the crate's sources are the ones the four calls of step 7 compiled and ran.
- Every statement of step 1 is checked against `20c90565c4` and its second parent's tree,
  and none of the merge's own files is one of them.

## Step 1: every statement of the round's section about the source, checked at the base

Each statement of the round's "Builds",
"Changes",
"Must not touch",
"Controls" and "Guest or fixtures" bullets,
and each statement of finding M6 that the round rests on,
is below with what the source answers.

### What still holds

- The arm exists where the round names it:
  `src/native/binary/binary_zfs_removal_force_guest_holders_tests.rs`,
  `zfs_removal_force_guest_a_holders_namespaces_arm` at `:638-676` (source).
- It requires a holder ended,
  status 0 and the clone gone:
  `reading.holder_ended` at `:661`,
  `reading.exit` against `Some(0)` at `:665-670`,
  and `!reading.clone_stands` at `:671-675` (source).
- The holder is a child in a private mount namespace of its own that holds nothing through a path:
  `a_child_in_a_mount_namespace_of_its_own` runs `unshare --mount --propagation private sleep`
  with the 600 second backstop (`:306-319`),
  and it sets no `current_dir` and opens no file of the clone,
  so it inherits this test process's working directory,
  which in the guest is `/opt/removal-force-guest/package/git-policy/cli` and never the clone (source).
  The guest runs it as `root`,
  so `unshare --mount` keeps this account's user namespace,
  and `namespace_owner.rs:79-81` answers locked only where the owning user namespace is not this process's,
  so the namespace is not locked (source).
- The weighing marks that task `DoesNotHold` and refuses the whole act,
  in a file the release read does not name.
  At this base the refusal half lives in that module:
  `src/native/worktree_clone_forced_removal/the_tasks_the_act_weighs.rs`,
  where `:295` skips a `DoesNotHold` task of an unlocked namespace,
  and `:368-378` answers `cannot_end(...)` for a namespace no task of which is shown to hold the clone (source).
  The reason it builds is at `:376`,
  whose own text is:

  ```text
  the clone stands at {} and no task of that namespace is shown to hold it, so ending nothing is the whole of what this act may do there, and this build has no route that unmounts inside a namespace
  ```

  The release read's citation of `the_weighing_the_act_makes.rs:268-273, 346-355` was exact at the tag
  `monochromatic-git-policy-cli-v0.6.1-alpha.59`,
  which I read with `git show <tag>:<path>`;
  the lines have moved to the file above since.
- One fact the release read did not have,
  and which my arm's assertions rest on:
  since the tag,
  the same weighing is also asked before the unmount,
  and that call passes `AnEmptyNamespace::IsNoRefusalYet`
  (`the_refusals_before_the_clone_leaves_its_slot.rs:207`),
  where the act passes `AnEmptyNamespace::RefusesTheRemoval`
  (`the_weighing_the_act_makes.rs:194`,
  source).
  So the refusal for a namespace whose tasks hold nothing is made after the clone left its slot
  and the plan was written,
  and the state the arm must assert is the unmounted slot and the standing plan.
- The `act-line` search is wrong against the sentence that exists now:
  `the_acts_own_line` searched,
  before this round's change,
  for `"ended the holder"`
  and `"ended those holders"`
  (its `contains` was the file's `:383`),
  and the file that held it is kept beside this report,
  as `arm-file-before-this-rounds-change.rs`,
  and the act's sentence is built here:
  `src/native/worktree_clone_forced_removal/the_acts_shapes_and_endings.rs`,
  at `:311`,
  whose format is:

  ```text
  two forces were given, so this removal ended process {} ({shown_command}) in mount namespace {}, {why} ({})
  ```

  No line of the act's own words matches the search,
  so the field read `none` even where the act had ended a holder.
- The record of the arm's result is a row of the section "The typed command against a held clone,
  three shapes" of `e2e/README.md`,
  at `:3426`,
  and the arm's row is at `:3447` (source).
- M6's two dated claims hold:
  `git merge-base --is-ancestor 05709f7943 420f1a8050` answers 1,
  so the arms commit is no ancestor of the weighing commit,
  and their own records give 05:52:08 and 07:53:45 (run).
  `012c437ae4`,
  which the README's `:3508` names as the wrapper the recorded rows show,
  is an ancestor of the arms commit (`git merge-base --is-ancestor 012c437ae4 05709f7943` answers 0,
  run).
- M6's "nothing shows it" holds:
  every arm of that file returns at once where the guest variable is unset,
  and `in_the_guest` prints the `SKIPPED` line there
  (`binary_zfs_removal_force_guest_fixture.rs:85-97`),
  source.
- The round's "Must not touch" holds as a promise:
  no file under `src/native/worktree_clone_forced_removal/` is changed by this round
  (the commits' own file lists,
  and `git status`).

### What no longer holds

- The round's Changes bullet names `e2e/forced-act-guest.ts`
  "where the arm's driver needs the same shape".
  That file is the driver of `mise run //package/git-policy/cli:e2e:forced-act`,
  and it runs `the_forced_act_guest_arm_tests`;
  the three typed-command arms run through `e2e/removal-force-guest.ts`,
  whose task is `e2e:removal-force` (`mise.toml:393-395`),
  and their names,
  nextest filters and markers live in `e2e/removal-force-guest-arms.ts`,
  at `:115-135`.
  The README says so itself,
  at `:3427-3429`.
  So the file the round names is not this arm's driver,
  and the driver this arm has needs no change:
  what the round changes is what the arm asserts,
  not its name (`7c`),
  its nextest filter (`a_holders_namespaces_arm`)
  or its marker line (`REMOVAL-FORCE arm=15 holder-shape=own-mount-namespace`).
- The round's Guest-or-fixtures bullet names the wrong task for the arm:
  it quotes the arm as running in these words:
  "through `mise run //package/git-policy/cli:e2e:forced-act`".
  The task is `mise run //package/git-policy/cli:e2e:removal-force`
  (`mise.toml:393-395`,
  source).
- Nothing else of the round's section,
  or of M6,
  disagrees with the source at this base.
  The line numbers M6 gives for the tag `0.6.1-alpha.59` are exact at that tag;
  those it gives for `the_weighing_the_act_makes.rs` name a file the refusal half has since left.

## Step 2: the reproduction, red

The arm's own reading,
printed by the arm before it judged any of it,
in a guest of this round's own,
at the tree before the change:

```text
REMOVAL-FORCE arm=15 holder-shape=own-mount-namespace holder-word=sleep holder-after=alive-when-read bystander-word=sleep bystander-after=alive-when-read exit=1 clone-after=stands mounted-at-the-slot-after=no plan-after=1 act-line=none
```

and the arm's failure:

```text
thread 'zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holders_namespaces_arm' (147714) panicked at src/native/binary/binary_zfs_removal_force_guest_holders_tests.rs:660:5:
the act ended the one task of the namespace that held the copy, so the clone's destroy could finish: REMOVAL-FORCE arm=15 ...
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1452 filtered out; finished in 1.79s
```

The command's own words about that holder,
whole (the refusal the act printed):

```text
two forces were given, and this removal could not name the processes that hold the clone in mount namespace mnt:[4026532363]: the clone stands at /root/removal-force-arm-15/checkout/.claude/worktrees/fix-flaky-test and no task of that namespace is shown to hold it, so ending nothing is the whole of what this act may do there, and this build has no route that unmounts inside a namespace. Nothing was ended and nothing else was changed
```

Every fact M6 predicted is in those lines:
the holder is not ended,
the exit is 1,
the clone stands,
and the `act-line` the arm's search reported is `none`.
Two facts the release read did not name are there too:
the mount is gone from the slot,
and the plan stands,
because the refusal happens after the entry unmounted the clone and wrote the plan.

The commands,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec` set,
with `MVM_BACKEND=ovh MVM_OVH_FLAVOR=b3-8-flex`:

```sh
# package/git-policy/cli: the round's guest, made and prepared once
mise run //package/git-policy/cli:e2e:removal-force -- create --name <guest> --log-dir <dir>
mise run //package/git-policy/cli:e2e:removal-force -- prepare --name <guest> --log-dir <dir>
# the tree before the change: build, then the three typed-command arms
mise run //package/git-policy/cli:e2e:removal-force -- build --name <guest> --log-dir <dir-red>
mise run //package/git-policy/cli:e2e:removal-force -- arm --arms 7a,7b,7c --name <guest> --log-dir <dir-red>
```

The red run's own log is kept whole beside this report
(`guest-arm-red-at-the-tree-before-the-change.log`),
and it holds the two other arms' readings too,
which are unchanged by this round
(`arm=13` and `arm=14`:
`holder-after=alive-when-read`,
`exit=1`,
`clone-after=stands`,
`mounted-at-the-slot-after=yes`,
`plan-after=0`,
`act-line=none`).

Three calls of this round met a provider or transport refusal,
and each is recorded here
because none of them was the machine's answer:

- the first `build` at 08:24 failed after 42 s at `mvm push`,
  whose own log holds the words
  `mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`;
- the first `clippy` at 09:09 refused in these words:
  "the launcher was refused,
  so 'xs-r1' started none of rented-action.log.step.sh",
  (that log name is the record's:
  since `bc6ca95ab1` (2026-12-01T21:01:50-05:00),
  each call names its own `rented-action-<action>-<token>.log`,
  and its step file is that name with `.step.sh` after it),
  after which `mvm --backend ovh exec xs-r1 -- sh -c 'hostname; uptime'` answered
  the machine's own host name and a load average,
  so the refusal was the call and not the machine;
- the first `native:rented:test` at 09:27 refused at the shared folder with the same provider 500.

## Step 3: what was built, file by file

### `package/git-policy/cli/src/native/binary/binary_zfs_removal_force_guest_holders_tests.rs`

The arm,
and the reading it stores:

- `TheReading` gains one field,
  `plans`,
  which `the_typed_command` already read and printed as `plan-after`,
  so the assertion can read the plan folder's entry count rather than the printed line.
- The module doc says what the third shape now shows:
  the act asked,
  weighing the copy's own task,
  ending nothing and refusing the whole namespace.
- `zfs_removal_force_guest_a_holders_namespaces_arm` asserts what the weighing does and what it leaves:
  the holder has a namespace of its own before the removal,
  the holder is alive after the command,
  the status is `REFUSED_EXIT_CODE` (the constant the removal's own answer ends a refusal in,
  `removal_command_path.rs:59` and `:107-112`,
  not a typed 1),
  the words carry `THE_REFUSALS_REASON`,
  the words carry the identity the kernel gave that holder's namespace,
  the clone's dataset stands,
  nothing is mounted at the slot,
  and the plan folder holds an entry.
- `the_mount_namespace_the_link_names` and `the_mount_namespace_of` are new,
  and `has_a_namespace_of_its_own` now asks them,
  so the namespace the arm asserts about is the one read before the removal,
  from the same link,
  once.
- `the_acts_own_line` reads `THE_ENDING_CLAUSE`
  (`"so this removal ended process "`) where it read `"ended the holder"` and `"ended those holders"`.
- `the_act_lines_search_finds_the_sentence_the_act_prints_for_an_ending` is a control of that reading
  that runs on any machine and needs no guest:
  an ending's sentence built the way `the_line_of_one_ending` builds it must be answered whole,
  and a refusal built the way `cannot_end` builds it must be answered `none`.

### `package/git-policy/cli/e2e/README.md`

The subsection "The typed command against a held clone,
three shapes" keeps its record of that wrapper's run as it was read,
naming `012c437ae4`,
and says beside the `7c` row what that row's assertions required and until when,
so no sentence of the record is left pointing at behaviour the release no longer has.
A new subsection,
"What the arm asserts now:
the weighing refuses a copy no task holds",
holds the new reading,
its two build-and-arm commands,
the command's own refusal,
the state each field names,
and the steps' own moments read from the logs' modification times.
"What these runs do not show" gains the sentence that the namespace shape is also the state that shows
a copy nothing holds through a path cannot be freed by two forces in this release.

### Not changed, and why

- `e2e/forced-act-guest.ts`:
  step 1's second point.
  It is not this arm's driver.
- `e2e/removal-force-guest.ts` and `e2e/removal-force-guest-arms.ts`:
  the arm's name,
  filter and marker stand as they were,
  so the driver needs no change for this round.
- `src/native/worktree_clone_forced_removal/`:
  the round's "Must not touch",
  untouched.

### The choices of shape

- The plan's "Builds" says the arm "is rewritten to assert what the weighing does".
  I took that,
  rather than the alternative of deleting the arm
  (way not taken:
  an arm that asserts nothing,
  which costs the only typed record of this shape;
  the arm would then be a name the driver marks as passed while measuring nothing).
- The plan's "Builds" says the `act-line` search is corrected to `"ended process"`.
  I took that,
  and narrowed the clause to `"so this removal ended process "`,
  because a shorter clause is a prefix of no other sentence this removal prints:
  the refusal sentences say "could not name the processes" and "nothing was ended",
  and a search for the bare words `ended process` would also match nothing else today,
  but the longer clause is pinned by the sentence's own producer.
- The plan does not say how much of the refusal's sentence the arm asserts.
  I assert the reason clause and the namespace,
  not the whole sentence,
  because the sentence's tail ("Nothing was ended and nothing else was changed") is finding M2,
  which round B4 rewrites;
  an arm holding the whole sentence would fail when B4 lands,
  and would also assert a thing that is not true of the slot.
  Way not taken:
  the whole sentence,
  which costs a forced red on B4's merge.
- The plan names no control for the corrected search.
  I added one that needs no guest,
  because otherwise no control reads `the_acts_own_line` at all (GFP).
  Way not taken:
  leaving the correction unexercised,
  which costs a line of a record field that no run checks.

## Step 4: the control, red first and then green

### The arm, in a guest

- Red,
  at the tree before the change:
  the run of step 2,
  `0 passed; 1 failed; 1452 filtered out`,
  with the failure at `:660:5` and the reading quoted above.
- Green,
  at the arm's commit `851ecbe851`,
  in the same guest and after one rebuild:

```text
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 1453 filtered out; finished in 1.87s
        PASS [   1.876s] (1/3) monochromatic-git-policy-cli::native_binary zfs_removal_force_guest_holders::zfs_removal_force_guest_a_holders_namespaces_arm
```

  and the reading the arm printed is the same line the red run printed,
  which is the point:
  the behaviour did not change,
  the assertion did.
  The green run's log is kept whole beside this report
  (`guest-arm-green-at-the-arms-commit.log`).

### The control of the act's own line, on a rented machine

- Green first,
  on the committed tree:
  `native:rented:test:binary -- xs-r1 the_act_lines_search` printed
  `Summary [0.007s] 1 test run: 1 passed, 1453 skipped`.
- Red,
  with the guarded line taken out:
  `THE_ENDING_CLAUSE` was set back to `"ended the holder"` in the worktree and the same call printed

  ```text
  assertion `left == right` failed: the record carries the act's own sentence for an ending, whole
    left: "none"
   right: "two forces were given, so this removal ended process 42119 (sleep) in mount namespace mnt:[4026532001], which held the clone at /slot through its working directory (exited-after-the-ask)"
  Summary [0.008s] 1 test run: 0 passed, 1 failed, 1453 skipped
  ```

  So the control fails exactly because the search answers `none` for an ending.
- Restored,
  and the same call printed the same summary again,
  `1 test run: 1 passed, 1453 skipped`,
  with the file identical to the commit (`git status` clean for it).

## Step 5: the README row, taken again from this round's run

The row is the `7c` reading in `package/git-policy/cli/e2e/README.md`,
"The typed command against a held clone,
three shapes".
The old block's `7c` line is the arm's reading at `012c437ae4`,
and it is a record of that wrapper,
so file-and-record rule `WR6` keeps it and the section beside the row says which wrapper it belongs to,
until when the assertions that stood beside it were true,
and where the new reading is.
The new row's line,
its commands and its state are in the new subsection (step 3),
taken from the green run of this round at the arm's commit `851ecbe851`,
with the steps' moments read from the logs' own modification times.

## Step 6: the four points the answer left open

Three of the four are no longer open questions at this base.
The session took them at `2026-12-01T08:16:03-05:00`
(`doc/decision/owner-answers-of-2026-11-29-...md`,
"The four points the unmount answer left open:
what the session takes,
with the owner's veto open",
which reached this branch in the second merge,
commit `11cdf582ad`) and the owner answered the third of them at 08:32:17 the same day.

- Point 1,
  the words of the line for a removal handed on before any plan:
  the session takes a line built from the parts the line after a plan has,
  with one clause about what the command itself had done.
  This round prints no such line and chooses none of its words;
  the act it asserts is refused in the command,
  and no child is forked,
  because the holder is neither the command's session leader,
  an ancestor,
  nor a task of its unit.
- Point 2,
  the words of the line for an ending before the plan:
  the session's answer holds that "An ending made before the plan prints the act's existing sentence
  and its `blocker-ended` line",
  so no words are left to choose.
  This round prints no ending line,
  because the act ended nothing,
  but its correction of `the_acts_own_line` is the same sentence the session's answer names,
  and the arm would print that sentence if a holder were ended.
- Point 3,
  how a person learns how a handed-on removal came out:
  the session takes the extended reader and the owner chose "Only when work is left".
  This round hands nothing on.
- Point 4,
  the size of the read:
  the measurement is round A1's,
  and it landed on `main` at `0c32040da0` while this round worked;
  the session's record says it is no question yet.
  This round measures nothing and prints no duration.

So this round met none of the four,
and left none of them touched.
It also does not mend finding M2,
whose sentence this round's arm deliberately does not assert (step 3).

## Step 7: the crate's checks on a rented machine

The calls' own outputs,
as they were printed,
are kept in the round's scratch folder beside this report.
They are under `rented-machine-run/`,
each with every 8-4-4-4-12 hexadecimal run masked as `<machine-or-boot-id>`,
so nothing of a machine's identity is left in one:
`check-stdout.log`,
`clippy-stdout.log`,
`binary-the_act_lines_search-green-stdout.log`,
`binary-the_act_lines_search-red-stdout.log`,
`binary-green-again-and-lib-test-stdout.log`,
and `lib-worktree_clone_forced_removal-no-fail-fast-stdout.log`.

One machine,
`xs-r1`,
of the size the decision fixes (`c3-16-flex`),
made by the first call and destroyed after the last,
on the merged tree `20c90565c4`:

- `native:rented:check`:
  exit 0,
  `cargo` line 1m 51s,
  5,736 MiB at its highest from the machine's own `/proc/meminfo`.
- `native:rented:clippy`:
  exit 0,
  `cargo` line 1m 00s,
  5,987 MiB.
  The first call to it was refused by a transport failure (step 2) and the second answered.
- `native:rented:test:binary -- xs-r1 the_act_lines_search`:
  `1 test run: 1 passed, 1453 skipped`,
  and the same filter green,
  red and green again for the guarded line (step 4).
- `native:rented:test -- xs-r1 worktree_clone_forced_removal --no-fail-fast`:
  `237 tests run: 236 passed, 1 failed, 11714 skipped`.
  The one failure is
  `worktree_clone_forced_removal::taskless_namespace_walk::tests::a_tasks_namespace_answers_its_id_and_a_table_with_no_task_answers_none`
  (split at `94109bfd9a`,
  committed 2026-12-01T12:48:06-05:00,
  into `worktree_clone_forced_removal::taskless_namespace_walk::tests::a_tasks_namespace_answers_its_id_or_this_kernel_has_none`,
  and `worktree_clone_forced_removal::taskless_namespace_walk::tests::a_table_with_no_task_answers_no_id`,
  which run on a rented machine since issue 6835),
  whose own text is `TheKernelHasNoListns { errno: 25 }`
  (the variant is named `TheKernelHasNoNamespaceCall { refusal: TheCallsRefusal }` since `7beb92eaa4` on 2026-12-01,
  and the sentence it prints for that refusal is
  `the kernel answered errno 25 to ioctl NS_GET_ID, so this kernel has no such call and a namespace no task holds cannot be listed here`):
  the guide names exactly this control as one a rented machine cannot run
  (`doc/how-to-write-this-packages-code-and-tests.md`,
  "What cannot run there"),
  and says the whole-library run it records there failed it too.
  This round changed no file that control reads.
  I did not run it on this workstation,
  because this round compiles nothing of this crate here;
  that is the one check of the guide's two workstation controls this round left undone.

The four calls were made again on the last merged tree,
`48c61b155f`,
after `origin/main`'s `49c1ca2e05` was merged in,
and each answered the same way:

- `native:rented:check`:
  exit 0,
  `cargo` line 17.00 s over the machine's kept build folder,
  3,850 MiB at its highest.
- `native:rented:clippy`:
  exit 0,
  25.58 s,
  4,723 MiB.
- `native:rented:test:binary -- xs-r1 the_act_lines_search`:
  `1 test run: 1 passed, 1454 skipped`,
  2,607 MiB.

No call was made after the fourth merge,
and the reason is measured rather than assumed:
`git diff 49c1ca2e05 ec8ee8b054 -- package/git-policy/cli` printed no line,
so nothing of this crate changed between the tree the four calls read and the tree this branch rests on.
The commits after the merge the four calls were made on changed Markdown only:
this report and one bullet of `e2e/README.md`.

On this workstation the round ran `mise run //package/git-policy/cli:format:rust -- --check`,
which printed nothing (exit 0),
and the repository's linter over every file it changed.
The linter names no line of this round's:
its remaining findings on those files are not this round's
(step 8 says which and why).

## Step 8: what was not verified, what was not run, and what was chosen

### Not verified

- The guest arm runs as `root`,
  as every arm of that driver does,
  so what an unprivileged caller meets at this shape is not this round's run.
- The arm asserts the state the refusal leaves;
  it does not assert that the pool's `busy` answer would have needed that holder ended,
  which is what the arm at `012c437ae4` showed and no run shows since.
- The corrected `act-line` search is exercised by the new control and by no arm:
  no arm of this driver ends a holder at this base.
- No ZFS work was done on this workstation,
  and no `/dev/zfs` was opened here.
  Every removal this round ran is a guest's.

### Not run, and why

- The whole library and the whole executable's target:
  the guide has a round run the modules it touched,
  and this round touched no library module.
- The two controls the guide puts on this workstation:
  the round compiles nothing of this crate here.
  One of them (`taskless_namespace_walk`) failed on the rented machine for the kernel reason the guide names.
- Nothing of `mise run toolchain:install`,
  no `pnpm install`,
  no container,
  no editor.
- No mutation campaign:
  the records say mutation campaigns are paused.

### Chosen, where the brief did not decide

- The report lives in a new file the plan's round does not name,
  `package/git-policy/cli/doc/the-guest-arm-that-asserts-what-the-weighing-does-2026-12-01.md`,
  because a report under `~/temp/agent` expires within a day (`SXD`).
  Way not taken:
  leaving the report in the scratch `keep/` only,
  which costs the round's record for every later reader.
- The arm's marker line and shape word are unchanged,
  so the driver's catalog needs no edit.
  Way not taken:
  renaming the shape to say the arm now measures a refusal,
  which costs an edit in a file the round does not name and a marker a run must re-learn.

### The linter's findings this round did not make

`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint` over the two changed files printed
13 `rust/folder-uses-links` errors in nine files this round never touched
(`src/native/invocation/` three,
`src/native/worktree_clone_cancel_and_settle_commands/` five,
`src/native/worktree_clone_forced_removal/the_detached_child.rs` one),
and 133 `markdown/semantic-line-breaks-at-no-boundary` warnings,
every one of them in `e2e/README.md` above line 3480,
where this round wrote nothing.
Every file those errors name is byte-identical to `origin/main` in this branch
(`git diff --name-only HEAD origin/main -- <each folder the finding names>` prints nothing),
so the errors are the tree's,
and the rounds that own those files are theirs.
No finding names a line this round wrote,
after I rewrapped my own prose and took the linter's own fix for the breaks it could place.

## Step 9: what is left running, and that no machine of this round stands

No process,
no unit,
no container and no guest of this round is left.
Every command ran in a transient `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec` set,
and `--expand-environment=no`,
so each ended with its command and left no unit behind.
`systemctl --user list-units` and `ps` were read at the end,
and nothing either prints was started by this round:
the one unit and the five processes that name this worktree are the driver that runs this round,
which the coordinating session started and which ends with it,
and the other units and processes on the machine belong to other rounds and other sessions.
The two machines this round rented are destroyed,
each by the task that owns its kind:
`native:rented:destroy -- xs-r1` answered exit 0,
`e2e:removal-force -- destroy --name xs-b3` answered exit 0,
and both were done at `2026-12-01T10:04:39-05:00`.
The listing of this round's own prefix,
`mise exec -- mvm --backend ovh list --prefix xs-`,
answered at `2026-12-01T10:05:22-05:00` with the one line

```text
no VM begins this round's prefix
```

and that line is kept beside this report,
in `machines-of-this-rounds-prefix-after-the-run.txt`,
so no machine of this round stands.
No listing of any machine is kept anywhere this branch commits:
what stands in the scratch folder is this round's own prefix and nothing of another round's.

The work is unapproved and non-final,
and the owner declares completion.
What is open:
- the arm's green rests on one guest run and one machine's build of the crate;
- the corrected search's control is shown red and green on a rented machine only;
- the refusal's tail ("nothing else was changed") is false of the slot and is finding M2,
  which round B4 owns;
- nothing here was reviewed by a reader of another vendor.
