# A landing's index reset reads every changed path: options for the owner

## Status

A proposal for the owner to decide from,
unapproved and non-final.
It was written by the Pi run for issue 6566 on 2026-11-27T06:14:06-05:00,
in the worktree of that round's branch;
mended on 2026-11-30 by the run of
`docs/git-policy-cli-the-landings-cost-is-measured-beside-native-git-its-cause-found-and-the-pages-questions-rebuilt-on-it`,
which measured the landing against native Git and found where its time goes;
and mended again on 2026-11-30 by the run of
`docs/git-policy-cli-the-landing-page-is-revised-against-its-second-gate-read-with-the-count-of-files-git-status-opens-after-a-wrapped-commit`,
which answered the second gate read in the section "The second gate read of 2026-11-30,
finding by finding" and measured the two things that read found resting on nothing:
what the proof costs at its byte bound and past it,
and what a landing's recorded stat data spares a plain `git status`;
and mended a third time on 2026-11-30 by the run of
`docs/planning-the-landings-index-page-measures-whether-the-staged-entries-carry-and-is-corrected-before-its-question`,
which measured the premise the first option rests on,
on both routes it would carry stat data from,
and answered the Question 5 section of the gate read of the six saved questions,
kept beside this page as `gate-read-of-2026-11-30-question-5-of-the-six-wrapper-questions.md`;
and mended a fourth time on 2026-12-01 by the run of
`fix/git-policy-cli-issue-6744-a-landing-reads-the-commits-tree-once-and-not-once-for-every-changed-path`,
which mended the walk the first three runs measured,
gave it a control that counts what it reads,
and measured it beside the build it mends in one round on a rented machine;
and mended a fifth time on 2026-12-02 by the run of
`perf/git-policy-cli-the-landings-carry-of-stat-data-is-measured-for-a-commit-of-one-path-and-its-one-racy-test-is-stated`,
which measured the carry's own read of the staging index for a commit of one path and for a commit of many,
found it slower for one path than the proof it replaces,
and had the landing read that index only when the change list is long enough for that read to pay for itself.
The fourth run changed code and left the questions below alone:
what a landing **writes** for a path is still the proof's business and the owner's question,
and only what the landing **works out** before it writes changed.
No code of the wrapper was changed by the first four runs;
two defects were filed instead,
[issue 6744](https://github.com/Aquaticats/Monochromatic/issues/6744) for the walk and
[issue 6788](https://github.com/Aquaticats/Monochromatic/issues/6788) for a fixer's rewrite that leaves a path
without stat data.
The walk is mended now,
in the fourth run's branch,
and issue 6744 stays open until the owner declares it done.

The walk is mended now,
in the fourth run's branch,
and issue 6744 stays open until the owner declares it done.

### What was built and measured, on 2026-12-01

This section is the page's status after the fifth mending run,
the round of branch
`feat/git-policy-cli-a-landing-carries-the-staging-indexs-stat-data-for-a-path-it-can-vouch-for-in-place-of-the-read-inside-the-index-lock`,
whose work is unapproved and non-final:
the owner declares completion.
It is the first run that changed what a landing **writes**,
and it built the answer this page recorded as taken with the owner's veto open:
a landing carries the staging index's stat data for a path it can vouch for.

What was built:

- A path's entry records the stat data the index the commit was staged through recorded,
  and the landing opens,
  reads and hashes no file for it,
  only where all five conditions below hold.
  Every other path keeps the proof,
  with the fifth condition this page owed it,
  or the all-zero value where the proof cannot vouch.
- The commit request names that index in a `staging` field,
  which the reader accepts only as the `commit.index` inside the request's own scratch tree,
  and the journaled intent records the same path,
  so a restarted service finishes the same update from it or keeps the proof when it is gone.
  The field is optional in both records,
  so a request or an intent of a release before it reads as a landing with no staging index.
- `package/git-policy/cli/SPEC.md` says what a landing writes for a path now,
  with the fifth condition,
  and the design line of `doc/planning/cli-git-main-commit-within-native-plus-five.md` keeps its text
  with what holds now and since `b46d9e2e5f` beside it.

What was measured,
on one rented `c3-16-flex` machine,
the build of `11cdf582ad` and the build of that branch alternating pass by pass in one round,
with native Git's own commit as the third arm,
four passes a shape:

- **Shape `a`:**
  one wrapped `git commit --all` of 4,096 rewritten paths nobody had staged.
  The time inside `.git/index.lock` was 98 to 126 ms with carrying and 132 to 170 ms without,
  a paired ratio of 0.58 to 0.91 of the build at the base,
  and the index update itself 87 to 111 ms against 124 to 156 ms.
  The wrapped command's own time was 1,727 to 1,887 ms against 1,710 to 1,939 ms,
  a ratio of 0.89 to 1.10,
  which is the machine's own noise and not a difference;
  every pair was inside `max(5,000 ms, 2 x native time)`,
  and native Git's commit of the same state took 517 to 568 ms.
- **Shape `b`:**
  one wrapped `git commit` of 4,096 paths a native `git add --all` staged first.
  The lock holds were 86 to 117 ms with carrying and 70 to 115 ms without,
  a paired ratio of 0.75 to 1.67,
  so this shape shows no difference at all:
  its landing finds the live index's entries already naming the commit's mode and object for every path,
  writes no entry,
  and pays neither the proof nor a carry.
  The figure is recorded because a reader would otherwise read shape `a`'s gain as the whole of the change.
- **What a plain `git status` reads after such a landing.**
  An `strace` of `openat` counted 4,098 of the landed files opened by the next `git status`
  in both arms,
  so this page's earlier finding stands and this round claims nothing for `git status`:
  the landing installs the index with the live index's older times,
  and Git hashes every landed file either way.
  The count answered 0 before its reader was taught both spellings of the call's first argument
  and 4,098 after,
  which is that count's own control.
- **The reads inside the lock.**
  The committed control lands sixty-four paths twice:
  the arm with no staging index reads every one of them,
  which is sixty-four files and their bytes,
  and the arm whose staging index can vouch for all sixty-four reads no file and no byte,
  with the entries equal to the file's `lstat` in both.

What this does not settle,
and a reader should not read into the figures:

- The gain is the proof's read and nothing else,
  and on a machine whose file system answers as fast as this one's it is 30 to 45 ms of a lock hold
  that is 100 to 170 ms,
  because the walk of issue 6744 is mended and the proof was never the large part of it.
- One machine and one round.
  Each shape ran four passes,
  and the ranges above are the spread of those passes and not a claim about other hardware.
- No arm measured a file system whose change time carries no nanoseconds,
  a replay whose landed object differs,
  or a restarted service whose staging index was removed.
  The first two are refused by the conditions this round's controls hold,
  and the third by the control that lands with a staging index that is gone,
  each in one process on the same machine rather than on a whole landing.


The third mending run measured the installed wrapper,
`0.6.1-alpha.57`,
and not a build of its branch:
no crate of the wrapper was compiled for it,
as the round's brief said.
It therefore says nothing about a wrapper another release installs,
and it did not verify:
a file system whose change time carries no nanoseconds,
a cold page cache,
the share of a realistic vendor drop's paths a formatter,
a conversion rule or a symbolic link keeps from carrying,
the 4,200-path shape past `MAX_CHANGES`,
and a replay whose landed blob for a path differs from the staged one.
Each is named again in the section "What a commit's staging index records,
measured on both routes".

Each claim about behaviour below names what it rests on:
a quoted line with its path and a symbol or a heading,
a command run in a throwaway repository under the run's own scratch with its count,
or the measurement files kept beside this page in
`doc/planning/cli-git-landing-index-reset-reads-every-changed-path-evidence/`.
Every Git claim is taken from the source or the manual of the release installed here
(`git version 2.56.1`) or from a probe of the gate read,
never from memory.

What the measurements of 2026-11-30 settled:

- A landing's cost on a change list of thousands of paths is **not** the proof that reads and hashes a written path.
  It is an unmeasured walk that reads and parses the commit's trees once for every name in the change list,
  paid even where the landing writes no entry and reads no file.
  It is a defect in code the project controls,
  and it is filed as [issue 6744](https://github.com/Aquaticats/Monochromatic/issues/6744).
- Every shape the first round measured is inside the package's rule
  (`package/git-policy/cli/README.md`,
  "Latency requirements":
  the wrapper's time minus native Git's time is at most `max(5,000 ms, 2 x native time)`) except one:
  the staged shape of 4,200 paths,
  outside it in four of eight passes.
  The other past-`MAX_CHANGES` shape measured,
  4,097 paths staged,
  was inside it in all eight,
  so being past `MAX_CHANGES` is not what puts a landing over the bound,
  and what does is not shown:
  the section "What could not be measured" says so.
  With the walk made cheap in an uncommitted build of the same release,
  the 4,200-path shape is inside it in six of six.
  The second round's largest shape,
  a `git commit -a` of 8,192 files of 8 KiB,
  was outside it in its one pass as well (9,001 ms of paired difference against a bound of 5,000),
  and its landing held the index lock for 8,808 ms of that:
  the walk again,
  which is issue 6744 and not this question.
- The proof is priced **per path and capped in bytes**,
  not priced in bytes:
  one open,
  one `fstat`,
  one attribute lookup,
  one read and one hash of a written path,
  about 17 microseconds a path,
  and at most 32 MiB of reading for a whole landing,
  which the specification measures at 10 to 20 ms of SHA-1 on this host.
  This round measured the cap:
  4,096 files of 8 KiB,
  exactly the 32 MiB,
  are all recorded,
  and 8,192 such files leave the second 4,096 at the zero value.
- What the record buys is the **wrapper's** own next commit,
  and not a plain `git status`'s after a `git commit -a`:
  the copy is installed with the live index's older times,
  so Git hashes every landed file either way.
  This round counted both,
  on seven shapes.
- The figures this page carried for the cost of the proof,
  and the 33.5 s and 34.9 s the record for issue 6546 reported,
  are withdrawn:
  the section "What was measured" says which,
  and the two finding-by-finding sections say why each could not stand.
- What a commit's own **staging index records** is measured on both routes,
  and the premise the first option rests on holds there:
  4,096 of 4,096 changed paths carry stat data equal to the file's `lstat` in all ten fields
  after a wrapped `git commit --all`,
  and 4,096 of 4,096 after a commit real Git built (an amend,
  and a commit that concludes a merge).
  Where a policy of the wrapper rewrote a file during the commit,
  0 of 16 carry it,
  because the commit's bytes are then not the worktree's.
  A `git merge` has no staging index at all,
  because its commit never reaches the commit service.
  The section "What a commit's staging index records,
  measured on both routes" holds the counts and the control.

Three reads are kept beside this page.
Two read it whole,
and each is answered in a section of its own:

- `gate-read-of-2026-11-30-a-second-pass-read.md`,
  answered in "The gate read of 2026-11-30,
  finding by finding";
- `second-gate-read-of-2026-11-30-a-second-pass-read.md`,
  answered in "The second gate read of 2026-11-30,
  finding by finding".

The third read holds six saved questions about the wrapper,
and its Question 5 section is about this page.
It is kept beside this page as `gate-read-of-2026-11-30-question-5-of-the-six-wrapper-questions.md`
and answered in "The gate read of the six saved questions,
of 2026-11-30,
on this question,
finding by finding".
Its verdict was that this page's question should not be asked yet,
because the premise its first option rests on was open and could be measured;
that premise is measured now,
and the section "What a commit's staging index records,
measured on both routes" holds the count.

What the owner's answer still decides,
in the section "The questions only the owner can answer":

- what a landing writes for a path the commit staged,
  which this round records there as a pick with the owner's veto open,
  because the measurement leaves one answer.

The second question that section used to ask,
what a landing writes where the staging index cannot be used,
is not asked:
the project keeps today's proof there with the owner's veto open,
and the page says why.

## What happens today

### A landing rebuilds every entry of its change list from the commit

A commit that reaches the commit service ends with the service moving the branch
and then rewriting the entries of the commit's paths in the worktree's index.
The service never writes the live index in place:
it copies it to a private file beside it,
rewrites the copy,
and renames the copy over the live index while it holds Git's `index.lock`
(`package/git-policy/cli/SPEC.md`,
"The service's hold on the index lock",
and `src/native/landing/service_land_follow.rs`,
`build_index`):

> The built index is written without a Git process (`index_reset_file.rs`,
> called from `build_index` in `service_land_follow.rs`;

So the copy starts as the live index,
and the entries the person staged are in it,
with the stat data the person's own `git add` wrote
(`package/git-policy/cli/SPEC.md`,
"filled from the live index while the lock is held").

The paths the reset names are either the list the command carried
or,
for a commit that real Git built in a scratch repository and the service landed
(an amend,
a signed commit,
a commit that concludes a merge,
a change list past `MAX_CHANGES`),
every path that differs between the old and the new commit
(`src/native/index/index_reset_file_names_and_checksums.rs`,
`names_of`,
whose `IndexPaths::Derived` arm is the second case).
`git merge` is not one of those commits:
it makes its own commit with `git commit-tree`
(`src/native/merge/merge_isolation_apply_commit.rs`,
`commit_merge`) and never reaches the service,
which the run of 2026-11-30 measured
(the section "What a commit's staging index records,
measured on both routes").

### An entry the reset writes is compared with the copy before it is written

The reset walks the union of the commit's paths and the paths the copy holds,
and it writes an entry only where the copy's entry differs from the commit's tree in mode or object name.
Where they already agree it leaves the entry,
and its stat data,
exactly as they stand
(`src/native/index/index_reset.rs`,
`reset_paths`):

```text
                let same: bool = matches!(held.as_slice(), [only] if only.stage() == 0 && only.mode == index_mode(entry.mode) && only.id == entry.id);
                if same {
                    continue;
                }
```

That line is the reason a staged commit lands without reading its files,
and it is measured below.

### Three things about the reset the first version of this page left out

**The whole leave to Git is one step,
and it covers more than a path it cannot write.**
After the loop,
any entry anywhere in the copy that is racily clean against the index file's time makes the in-process update return
nothing,
and Git's own `git reset --no-refresh` runs instead
(`src/native/index/index_reset.rs`,
`reset_paths`,
final loop over `index.entries`;
`SPEC.md`,
"An entry another session staged in the same second as the copy is racily clean to Git,
so the update leaves that landing to Git").
`reset_file` also declines on a name that is not plain,
on a file-directory conflict,
and on any index form it does not reproduce,
and every decline is one `?` rather than a partial write
(`src/native/index/index_reset_file_reset.rs`,
`reset_file`).
Where the in-process update declines,
the cost is Git's own reset with thousands of pathspecs on the command line
(`src/native/landing/service_land_follow_index_reset.rs`,
`reset_once_asked`).

**A refresh through Git under the same lock is paid only when the question finds something stale.**
`keep_the_stat_data`
(`src/native/landing/service_land_follow.rs`)
asks `git update-index --refresh` about every entry outside the change list,
before the copy is installed,
so "then ask `git update-index --refresh`" is not a new kind of work.
It is not unconditional work either:
`refresh_stat_data_when_stale`
(`src/native/commit/commit_index_stat_refresh.rs`)
asks an in-process question first and starts Git only where it finds stale entries
(`StaleStatData::Current` returns `StatRefresh::NotNeeded`),
and no landing this page measured carries a `git update-index` step:
the `steps` field of all 42 landings in `measured-2026-11-30-paired-commits-beside-native-git.out` holds one of six Git commands and never that one.
The paths the reset wrote are left out of that question,
so a listed path whose entry already matched the commit and carries stale stat data is neither written nor refreshed.

**The proof's reading is bounded in bytes,
and its cost is charged per path.**
`CONTENT_LIMIT` is 32 MiB for the whole landing
(`src/native/worktree/worktree_clean_content.rs`,
`CONTENT_LIMIT`),
every byte read is charged against it,
including a read that is later refused,
and a file past what is left of it keeps the all-zero value
(`src/native/index/index_reset_worktree_stat_landing.rs`,
`record`,
whose `room` is `CONTENT_LIMIT.saturating_sub(self.hashed.get())`).
So the bytes a landing reads are capped whatever the change list holds,
and what grows with the change list is the number of paths the proof opens:
one open,
one `fstat`,
one attribute lookup,
one read and one hash a written path,
measured by this page's own counters at about 69 ms for 4,096 paths
(101 ms of reset with `puts=4096` against 32 ms with `puts=0` and the same names)
and by `SPEC.md` at 2.9 to 3.1 ms for 200 paths,
which is 15 to 17 microseconds a path.
The comment in the source states the bound in the same words:
"a landing that lands a whole worktree reads at most `CONTENT_LIMIT` bytes of it inside the landing's index lock"
(`src/native/index/index_reset_worktree_stat.rs`).
The specification measures what the bytes cost there:
"32 MiB of SHA-1 costs 10 to 20 ms on this host" (`SPEC.md`,
"The service's hold on the index lock").

### A written entry carries the file's stat data only through a proof that reads and hashes it

Every entry the reset does write asks the worktree for the stat data,
and the answer is either the file's own fields or all zeros
(`src/native/index/index_reset.rs`,
`Edit::put`):

```text
            WorktreeStat::Recorded(source) => source
                .recorded(path, wanted.id.as_slice(), mode)
                .unwrap_or_default(),
```

`recorded` is `LandingStat::record`
(`src/native/index/index_reset_worktree_stat_landing.rs`),
and after its stat checks and its attribute check it opens the file,
reads it and hashes it into a blob name,
refusing everything else.
The doc comment of `src/native/index/index_reset_worktree_stat.rs` states the bar:

> So the stat data here is recorded only when all five hold:

and `SPEC.md`
("The service's hold on the index lock",
the paragraph on the entries the update makes from the tree) states the same rule for the landing:

> The entries the update makes from the tree record the worktree's stat data where the file provably holds the tree's bytes
> (`index_reset_worktree_stat.rs`),
> and the all-zero value `git reset --no-refresh` writes everywhere else.
> A path's file proves it when all of these hold:

The fifth condition is in the source and in `stamp_proves_one_version`
(`src/native/index/index_reset_worktree_stat_proofs.rs`),
and the `SPEC.md` list states four of the five;
that gap is worth its own small correction,
and none was made here.

### Where a person meets the read

The read happens for every entry the reset writes,
so the shape of the cost is decided by whether the live index already held the commit's content:

- Everything staged,
  and the commit built from that index:
  the copy holds the commit's blobs,
  the reset writes nothing,
  and no file is read.
  Measured:
  4,097 names,
  `puts=0`,
  no proof call at all.
- Nothing staged,
  and the commit made with `git commit -a`:
  the copy holds the previous commit's blobs,
  the reset writes every changed path,
  and each of them is read and hashed once.
  The staging that built the commit has already read the same file once
  for its own object name,
  so the bytes are read twice per changed path.
  Measured on 4,096 files of twelve bytes:
  `puts=4096`,
  the proof read 4,096 times and 48,045 bytes in all,
  and the reset that included it came to 101 ms,
  of which about 69 ms is the proof
  (the same names with `puts=0` took 32 ms of reset).
- A vendor drop,
  an import,
  an amend,
  a rebase,
  a commit past `MAX_CHANGES`,
  or any other commit real Git built and the service landed:
  the copy holds whatever the person had staged,
  so the read lands on every path of the commit the person had not staged,
  which is the whole of a vendor drop or an import.
  Which paths carry stat data in that commit's staging index,
  and so what the first option below could carry,
  is measured in the section "What a commit's staging index records,
  measured on both routes".
- Nothing a `git merge` makes,
  unless a person stops the merge and commits it:
  the merge command makes its own commit with `git commit-tree` and no request reaches the service,
  so no landing runs and no path of it is read (measured,
  the same section).

## What native Git does in the same place

### `git commit` of a staged index

Git refreshes the whole index and writes it only where something changed
(`builtin/commit.c`,
`prepare_to_commit`;
[`git/git` at `v2.56.1`](https://github.com/git/git/blob/v2.56.1/builtin/commit.c)):

```c
	if (!only && !pathspec.nr) {
		repo_hold_locked_index(the_repository, &index_lock,
				       LOCK_DIE_ON_ERROR);
		refresh_cache_or_die(refresh_flags);
		if (the_repository->index->cache_changed
		    || !cache_tree_fully_valid(the_repository->index))
			cache_tree_update(the_repository->index, WRITE_TREE_SILENT);
		if (write_locked_index(the_repository->index, &index_lock,
				       COMMIT_LOCK | SKIP_IF_UNCHANGED))
```

`refresh_index` `lstat`s each entry and reads content only where the stat data moved
or the entry is racily clean
(`read-cache.c`,
`refresh_cache_ent` and `ie_match_stat`).
So Git's own commit of a staged change list costs one `lstat` per index entry and no hash of a changed path,
and `SKIP_IF_UNCHANGED` means the index file is not even rewritten.

### `git commit -a`

Git stages into the real index and then refreshes it
(`builtin/commit.c`,
`prepare_to_commit`,
the `all || (also && pathspec.nr)` arm):

```c
	if (all || (also && pathspec.nr)) {
		...
		add_files_to_cache(the_repository, also ? prefix : NULL,
				   &pathspec, ps_matched, 0, 0, 0 );
		...
		refresh_cache_or_die(refresh_flags);
```

The entries that `add_files_to_cache` writes carry the stat data of the same `lstat`
that its own read hashed,
so `-a` reads each changed file once,
and the refresh behind it finds the entries clean.

### `git reset`, and what a single tree merge keeps

A mixed reset writes the tree's entries with no stat data,
because `make_cache_entry` is called with no refresh option
(`builtin/reset.c`,
`update_index_from_diff`),
and `refresh_cache_entry` returns the entry untouched without `CE_MATCH_REFRESH`
(`read-cache.c`).
Then,
unless `--no-refresh` was given,
`reset` refreshes the whole index and can advise against its own refresh
(`builtin/reset.c`,
`reset_refs`' refresh and advice).

Git's own rule for keeping an index entry's stat data is stated in `git-read-tree(1)`,
"Single Tree Merge",
as installed here:

> If only 1 tree is specified,
> git read-tree operates as if the user did not specify -m,
> except that if the
> original index has an entry for a given pathname,
> and the contents of the path match with the tree being read,
> the stat info from the index is used.

The manual adds,
in the same paragraph,
that the index's own stat data then takes precedence over the merged tree's.

That sentence states one condition:
the contents of the path must match the tree being read,
so the index entry's object name must equal the landed commit's for that path.
Git does not compare the index's stat data with the file there,
so Git's single tree merge trusts a stat record it has not checked against the inode.
The option that carries stat data adds a second condition of the wrapper's own:
the file's `lstat` now reports exactly the nine fields the staging entry recorded
(otherwise the entry is stale and the next command hashes the file anyway).
That makes carrying stricter than Git's own rule,
not identical to it.

Git therefore has the same choice the wrapper has,
and Git's default is the refresh:
one `lstat` per entry and one hash of every path the reset wrote,
because a written entry has no stat data to compare.
The wrapper took the other branch (`--no-refresh`) and wrote its own proof,
which reads and hashes a path only when the file can prove the bytes.

### The racy rule, `core.trustctime` and `core.checkStat`

Git's comparison reads the entry's recorded fields and the file's,
and trusts them where they agree
(`statinfo.c`,
`match_stat_data`,
which `ie_match_stat` in `read-cache.c` calls).
Two settings widen or narrow what that comparison reads:

- `core.trustctime` (true by default) makes the change time a field the comparison reads;
  false ignores it
  (`Documentation/config/core.adoc`).
- `core.checkStat` (missing or `default`) reads the sub-second parts of the times,
  the owner,
  the group,
  the inode and the device;
  `minimal` reads only whole seconds and the size
  (`Documentation/config/core.adoc`).

"Racily clean" is the one hole in that trust,
and Git states it in three places,
the manual
(`Documentation/technical/racy-git.adoc`):

```text
The first `update-index` computes the object name of the
contents of file `foo` and updates the index entry for `foo`
along with the `struct stat` information.  If the modification
that follows it happens very fast so that the file's `st_mtime`
timestamp does not change, after this sequence, the cached stat
information the index entry records still exactly match what you
would see in the filesystem, even though the file `foo` is now
different.
```

the guard (`read-cache.c`,
lines 362 to 375 of `v2.56.1`,
which is `is_racy_stat`):

```c
static int is_racy_stat(const struct index_state *istate,
			const struct stat_data *sd)
{
	return (istate->timestamp.sec &&
#ifdef USE_NSEC
		 /* nanosecond timestamped files can also be racy! */
		(istate->timestamp.sec < sd->sd_mtime.sec ||
		 (istate->timestamp.sec == sd->sd_mtime.sec &&
		  istate->timestamp.nsec <= sd->sd_mtime.nsec))
#else
		istate->timestamp.sec <= sd->sd_mtime.sec
#endif
		);
}
```

and the smudge that keeps the hole from moving
(`read-cache.c`,
lines 353 to 357 of `v2.56.1`),
which is also why an entry written without stat data is read:

```c
	/* Racily smudged entry? */
	if (!ce->ce_stat_data.sd_size) {
		if (!is_empty_blob_oid(&ce->oid, the_repository->hash_algo))
			changed |= DATA_CHANGED;
	}
```

So an entry whose recorded size is zero is always "changed",
and the reader that wants to know reads the file.
That is the path by which the wrapper's zero value costs the next command a hash.

The nanosecond branch is compiled only `#ifdef USE_NSEC`,
and the gate read's probe found the Git installed here comparing two change times 10 ms apart as equal
(`gate-read-of-2026-11-30-a-second-pass-read.md`,
probe 5),
so for this binary the comparison is to the second
and the racy rule is `istate->timestamp.sec <= sd->sd_mtime.sec`.
The wrapper's proof compares to the nanosecond,
which is stricter than this binary.

### The index's own timestamp

The timestamp the racy rule compares with is the index file's own modification time,
set when the index is read and again when it is written
(`read-cache.c`,
`istate->timestamp`).
An index file touched later than every entry it holds moves the racy window past all of them,
so nothing is hashed on doubt;
an index file written a moment after the entries it describes puts every one of them inside the window,
and every read of them hashes.
That is why the landing puts the live index's times back onto the copy after each write of it
(`src/native/index/index_reset_publish.rs`,
`publish_with`,
and `SPEC.md` on the copy's times),
and why a cheap form that writes stat data has to keep that discipline to help rather than to hide.

## What was measured

### The method

One release build of `main`
(`mise run //package/git-policy/cli:build`,
which is `cargo build --release --locked --offline --bins`),
at commit `c245963e4e`,
version `0.6.1-alpha.58`,
finished 2026-11-30T07:47:25-05:00,
run from the worktree of this branch.
The build kind is release everywhere in this section:
no figure below comes from a debug build.
The branch merged `origin/main` after the measurement,
and the three directories the landing's cost runs through
(`src/native/index/`,
`src/native/landing/`,
`src/native/repo_read/`) hold no difference between the measured commit and the merged tree,
so the figures describe the code the branch carries.

The measurement is a script of the run's own,
`landing-cost-beside-native-git.ts`,
kept with its output in the evidence folder.
It makes two throwaway repositories for each shape under the run's scratch folder,
one per arm,
both copied from one fixture,
with the run's own `HOME`,
`XDG_RUNTIME_DIR`,
`XDG_CACHE_HOME`,
`XDG_STATE_HOME`,
`XDG_CONFIG_HOME`,
`GIT_CONFIG_NOSYSTEM=1`,
and a `GIT_CONFIG_GLOBAL` that does not exist,
so neither Git nor the wrapper reaches this account's commit service or settings.
It keeps no session bus address in the environment of any Git process.
It starts the commit service itself,
as the package's binary tests and `native:perf` start one,
pointed at a socket in a runtime directory of the run's own,
and it checks with `git monochromatic-git-policy-cli service status` that the wrapper reaches that service.

For each pass it prepares **both** arms identically and outside the timer,
then times the wrapper's commit and native Git's commit of the same state,
alternating which side goes first by pass,
so that cache order cancels.
Each pass's figures are the whole command's wall clock,
measured around the process.
A pair is the wrapper's time minus native Git's,
and the ratio is the wrapper's time divided by native Git's.
`package/git-policy/cli/README.md`
("Latency requirements") holds every wrapper commit to a paired difference of at most `max(5,000 ms, 2 x native time)`,
which is the rule each shape's last figure tests.

The host was under other sessions' work throughout,
as `AGENTS.md` rule `NQH` expects:
the load average read 12.16 at 2026-11-30T07:42:03-05:00,
37.75 at 2026-11-30T07:48:40,
and 17.09 at 2026-11-30T08:21:14-05:00.
No run waited for a quiet machine,
and no load was made by this run.

### The three shapes

**Every `git commit -a` figure here comes from 8 passes of one shape**:
a repository whose fixture holds `a.txt`,
`many/f0.txt` of 34,603,008 bytes,
and `many/f1.txt` to `many/f4096.txt` of about twelve bytes each.
Each pass rewrote `many/f1.txt` to `many/f4096.txt` and committed them with `git commit -a`,
so the change list was 4,096 paths that nobody had staged.
The wrapper's arm carried its policy opt-outs
(`--no-enforce-only --no-enforce-bulk-add`),
which native Git has no words for;
the commit either arm made is the same commit.

The two arms,
each sorted on its own (milliseconds),
so a reader cannot pair one arm's time with the other's;
the paired differences below are computed pass by pass from the raw samples:

```text
native Git    294   329   389   413   799   931  1107  1631
the wrapper  3271  3293  3309  3883  3903  4198  4279  4442
```

- the paired difference:
  **2,340 to 3,890 ms**,
  median 3,053 ms.
  It is one wrapper commit against one native commit of the same state,
  both whole commands,
  so it holds the walk,
  the reset and the read,
  and every other step of both arms:
  it is not the cost of any one of them,
  and the landing's own `index_update_ms` below is the only share of it this round split off.
- the ratio:
  **2.72 to 11.25**,
  median 7.15.
- the rule:
  **inside it in 8 of 8 passes**.
- the landing's own `index_update_ms` from the service's answered line:
  2,445 to 3,285 ms.

**The staged shape**,
8 passes:
the same fixture,
`many/f0.txt` to `many/f4096.txt` all rewritten and staged with `git add --all` outside the timer,
then `git commit` with no `-a`,
which is the shape this page measured at 3.06 s before.

The two arms,
each sorted on its own (milliseconds),
so a reader cannot pair one arm's time with the other's;
the paired differences below are computed pass by pass from the raw samples:

```text
native Git     26    57    66    66   484   722   724  1287
the wrapper  2628  2833  2841  2953  3025  3054  3329  3466
```

- the paired difference:
  **2,111 to 2,987 ms**,
  median 2,588 ms.
- the ratio:
  **2.69 to 112.73**,
  median 24.57 (the largest ratio is a pass whose native arm took 26 ms).
- the rule:
  **inside it in 8 of 8 passes**.
- `index_update_ms`:
  2,240 to 2,864 ms.

**The record's shape**,
8 passes:
a fixture whose base commit holds `a.txt`,
`b.txt` and `c.txt` only,
and whose change list is built anew in every pass and staged before the timer:
4,196 new files under `many/`,
`c.txt` replaced by a directory holding `c.txt/inner.txt`,
`run.sh` at mode 100755,
a symbolic link `link`,
and the removal of `c.txt` itself.
The pass also writes a gitlink `sub` with `git update-index --add --cacheinfo`,
and the `git add --all` that follows removes it,
because no `sub` directory exists to hold it:
`git add --all` after such a `cacheinfo` leaves the index without a `sub` entry,
measured on plain Git 2.56.1
(`measured-2026-11-30-gitlink-probe.txt`),
and the counters agree,
`names=4200` against `tree_entries=4199`.
That is 4,200 changed paths,
past `MAX_CHANGES` (4,096),
so the wrapper builds the commit with real Git in a scratch repository
and the landing's change list is derived from the two trees.
The record's change list also held a name that is not UTF-8;
this host's filesystem refused to create one
(`EILSEQ` on open,
from the run's own attempt),
so this shape has none.

The two arms,
each sorted on its own (milliseconds),
so a reader cannot pair one arm's time with the other's;
the paired differences below are computed pass by pass from the raw samples:

```text
native Git     30    30    31    72    76   486   880  1538
the wrapper  3626  3713  4428  4562  5442  5638  6089  8475
```

- the paired difference:
  **3,025 to 7,595 ms**,
  median 4,754 ms.
- the ratio:
  **2.97 to 204.47**,
  median 54.95.
- the rule:
  **outside it in 4 of 8 passes**
  (5,413 against a bound of 5,000;
  6,059 against 5,000;
  7,595 against 5,000;
  5,152 against 5,000),
  inside it in the other four.
- `index_update_ms`:
  2,832 to 7,630 ms,
  so the landing is nearly the whole difference on this shape too.

The bound's floor is what these four pass over.
The shape is the one a person meets after an import or a merge that lands a vendor drop,
and the defect in the next section is what carries it past.

### Where the time goes

Three counts,
one landing each,
taken from the code with counters in a build of this run's own
that is not committed
(a `static` counter per step and one line on the service's standard error per landing;
the instrumented sources are kept with the output).

A release build of the same commit with counters measured,
for one landing of each shape:

- **`git commit -a`,
  4,096 names:**
  `tree_reads=8192`,
  `tree_parsed_entries=16,789,504`,
  the walk 2,517 ms,
  the reset after the walk 101 ms,
  `selected_calls=8,398,848`,
  `puts=4096`,
  and the proof's own line:
  `calls=4096 proved=4096 bytes=48045`.
- **the staged shape,
  4,097 names:**
  `tree_reads=8194`,
  `tree_parsed_entries=16,793,603`,
  the walk 2,478 ms,
  the reset 32 ms,
  `selected_calls=8,398,850`,
  `puts=0`,
  and no proof call at all.
- **the record's shape,
  4,200 names:**
  `tree_reads=8397`,
  `tree_parsed_entries=17,631,617`,
  the walk 3,417 ms,
  the reset 38 ms,
  `selected_calls=8,830,498`,
  `puts=0`,
  and no proof call at all.

So the read the issue is about is a small part of every shape measured here:
4,096 opens,
4,096 SHA-1s of twelve-byte files,
48,045 bytes in all,
inside 101 ms,
against a walk of 2,517 ms on the same landing.

### The walk, and the control that proves it is the walk

**What the walk did until 2026-12-01.**
`tree_entries_at`
(`src/native/index/index_reset_tree.rs`) called `entries_at` once for each name of the change list,
and each call started at the root tree and read and parsed every tree on the way down
(`entries_at`,
`entries_of`).
`ObjectDatabase::read` holds no cache
(`src/native/repo_read/repo_read_odb.rs`,
`read`),
and `parse_tree` builds a fresh `Vec<TreeEntry>` with two `Vec`s per entry
(`src/native/repo_read/repo_read_tree.rs`,
`parse_tree`).
A name under one directory of N entries therefore cost one read and one parse of that directory's whole tree,
and a change list of N such names cost N parses of N entries:
4,096 x 4,099 = 16.8 million entries parsed for the `-a` shape,
which is what the counters read.

**Why it was written that way.**
The function was made in `577a2be1ac` (2026-11-03T09:07:51-05:00) for the command a person types,
`git reset <commit> -- <paths>`,
whose own doc line states the assumption it was written under:
"walking down the named paths reads a few small trees instead of listing a whole checkout".
For a handful of pathspecs that is true,
and descending per name is the direct translation of what `git ls-tree <commit> -- <path>` answers.
The landing then hands the same function a change list,
one name per changed path
(`names_of`,
`IndexPaths::Derived` and `IndexPaths::Listed`),
which is the shape the function was not written for.

**What it does now.**
`tree_entries_at` sorts the names and drops the repeats,
then descends the commit's tree once.
`entries_below` answers every name that continues with one component from one read and one parse of that
component's tree:
`partition_point` finds the stretch of names that begins with the entry's name and a slash,
`binary_search` answers whether a name is exactly the entry's own path,
one `flatten_tree` answers a name that is a directory,
and the entry itself answers a name that is a file.
The answer is still sorted by path and de-duplicated,
so `reset_paths` and the attribute-directory read see what they saw before.
The walk holds one tree's parsed entries at a time on its descent,
beside the sorted name list and the answer,
so nothing grows with the count of trees or with the count of names beyond the list itself.
The mend is in the branch
`fix/git-policy-cli-issue-6744-a-landing-reads-the-commits-tree-once-and-not-once-for-every-changed-path`,
whose commits are `d226fd9250`,
`cca01cf8a5` and `f7f3c325ea`.

**The counters,
before and after,
in one round.**
Measured on 2026-12-01 on one rented `c3-16-flex` machine,
4 passes a shape,
the two builds alternating in the same round,
each landing's own counters on the service's standard error
(`SCRATCH-MEASURE`,
added to both builds for the measurement and never committed):

- `git commit -a`,
  4,096 names:
  before,
  `tree_reads=8192`,
  `tree_parsed_entries=16,789,504`,
  a walk of 6,064 to 6,185 ms,
  `index_update_ms` 6,198 to 6,328;
  after,
  `tree_reads=2`,
  `tree_parsed_entries=4,099`,
  a walk of 3 to 4 ms,
  `index_update_ms` 140 to 153.
- the staged shape,
  4,097 names:
  before,
  `tree_reads=8194`,
  `tree_parsed_entries=16,793,603`,
  a walk of 6,185 to 6,359 ms,
  `index_update_ms` 6,246 to 6,439;
  after,
  `tree_reads=2`,
  `tree_parsed_entries=4,099`,
  a walk of 3 ms,
  `index_update_ms` 63 to 67.
- the record's shape,
  4,200 names:
  before,
  `tree_reads=8397`,
  `tree_parsed_entries=17,631,617`,
  a walk of 6,427 to 6,584 ms,
  `index_update_ms` 6,491 to 6,648;
  after,
  `tree_reads=2`,
  `tree_parsed_entries=4,202`,
  a walk of 3 ms,
  `index_update_ms` 64 to 65.

The three before figures are the page's own,
8,192 and 8,194 and 8,397 reads and 16.8 million parsed entries,
reproduced on another machine,
whose walk is 6.1 to 6.6 seconds a landing against the 2,517 to 3,417 ms the host of 2026-11-30 measured.
The second read after the mend is the root tree and one tree below it,
which is the change list's own two directories,
and 4,099 or 4,202 entries parsed is those two trees once each.
As a ratio of one landing to the other in the same round,
the mended landing holds `.git/index.lock` 41.4 to 44.8 times less long on the `-a` shape,
95.2 to 100.0 times less long on the staged shape and 99.9 to 103.9 times less long on the record's shape,
and its walk is 1,546 to 2,054 times shorter on the `-a` shape and 2,062 to 2,195 times shorter on the other two.
The whole wrapped command falls from 7,936 to 8,123 ms to 1,901 to 2,006 ms on the `-a` shape,
so the paired difference against native Git falls inside the package's rule
(`package/git-policy/cli/README.md`,
"Latency requirements") in 4 of 4 passes on every shape,
where before the mend it was outside it in 12 of 12.

**The control.**
`one_landing_of_a_directorys_paths_reads_that_directorys_tree_once`
(`src/native/index/index_reset_file_tests.rs`) runs a landing whose change list names 34 paths in two directories,
compares it with `git reset` on a copy of the same repository,
and asserts the walk's own counts from a counter the code carries in a test build only
(`walk_work` in `index_reset_tree.rs`):
3 trees read and 42 entries parsed.
A walk that descends from the root for every name reads 68 trees there,
and the control was seen red against exactly that tree before it was seen green:
`the walk read 68 trees for 34 names`,
left 68,
right 3,
with the walk's body from before the mend and nothing else different,
while the same control passed on the branch's tree in the same run.

Its second cost is beside it:
`reset_paths`
(`src/native/index/index_reset.rs`) calls `selected` for every entry of the index,
which walks the change list and returns at the first name that matches
(`selected`),
so `selected_calls=8,398,848` is about half of the 4,098 entries times the 4,096 names of the `-a` shape,
and the page counts it as one scan of the index against the change list rather than as every entry against every name.

**The 2026-11-30 round's control,
kept as it was measured.**
As the control that the walk is what the time is made of,
the release of that day was built once with one change to the walk:
each directory's tree is parsed once per walk and kept in a `HashMap` keyed by its object name.
Every count of work stayed the same
(`puts`,
the proof's calls and bytes,
`selected_calls`),
and the parsing went away:
`tree_reads=2` and a walk of 599 ms for the `-a` shape,
623 ms for the staged shape.
The control did not remove the work the copy leaves:
the cached tree is cloned for every name
(`counters-and-a-cached-walk.patch.txt`,
`if let Some(known) = cache.get(tree) { return Some(known.clone()); }`),
and `entries_at` still scans the clone linearly,
which is why the walk only falls to 599 and 623 ms and not to nothing.
So what is left after this control is the per-name clone and scan,
which is of the same order as the parsing it removed,
and the rest of the commit,
which this round did not split further;
the counters put the scan alone at 28 to 38 ms a landing
(`reset_ms` on the three landings that write no entry).

The same uncommitted build,
timed the same way,
6 passes per shape:

- `git commit -a`:
  the paired difference **392 to 1,672 ms**,
  median 1,364 ms.
- the staged shape:
  **659 to 1,618 ms**,
  median 1,117 ms.
- the record's shape:
  **487 to 1,674 ms**,
  median 1,203 ms,
  and **inside the rule in 6 of 6 passes**.

So the counter's walk is 2,517,
2,478 and 3,417 ms of those three landings,
and the median paired difference falls by 1,689 ms on the `git commit -a` shape,
by 1,471 ms on the staged shape,
and by 3,551 ms on the record's shape,
when the parsing goes away.
What is left after the walk is the per-name clone and scan,
the rest of the commit and the proof,
and that was where the defect filed as issue 6744 stood between this landing and the rule's floor.
The counter's walk is one landing per shape,
so its 2,517,
2,478 and 3,417 ms have no spread of their own,
and the rule's verdicts below come from the 6 and 8 passes,
not from those single landings.
With the walk mended,
all three shapes are inside the rule in 4 of 4 passes each,
which the section "The counters,
before and after,
in one round" measures.

### What a plain `git status` reads after a landing

The question is what the stat data a landing records buys Git's own next command.
The second gate read inferred from the code that after a wrapped `git commit -a` it buys nothing,
and named the count that would settle it.

The method:
one release build of `main` in this branch's worktree
(`mise run //package/git-policy/cli:build`,
`0.6.1-alpha.58`,
finished 2026-11-30T10:16:20-05:00),
the script `landing-cost-beside-native-git.ts` with its `--probe-status` step,
kept with its output in the evidence folder,
and seven shapes in one round on a host whose load average read 11.56 at its start
(2026-11-30T14:03:37-05:00) and 8.87 at its end (2026-11-30T14:05:40-05:00).
Each pass prepares both arms outside the timer and times both commits,
and then the probe measures the repository the wrapped arm left,
in four arms that differ only in the index bytes and in the index file's own time:

- **recorded,
  own time**:
  the index the landing installed,
  with the time it installed;
- **recorded,
  time past**:
  the same index bytes,
  the file's modification time put five seconds past the entries;
- **zeroed,
  own time**:
  the same entries rewritten with `git ls-files --stage | git update-index --index-info`,
  which writes each as a new cache entry with no stat data,
  at the landing's own index time;
- **zeroed,
  time past**:
  the same zeroed index,
  its time five seconds past the entries.

Each arm runs a plain `git status --short` under `strace -f -y -e trace=openat,read`.
A count is the worktree files opened and the bytes read from them:
a directory,
an open that failed,
Git's own files and the libraries and configuration Git reads are excluded,
and the script's `--recount` prints the same numbers from a kept trace.

The control is the pair at a time past the entries.
The same recorded entries are then opened by nothing and the same zeroed entries are every one of them read,
on one worktree and one set of entries,
so the probe is shown able to see a difference before any "no difference" is believed.

The counts,
one pass per shape,
as `changed opens / all worktree opens` and bytes from the changed paths:

- **`git commit -a`,
  4,096 files of twelve bytes** (`recorded=4096`,
  `zeroed=0`):
  recorded at its own time **4,096 / 4,096** opens and 48,045 bytes;
  recorded at a time past the entries **0 / 0**;
  zeroed at its own time **4,096 / 4,098** opens and 48,045 bytes;
  zeroed at a time past the entries **4,096 / 4,098**.
- **the staged shape,
  4,097 files** (`recorded=4097`,
  `zeroed=0`):
  recorded own **0 / 0**;
  recorded past **0 / 0**;
  zeroed own **4,097 / 4,098**;
  zeroed past **4,097 / 4,098**.
- **the record's shape,
  4,199 paths** (`recorded=4199`,
  `zeroed=0`):
  recorded own **4,198 / 4,200**;
  recorded past **0 / 0**;
  zeroed own **4,198 / 4,200**;
  zeroed past **4,198 / 4,200**.
- **the cap shape,
  4,096 files of 8 KiB** (`recorded=4096`,
  `zeroed=0`):
  recorded own **4,096 / 4,097** opens and 33,554,432 bytes;
  recorded past **0 / 0**;
  zeroed own **4,096 / 4,097** and the same bytes;
  zeroed past **4,096 / 4,097**.
- **the past shape,
  8,192 files of 8 KiB** (`recorded=4096`,
  `zeroed=4096`):
  recorded own **8,192 / 8,193** opens and 67,108,864 bytes;
  recorded past **4,096 / 4,096** (the zeroed half only);
  zeroed own **8,192 / 8,193** and the same bytes;
  zeroed past **8,192 / 8,193**.

What the counts settle:

- **The proof's record does not spare a plain `git status` anything after a `git commit -a`.**
  On every `-a` shape the recorded arm opened and read every landed file,
  exactly as the zeroed arm did,
  and the control shows the same entries idle at a time past them.
  The reason is in the code:
  the copy is installed with the live index's older times
  (`index_reset_publish.rs`,
  `publish_with`,
  and `service_land_copy.rs`,
  `keep_the_live_times`),
  and Git reads an entry that is as new as the index file
  (`read-cache.c`,
  `is_racy_stat`).
- **The whole count it buys is the wrapper's own next commit's.**
  `matches_recorded` compares ten fields and applies no racy test,
  which is the benefit `SPEC.md` claims and the reason `SPEC.md` records the proof at all.
- **A shape where the landing writes nothing is not evidence either way.**
  On the two staged shapes the entries are the person's own staged ones,
  and they were trusted until a file was written in the index file's own second:
  the staged shape opened none of them and the record's shape opened all 4,198,
  which is the racy rule and not the landing.
  The zeroed arm opened every one on both.
- **Past the cap the record is what decides.**
  On the past shape the proof recorded 4,096 of 8,192 paths,
  and the plain status at a time past the entries read exactly the 4,096 it had zeroed,
  which is the measurable gain a carried record would have had for all 8,192.

#### What the proof's cap costs, measured

The two shapes with files of 8 KiB are the cap's measurement:

- at **4,096 files of 8 KiB**,
  which is 33,554,432 bytes and exactly `CONTENT_LIMIT`,
  the proof recorded all 4,096 and the next status read 32 MiB of them because the index file was older;
- at **8,192 files of 8 KiB**,
  which is twice the cap,
  the proof recorded exactly the first 4,096 and left 4,096 at the zero value,
  and the same status read those 4,096,
  the other half being idle at a time past the entries.
- two smaller shapes,
  of **one** file and of **2,048** files of 8 KiB,
  recorded 1 and 2,048,
  so the bound is a landing's budget and neither a file's size nor the shape.

The past shape's landing also shows what the walk costs at that size:
`index_update_ms` 8,808 and `lock_hold_ms` 8,812,
against 2,355 and 2,360 for the cap shape's 4,096 names.
Its bytes are the same 32 MiB the cap shape reads.

So the bytes a landing reads are 32 MiB whatever the change list holds,
and what grows with the change list is the number of paths the proof opens:
about 17 microseconds a path,
which the earlier round's counters measure at about 69 ms for 4,096 paths
and `SPEC.md` at 2.9 to 3.1 ms for 200.
This round does not time the byte axis against the path axis:
its landings' `index_update_ms` are one per shape on one host at load 8.87 to 11.56,
the walk is 2.3 to 8.8 s of them,
and a 10 to 20 ms difference between 48 KiB and 32 MiB of reading is below what one pass on that host can resolve.
What it measured instead is the bound's effect,
in the recorded and zeroed counts above.

One shape of this round first recorded nothing at all,
and the cause was not the cap:
its files did not end in a newline,
the wrapper's fixer added one,
and the commit then held 8,193 bytes while the worktree file the proof read still held 8,192,
so the proof refused every path and the next command read them all.
Measured on one such file
(`measured-2026-11-30-fix-rewrites-a-file-under-the-proof.json`),
and filed apart from this page as [issue 6788](https://github.com/Aquaticats/Monochromatic/issues/6788).
The fixtures behind the counts above end every file with a newline,
so no fixer touches them.

### What could not be measured

- A change list past `MAX_CHANGES` after the carrying was built
  (added 2026-12-02T05:49:48-05:00 for issue 6566).
  The measurement of 2026-12-01 covers change lists of 4,096 paths,
  which is `MAX_CHANGES` itself;
  the lists past it were timed before the carrying existed.
  What holds the change for them is a count of reads and not a time:
  the control `a_landing_of_many_paths_reads_no_file_for_the_ones_the_staging_index_vouches_for`.
- A real vendor drop.
  The proof's reading is capped at 32 MiB a landing and its cost is per path,
  so what a drop would add is paths and not bytes,
  and this round measured the cap with two shapes of the same file size (the section "What the proof's cap costs,
  measured") instead of making a drop.
  What that leaves open is the share of a realistic drop's files the proof refuses for another reason:
  a conversion rule,
  a carriage return,
  a symbolic link or a gitlink.
- A cold page cache.
  Every file was written seconds before its commit,
  so the proof's reads were warm,
  and no figure here says what a cold read would cost at the cap.
- The record's 33.5 s and 34.9 s themselves.
  The record's build was a debug build at a load average of 123 to 186,
  its scratch has expired,
  and this release build under a load average of 12 to 38 measured the same shape at 2.8 to 7.6 s of landing.
  What the record's figure is compatible with is the walk at debug speed under that load,
  which is inference from the counters,
  not a re-measurement of it.
- Whether a packed tree changes the walk.
  A pack read may cache differently from a loose read.
  The first round's fixtures set `maintenance.autoDetach false` and its `steps` show `git maintenance` runs of 360 to
  1,180 ms,
  so a repack during its run is possible and its claim that every object is loose is not shown.
  This round's fixtures disable automatic maintenance altogether (`gc.auto 0`,
  `maintenance.auto false`),
  so its objects stayed loose,
  and its figures say nothing about a packed tree either.
- What the private index the client stages `-a` into holds.
  Measured since the run of 2026-11-30,
  in the section "What a commit's staging index records,
  measured on both routes":
  4,096 of 4,096 changed paths carry stat data equal to the file's `lstat` in all ten fields,
  and 0 of 16 where a policy of the wrapper rewrote the file.
  What no run has measured is that share on a file system whose change time carries no nanoseconds,
  and on a realistic vendor drop.
  The 401 ms `git add` this page used to cite for it is withdrawn:
  no landing in the evidence folder carries a `git add` step,
  and the figure could not be traced to any file there.
- Whether the two staged shapes differ for a reason of their own.
  The 4,200-path shape was outside the rule in four of eight passes and the 4,097-path shape in none,
  so being past `MAX_CHANGES` does not decide it,
  and the rounds of this day that ran at load 174 to 336 were cut,
  while the round kept ran one pass per shape at load 8.87 to 11.56,
  which compares no two shapes either.
  A round that interleaves them on one host would settle it.
- A landing that falls to Git's own reset.
  All the landings in the folder stayed in process:
  no `steps` field holds a `git reset`,
  so the path that runs when a racy entry anywhere in the copy declines the update was not exercised this round or the
  one before it.
- How the shape behaves with `core.fsmonitor`,
  a sparse checkout or a split index,
  which the in-process update declines,
  and which the page says nothing else about.
- Whether a `git status` after a landing spares anything on another operating system.
  The in-process update is `cfg(target_os = "linux")` only
  (`service_land_follow.rs`),
  so on every other platform Git's own reset always runs and none of these figures applies.

## The carry's own read, measured for a commit of one path and for a commit of many

Recorded 2026-12-02T15:03:29-05:00 by the run of branch
`perf/git-policy-cli-the-landings-carry-of-stat-data-is-measured-for-a-commit-of-one-path-and-its-one-racy-test-is-stated`,
unapproved and non-final:
the owner declares completion.
It answers the Low finding that the carry reads,
checksums and parses the whole staging index inside the landing's index lock
and that no record measures what that costs a small commit.
Every file it used is in the evidence folder:
the three rounds' logs,
the harness,
the runner and the summary script.

### The method

- **One machine,
  the run's own**:
  one rented `c3-16-flex` machine,
  made and destroyed by the run,
  with nothing else of the run on it while a round ran.
- **One fixture of this repository's index size**:
  34,036 tracked files at this repository's own path depth and length,
  whose `.git/index` is 5,537,804 bytes against this repository's 5,223,496 bytes.
  Its base commit holds every file,
  and a second commit changes 4,096 of them,
  which is `MAX_CHANGES`.
- **Two arms of one build**,
  both the landing's own seam as the service calls it
  (`landing_reset_carrying`,
  which names the staging index,
  and `landing_reset`,
  which names none,
  in `src/native/index/index_reset_support_landing.rs`),
  each taking the live index's lock as the landing does.
  The arm without the carry is the control `a_landing_that_names_no_staging_index_keeps_the_proof`.
- **Passes alternate which arm goes first.**
  A pass copies the fixture twice,
  writes the landed bytes into both copies,
  ages them,
  stages them into an index of each copy's own,
  lets the copies settle for two seconds,
  and then times the two landings with a pause between them,
  because the copies write 34,036 files and that write can still be running under a timer.
- **Two shapes**:
  a change list of one path,
  and a change list of 4,096 paths.
- **What is timed**:
  the whole landing call in microseconds,
  the file content each arm read (`content_read`),
  and in the same pass the staging index's own read
  (`read_index`:
  the read,
  the checksum and the parse),
  which is the work the carry adds.
- **The harness** is `harness-appended-to-index_reset_worktree_stat_carried_tests.rs.txt`,
  one test appended to the crate's own controls file and never committed;
  `run-the-measurement-of-the-staging-index-read-on-the-rented-machine.sh` runs it
  and `summarize-the-staging-index-read.py` reads its lines out.
  The three rounds' logs are `measured-2026-12-02-staging-index-read-first-round.out`,
  `measured-2026-12-02-staging-index-read-second-round.out`
  and `measured-2026-12-02-staging-index-read-after-the-mend.out`;
  the second round is the one with the settle and the read-alone timing,
  and the third is the mended tree's.
  The repository's own linter reports three findings over these files,
  all of them `markdown/semantic-line-breaks-at-no-boundary` warnings on lines this run did not write;
  every line this run wrote is clean.
  Its `cargo fmt --check` prints nothing and the crate's clippy over the merged tree reports no finding.

### The readings

Round one,
24 passes of the one-path shape and 8 of the many-path shape
(each arm's figures sorted on their own,
so a reader cannot pair one arm's line with another's):

```text
one path     carried median 201.5 ms (57.6 to 682.0 ms)   proved median 175.6 ms (39.1 to 207.6 ms)
             paired difference -122.4 to +512.7 ms, median +23.0 ms; ratio 0.34 to 9.45, median 1.16
4,096 paths  carried median 353.1 ms (233.2 to 407.7 ms)  proved median 773.0 ms (716.5 to 836.3 ms)
             paired difference -575.1 to -308.8 ms, median -443.8 ms; ratio 0.29 to 0.57
the staging index's read alone: 14.5 to 21.6 ms, median 16.2 ms, 24 passes
```

Round two,
the same shapes with the settle:

```text
one path     carried median 203.2 ms (140.9 to 382.8 ms)  proved median 182.0 ms (43.5 to 290.6 ms)
             paired difference -148.6 to +339.4 ms, median +21.5 ms; ratio 0.49 to 8.81, median 1.12
4,096 paths  carried median 301.6 ms (232.2 to 354.9 ms)  proved median 798.4 ms (723.7 to 848.2 ms)
             paired difference -605.9 to -368.8 ms, median -511.4 ms; ratio 0.28 to 0.49
the staging index's read alone: 9.6 to 13.7 ms, median 9.9 ms, 24 passes
```

What the figures are,
and are not:

- The landing's own time cannot separate the effect this section is about:
  119 to 136 percent of its median within one arm,
  with paired differences whose ranges cross zero,
  because both arms rewrite and flush a 5.5 MiB index on the machine's loop-mounted btrfs image,
  and the service's own line for that flush reads 1 to 121 ms in the logs,
  which is most of the 180 ms a landing takes and most of the spread.
  The figures this section rests on are the two components timed on their own;
  the landing-level differences are reported beside them as what they are,
  and nothing here reads a difference of theirs as a measurement of the carry.
- The reading that resolves the finding is the staging index's own read,
  which measures exactly the work the carry adds:
  9.9 to 16.2 ms over the two rounds,
  24 passes each.
  For a change list of one path that read buys nothing:
  the wrapper's own `content_read` counter shows the carried arm reading no file and the proved arm one.
- What one path's proof costs is read from the many-path shape:
  the proof was 466.8 ms slower than the carry in round one,
  532.9 ms slower in round two
  and 358.0 ms slower in the round after the mend,
  over 4,096 paths,
  which is 88,
  114 and 130 microseconds a path.
- The rounds disagree on the read's own time:
  16.2 ms in the first round,
  9.9 ms in the second,
  and 9.3 ms in the round after the mend,
  because the later rounds time it after both landings have read the staging index,
  so its bytes are in the page cache;
  the first round's figure is closer to what a landing that reads it cold pays.

### The readings after the mend

The same shapes over the mended tree,
on the same machine,
24 passes of the one-path shape and 8 of the many-path shape:

```text
one path     carried median 183.7 ms (39.4 to 370.4 ms)   proved median 186.3 ms (39.1 to 264.2 ms)
             paired difference -147.3 to +331.3 ms, median +2.5 ms; ratio 0.21 to 9.47, median 1.01
4,096 paths  carried median 356.9 ms (232.2 to 406.6 ms)  proved median 742.3 ms (622.4 to 846.3 ms)
             paired difference -614.1 to -328.8 ms, median -358.0 ms; ratio 0.27 to 0.55
the staging index's read alone: 9.2 to 13.4 ms, median 9.3 ms, 24 passes
```

For one path the two arms are now the same work:
`content_read` counts one file for each of them,
and their medians differ by 2.5 ms inside a spread of 121 to 180 percent,
which is the landing's own noise.
Before the mend those two arms' medians differed by +21.5 and +23.0 ms,
which is that same cost seen through a noise that cannot resolve it.
For 4,096 paths the carry still pays for itself:
it reads no file and is 358.0 ms faster than the proof,
87 microseconds a path.
The read-alone line is the harness's own direct timing of `read_index`,
which the gate does not touch,
so it is the same 9.3 ms in both trees:
it is there to show what the carry no longer pays on a one-path landing.

### What it settled, and what was done

The two components put the point where the read pays for itself:
the staging index's read costs 9.3 to 16.2 ms whatever the change list's length,
and one path's proof costs 88 to 130 microseconds,
so the read pays for itself at 76 to 142 paths in the three rounds
(9.9 ms against 130 microseconds is 76,
16.2 ms against 88 is 184,
and each round's own pair gives 142,
76 and 106),
which is one path for every 239 to 448 entries of an index of 34,036.
The landing reads the staging index only when the change list holds one path
for every `INDEX_ENTRIES_PER_PROVEN_PATH` entries of the index being written,
which is 128.
That is below the lowest of those shares,
so the read starts later than any of those equal points:
a change list of 127 paths names the index only for an index of at most 16,256 entries,
one of 128 paths for at most 16,384,
and one of 129 paths for at most 16,512,
and for an index of this repository's 34,036 entries the first list that names it is 266 paths.
What that delay costs is small and it is the safe side:
at 265 paths the carry would have saved 23.3 ms of a proof against a 16.2 ms read,
so a change list the gate leaves to the proof pays at most about 7 ms more than the carry would have.
The share is a share rather than a count because the read is paid per entry of the index
and the saving per path of the change list.
The constant is written beside the measurement in `index_reset_worktree_stat_carried.rs`.
The controls hold both of its sides over one index of 480 entries,
where the figure is four paths:
`a_change_list_short_of_the_figure_proves_and_one_at_it_carries` lands three paths and proves all three,
then four and carries all four without reading a file,
and `a_landing_of_many_paths_reads_no_file_for_the_ones_the_staging_index_vouches_for` keeps its
count of the read the carry spares.
The first of those was shown red with the gate removed at the share that ships:
over a tree whose gate is `let carried_from: Option<&Path> = staging;` it failed 1 of 2,
`left: 0`,
`right: 3` on "a change list short of the figure proves every path it writes",
while the many-path control passed in the same run
(`measured-2026-12-02-the-figure-control-red-at-128.out`).
`SPEC.md` states the gate beside the conditions a carried record is asked for.

What the figure does not settle:

- The share is measured on one machine and one mix of file sizes.
  A workload that proves larger files spends more a path and reaches its own equal point at fewer paths,
  so this share keeps the proof longer than such a workload needs.
- The carry also reads the staged entries into a list of their own,
  which was not timed apart from the read:
  the landing-level medians of 21.5 and 23.0 ms are that list and the read together,
  and the read alone,
  9.3 to 16.2 ms,
  is the part a share of the index explains.
  Both are paid when the gate opens and neither when it does not,
  but the share is measured on the read,
  and the projection from 34,036 entries to an index of another size holds for the read and not for the list.
- One path's proof cost 88 to 130 microseconds across the three rounds,
  and the read 9.3 to 16.2 ms,
  which moves the equal point between 76 and 142 paths a round,
  or 184 at the widest mix of the two;
  the share stands below all of those,
  so the gate opens later than any reading of it,
  and by up to about 7 ms of proof a landing between 143 and 265 paths.
- The landing-level arms are the reason this section rests on the two components and not on their difference:
  a difference of 10 to 20 ms is inside their spread on this machine.
- Not measured here:
  a file system whose flushes are cheap,
  where the landing's own noise would be smaller and the read's share larger.


## What a commit's staging index records, measured on both routes

Recorded 2026-11-30T20:02:43-05:00 by the run of
`docs/planning-the-landings-index-page-measures-whether-the-staged-entries-carry-and-is-corrected-before-its-question`.

The first option below carries the stat data a commit's own staging index recorded,
instead of reading and hashing each written file a second time.
What it can carry is exactly the share of the commit's paths whose staging entry
equals the file's `lstat` in every field Git records,
so that share decides whether the option is the smaller read or nothing at all.
Earlier versions of this page called it open;
the gate read of the six saved questions of 2026-11-30 named it as the premise the ranking rests on,
and the run of 2026-11-30 measured it.

### The method

The script `index-stat-carry-per-route.ts`,
kept with its five runs in the evidence folder,
and the command lines in `measured-2026-11-30-index-stat-carry-command-lines.txt`.
The wrapper is the installed one,
`0.6.1-alpha.57`,
and native Git is `/usr/bin/git` at `2.56.1`,
which is the binary the wrapper runs;
no crate of the wrapper was built and no source file of it was changed.
Every run made its own throwaway repository under the run's scratch folder,
with its own `HOME` and `XDG_*` directories,
a `GIT_CONFIG_GLOBAL` that does not exist,
and a commit service started by the script on a socket of the run's own,
so no command reached this account's service,
settings or session bus.

A staging index lives in the attempt's scratch tree,
`<common-dir>/monochromatic-git-policy-cli-scratch/.../commit.index`,
and the service removes that tree once the landing is over.
So the script polls the repository's wrapper directories every five milliseconds
and copies every version of every index file it finds,
and the comparison uses the last version of `commit.index` the poller kept.
That is the file the wrapper staged the selection into and the index real Git committed from.

The comparison reads the index's own bytes,
not a Git listing,
and takes each entry's ten recorded fields beside the file's `lstat`:
the change time's second and nanosecond,
the modification time's second and nanosecond,
the device,
the inode,
the mode,
the user,
the group and the size.
The mode is compared with the mode Git records for what stands at the path,
and the device and inode are compared as 32 bits,
which is what the index format holds.
The installed Git records the nanoseconds:
a plain `git add` of three files gives `ctime: 1796086837:155898517`,
the same nanoseconds `lstat` reports,
so a comparison that ignores them would not be tighter than Git's own.

### The five routes

- **`a`,
  one wrapped `git commit --all` of 4,096 rewritten paths nobody had staged**:
  the staging index holds 4,097 entries,
  and **4,096 of 4,096** changed paths carry stat data equal to the file's `lstat` in all ten fields,
  none carries the zero value and none is missing.
  The landed live index recorded 4,096.
- **`amend`,
  one wrapped `git commit --amend` of 4,096 paths staged with native `git add --all`**:
  **4,096 of 4,096** match,
  none zeroed,
  and the landed index recorded 4,096.
  The captures show the file through the commit:
  the copy of the live index is 327,808 bytes,
  which is the size of the index the person's own `git add --all` left,
  and the same file is 327,852 bytes after real Git's commit.
  That the 44 extra bytes are the tree cache is read from the index format
  and from what Git writes after a commit (`builtin/commit.c`,
  `prepare_to_commit`,
  whose `cache_tree_update` runs before `write_locked_index`);
  the capture does not decode the extension.
- **`merge-commit`,
  one wrapped `git commit` that concludes a merge of 4,096 paths**:
  **4,096 of 4,096** match,
  none zeroed,
  and the landed index recorded 4,096.
  The staging index is byte-identical to the live index the merge left,
  because the merge's own carry refreshes the index after it writes the files
  (`git update-index -q --refresh`,
  `src/native/merge/merge_isolation_carry_writes.rs`),
  which reads and hashes every file it wrote.
- **`a-fixer`,
  16 paths,
  the same `--all` commit with files the wrapper's formatter rewrites**:
  **0 of 16** match and **16 carry no stat data at all**,
  and the landed index recorded 0 and left 16 at the zero value.
  The reasons are in the captures:
  as the formatter rewrites each file,
  the private index is rewritten too and that path's stat data goes to zero,
  so the versions hold 0,
  1,
  3,
  4,
  6,
  7,
  9,
  11,
  12,
  14 and 16 zeroed entries of the 17 as the rewrite proceeds.
  This is the shape of [issue 6788](https://github.com/Aquaticats/Monochromatic/issues/6788).
- **`merge`,
  one wrapped `git merge --no-ff`**:
  **no staging index exists at all**.
  The service's log holds its start,
  its ready line and its exit and no answered request,
  and the command made a merge commit with two parents in one landing-free step.
  A `git merge` therefore carries nothing,
  because no landing runs for it.

### The control proved the comparison can see a difference

After every landed route's comparison,
the script edited one file of the 4,096 and compared again:
**4,095 matched and 1 differed** each time,
and the differing path was the edited one,
with its size,
its change time and its modification time unlike the entry's.
The `a-fixer` route's control still showed all 16 differing.
So an "every one of them matches" above is a count of a comparison shown able to say otherwise,
and not a comparison that would answer the same whatever the index held.

### What the counts settle, and what they do not

The premise holds on both routes the first option would carry from,
for the paths whose bytes the commit committed as the worktree holds them:
4,096 of 4,096 after a `git commit --all`,
4,096 of 4,096 after an amend,
and 4,096 of 4,096 after a commit that concludes a merge.
It fails exactly where a policy of the wrapper rewrote a file during the commit,
because the commit's bytes are then not the file's bytes:
0 of 16 there.
And a `git merge` is not a route this option has anything to carry from,
because the landing never sees it.

What these counts do not settle:

- A file system whose change time carries no nanoseconds.
  The fifth condition of the carried entry exists for it,
  and this host's file system carries them,
  so that arm was not measured.
- The share on a realistic vendor drop,
  where a carriage return,
  a conversion rule or a symbolic link joins the formatter as a reason a path cannot be carried.
  The `a-fixer` route measures the formatter's own share on one shape and no others.
- A cold page cache for the reads both options pay.
- The 4,200-path shape past `MAX_CHANGES`,
  whose landing also derives its paths.
  The amend measures that arm of `names_of` (`IndexPaths::Derived`) and not that shape.
- A replay whose landed blob for a path differs from the staged one.
  There the object-name condition refuses the path before the `lstat` test is ever asked,
  which is the option's own design and not a count.

## The defect the first round filed, and the mend of the walk

[Issue 6744](https://github.com/Aquaticats/Monochromatic/issues/6744) holds the walk and the scan,
with the counts above.
It is a defect in code the project controls,
not a decision for the owner,
so it is filed and not asked.
The walk is mended in the branch of 2026-12-01,
and the scan is mended in the branch of 2026-12-01 that filed it as issue 6831:
`reset_paths` now calls `selected_paths` once,
and that call reads the entries and the names in one pass
(`package/git-policy/cli/src/native/index/index_reset_selection.rs`),
which took the scan from 8,398,848 questions to 8,193 on the `-a` shape
and its own time to 0.0033 to 0.0056 of the build it replaces,
measured on one machine with the two builds alternating in one round
(`doc/planning/cli-git-landing-selects-its-entries-in-one-pass-and-the-control-that-counts-it.md`).
That round's page also says what it could not measure:
a change list ten times as long is refused before the scan by `walk_pair`,
so issue 6831's first done-sentence is open.
The issue stays open until the owner declares it done,
whose conditions are the walk's counts and the scan's,
and this page records the walk's half as met,
and the scan's half as mended with its measurement and its open sentence.

The questions below stand apart from it.
The option they weigh changes what a landing **writes** for a path it has not read,
which moves the proof's read;
the defect changes what the landing **works out** before it writes anything,
which is where most of the measured time goes.
An answer to the questions does not repair the defect,
and a repair of the defect does not decide the questions:
with the walk made cheap the record's shape still spends 786 to 943 ms of `index_update_ms`,
and the proof's read is still there for the shapes that write entries.

## The options

Six forms a landing could take,
each designed until its problems show,
plus one form that was designed and rejected.

### Option A: keep the proof, read and hash every path the reset writes

#### What it does

Nothing changes.
The reset writes the commit's entries,
and each one carries the file's stat data only after the five-condition proof read and hashed that file.

#### Pros

- Nothing about a person's edit can be hidden:
  the stat data written is the stat data of the inode whose bytes were hashed,
  and an entry that cannot prove that keeps the zero value,
  which every reader must hash.
- The wrapper's own next commit finds the entries clean and starts no Git for them
  (`SPEC.md`,
  "The next commit's staleness question finds the recorded entries clean and starts no Git for them",
  and `matches_recorded` in `commit_index_stat_staleness_worktree_file.rs`,
  which compares ten fields and applies no racy test).
  A plain `git status` gains nothing after a `git commit -a`,
  which this page measured:
  the copy is installed with the live index's older times,
  so every entry the proof recorded is racily clean to Git and every such status hashes it anyway
  (the section "What a plain `git status` reads after a landing").
- The differential controls compare the installed index against Git's own `git reset` entry by entry,
  and hold the two equal in everything but the stat data of the entries the landing records
  (`index_reset_file_tests.rs`,
  `without_stat_data` and `same_as_git_but_for_the_recorded_stat_data`),
  which is this form.

#### Cons

- The landing pays one open,
  one read and one hash of every written path inside Git's `index.lock`,
  about 17 microseconds a path,
  measured at about 69 ms for 4,096 paths
  (101 ms of reset with `puts=4096` against 32 ms with `puts=0` and the same names)
  and at 2.9 to 3.1 ms for 200 paths in `SPEC.md`.
  On the measured `-a` shape the whole reset was 101 ms,
  and the proof was about 69 ms of it.
- What it reads is capped,
  so the bytes are not a second price of the same order.
  Every byte is charged against `CONTENT_LIMIT`,
  32 MiB for a whole landing,
  which `SPEC.md` measures at 10 to 20 ms of SHA-1 on this host;
  a vendor drop of a thousand files at a megabyte each therefore pays 1,000 opens and 1,000 hashes
  and 32 MiB of reading,
  not a gigabyte of reading.
- The bytes are read twice per changed path when the wrapper staged them itself,
  once for the object name and once for the proof.
- The paths it cannot prove keep the zero value and are hashed by the next command that asks:
  a file past what is left of the 32 MiB,
  a symbolic link,
  a gitlink,
  a file whose attribute rules convert its bytes,
  and a file whose change time carries no nanoseconds.
  On the measured shape past the bound the next plain status read 4,096 such files.

#### At the terminal

The person runs the commit,
and the shell returns when the last written file has been read and hashed.

```text
# the person's terminal, with the measurement above
$ git commit -a -m "edit four thousand files"
 4096 files changed, 4096 insertions(+), 4096 deletions(-)
# the landing's reset took 101 ms, of which about 69 ms is the proof's 4,096 opens and hashes
# the next git status hashes the same 4,096 files again, because the index file is older than them
```

Afterwards,
for a path whose bytes the proof hashed,
`git status --short` prints nothing and `git diff` is empty,
because the entry records the stat data of the file that was hashed.
For a path the proof refused
(a file past the read bound,
a link,
a gitlink,
a file that changed while read,
an attribute conversion),
the entry keeps the zero value,
`git status --short` hashes the file,
and it prints nothing when the bytes still equal the commit's,
or ` M` when the person edited it again.

### Option B: keep the live index's stat data where the blob already matches

This is the form the issue names,
and it is listed here because the owner will ask about it.

#### What it does

The landing would keep an entry's stat data where the copy's object name and mode already equal the commit's,
and refuse to read that file.

#### Pros

- It states the rule native Git applies everywhere,
  so a reader of the code can check it against Git's documented behaviour.
- It costs no new field on the wire and no change to the journal record.

#### Cons

- The code already does exactly this,
  one line before the write
  (`src/native/index/index_reset.rs`,
  `reset_paths`,
  the `same` test):
  where the blob and mode agree the reset continues and never asks for stat data.
  The staged shape measured `puts=0` on 4,097 paths for that reason.
- Where the blob differs,
  which is the only case that writes today,
  the live index's stat data describes the **old** bytes,
  so keeping it would leave the entry stale and make the next command hash the file anyway.
  The form therefore changes no landing's cost.

#### At the terminal

Nothing a person could see:
the same commit,
the same duration,
the same index.

```text
# the person's terminal, with the measurement above
$ git commit -m "everything already staged"
# the landing writes no entry: 4,097 names, puts=0
```

### Option C: carry the stat data of the commit's own staging index

#### What it does

The index the commit was staged through already holds,
for every changed path,
the object name **and** the stat data of the file whose bytes it hashed.
For the wrapper's own route that is the private commit index the preparation staged the selection into
(`commit.index` in the attempt's scratch tree),
and for a commit real Git built and the service landed it is the same file:
the copy of the live index the person's own `git add` wrote,
which real Git's `git commit` then wrote again.
There is no such index for a `git merge`,
which makes its own commit with `git commit-tree` and never reaches the service.
The landing would take the stat data from that index instead of proving the file again.

How much of a commit's change list that index actually describes is measured,
for the `-a` route and for two shapes real Git builds,
in the section "What a commit's staging index records,
measured on both routes":
4,096 of 4,096 paths on each of them,
and 0 of 16 where a policy of the wrapper rewrote the file during the commit.

It would write that stat data only where all of these hold:

- the staging index's object name for the path equals the landed commit's for that path
  (Git's own condition,
  from `git-read-tree(1)`,
  "Single Tree Merge":
  the contents of the path match the tree being read),
- the file's `lstat` now reports exactly the nine fields the staging entry recorded
  (size,
  modification and change times to the nanosecond,
  device,
  inode,
  mode,
  user,
  group,
  and the change time's own second),
  which is the wrapper's own addition:
  Git's single tree merge does not compare the index's stat with the file,
  and this makes carrying stricter than Git's rule rather than identical to it,
  and
- the file's change time carries nanoseconds,
  the proof's own fifth condition
  (`stamp_proves_one_version` in `index_reset_worktree_stat_proofs.rs`),
  because a same-size rewrite whose modification time is put back inside the recorded second leaves every one of the
  nine fields equal on a file system that stores whole seconds.
  Without that condition carrying would be weaker than the proof it replaces on those file systems,
  and the wrapper's own staleness walk,
  which applies no racy test,
  would read the entry as clean too.

Reading that index is a cost the option pays whatever the change list holds,
so the landing names it only when the change list holds one path
for every `INDEX_ENTRIES_PER_PROVEN_PATH` entries of the index being written,
which is 160 since 2026-12-02,
and starts the read at 213 paths for an index of this repository's size;
the section "The carry's own read,
measured for a commit of one path and for a commit of many" holds the measurement.

Every other path keeps the all-zero value.

What that can and cannot hide from `git status`:

- It cannot hide an edit the person made after the stat data was taken:
  such an edit moves the size,
  or a time,
  and the `lstat` test refuses it,
  so the entry gets zeros and `git status` hashes the file.
- It cannot hide a path where the landed commit holds other bytes than the staging index did:
  the object-name condition refuses it.
  Without that condition it could,
  and that is the case a replay produces:
  when the branch moved while the commit was prepared,
  the service replays the captured change onto the branch as it is now
  (`SPEC.md`,
  the retry paragraph,
  and `src/native/landing/service_replay_the_captured_change.rs`,
  `retry_of`),
  and where landed history and the captured change both touched a path,
  the landed blob is a merge result while the private index still holds the captured blob
  (`doc/decision/cli-git-concurrent-commits.md`,
  "Serial landing").
- It can neither hide nor spare anything on a build whose comparison is to the second,
  which is what the Git installed here does
  (`read-cache.c`,
  `is_racy_stat`,
  and the gate read's probe 5):
  the entry a landing records is as new as the installed index file,
  so Git hashes the file on its next command whatever the entry holds.
  That is a property of the installation and not of this option,
  and it is why the next-command gain below is the wrapper's own commit's and not `git status`'s.
- What a person can see after the landing is the same under this option and under today's proof,
  which this page measured:
  both leave a plain `git status` hashing every landed path after a `git commit -a`.

#### Pros

- A written path costs one `lstat` and no read,
  and what it saves is one open,
  one read and one hash a path:
  about 69 ms of a reset on 4,096 paths,
  and at most 32 MiB of reading.
  The premise this needs was measured and holds:
  4,096 of 4,096 paths of the `-a` route,
  and of an amend and of a commit that concludes a merge,
  carry a staging entry equal to the file's `lstat` in all ten fields.
  The saving grows in proportion as the walk of issue 6744 is repaired:
  on this round's `git commit --all` of 4,096 paths the landing held the index lock 2,840 ms
  and its index update measures 2,836 ms
  (the run kept in `measured-2026-11-30-index-stat-carry-route-a-commit-all.out`),
  the walk is 2,517 ms of such an update and the reset loop 101 ms by the earlier round's counters,
  so the proof's 69 ms is a fortieth of the lock today and most of the reset would be left to it were the walk gone.
- It records the entries for the paths today's proof refuses past `CONTENT_LIMIT`,
  which is what it buys beyond the proof and where the proof's cap first binds:
  on the measured shape of 8,192 files of 8 KiB the proof recorded the first 4,096 and left 4,096 at the zero value,
  and a plain `git status` then read those 4,096 files,
  32 MiB of bytes.
  A carried record would have had the staging index's stat data for all 8,192,
  which is the one measured gain the proof cannot reach at all.
- The entries stay clean for the wrapper's own next commit,
  which is the property `SPEC.md` buys with the proof
  ("starts no Git for them").
- Git has the same rule for its own single tree merge,
  applied to a memory the wrapper already has,
  with the `lstat` test of its own that Git does not make.

#### Cons

- The journal record carries no stat data and no name of the staging index
  (`src/native/service/service_journal_intent_text_and_parse.rs`,
  the `Intent` record),
  so the form needs either a new field on the wire and in the journal,
  or the staging index left where a restart can read it.
  That is a protocol change,
  with the release-to-release story a protocol change always needs.
- It amends a recorded design line.
  `doc/planning/cli-git-main-commit-within-native-plus-five.md` says the entries come from the commit's tree:

  > not from stat data the capture took:
  > the capture holds none,
  > the journaled intent holds only the paths
  > (so a restarted service finishes the same update),

  This option reverses that sentence for the shapes that have a staging index.
  A restarted landing has none once the client's tree is removed.
- Two shapes have no staging index to copy from:
  a request from an older release,
  and the reconciliation's own index update.
  Both keep today's proof or the zero value,
  so two paths through the landing exist.
- The racy rule is applied once,
  against the copy's own time,
  and not a second time against the staging index's own time,
  because the staging index carries the live index's times
  (`package/git-policy/cli/src/native/commit/commit_index_bytes.rs`,
  `write_index_bytes`),
  so a test against that date would refuse every file the person edited since their last `git add`
  and the carry would reach almost nothing.
  What the one application leaves uncovered is the wrapper's own staleness question,
  `matches_recorded` in `commit_index_stat_staleness_worktree_file.rs`,
  which applies no racy test,
  so a same-size rewrite inside one timestamp tick reads there as no change;
  Git's own commit tests each entry against the installed index's date,
  and that is the backstop.
- The differential controls against `git reset` would have to be stated again:
  the installed index already differs from Git's by carrying stat data,
  and this widens which entries differ.

#### At the terminal

The example is the shape where this option changes something:
the commit whose paths were not already in the person's index.

```text
# the person's terminal, with the measurement above
$ git commit -a -m "edit four thousand files"
 4096 files changed, 4096 insertions(+), 4096 deletions(-)
# today: the landing's reset takes 101 ms, about 69 ms of it opening, reading and hashing 4,096 files
# with carrying: 4,096 lstat calls and no read, because the staging index already hashed every one of them
# either way the next git status hashes the same 4,096 files, because the index file is older than them
```

The person's next `git status` prints nothing in both arms,
and a file the person edited again after the commit was staged differs in `lstat`,
gets the zero value,
and prints ` M` for that path.

### Option D: write the zero value and let the next command pay

#### What it does

The landing writes the commit's entries with all-zero stat data,
exactly as `git reset --no-refresh` writes them,
and the proof is dropped.

#### Pros

- The landing holds the lock for the index write alone and reads nothing.
- Nothing can be hidden,
  not even by a proof that is wrong:
  an entry with a zero size is "changed" to every reader
  (`read-cache.c`,
  lines 353 to 357),
  so the next command hashes the file.
- It is one behaviour instead of two,
  and it is what Git's own `--no-refresh` does.

#### Cons

- The wrapper's own next commit pays one hash a path,
  and native Git's next command pays a Git start and a hash a path,
  which is the cost `SPEC.md` names in its paragraph on the next commit's staleness question.
- A plain `git status` pays the same either way after a `git commit -a`,
  which this page measured:
  the entries a landing writes are as new as the installed index file,
  so Git hashed all 4,096 of them under today's proof as well.
  Where zeros do cost a person a second wait is a landed file *older* than the live index,
  which happens when the person staged something else after editing it;
  today's proof spares the wrapper's own next commit that read,
  and zeros do not.
- This option reverses the stat-data rule of the specification,
  which is the specification's own recorded trade,
  and it is the form question 2 of the gate read's second finding argued against keeping as a question.
- The two index bytes the differential controls compare would change for every path a landing writes,
  so every control that asserts on stat data has to be restated,
  and that is also the one place zeros simplify the controls:
  the installed index becomes byte-equal to Git's own `git reset` output again,
  and the normalising helper that compares the two but for the recorded stat data is no longer needed.

#### At the terminal

The commit returns quickly and the person's next command is the slow one.

```text
# the person's terminal, with the measurement above
$ git commit -a -m "import"
# returns after the index write and no read at all
$ git status --short
# and this now hashes each landed file before it prints a clean line
```

### Option E: write the zero value, then refresh through Git after the lock is released

#### What it does

The landing writes zeros,
installs the index,
releases the lock,
and then asks `git update-index --refresh` for the whole index in the service,
after the person already has the answer.
Git's own `git reset` does this inside its own command
(`builtin/reset.c`,
the refresh and the advice after it).

#### Pros

- The lock is held for the index write alone,
  so another client's commit does not wait behind the reads.
- The refresh is Git's own code and Git's own rule,
  so nothing about which entry keeps what stat data is decided here.
- A crash after the installation leaves an index every reader can use.

#### Cons

- The work is not saved,
  only moved:
  the refresh hashes every path the reset wrote,
  because a written entry has no stat data to compare,
  so the total cost is at least Option A's.
  A refresh through Git under the lock is paid today only when the in-process staleness question finds something stale
  (`refresh_stat_data_when_stale` in `commit_index_stat_refresh.rs` returns `StatRefresh::NotNeeded` when it finds
  nothing),
  and it covers the entries outside the change list only
  (`src/native/landing/service_land_follow.rs`,
  `keep_the_stat_data`),
  so what is new here is a refresh of the landed paths,
  after the lock,
  which the landings this page measured never ran.
- A second writer of the live index,
  after the lock is gone,
  races whatever the person stages next,
  and needs the lock again to write,
  which is a new ordering problem in a place the package has spent controls on
  (`doc/troubleshooting/git-policy-cli-landing-controls-wait-on-order-not-time.md` is the file for the last one).
- The service's timing record would carry a phase no client waits for,
  and the next command may still find zeros if it arrives before the refresh.

#### At the terminal

The commit returns before the files are hashed,
and the wait for those files moves to whichever command comes next.

```text
# the person's terminal, with the measurement above
$ git commit -a -m "import"
# returns once the index is installed and the lock is released
$ git status --short
# clean, and fast, if the service has finished its refresh; the same hashes as Option A if it has not
```

### Option F: a flag that picks between the proof and the zero value for one commit

#### What it does

The landing's behaviour becomes a choice:
today's proof by default,
and one option (`--no-landing-refresh`,
or a `core.` setting) that lands with zeros for a commit a person knows is a vendor drop.

#### Pros

- The person who meets the cost can decide when to pay it,
  and the person who does not is unaffected.
- The default keeps every control and every differential comparison as they stand.

#### Cons

- It delivers today's behaviour plus a flag,
  so it removes no read for anyone who does not know the flag exists.
- The wrapper's own behaviour then depends on an option native Git has no equivalent of,
  and the flag needs its own documentation,
  controls and a story for a service of another release.

#### At the terminal

The person who knows the flag saves the landing's read;
everyone else waits as today.

```text
# the person's terminal, with the measurement above
$ git commit -a --no-landing-refresh -m "import"
# returns after the index write, with no read of the landed paths,
# and the next command hashes every one of them
```

### A form designed and rejected: record the stat data without proving the bytes

Record the file's `lstat` fields for a written entry without hashing the bytes,
guarded only by the racy rule and by the inode's own change time.
This is the cheapest form of all,
one `lstat` a path with no memory to carry,
and it is rejected:

- for an entry the reset writes,
  the bytes the entry records came from staging that happened earlier,
  and nothing in the landing knows the stat data those bytes were read at,
  so any rewrite between the staging and the landing that kept the size and the modification time
  leaves the entry looking clean,
  which is the one outcome the whole proof exists to prevent;
- the racy rule narrows that window to the index's own second,
  and `core.trustctime=false`
  or a file system with coarse times widens it again
  (`statinfo.c`,
  `match_stat_data`);
- the wrapper's own staleness question trusts the same fields,
  so a wrong record would hide the edit from the next commit as well as from `git status`.

## Ranking

Ranked by what each form delivers for a person whose edit must never be hidden from the next commit,
and for a landing of thousands of paths.
Effort to build is a cost to state,
not a reason to rank a form lower,
and none of the reasons below is a price.

The three things this ranking weighs are the ones the measurements of 2026-11-30 bear out,
not the ones this page carried before them:

- the proof's own read is one open,
  one read and one hash a written path,
  about 17 microseconds a path and about 69 ms for 4,096 of them,
  with at most 32 MiB of reading a landing and 10 to 20 ms of SHA-1 for that;
- what a recorded entry spares is the wrapper's own next commit's Git start and hash,
  and not a plain `git status`'s:
  after a `git commit -a` the installed index is older than every landed file,
  so Git hashes every landed file under zeros and under the proof alike;
- what a commit's own staging index carries,
  which is the premise carrying needs,
  was measured on both routes and holds:
  4,096 of 4,096 changed paths on the `-a` route,
  on an amend and on a commit that concludes a merge,
  and 0 of 16 where a policy of the wrapper rewrote the file.
  A `git merge` carries nothing because no landing runs for it.

Ranking:
C > A > D > E > F > B.

- **C over A**:
  both leave the wrapper's own next commit clean entries,
  and C reaches them with one `lstat` a path where A opens,
  reads and hashes every written file.
  C can carry on 4,096 of 4,096 paths of both measured routes,
  and on none of the 16 a formatter rewrote
  (the section "What a commit's staging index records,
  measured on both routes");
  a path C cannot carry keeps the zero value,
  which is what A writes for a path it cannot prove.
  A's price is bounded on the byte axis and grows on the path axis:
  about 17 microseconds a written path,
  and at most 32 MiB of reading,
  which the specification measures at 10 to 20 ms of SHA-1.
  What C adds beyond that saving is the paths the proof's cap refuses:
  on the measured shape of 8,192 files of 8 KiB the proof recorded 4,096 and left 4,096 at the zero value,
  and a plain `git status` read those 4,096 files,
  where a carried record would have described all 8,192.
  C's price is a field on the wire and in the journal,
  a fifth condition to apply to carried entries,
  and no help at all where no staging index exists.
- **A over D**:
  A leaves the wrapper's own next commit nothing to read,
  and D hands it one hash a path plus one Git start,
  which is the trade `SPEC.md` records.
  For a plain `git status` the two are equal after a `git commit -a`,
  which this page measured,
  so D's price is real for the wrapper's next commit and nil for Git's next command.
- **D over E**:
  both write zeros and let the next command hash,
  and E adds a second writer of the live index after the lock is released and a phase no client waits for,
  so E buys the same result with a new ordering problem.
- **E over F**:
  F delivers A plus a switch,
  and E delivers zeros for everyone with one code path,
  so a person who sets no flag gains nothing from F where E gains the lock time on every landing.
- **F over B**:
  F changes a landing's cost for the person who asks,
  where B changes nothing at all for anyone,
  because the entries it would spare are the ones the reset already leaves alone.

Two reasons sit outside this ranking:

- The defect filed as issue 6744 is not an option.
  Its walk is 2,478 to 3,417 ms of the three landings the counters measured,
  it is repaired in code the project controls,
  and no answer to these questions repairs it.
- The order of these two,
  C and A,
  is what the first question asks.
  This ranking is the run's reading of the trade,
  and the question says so.

## The questions only the owner can answer

What this section holds was put to the owner as a saved question on 2026-11-30 and was not asked,
because the record of that day defers it:
"the recommended option rests on whether the staging index's stat data equals the files',
which the page calls open and which can be measured;
the page also contradicts itself on whether real Git's routes carry.
A round measures it and corrects the page first"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Eight saved questions that are not asked,
and what stands in their place",
written at 2026-11-30T19:54:51-05:00).
That premise is measured now
(the section "What a commit's staging index records,
measured on both routes"),
the contradiction is corrected,
and the measurement leaves one answer,
so this page records it below as a pick the owner can still strike,
with the two other options written out in full because a strike chooses between them.
No record settles what a landing writes for a path the commit staged:
`rg 'stat data' doc/decision/` finds three records,
two about the clone rungs and this one about the deferral.

### Question 1: what a landing writes for a path the commit staged

**Header:**
landing stat data

**What `git status` prints afterwards,
under every one of the options.**
The same thing.
For a path you have not touched since the commit,
`git status --short` prints nothing and `git diff` is empty under all three options;
for a path you edited again it prints ` M` under all three.
And a plain `git status` after a `git commit -a` opens and reads every landed file under all three,
because the landing installs the index with the live index's older time,
so Git reads each entry as new as the index file.
What the options differ in is not what your next command prints:
it is how long the landing holds Git's `index.lock`,
what the wrapper's own next commit has to read,
and what the package has to carry and keep to know either.

**Question:**
When you run `git commit` through the wrapper,
its commit service finishes by rewriting the index entries of the paths you committed,
so that the wrapper's next commit finds them clean.
An index entry records the file's size,
inode,
device,
mode,
user,
group,
change time and modification time,
the times to the nanosecond (its stat data),
and a reader that finds all of them equal to the file's `lstat` skips opening the file.
Today the service writes that record only after it has opened the file,
read it and hashed it,
while it holds Git's index lock (the file `.git/index.lock`,
which keeps another writer out of the index),
and writes zeros where it cannot vouch for the file.
The measurement of 2026-11-30 holds four things about that:

- The read costs one open,
  one read and one hash of each file it writes,
  about 17 microseconds a path and about 69 ms for 4,096 files,
  and every byte it reads is charged to a cap of 32 MiB for a whole landing,
  which is 10 to 20 ms of SHA-1 on this host,
  so a vendor drop of a thousand files at a megabyte each does not read a gigabyte.
  The 69 ms is the difference of two single landings of one fixture through one build with counters:
  101 ms of reset with the 4,096 entries written,
  against 32 ms with the same names and none written.
  It holds the 4,096 opens,
  reads and hashes together with the writing of the 4,096 entries,
  it has no spread of its own because each landing ran once,
  and the package's specification measures the same reading at 2.9 to 3.1 ms for 200 paths.
- What the record buys is the wrapper's own next commit's Git start and hash of each landed path,
  and nothing of a plain `git status`'s after a `git commit -a`:
  counted on seven shapes,
  the landed index is older than every landed file,
  so Git hashes every one of them with the recorded entries and with the same entries zeroed.
  Zeros do cost you a wait where a landed file is older than the live index,
  which happens when you staged something else after editing it.
- A commit's own staging index carries the same record,
  and how much of it a landing could carry was measured on both routes:
  4,096 of 4,096 changed paths of a wrapped `git commit --all`,
  4,096 of 4,096 of an amend,
  and 4,096 of 4,096 of a commit that concludes a merge,
  each equal to the file's `lstat` in all ten fields;
  0 of 16 where a policy of the wrapper rewrote the file during the commit,
  because the commit's bytes are then not the file's.
  A `git merge` has no staging index at all,
  because its commit never reaches the service.
- The same measurement found a separate and larger cost in this landing:
  a walk that reads and parses the commit's trees once for every name in the change list,
  about 2,517 ms of one landing of 4,096 paths,
  with 392 to 1,672 ms of paired difference left after a control build makes that parsing disappear,
  and the rest of that difference attributed to no step.
  It is a defect in code the project controls,
  filed apart from this question as [issue 6744](https://github.com/Aquaticats/Monochromatic/issues/6744),
  and no answer to this question repairs it.

**The pick:
the landing carries the staging index's stat data.**
The measurement leaves one answer,
and this page records it as taken,
with the owner's veto open,
rather than as a question.
Ranking:
carry the staging index's stat data > keep today's proof > write zeros.
Carrying ranks above the proof because both leave the wrapper's own next commit the same clean
entries and carrying reaches them with one `lstat` a path where the proof opens,
reads and hashes the file,
which is about 69 ms of a 4,096-path landing and at most 32 MiB of reading,
and because carrying also describes the paths past the 32 MiB cap the proof refuses.
The proof ranks above zeros because zeros hand the wrapper's next commit one hash a path and one Git start,
and zeros win only where holding the lock for reads matters more than that.
Where the answer is one:
on every route measured,
carrying keeps every path the proof keeps
(4,096 of 4,096 on each of the three landed routes),
and it loses nothing where the staging index carries nothing,
because there the proof records nothing either (0 of 16 both ways on the rewriting-policy shape).
So carrying is nowhere worse on a measured route,
and it is the cheaper read wherever the staging index has the entry.
A strike of the pick chooses option 2,
today's proof,
or option 3,
zeros;
both are written out here for that choice,
and the veto stands until the owner answers.

**Options:**

1. **Carry the staging index's stat data (Recommended)** How:
   for each path the commit staged,
   the landing writes the stat data the staging index recorded,
   and only when all of these hold:
   that index's object name for the path equals the landed commit's,
   the file's current `lstat` equals the recorded one in all ten fields (size,
   the modification and change times to the nanosecond,
   device,
   inode,
   mode,
   user,
   group,
   and the change time's own second),
   and the file's change time carries nanoseconds,
   so that a same-size rewrite inside one second cannot pass the test.
   Every other path keeps the zero value,
   which is what the proof writes for a path it cannot prove.
   Changes for good:
   the request already names the attempt's tree,
   and the journal record does not,
   so the landing needs either a field on the wire and in the journal that reaches the staging
   index or the index left where a restart can read it;
   two code paths exist,
   because a request from an older release and a restarted service that lost the staging index have none,
   and those keep today's proof;
   the controls that compare the installed index with Git's own `git reset` are restated;
   and one recorded design line is amended.
   `doc/planning/cli-git-main-commit-within-native-plus-five.md`,
   amended on 2026-11-08,
   says the entries a landing writes come from the commit's tree and not from stat data the capture took,
   because the journaled intent holds only the paths and a restarted service must finish the same update;
   carrying reverses that sentence for the shapes that have a staging index.
   Gives up:
   the read as proof.
   Correctness then rests on Git's own rule for a single tree merge plus the `lstat` test above,
   so a file system whose change time has whole seconds keeps zeros for every carried path,
   and a path whose landed blob differs from the staged one,
   which is what a replay over a moved branch produces,
   keeps zeros as well.
   Example:
   with 4,096 files edited and nothing staged,
   `git commit -a -m "edit four thousand files"`
   writes the 4,096 entries from the staging index's record without opening one of them,
   so the 2,840 ms it held `.git/index.lock` on 2026-11-30 loses the 69 ms the proof was and nothing else;
   your next `git status --short` prints nothing,
   as it does today,
   and the wrapper's next `git commit` starts no Git for those paths,
   as it does today.
   Edit one of the files again and its `lstat` no longer matches the record,
   so it keeps zeros and `git status --short` prints ` M` for it;
   that is the control this measurement ran on 4,096 paths,
   which left 4,095 matched and 1 differing.
2. **Keep today's proof** How:
   unchanged;
   the landing reads and hashes each file it writes,
   records stat data only when the bytes equal the commit's,
   and writes zeros elsewhere.
   Changes for good:
   nothing.
   Gives up:
   one open,
   one read and one hash of every committed file that was not staged beforehand,
   inside the index lock,
   which is about 17 microseconds a path and at most 32 MiB of reading a landing;
   and every path past that cap keeps zeros,
   which the next command that asks hashes.
   On the measured `git commit --all` of 4,096 paths the reset took 101 ms,
   about 69 ms of it this proof,
   and the landing's own walk took 2,517 ms beside it.
   Example:
   the same `git commit -a -m "edit four thousand files"` reads and hashes all 4,096 files,
   your next `git status --short` prints nothing,
   and the wrapper's next `git commit` starts no Git for them;
   a plain `git status` after the commit still hashes all 4,096,
   as it does under carrying.
3. **Write zeros,
   skip proof** How:
   the landing writes all-zero stat data for every path it writes,
   as `git reset --no-refresh` does,
   and reads no file.
   Changes for good:
   it reverses the stat-data rule in the package's specification,
   so the installed index becomes byte-equal to Git's own `git reset` again and the helper that
   blanks stat data before comparing the two is no longer needed.
   Gives up:
   the wrapper's next commit,
   which then hashes every landed path and starts one Git,
   and the paths a file older than the live index would otherwise have left clean.
   Example:
   after the same `git commit -a -m "edit four thousand files"` a plain `git status --short` hashes 4,096 files,
   as it does today,
   and the wrapper's next commit pays a Git start and a hash of every one of them;
   a file you edited since still shows as ` M` (checked with plain Git 2.56.1:
   a zero-stat entry for an edited file shows as modified).

### What a landing writes where the staging index cannot be used

This is not asked:
the project writes today's proof for these paths,
and the owner can veto it.
Three situations reach it:

- a request from an older release,
  which carries no stat data and no name of a staging index;
- a restarted service that no longer has the staging index,
  because the client's private index was removed with the client's tree;
- a replay of the staged commit after the branch moved,
  where the landed blob for a path is a merge result and so differs from the one the staging index holds
  (`SPEC.md`,
  the retry paragraph,
  and `src/native/landing/service_replay_the_captured_change.rs`,
  `retry_of`).

For those paths the landing keeps the proof and its five conditions:
it reads and hashes the file where it can vouch for the bytes and writes zeros where it cannot.
The reason is the measured one above:
the proof's cost is bounded and per path,
and zeros would leave those paths to the wrapper's next commit,
which hashes them and starts a Git.
What that gives up is the second read inside the lock on the shapes that reach these paths at all.
The owner's veto would make those paths zeros,
and the next wrapper commit on such a path would pay one hash and one Git start;
the first `git status` after a restart that lost the staging index would hash the landed paths.

### What the measurement already answers, and is not asked

- **Which measurement is the cost to beat.**
  Answered:
  the paired rule of `package/git-policy/cli/README.md`,
  "Latency requirements" (the wrapper's time minus native Git's time,
  alternating,
  at most `max(5,000 ms, 2 x native time)`).
  It is adopted and there is nothing to ask.
  The record's 33.5 s and this page's 3.06 s and 7.00 s are withdrawn as figures,
  and the paired differences in "What was measured" stand in their place.
- **Which shapes a cheap form must cover.**
  Answered by the same measurement:
  every shape pays the walk,
  so a form that helps must be the landing's single behaviour and not a shape's exception.
  What differs by shape is the proof's read,
  and the measurement of 2026-11-30 priced it per path and capped its bytes on every shape that writes entries.
- **What the proof's read costs,
  and what its record buys.**
  Measured,
  so no longer asked:
  one open,
  one read and one hash a written path,
  about 17 microseconds and at most 32 MiB of reading a landing;
  and a recorded entry that spares the wrapper's own next commit and not a plain `git status`.
  The section "What a plain `git status` reads after a landing" holds the counts,
  and the ranking's reasons above rest on them instead of on the cost this page carried before.
- **What a landing writes where the staging index cannot be used.**
  Adopted with the owner's veto open:
  today's proof for those paths,
  as "What a landing writes where the staging index cannot be used" says,
  because the proof's price is bounded and zeros cost the wrapper's next commit a Git start and a hash a path.
- **What a landing writes for a path the commit staged.**
  Adopted with the owner's veto open:
  carrying the staging index's stat data,
  because the measurement leaves one answer,
  and the section "Question 1:
  what a landing writes for a path the commit staged" says why,
  and writes the two options a strike chooses between out in full.
- **Whether any of this should be a flag.**
  Adopted with the owner's veto open:
  no flag,
  and the ranking above says why F ranks below A and E.
- **The refresh after the lock (Option E).**
  Not asked and not ranked as a candidate:
  it moves the hashes out of the lock but delivers what D delivers with a second writer of the live index,
  a phase no client waits for,
  and a refresh that the landings this page measured never ran.
  It would need an answer of its own only if the owner asked for it.
- **What the differential controls pin.**
  It waits on the answer to question 1:
  the installed index differs from `git reset` by the stat data it carries,
  and carrying widens which entries differ.
- **The fifth condition in `SPEC.md`.**
  Owed to the specification and not made here:
  the source states five conditions and `SPEC.md` lists four,
  the missing one being that the file's change time carries nanoseconds
  (`src/native/index/index_reset_worktree_stat_proofs.rs`,
  `stamp_proves_one_version`).
- **The walk and the scan.**
  Filed as issue 6744,
  repaired whatever the owner answers.

## The gate read of 2026-11-30, finding by finding

The review is kept unchanged beside this page as `gate-read-of-2026-11-30-a-second-pass-read.md`,
and its probes are cited from there.
It was written by a Claude Sonnet reviewer that is not independent of the run that asked for it,
and it is unapproved and not final.

### Finding 1 (blocking): the 33.5 s is pinned on the proof, and the shape it came from reads nothing

**Right,
and mended.**
The record's shape is past `MAX_CHANGES` with everything staged,
and this round measured it:
4,200 names,
`puts=0`,
no proof call at all,
and a walk of 3,417 ms.
The debug build at a load average of 123 to 186 is compatible with the walk alone at that size,
and the 33.5 s is withdrawn from this page and named as withdrawn.
The page now says which shapes were measured,
in which build,
with native Git's arm beside each,
and the cause is filed as [issue 6744](https://github.com/Aquaticats/Monochromatic/issues/6744),
with the counts,
rather than put to the owner.

### Finding 2 (blocking): the Recommended option's own example describes what the code already does

**Right,
and mended.**
The first option's example is now the `git commit -a` shape,
where the reset writes 4,096 entries and the proof reads them,
and it gives the measured bytes and time.
The list of shapes that read no longer includes "every commit past `MAX_CHANGES` that real Git builds":
this round measured that shape writing no entry,
and the section "Where a person meets the read" says what it costs instead.

### Finding 3 (blocking): Option 1 as written can hide a person's bytes from `git status` and the next commit

**Right,
and mended.**
The option now states both of Git's conditions,
taken from `git-read-tree(1)`,
"Single Tree Merge":
the staging index's object name for the path equals the landed commit's,
and the nine recorded stat fields equal the file's `lstat` now.
It says what that can hide (an edit inside the recorded second,
on a build whose comparison is to the second,
which is this Git's own hole and Git's own single tree merge's) and what it cannot (any later edit that moves a field,
and any path whose landed blob differs from the staged one,
which is the replay case the finding names).

### Finding 4 (should fix): the cost to beat is already a recorded rule, and no figure had a native arm

**Right,
and mended.**
The paired measurement was made and is in "What was measured",
and the question about which measurement stands is answered there and adopted rather than asked.
The arithmetic that put the reading shape at or over the bound is replaced by the measurement:
the `-a` shape is inside it in 8 of 8 passes,
and the record's shape is outside it in 4 of 8.

### Finding 5 (should fix): the page and the question leave out what else the landing does

**Right,
and mended.**
"What happens today" now says that any racily clean entry sends the whole landing to Git's own reset,
that a refresh through Git under the same lock is already paid for the entries outside the change list,
and that the proof's reading is bounded in bytes while its cost is charged per path.

### Finding 6 (should fix): Option 1's premise is unverified on one route and conflicts with a recorded design line

**Partly answered then,
and settled since.**
The conflict with the plan page's line is stated in the option's cons,
with the sentence quoted.
This round's answer had one thing wrong in it:
it said "The shapes real Git builds keep the read",
which would have meant no staging index to carry from on exactly the routes the question is about.
The measurement of 2026-11-30 shows the opposite for the routes the service lands:
an amend and a commit that concludes a merge each carry 4,096 of 4,096 changed paths,
and what carries nothing is a `git merge`,
which never reaches the service at all.
The premise is measured now,
in the section "What a commit's staging index records,
measured on both routes",
with its boundary:
a policy of the wrapper that rewrites a file during the commit leaves that path's entry without stat data,
0 of 16 on the measured shape.

### Finding 7 (should fix): Option 2 is misdescribed, and it reverses a recorded rule

**Right,
and mended.**
The third option now says it reverses the specification's stat-data rule,
names the price the specification records (one Git start and one hash of each landed path),
and names the command that pays it:
the next commit,
and the next `git status`.
The second question's give-up is stated as losing clean entries on the shapes it covers,
not as accepting a zero value,
which is today's behaviour.

### Finding 8 (should fix): separable decisions were folded

**Right,
and mended.**
The page asks two decisions as two questions,
in one batch,
and the rest is in "What the measurement already answers,
and is not asked":
the cost to beat,
the shapes,
the flag (adopted with the veto open),
the differential controls (they wait),
and the `SPEC.md` fifth condition (owed,
not asked).

### Finding 9 (should fix): the ranking rests on a reason the question does not give

**Right,
and mended.**
The ranking is C > A > D > E > F > B,
and each adjacent pair is reasoned on who pays and when:
the proof keeps the lock for a read bounded by bytes and leaves the next command nothing,
zeros hand the next command one hash a path and one Git start.
The measurement is named where it changes what a reader would guess:
the proof's read is 101 ms on the measured shape.

### Finding 10 (should fix): the question cannot be answered by someone who has not read the page

**Right,
and mended.**
The question says what stat data is for,
names the command the person types,
gives each option an example with what `git status` prints afterwards,
and names the filed defect so that a reader does not confuse the two costs.

### Finding 11 (should fix): an option family is missing

**Answered in the ranking and in the filed issue.**
Two of the four families the finding names are the defect:
the fix that parses each tree once per walk and the entries-times-names scan are filed as issue 6744,
with the counts and the control that shows what they cost.
The other two are not offered because the measurement puts them below the options:
proving before the lock is Option C's premise without a staging index to read,
and proving while it is cheap and writing zeros beyond a bound is Option A with a smaller `CONTENT_LIMIT`,
which the specification already applies and which bounds the cheap axis.
The bytes are 32 MiB at most and 10 to 20 ms of SHA-1,
so a smaller byte bound saves at most that,
while the paths each cost an open,
a read and a hash whatever the bound is.
Running the proof in parallel inside the lock would shorten the roughly 69 ms the proof costs on the measured shape,
which is not where the time goes.
The same paragraph of the first read's answer said the proof's cost grows with the bytes,
which this page has withdrawn.

### Finding 12 (should fix): the page does not say what a person's next `git status` and `git diff` show

**Right,
and mended.**
Each option's "At the terminal" block now says what the next `git status --short` and `git diff` print,
for a path the proof proved,
for a path it refused,
and for a file edited again after the commit.

### Finding 13 (minor): every `SPEC.md` and `README.md` line number on the page has moved

**Right,
and mended where the page cites.**
Citations now name a file and a symbol,
a heading,
or a manual section,
and the two Git line citations this page keeps are checked against the `v2.56.1` source:
the racy smudge is `read-cache.c` lines 353 to 357
(not 448 to 456,
which is `ie_modified`),
and `is_racy_stat` is lines 362 to 375.
`builtin/reset.c`,
`builtin/commit.c` and `read-cache.c`'s `refresh_index` are cited by symbol.

### Finding 14 (minor): the fixture is described as small files, and the builds differ

**Right,
and mended.**
"What was measured" describes each fixture as it is:
one file of 34,603,008 bytes and 4,096 files of about twelve bytes for the plain shapes,
4,196 new files and four awkward kinds of path for the record's shape,
and it says the build is release everywhere.
The 33 MiB file is in the staged shape's change list and not in the `-a` shape's,
which is how the record's fixture was built.

### Finding 15 (minor): Option F's con contradicts Option D's safety

**Right,
and mended.**
The con is deleted.
A zero-stat entry loses no work:
Git hashes the file,
and the page's Option D says so.

### Finding 16 (minor): the "36 times gain on the same kind of work" is overstated

**Right,
and mended.**
The claim is deleted.
The measured saving of carrying is the bytes the proof would have read,
which is what the option's pros now state.

### Finding 17 (minor): the same contradiction is in the issue body and the handover entry

**Right,
and this page now says what the issue's numbers are.**
Correcting the issue body and the handover entry is outside this round's brief,
which asks for the page,
the measurement,
the filing of a defect and the review's own file;
the round that owns issue 6566 can carry the two corrections from here,
and the filed issue 6744 holds the counts they would cite.

### Finding 18 (minor): the 3.06 s in the page's "What is not known" is a whole-command figure

**Right,
and the figure is withdrawn.**
The staged shape is now given as a paired difference (2,111 to 2,987 ms) and as the service's own
`index_update_ms` (2,240 to 2,864 ms),
which are the two figures the finding asks a reader to be able to split.

### Finding 19 (minor): the page describes Git's time comparison for a build the installed binary is not

**Right,
and mended.**
The page now names the build option,
says that the installed Git's comparison is to the second (with the gate read's probe 5),
quotes `is_racy_stat` with both branches,
and says that the wrapper's proof compares to the nanosecond.

## The second gate read of 2026-11-30, finding by finding

The review is kept beside this page as `second-gate-read-of-2026-11-30-a-second-pass-read.md`,
unchanged apart from the line breaks this repository's linter asks for.
It was written by Claude Sonnet,
a model of the same vendor as the sessions that asked for it,
so it is a second pass and not a review by another vendor,
and it is unapproved and not final.
Every finding below is answered where the page makes the claim it names,
and each answer says what it was checked against.

### High 1: the proof's cost is per path, and its bytes are capped

**Right,
and mended.**

The page priced the proof in bytes and spoke of a vendor drop reading gigabytes.
The code caps it:
`record` refuses a file larger than what is left of `CONTENT_LIMIT`,
`CONTENT_LIMIT` is 32 MiB for a whole landing
(`package/git-policy/cli/src/native/worktree/worktree_clean_content.rs`),
every byte read is charged to it,
including a read the stability checks later refuse,
and a file past the room keeps the zero value
(`index_reset_worktree_stat_landing.rs`,
`record`;
`index_reset_worktree_stat_proofs.rs`,
`read_by_chunks`,
which charges what it took).
`SPEC.md` says the same in one sentence:
"One landing reads at most `CONTENT_LIMIT` bytes in all",
and measures what those bytes cost:
"32 MiB of SHA-1 costs 10 to 20 ms on this host".

What the proof charges is a path,
not a byte:
one open,
one `fstat`,
one attribute lookup,
one read and one hash a written path.
The page's own counters give about 69 ms for 4,096 paths
(101 ms of reset with `puts=4096` against 32 ms with `puts=0` and the same names),
and `SPEC.md` measured the whole proof at 2.9 to 3.1 ms for 200 paths on 2026-11-09,
which is 15 to 17 microseconds a path.
The question's option 2 said "(at most 32 MiB read per landing)" and "would cost the bytes they hold" in the same
breath,
which is the contradiction the finding names.

What carrying buys past the cap was measured,
not argued:
on the shape of 8,192 files of 8 KiB,
which is twice the cap in bytes,
the proof recorded the first 4,096 paths and left the other 4,096 at the zero value,
and a plain `git status` then opened and read those 4,096 files,
where a carried record would have described all 8,192
(the section "What a plain `git status` reads after a landing").
The same section shows that the 4,096 recorded ones are hashed by that status as well,
so the gain carrying buys against the proof is the paths past the cap,
and the read it avoids,
and not the bytes for the paths inside it.

The shapes the finding asked for as the settling measurement:
the cap shape (4,096 files of 8 KiB,
exactly `CONTENT_LIMIT`) and the past shape (8,192 files of 8 KiB) are in this page's evidence folder,
warm.
What is still missing is named in "What could not be measured":
a cold page cache,
and the share of files a realistic drop refuses for a conversion,
a carriage return or a symbolic link.

### High 2: what the recorded entries buy, measured

**Right,
and settled by the measurement.**

The mechanism the finding inferred from the code holds,
and every link was read:

- The proof's stamp is the copy's own modification time,
  which `PrivateCopy::make` has just created
  (`index_reset_file_reading.rs`,
  `read_index`,
  which reads `fs::metadata(file).modified()` of the copy;
  `service_land_copy.rs`,
  `PrivateCopy::make`),
  so a file edited after the live index was written is older than the stamp and is proved.
  The counters agree:
  `calls=4096 proved=4096` on the `-a` shape.
- The copy is then installed with the live index's older times
  (`index_reset_file_reset.rs` passes `times` to `publish`;
  `index_reset_publish.rs`,
  `publish_with` calls `set_times` before the rename;
  `service_land_copy.rs`,
  `keep_the_live_times`),
  and `SPEC.md` says why:
  "The copy carries the access and modification times the live index had,
  before and after each step that writes it,
  because Git re-reads the stat data of an entry only while that entry is as new as the index file".
- Git compares an entry with the index file's own time
  (`read-cache.c`,
  `is_racy_stat`,
  and the smudge that reads an entry whose recorded size is zero),
  so every entry the landing wrote is racily clean to Git and every `git status` that refreshes the index hashes it.
- The wrapper's own staleness question has no racy test:
  `matches_recorded` compares ten fields and asks nothing about the index's time
  (`commit_index_stat_staleness_worktree_file.rs`),
  and `SPEC.md` claims the benefit for exactly that question:
  "The next commit's staleness question finds the recorded entries clean and starts no Git for them".

The count the finding asked for was made,
and it is in the section "What a plain `git status` reads after a landing":

- after a wrapped `git commit -a` of 4,096 files,
  a plain `git status --short` opened and read all 4,096 files
  with the landing's recorded entries and all 4,096 with the same entries zeroed;
- on the same worktree,
  with the entries kept and only the index file's time moved past them,
  the same status opened nothing,
  which is the control that proves the probe can see a difference at all.

So the trade the page told,
"read now or read at the next command",
holds for the wrapper's next commit only,
and the page now says so under Option A,
Option C,
Option D,
the ranking and the question.

### Medium 1: the cheap-walk control still copies each tree for every name

**Right,
and mended.**

The control's patch returns a clone of the cached tree for every name
(`counters-and-a-cached-walk.patch.txt`,
`if let Some(known) = cache.get(tree) { return Some(known.clone()); }`),
and `entries_at` then scans that vector linearly
(`index_reset_tree.rs`,
`entries_at`),
so the per-name copy and scan survive the control.
The counters say so:
`tree_reads=2`,
`tree_parsed_entries=4099`,
and the walk still 599 and 623 ms.
The page now says what the control removed and what it left,
stops calling what remains "the scan and the rest of the commit",
and says that the 392 to 1,672 ms the cheap build leaves is not attributed to any step.
The scan itself is small,
as the finding says:
`reset_ms` is 32,
38 and 28 ms on the three landings that write no entry.

### Medium 2: the shape-dependence the Status section states is not shown

**Right about the sentence,
and partly mended;
the rest is now named as unmeasured.**

Shape b carries 4,097 names
(`measured-2026-11-30-counters-per-landing.txt`),
which is past `MAX_CHANGES` (4,096) as well,
and it is inside the rule in eight of eight passes,
so "the commit past `MAX_CHANGES` with everything staged" does not by itself pick the shape that goes outside.
The Status section now names the shape that was outside (the staged shape of 4,200 paths,
four of eight passes) and says the other past-`MAX_CHANGES` shape was inside in all eight.
The read's own reading of the contrast (the load of the later run rather than the shape) is not settled here:
this round's landings ran one after another on a host at load 174 to 336,
so it can add no clean comparison of the two staged shapes,
and "What could not be measured" says so.
Two further points the finding makes are now answered:

- The page said that for "any commit real Git built,
  past `MAX_CHANGES` or not" the read lands on every path the person had not staged.
  This round measured such a commit:
  the past shape is a `git commit -a` of 8,192 files,
  past `MAX_CHANGES`,
  which the wrapper builds with real Git,
  and the proof read 4,096 of the 8,192 changed paths.
- The finding's observation that only shape a ran the proof is no longer true:
  the cap and past shapes ran it as well,
  and the recorded and zeroed counts show its bound.

### Medium 3: Question 1's option 1 answered Question 2 in advance

**Right,
and mended.**

Option 1 no longer says "every other path gets zeros":
it says every other path is decided by "What a landing writes where the staging index cannot be used",
which is now a decision the project takes with the owner's veto open rather than a question.
Question 2 is gone.
Its example was also wrong for a replay in general,
which the finding says and this page now states in the wording of that section:
only a path whose landed blob differs from the staged one falls to the proof,
and the rest is carried.
Option E,
which was in neither question nor the list of things not asked,
is now in that list with its reason.

### Medium 4: the figure offered for the first option's premise is not in the folder

**Right,
and withdrawn.**

None of the landings this page measured carries a `git add` step,
and the 401 ms figure could not be reproduced from any file in the folder,
so the sentence is deleted rather than defended.
The premise itself is measured since the run of 2026-11-30,
in the section "What a commit's staging index records,
measured on both routes":
4,096 of 4,096 changed paths carry stat data equal to the file's `lstat` in all ten fields on the `-a` route,
on an amend,
and on a commit that concludes a merge,
and 0 of 16 where a policy of the wrapper rewrote the file.
The ranking's first pair therefore rests on that count as well as on the measured costs,
and the paths past `CONTENT_LIMIT`
and the paths a formatter rewrote are the two places it buys nothing.

### Medium 5: the owner-facing handover and the issue still carry the withdrawn framing

**Right,
and the handover entry is superseded.**

`doc/handover/questions-for-the-owner.md` now says that the page carries the question,
withdraws the 33.5 s and 34.9 s,
the "every commit past `MAX_CHANGES` that real Git builds" line and the `C > D > E > A > F > B` ranking,
and points at the page's ranking.
The issue body was not changed:
this round's brief asks for the page and its evidence,
and a corrective comment on issue 6566 belongs to the round that owns it.

### Medium 6: what the page leaves out of the cost, the lock hold and the owner's rule

**Right,
and mended.**

The page now quotes the lock hold:
every landing line the service answered carries `lock_hold_ms`,
and on this round's landings it is within a few milliseconds of `index_update_ms`,
so it is the walk and not the proof that is inside Git's `index.lock`
(`measured-2026-11-30-status-probe.out`).
It also names the two things that favour the forms that read less inside the lock:

- `doc/decision/cli-git-concurrent-commits.md` records the owner's words
  "Agents should never wait on each other on commits or merges",
  which the multi-second walk breaches whatever the proof does,
  and which this round's single-client harness cannot show (`lock_wait_ms` is 0).
- The proof's read has no time bound,
  which the specification states as native Git's own behaviour
  (`SPEC.md`,
  "A read has no time bound"),
  so a slow or stalled file system holds every other session until the client's ceiling.

### Medium 7: Option C as written dropped the proof's fifth condition

**Right,
and mended.**

Option C now keeps it:
a carried entry is written only where the file's change time carries nanoseconds
(`index_reset_worktree_stat_proofs.rs`,
`stamp_proves_one_version`,
whose reason is stated at `:108` to `:119`),
because a same-size rewrite whose modification time is put back inside the recorded second leaves all nine fields
equal on a file system that stores whole seconds,
and the wrapper's staleness walk would read that entry as clean too.
The page's sentence that carrying "cannot hide an edit" was false without it and is corrected.
The specification's four listed conditions against the source's five are still owed to `SPEC.md`,
as the page says.

### Low 1: "in the order they ran" was not what the lists showed

**Right,
and mended.**
Each list is now labelled as one arm sorted on its own,
with a sentence that a reader cannot pair the two arms' lines,
and the paired differences stay the pass-by-pass figures.

### Low 2: smaller threats to the measurement

**Right about each,
and the page now names them.**
The pristine and the cheap build were not interleaved in one round,
the load readings are not matched to runs,
the counters and cheap builds were made by a different command than the pristine one
(a copied package folder with rewritten path dependencies and no `--locked`),
and the counters are one landing per shape.
The ratios are dominated by native times from 26 ms,
and the decision statistic is the paired difference against the bound.

### Low 3: "a refresh through Git under the same lock is already paid" was conditional

**Right,
and mended.**
`refresh_stat_data_when_stale` asks an in-process question first and starts Git only where it finds stale entries
(`commit_index_stat_refresh.rs`,
`StaleStatData::Current` returns `StatRefresh::NotNeeded`),
and no landing in the folder carries a `git update-index` step.
The page now says so,
in the section on what the reset leaves out and under Option E's con.

### Low 4: Option A's pro about the differential controls was not what the controls do

**Right,
and mended.**
The controls compare the two indexes as equal in everything but the stat data of the entries the landing records
(`index_reset_file_tests.rs`,
`without_stat_data`,
`same_as_git_but_for_the_recorded_stat_data`),
and Option A now says that instead of "byte for byte".
Option D's con gains what the finding says is its other side:
zeros make the installed index byte-equal to Git's again and the normalising helper unnecessary.

### Low 5: the manual's sentence has one condition, not two

**Right,
and mended.**
`git-read-tree(1)` states one condition,
that the contents of the path match the tree being read,
and Git does not compare the index's stat data with the file there.
The page now says the `lstat` test is the wrapper's own addition,
and that carrying is therefore stricter than Git's own single tree merge rather than identical to it.

### Low 6: "an edit inside the recorded second is missed" conflated two tests

**Right,
and mended.**
The option's `lstat` test is to the nanosecond and does not miss a same-second edit made before the landing.
What misses it is Git's racy rule after installation,
on the build compared to the second,
and the same rule is why the recorded entries spare a plain status nothing after a `git commit -a`.
The page now separates the two,
here and under Option C.

### Low 6b: the measured shape c has no gitlink

**Right,
and mended.**
`git add --all` after a `git update-index --add --cacheinfo` gitlink removes the gitlink when no directory holds it,
measured on plain Git 2.56.1 in a throwaway repository
(`measured-2026-11-30-gitlink-probe.txt`),
and the counters agree (`names=4200`,
`tree_entries=4199`).
The fixture description now says the staged list is 4,200 names including the removal of `c.txt`,
and that the gitlink is written and then removed.

### Low 7: two code descriptions were inexact

**Right,
and mended.**
`selected` returns at the first match
(`index_reset.rs`,
`selected`),
so `selected_calls=8,398,848` is about half of 4,098 times 4,096,
which the page now says instead of "every entry against every name".
And only `IndexPaths::Listed` passes pathspecs on the command line:
`Named` and `Derived` feed a NUL-separated pathspec file on standard input
(`service_land_follow_index_reset.rs`,
`reset_once_asked`),
which the page now says.

### Low 8: "101 ms" was the whole reset, not the proof

**Right,
and mended.**
`reset_ms` is the timer around `reset_paths`,
which includes the scan and the entry writes,
and the same reset with `puts=0` took 32 ms,
so the proof is about 69 ms.
Every place the page said the proof cost 101 ms now says the reset did,
and the proof about 69 ms of it.

### Low 9: records the page did not cite

**Right,
and cited now.**
The plan page's "Amended 2026-11-08" record
(`doc/planning/cli-git-main-commit-within-native-plus-five.md`)
is the written source of the rule the options keep or reverse.
`doc/decision/cli-git-concurrent-commits.md` carries the owner's words about agents waiting,
and `SPEC.md` carries the read with no time bound;
both are cited under Medium 6.
No decision record settles stat-data handling,
which the page states where it lists what the owner decides.

### Low 10: unchecked or unmeasured cases

**Right,
and each is now named in "What could not be measured" or in the page's method.**
The in-process update is Linux-only (`service_land_follow.rs`),
so on other platforms Git's own reset always runs and these figures do not apply;
every file was written seconds before its commit,
so the proof's reads were warm;
a file system whose change time has no nanoseconds keeps zeros for every path under the proof;
and this round's fixtures disable automatic maintenance,
so their objects stayed loose,
while the earlier round's fixtures did not and its `steps` show `git maintenance` runs.

### Low 11: terms the owner must be told

**Right,
and mended.**
Question 1 now says what "the nine fields" are and what Git's index lock is,
and the three situations Question 2 named are written out in "What a landing writes where the staging index cannot
be used":
a request from an older release,
a restarted service that lost the staging index,
and a replay whose landed blob for a path differs from the staged one.

## The gate read of the six saved questions, of 2026-11-30, on this question, finding by finding

The review is kept beside this page as `gate-read-of-2026-11-30-question-5-of-the-six-wrapper-questions.md`,
unchanged apart from the line breaks this repository's linter applied.
It covers six saved questions about the wrapper,
and its Question 5 section is the one about this page.
It was written by a Claude Sonnet reader at about 19:50 (-05:00) on 2026-11-30,
a model of the same vendor as the sessions that asked it,
so it is a second pass and not an independent review,
and it is unapproved and not final.
Its verdict was "DO NOT ASK yet",
with three things to do first,
and each item below is answered here against the source or the measurement.

### The proof's read and its cap

- "Holds:
  today's proof reads and hashes each written file inside the lock and writes zeros where it cannot vouch".
  **Held.**
  `record` in `src/native/index/index_reset_worktree_stat_landing.rs` opens the file,
  reads it and hashes it,
  and answers nothing on a stat,
  attribute or stability refusal,
  which `Edit::put` in `src/native/index/index_reset.rs` turns into the all-zero value
  (`unwrap_or_default`).
  The reader's range,
  `:370` to `:395`,
  sits inside that function,
  which is `:362` to `:401` in the installed release's file:
  the symbol is `record`,
  and a citation by symbol is what this page keeps.
- "Holds:
  the cap is 32 MiB for the whole landing".
  **Held.**
  `pub const CONTENT_LIMIT: u64 = 32 << 20;` is `:78` of `src/native/worktree/worktree_clean_content.rs`,
  unchanged at that line,
  and the room is charged at `:388` of the landing file above,
  `CONTENT_LIMIT.saturating_sub(self.hashed.get())`,
  which is the line the reader gave.
- "Holds:
  the journal record carries no stat data and no name of a staging index".
  **Held.**
  `Intent` in `src/native/service/service_journal_intent_text_and_parse.rs` holds the batch number,
  the worktree root,
  the common Git directory,
  the reference and its two values,
  the request identities,
  the commits,
  the holders,
  the transports,
  the paths,
  whether the paths are derived,
  the conclusion state to remove,
  the real index and the Git directory.
  It names the real index and never a staging index,
  and it holds no stat data of any path.

### What the record buys

- "Holds:
  a plain `git status` after a wrapped `git commit -a` opens every landed file,
  with a control that shows the probe can see a difference".
  **Held,
  and it is this page's own measurement**:
  seven shapes,
  the four arms in the section "What a plain `git status` reads after a landing",
  and the control is the pair at a time past the entries,
  where the same recorded entries are opened by nothing and the same zeroed entries are all read.

### The cost of the proof

- "Holds,
  with a qualification:
  about 17 microseconds a path and about 69 ms for 4,096 files".
  **Held,
  with the qualification.**
  The 69 ms is the difference of two single landings of one fixture through one build with counters:
  the `-a` shape,
  4,096 entries written,
  101 ms of reset,
  against the staged shape,
  the same names and none written,
  32 ms.
  It therefore holds the writing of the 4,096 entries as well as the 4,096 opens,
  reads and hashes,
  and it has no spread of its own because each landing ran once.
  The shape list and the question now say what it contains;
  the specification's own 2.9 to 3.1 ms for 200 paths is the independent check of the order of magnitude,
  and the run of 2026-11-30 keeps the 17-microsecond-per-path figure as the per-path cost it is.
- "Overstated:
  'a separate,
  larger cost in the landing,
  2,340 to 3,890 ms of paired difference ... which is a defect'".
  **Held,
  and mended.**
  That range is one wrapper commit's whole time minus one native commit's on the `-a` shape,
  both whole commands,
  so it holds the walk,
  the reset,
  the read and every other step of both arms.
  The shape list now says so where the range is given,
  and the question says instead what the measurement attributes:
  a walk of 2,517 ms of one landing,
  392 to 1,672 ms of paired difference left after a control build makes the parsing disappear,
  and the rest of that difference attributed to no step.

### The premise the ranking rests on

- "Not shown,
  and it decides the ranking:
  'Carrying and the proof reach the same clean entries for the wrapper's own next commit' ...
  If the nine fields rarely match,
  the ranking carry > proof reverses."
  **It held as a gap,
  and it is measured now.**
  The counts are in the section "What a commit's staging index records,
  measured on both routes":
  4,096 of 4,096 changed paths carry a staging entry equal to the file's `lstat` in all ten fields
  after a wrapped `git commit --all`,
  after an amend,
  and after a commit that concludes a merge;
  0 of 16 where a policy of the wrapper rewrote the file during the commit.
  So the premise holds on the routes a landing writes entries from the worktree,
  and it fails exactly where the commit's bytes are not the file's,
  which is a path the proof refuses as well.
  The ranking's first pair now cites the count beside the measured costs.

### Which routes carry

- "The page contradicts itself on which routes carry".
  **Held,
  and both passages are corrected.**
  The first option said "for a commit real Git built it is the scratch index that Git staged into";
  the answer to Finding 6 said "The shapes real Git builds keep the read".
  What the measurement shows is a third thing neither passage said:
  an amend and a commit that conclude a merge carry 4,096 of 4,096 each,
  and a `git merge` has no staging index at all because its commit is made with `git commit-tree` outside the service
  (`src/native/merge/merge_isolation_apply_commit.rs`,
  `commit_merge`),
  which the run measured as no service request and no index file.
  The question's "for each path the commit staged" now names the shapes it covers.

### What a person sees, and the text defects

- "What a person sees is the same under options 1 and 2,
  and the example of option 1,
  'the next status reads only what the index's own time makes racy',
  is true and says nothing,
  because after a `git commit -a` that is every landed file".
  **Held.**
  The question now opens with what `git status --short` and `git diff` print under each option,
  and the example is gone.
- "Text defects for any version that is asked:
  pointers to text outside the question,
  'the plan page's line ... from the capture' with no explanation,
  and the options elided in the saved file".
  **Held,
  and mended.**
  The question no longer points at another section:
  it says in its own words what happens to the three kinds of path a staging index cannot describe
  (a request from an older release,
  a restarted service that lost the index,
  and a replay whose landed blob differs),
  and it explains the design line it amends rather than naming it,
  quoting what that line says and why it was written.
  The options are written out in full with how each works,
  what each changes for good,
  what each gives up and one example.

### Whether a record decides it

- "Does a record decide it:
  No."
  **Held for the substance,
  with one addition the reader could not have seen.**
  `rg 'stat data' doc/decision/` finds three records:
  two about the clone rungs and one about this question,
  and the last is the deferral of 2026-11-30T19:54:51-05:00:
  "A round measures it and corrects the page first".
  No record settles what a landing writes for such a path.
  The reader is also right that the 2026-11-08 amendment it named cites a handover section,
  and `rg` over `doc/handover/` finds no heading with that text today.
