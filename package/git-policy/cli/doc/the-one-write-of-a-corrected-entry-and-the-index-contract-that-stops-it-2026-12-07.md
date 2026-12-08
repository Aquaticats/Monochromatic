# The one write of a corrected entry, and the index contract that stops it

Unapproved and non-final:
the owner declares completion.
Written 2026-12-07 by the round that built it,
on `fix/git-policy-cli-a-correcting-commit-stages-each-corrected-entry-once`,
made from `main` at `46542944fd` (2026-12-07T05:24:08-05:00).

## 1. What this round was

Issue 6358's own page says what would bring `corrections-10000` inside the owner's rule
(`issue-6358s-three-rounds-measured-together-and-their-three-controls-2026-12-04.md`,
lines 399 to 415):

> The staging start alone is 2,993.0 ms,
> so a commit that staged the corrected entries from the pass that already holds those bytes,
> with one `git update-index --index-info` instead of the `git add` start,
> would land inside with 283 to 500 ms to spare if that start cost nothing.

The owner chose "Build it" on 2026-12-07
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The 10,000-file commit is built inside the cost rule"),
with the option's text:

> Policies read each named file's worktree bytes before anything is staged;
> git add stages the untouched files and one write stages the corrected ones.

This round built the two controls that shape needs,
and then built the shape.
**The shape does not land,
and this page says exactly where it stopped.**
No timing was measured:
no round has run the replacement,
and this one did not either.

## 2. The state on `main` this round confirmed

Read at `46542944fd`.
Every line below was read there;
every quotation is that file's text.

### The two writes of one corrected entry

`src/native/commit/private_index_stage.rs:118` declares `stage_corrections`.
Its first start is the blob write,
`private_index_stage.rs:245`:

```text
        &["hash-object", "-w", "--no-filters", "--stdin-paths"],
```

Its second start is the entry write,
in `update_entries_through_git` (`private_index_stage.rs:289`),
at `private_index_stage.rs:311`:

```text
        GitRequest::new(stage.cwd, &["update-index", "--add", "-z", "--index-info"]);
```

Its caller is `src/native/commit/commit_convergence.rs:195`,
`if stage_corrections(&self.stage, proposals.as_slice()).is_err() {`.

The `git add` that stages the named selection first is `stage_named_files`,
`src/native/commit/commit_selection_staging.rs:327`,
whose words are set at `:334`:

```text
    let arguments: Vec<OsString> = ["add", "--pathspec-from-file=-", "--pathspec-file-nul"]
```

`add_selected_paths` (`commit_selection_staging.rs:98`) is called at
`src/native/commit/commit_index_staging.rs:186` and `:208`,
from `stage_into_the_private_index` (`commit_index_staging.rs:99`),
which `initialize_commit_index` (`src/native/commit/commit_index.rs:135`) calls at `commit_index.rs:186`.

### The order a named-path commit's preparation runs

- `stagedDeletions`,
`landing/service_prepare.rs:157`,
only when `setup.named` (`:158`):
it reads the **real** index,
named at `service_prepare.rs:162` to `:168`,
with `git diff-index --cached --name-only --diff-filter=D -z <base> --` in chunks
(`commit_staged_deletions.rs:98` carries the filter word),
and writes nothing.
- `index`,
`service_prepare.rs:174`:
it reads the real index once,
its two copies,
`read-tree --reset`,
the additions carry,
and then `git add` over the selection,
and writes `captured_index`,
`commit_index` and the blobs `git add` wrote.
`refresh_stat_data_when_stale` (`commit_index_stat_refresh.rs:285`) follows it.
- `unmergedFiles`,
`service_prepare.rs:223`:
it reads `git ls-files --unmerged -z --full-name` over the **private** index,
and writes the resolved copies' entries.
- `changedPaths`,
`service_prepare.rs:227`:
`list_changed_index_paths` (`commit_index_listings.rs:223`) reads
`git diff --cached --name-only -z <base>` over the private index,
and writes nothing.
- `policies`,
`service_prepare.rs:254`:
`the_policies` (`service_prepare_the_policies.rs:59`) reads that index's entries and each
candidate's blob against the base
(`commit_facts.rs:4` to `:5`,
`staged_at_base` at `service_prepare_the_policies.rs:81`),
runs `converge_commit_policies` (`commit_convergence.rs:315`),
and writes each proposing pass's corrected blobs and entries into the private index.
- `worktreeRecords`,
`service_prepare.rs:278`:
it reads the private index's entries and each corrected copy under `commit.corrected/`,
and writes nothing.
- `treeCheck`,
`service_prepare.rs:303`:
`write_private_tree` (`commit_index_listings.rs:145`) and `base_tree_of` read,
and Git writes the tree objects.
- `changes`,
`service_prepare.rs:323`:
`changes_of` (`service_prepare_changes_config_and_pathspec_steps.rs:75`) reads,
and writes nothing.

Two steps need the entries `git add` staged before any correction is known:
`list_changed_index_paths` (`:227`),
which also decides Git's "nothing to commit" at `:239` to `:258`,
and `the_policies` (`:254`).

Every line the brief cites stood where it said at this base.
Run 3 re-read the `SPEC.md` lines after `main` moved to `96625da5c5`,
which inserted five lines above `Preparation constructs candidate facts`,
and the numbers below are the merged tip's.
The brief's `SPEC.md` numbers had moved:
the rule stands at `29618` to `29623` and not at `29688`;
"two Git starts" at `428` to `433`;
"Preparation constructs candidate facts" at `24520` to `24522` and not at `24591`;
step 3 of "Explicit-path commit" at `24621` and not at `24692`;
step 4 at `24718` and not at `24789`;
and "Changing a settled product behavior" at line `14`.
`binary_commit_shape_tree_tests.rs:485` is `a_repository_with_an_ignore_rule`;
the corrections shape's control is at `:544`.

### Merges that moved under the measured page's lines

- `2a1f40461d` (2026-12-05T00:16:54-05:00) is the measured page's own merge.
- `d1b30afe18` (2026-12-05T02:12:59-05:00) removed the `fsync` a commit made on its private index,
and lowered the budget controls' constants.
Its `git show --stat` names `src/native/commit/commit_carried_additions.rs`,
`src/native/index/index_reset_publish.rs`,
`src/native/landing/service_land.rs`,
`src/native/binary/binary_budget_tests.rs`,
their test files,
and `doc/planning/cli-git-spawn-and-sync-reduction.md`.
- `334c21e0f2` (2026-12-05T01:57:12-05:00) changed
`src/native/policy/policy_final_newline.rs` and `src/native/policy/policy_content.rs`,
the policy and the correction value the 10,000 corrections go through,
and `src/native/commit/commit_index_tests.rs` with `src/native/policy/policy_pass_tests.rs`.
- After the brief:
`5efb1ec84a` (2026-12-06T16:14:46-05:00) made the additions carry write the private index
with the times of the index its records came from,
so that Git's racy rule hashes exactly the files the person's own index would;
`0b1eeb1ce7` (2026-12-06T18:03:00-05:00) made every tree of a named-path commit stand in Git's own order.
Neither changes the two starts this page is about,
and `0b1eeb1ce7`'s message says `commit_carried_additions.rs`
"sits at the linter's code-line bound so the next edit there splits it",
which this round respected.

## 3. What `main` costs for the scenario

The control's scenario is a repository whose `a.txt` holds `base\n` at the base commit and `one`,
  with no final newline,
  when the commit runs,
committed as `git commit --quiet --message=x -- a.txt` under `strace --follow-forks`.

An empty `Budget` prints every figure the commit makes,
and that run is kept in this round's report
(`rented-test-binary-budget-corrects-measured-on-main-2026-12-07.txt`).
`main` measures,
  with Git 2.56.1 on the round's rented machine:

- `add` 1,
`hash-object` 1,
`update-index` 1;
- `cat-file` 2,
`check-attr` 1,
`diff-index` 1,
`rev-parse` 3,
`var` 2,
`version` 1,
`write-tree` 1;
- every other subcommand 0,
every other program 0,
no wrapper sync,
and no Git sync.

The shape's counts are `add` 0,
`hash-object` 1,
`update-index` 1:
the pass's two starts stand (`SPEC.md:428`),
and a commit whose named paths the policies all correct names no path to `git add` at all.

## 4. The two controls

Both were committed before any line of release code changed:
`537d884513` and `43d0d03d02`.

### The counting control

`src/native/binary/binary_budget_tests.rs` holds `Scenario::Corrects` and `CORRECTS`.
It is red on `main` by design,
and its failure names the one count:

```text
  starts of git add: observed 1, budget 0
```

The whole output is in the report as `rented-test-binary-budget-corrects-red-2026-12-07.txt`.
**It is still red**,
because the shape it counts does not land.

### The control of unchanged behaviour

`src/native/binary/binary_commit_shape_tree_tests.rs` holds `a_mixed_corrections_shape`:
the same `MANY_FILES` paths with half of them missing their final newline,
so that a staging which dropped an untouched path and one which kept a corrected path out of the pass both show.
`the_two_arms_land_one_tree` now reads the person's index back for such a shape
(`git diff --cached --name-only` and `git diff --name-only` both empty),
and compares every named file's worktree bytes with the blob `HEAD` holds at it.

It is green on `main`,
because a control of an invariance cannot be red before the change it guards exists:
on the merged tip the run filtering `commit_shape_tree::` reported "9 tests run:
  9 passed,
  1543 skipped".
`Shape.without_final_newline: bool` became `Shape.corrected: usize`,
so that one field says "none",
  "all" and "the first half",
and no second flag has to agree with it.

It was shown able to fail once,
on the round's rented machine,
under one uncommitted planted fault:
`commit_convergence.rs`'s pass was given an empty correction list
(`stage_corrections(&self.stage, &[])`),
so that a corrected entry kept pointing at the bytes `git add` staged.
The control failed exactly where it should:

```text
assertion `left == right` failed: shape-mixed-corrections: the wrapper lands the tree real Git lands for the same change set
  left: "cf27f0c83ef941ce5b1cd9b8fd354cefb9fee772"
  right: "40e33769fa49efe549e72c42973fff55b5fd9cb0"
```

One test run:
  0 passed,
  1 failed,
  1551 skipped,
and the fault was undone in the same run:
the file's digest and its backup's are equal,
`87d0a264d0...`,
in that log.

## 5. The design that was built, and what it cost

`commit_index_named_worktree_entries.rs` was new.
It wrote one entry per selected element that names a plain file the private index already held:
the bytes the worktree holds,
the object name those bytes hash to,
and the file's own stat data.
That entry made the path a candidate,
so that the pass knew which of the paths the command named it corrected before anything was staged;
the policies read the bytes this process held instead of starting `git cat-file`;
and `git add` then staged,
  after the passes settled,
the paths it wrote that no pass corrected.

What it did not take,
  and still would not:
a path no entry holds,
because an ignore rule's refusal must stand;
an absent path,
  which is staged as its deletion;
a link,
an executable file,
a submodule,
a directory,
and a pattern.
Each stayed with `git add`,
  before the policies,
so that each was still a candidate and Git's own answer for it was unchanged.

A file under a clean filter or an end-of-line rule would have been read as the bytes the
worktree holds and not as the bytes Git would store,
which the owner's answer gives up.

## 6. What stopped it

The private index a preparation leaves must be one `git write-tree` accepts.
Forty-four controls of `initialize_commit_index` and of the staging functions assert what
that index holds,
and every later read of the commit reads it.

An entry written in process names a blob nothing has written yet.
The pass's own `git hash-object -w` writes it when it corrects that path;
the deferred `git add` writes it when it does not;
and between those moments the index names an object that does not exist:

```text
error: invalid object 100644 c1827f07e114c20547dc6a7296588870a4b5b62c for 'lib/_a.js'
fatal: git-write-tree: error building trees
```

That is how `1869 tests run: 1825 passed, 44 failed` came about for the library's `commit::`,
`candidate::` and `landing::` filters.

Moving the staging out of `initialize_commit_index` and into `prepare` gave the library back its contract,
`1869 tests run: 1869 passed, 10710 skipped`,
and then the saving was gone:
the index build still staged the whole selection (`add` 1),
and the new seam staged the untouched paths a second time,
which the budget controls read as `starts of git add: observed 2, budget 1`.
Both trees are in this round's history,
and the second one was reverted in `160ad283fb`.

## 7. What would have to change, and what each costs

1. **Write the transient blobs in process**,
  as loose objects,
so that the index is valid throughout.
The `git add` start this removes is 2,993 ms of a 10,000-file correction,
and the measured page leaves 283 to 500 ms of room,
so that 10,000 deflated writes of the uncorrected bytes would have to fit in that room.
Nobody has measured them;
this round did not.
2. **List the candidates from a new source**:
the named worktree files read in process,
with their own version and their own attribute basis,
instead of the private index's entries.
Then nothing is staged before the policies,
the index keeps its contract,
and the changed-path list,
  the conflict set and the "nothing to commit" ending all come from that listing.
That is a new `CandidateRequest` variant,
  a new version and a new attribute basis,
and it opens a part of the candidate layer no round has changed.

The budget control stays red until one of those lands,
which is what it is for.

## 8. What was not run, and why

- No three-arm measurement.
The shape it would measure does not land,
and the measured page's own arithmetic is the only figure either route rests on.
- The harness copy,
  its summariser and its runner were taken out of the evidence folder
beside this page once it was clear that no campaign would run;
what stands is the planted-fault runner,
  whose script this round used.
- The planted-fault demonstration was run on the merged tip,
and it is quoted in section 4.
- The whole `source_guard` module was run on the merged tip;
its result line is in the round's report.

## 9. The page this one reads

`issue-6358s-three-rounds-measured-together-and-their-three-controls-2026-12-04.md`,
whose evidence folder this round did not touch.
Its section 6 holds the split the shortfall comes from,
and its lines 399 to 415 hold the sentence this round was built on.

## 10. Run 2, 2026-12-07: the loose-object write measured, and route 1 closed

The owner's session took route 1,
the transient blobs written into the object database in process,
and asked for its cost to be measured before anything was built.
10,000 blobs of `corrections-10000`'s own bytes,
39 bytes each,
written the way a per-file staging would write them,
cost 877 ms,
then 1,147 ms,
then 1,177 ms,
at Git's own loose-object level,
against the room of 283.2 to 500.5 ms which this page rests on,
Git's own `git hash-object -w` writes the same 10,000 blobs in 1,235.0 ms,
so the cost is the object store and not either program,
and no implementation of those writes fits in the room.
Route 1 buys the 2,993.0 ms of the `git add` start and pays 877 to 1,177 ms of it back,
which leaves the shape 377 to 894 ms outside the rule.
Route 2,
the candidate listing read from the named worktree files,
with no index entry written first,
pays no object write at all,
and is the only one of the two that can still reach the bound.

The measurement was made with a temporary test that was reverted;
the round's own report holds it and the machine's whole log.

## 11. Run 3, 2026-12-07: one pack fits the room's upper part and misses its narrow end

Run 2 closed route 1 measured on loose objects,
whose cost was 10,000 files and their renames.
This run measured the same 10,000 blobs written into one pack file with its version 2 index,
in process,
through `miniz_oxide` and this crate's own index writer.
The machine,
the arms and the sample count are run 2's:
three samples on a `c3-16-flex` machine the round rented,
with the temporary test reverted and the machine's whole log in the round's report.

### The figures

Each sample writes 10,000 blobs of `corrections-10000`'s own bytes,
39 bytes each,
into one `.pack` and one `.idx`.
The parts are run 2's:
the object names,
the deflates,
the pack,
and the index.

- sample 0:
total 298 ms,
names 15 ms,
deflates 234 ms,
pack 40 ms,
index 8 ms;
- sample 1:
total 293 ms,
names 14 ms,
deflates 230 ms,
pack 40 ms,
index 8 ms;
- sample 2:
total 294 ms,
names 14 ms,
deflates 231 ms,
pack 40 ms,
index 8 ms.

The pack's own part is the assembly of the whole file and its one atomic write;
the index's is its assembly and its write.
Together they are 48 ms,
against run 2's 563 to 839 ms for 10,000 loose files and their renames.
What is left is the deflate,
230 to 234 ms,
and the object names,
14 to 15 ms.

### Does one pack fit

The room is 283.2 to 500.5 ms,
and it is a range because it is the six measured rounds' own `git add` less each round's own excess,
so it is one bound a round and not a threshold.
The totals are 293,
294 and 298 ms,
with a median of 294 ms.

Against the room's widest end,
500.5 ms,
one pack fits at every sample,
with 207.5,
206.5 and 202.5 ms to spare,
and the median with 206.5 ms to spare.
Against the room's narrowest end,
283.2 ms,
it does not fit:
the three samples are 9.8,
10.8 and 14.8 ms over,
and the median is 10.8 ms over.

Measured plainly:
**one pack sits inside the room's upper part and just outside its narrowest end.**
That is a large improvement on the loose objects of run 2,
which sat outside every part of the room by 593.8 to 893.8 ms.
The writing is what changed,
from 563 to 839 ms of loose files and renames down to 48 ms for one pack and its index.
What did not change is the deflate,
230 to 234 ms,
which is 78 per cent of the median total and the only part left that a cheaper writer could lower.

Round by round,
  the room is 500.5,
  491.6,
  423.8,
  283.2,
  455.2 and 423.2 ms,
  so a route that costs 293 to 298 ms comes inside five of those six rounds and outside the one whose room is 283.2 ms.
  That is the shape's verdict in the form the rule states it:
  inside five rounds of six,
  outside one by 9.8 to 14.8 ms,
  where the loose objects were outside all six by 593.8 to 893.8 ms.

Run 2's note on the arithmetic holds here too:
the room assumed the staging start cost nothing,
so a route that writes the objects pays that write out of the same room and cannot reach the narrow end.

### The proof the pack is one Git reads

- `git cat-file -e` of the pack's first,
middle and last object:
exit 0 for all three,
empty standard error (`d19a877da88375891a25ef08619ed5e479caaae1`,
`e09cd9cb990f1ea1ddff6f46eaa257818bfb49d0`,
`7fbe885f421fbc589dc3cbf8c73be74d25608f9d`).
- `git write-tree` over an index whose 10,000 entries name those objects:
exit 0,
tree `09ccf800b3bf31f8a84773f8075de30048d5d958`,
empty standard error.
- `git count-objects -v`:
`in-pack: 10000 packs: 1`,
`count: 201`,
`size-pack: 858`,
so Git took the objects from the pack and not from 10,000 loose files.

### Correction, 2026-12-07: the proof above was not a proof

Those three commands accept a pack whose entries Git cannot inflate.
`git cat-file -e` answers from the pack's index alone,
  and `git write-tree` writes trees from the names an index holds without reading a blob,
  so neither ever decompresses an entry.
`git count-objects -v` counts what the index lists.
Run 4 asked `git fsck --no-dangling` of the pack this page measured and Git refused it:

```text
error:
  cannot unpack 5626abf0...
  from .git/objects/pack/pack-5eb5bdcd....pack at offset 12
fatal:
  pack has bad object at offset 12:
  inflate returned -5
```

The cause is in `doc/troubleshooting/a-pack-entry-holds-the-deflated-object-alone.md`:
a pack entry holds the object's own bytes,
  and this page's writer deflated the loose-object framing `blob <size>\0` ahead of them.
The timings in this section stand,
  because they are the cost of writing the same bytes through the same loop;
the two sentences that called the pack one Git reads do not,
  and run 4's section 12 is the measurement of the fixed writer.

### What remains unmeasured

The pack is written once the corrections are known and before `git write-tree` reads the private index,
and nothing measured here says what a commit pays to find it:
one directory read of `objects/pack` for each Git start that resolves an object.
The deflate is 78 per cent of the total,
so a slower machine or a different deflate takes the shape back outside the room.

## 12. Run 4, 2026-12-07: the one-pack staging, measured in three arms

The staging this page's sections 5 and 6 could not land is built and measured.
Its evidence folder is `the-one-pack-staging-measured-in-three-arms-2026-12-07-evidence`,
holding the harness,
  its summariser,
  the machine's script,
  the kept samples and the machine's whole log.

The arms are the measured page's own:
  real Git,
this branch (the `wrapped` arm the rule judges,
  built from a clean tree of commit `1f41841804`),
and `main`'s tip `61324350e2` (the `before` arm).
Three paired rounds a shape,
  taken in turn,
  plus two spread rounds on one binary,
  on one `c3-16-flex` machine,
  after a smoke run at a thousandth of the size.

### `corrections-10000`: inside the rule in all three rounds

- round 0:
  native 1,887.3 ms,
  this branch 6,559.1,
  delta **4,671.8** against a limit of 5,000.0
(`inside: true`);
- round 1:
  native 1,804.5,
  this branch 6,692.7,
  delta **4,888.2** against 5,000.0
(`inside: true`);
- round 2:
  native 1,837.7,
  this branch 6,520.9,
  delta **4,683.2** against 5,000.0
(`inside: true`).

So the shape the issue has measured outside its rule since 2026-12-04 is **inside it in three of three rounds**,
  with 111.8 to 328.2 ms to spare at the floor.
The ratio to real Git is 3.4754,
  3.7089 and 3.5484,
  and the ratio of this branch's time to `main`'s tip is 0.6931 to 0.7106,
  so the staging is 29 to 31 per cent of that tree's time.
The tree before this round,
  measured in the same rounds,
  was outside all three:
its deltas were 7,538.8,
  7,614.2 and 7,570.5 ms.

What changed,
  from round 2's own step record of the wrapped arm:
`git hash-object` 1,227 ms,
  `check-attr` 41 ms (the new question over 10,000 paths,
  one start),
  `update-index` 74 ms,
  `write-tree` 105 ms,
  and **no `git add` at all**,
  where the `before` arm's record shows `git add` 3,025 ms and the measured page's own split shows 2,993.0 ms.

### `corrections-20000`: outside, as the measured page said it would be

Deltas 10,510.5,
  10,275.7 and 10,576.4 ms against limits of 6,872.4,
  6,850.4 and 6,989.6,
`inside: false` in three of three.
The branch is again faster than `main`'s tip,
  at 0.7352 to 0.7546 of its time,
  and the work `write-tree` and the registration after the landing do is what is left:
this shape was never in reach of one write.

### `edits-20000`: inside, and faster than real Git

Deltas **-223.9,
  -219.3 and -252.8 ms** against limits of 6,951.4,
  6,766.8 and 6,929.2,
`inside: true` in three of three,
  and a ratio to real Git of 0.9270 to 0.9356.
The branch's time is 0.3922 to 0.3952 of `main`'s tip,
  because the one `git add` over 20,000
paths (5,494 to 5,731 ms in the `before` arm) is gone and the staging writes the pack instead.

### The spread of one arm against itself

Two spread rounds of one binary,
  taken in turn,
  per shape:

- `corrections-10000`:
  pair ratios 1.0342 and 0.9813,
  median 1.0077;
- `corrections-20000`:
  0.978 and 1.0074,
  median 0.9927;
- `edits-20000`:
  1.0122 and 1.0114,
  median 1.0118.

Every paired round of every shape landed one tree in both wrappers' arms and in real Git's
(`rounds_with_one_tree` equals `rounds_total` in each shape).

### What the round did not measure

`new-files-20000` and `commit-a-4096`,
  which the measured page holds inside the rule;
this round measured the shape it was built for,
  the shape that could not come inside,
  and the 20,000-file edits shape that the same `git add` removal changes.
No renames shape exists in the harness.

## 13. Run 5, 2026-12-07: five shapes, the corrected bytes in the pack

Same harness,
  same three arms,
  three paired rounds a shape and two spread rounds,
  one `c3-16-flex` machine.

- `corrections-10000`:
added 3,010.6,
  2,882.3 and 2,975.1 ms against a floor of 5,000.0,
inside three rounds of three,
with 1,989.4 ms to spare at the tightest round and a spread of 0.9799 to 0.9924 of its own median;
- `corrections-20000`:
added 6,738.8,
  6,880.0 and 6,897.9 against limits of 6,668.6,
  6,756.8 and 6,727.4,
outside three rounds of three,
  by 70 to 171 ms;
- `edits-20000`:
  added 11.0,
  47.0 and -73.7,
  inside three of three;
- `new-files-20000`:
  added -1,554.3,
  -1,710.8 and -1,636.1,
  inside three of three;
- `commit-a-4096`:
  added 202.8,
  379.5 and 462.7 against the floor,
  inside three of three.

Corrections-10000's added time fell from run 4's 4,671.8 to 4,888.2 ms to 2,882.3 to 3,011.0 ms,
  because the pass's `git hash-object` start (1,188 ms) is gone and the corrected bytes join the pack.
The margin,
  1,989.4 ms,
  is more than twenty times that shape's own spread.

## 14. Run 6, 2026-12-07: the five shapes measured on the final tip's build

The build the figures come from is the worktree at commit `5493c152e2`,
  pushed clean (no planted fault in the tree),
  with `main`'s step 6 of the source layout merged into it.
Five shapes,
  three arms,
  three paired rounds and two spread rounds a shape,
  one `c3-16-flex` machine.

- `corrections-10000`:
  added 2,934.4,
  2,901.4 and 2,869.3 ms against the 5,000.0 floor,
**inside three rounds of three**,
  the tightest with 2,065.6 ms to spare,
and that shape's own spread 1.0078 to 1.0211 of its median (1.0145),
  about 46 ms;
- `corrections-20000`:
  added 6,758.6,
  6,871.1 and 7,006.2 ms against limits of 6,890.0,
6,952.2 and 6,831.2,
  **inside two rounds of three** and outside the third by 175.0 ms,
with a spread of 0.9939 to 1.0044 (about 45 ms) so the shortfall of that round is real;
- `edits-20000`:
  added -30.9,
  -227.4 and -253.6,
  **inside three of three**;
- `new-files-20000`:
  added -1,557.1,
  -1,696.6 and -1,617.7,
  **inside three of three**;
- `commit-a-4096`:
  added 455.2,
  475.3 and 476.2 against the floor,
  **inside three of three**.

`corrections-20000` moved from outside three of three in run 5 to inside two of three here,
which the batch packing of the pass's corrected bytes explains:
  its own `hash-object` start was 2,400 ms of that shape.

## 15. Run 7, 2026-12-07: every shape inside, on the committed tip

The build is the worktree at commit `41a1d5333c`,
  pushed with nothing uncommitted:
`the-one-pack-staging-measured-in-three-arms-2026-12-07-evidence` holds
`the-tree-the-measurement-was-pushed-from-2026-12-07.txt`,
which records that commit and an empty `git status --short` at the moment of the push.
Five shapes,
  three arms,
  three paired rounds and two spread rounds a shape.

- `corrections-10000`:
  added 2,871.6,
  2,650.9 and 2,727.5 ms against the 5,000.0 floor,
ratio to real Git 2.5220,
  2.4640 and 2.4411,
  **inside 3 of 3**;
- `corrections-20000`:
  added 6,518.9,
  6,629.7 and 6,361.8 against limits of 6,806.6,
  6,797.2
and 6,808.2,
  ratio 2.9155,
  2.9507 and 2.8689,
  **inside 3 of 3**;
- `edits-20000`:
  added -461.1,
  -436.6 and -430.0,
  ratio 0.8658,
  0.8717 and 0.8732,
**inside 3 of 3**,
  faster than real Git;
- `new-files-20000`:
  added -1,336.7,
  -1,394.1 and -1,328.2,
  ratio 0.6737,
  0.6623 and 0.6716,
**inside 3 of 3**;
- `commit-a-4096`:
  added 298.5,
  472.8 and 454.1 against the floor,
  ratio 1.3352,
  1.7399 and 1.6993,
  **inside 3 of 3**.

The spread of one arm against itself,
  per shape,
  is 0.9972,
  0.9884,
  0.9802,
  1.0045 and 1.0356 of each median,
  ranging 0.9535 to 1.0455.
  Every paired round of every shape landed one tree in both wrappers' arms and in real Git's.
  

This is the first round in which the 20,000-correction shape is inside the rule in every round measured:
  its added time fell from run 6's 6,758.6 to 7,006.2 ms to 6,361.8 to 6,629.7 ms,
  because a correcting pass's bytes join the commit's own pack and no `git hash-object` start runs for them.
