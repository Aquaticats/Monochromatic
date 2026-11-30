# A landing's index reset reads every changed path: options for the owner

## Status

A proposal for the owner to decide from,
unapproved and non-final.
It was written by the Pi run for issue 6566 on 2026-11-27T06:14:06-05:00,
in the worktree of that round's branch,
and mended on 2026-11-30 by the run of this branch:
`docs/git-policy-cli-the-landings-cost-is-measured-beside-native-git-its-cause-found-and-the-pages-questions-rebuilt-on-it`.
That second run measured the landing against native Git,
found where its time goes,
and answered the gate read of 2026-11-30 in the section "The gate read of 2026-11-30,
finding by finding".
No code of the wrapper was changed by either run.

Each claim about behaviour below names what it rests on:
a quoted line with its path and a symbol or a heading,
a command run in a throwaway repository under the run's own scratch with its count,
or the measurement files kept beside this page in
`doc/planning/cli-git-landing-index-reset-reads-every-changed-path-evidence/`.
Every Git claim is taken from the source or the manual of the release installed here
(`git version 2.56.1`) or from a probe of the gate read,
never from memory.

What the measurement of 2026-11-30 settled:

- A landing's cost on a change list of thousands of paths is **not** the proof that reads and hashes a written path.
  It is an unmeasured walk that reads and parses the commit's trees once for every name in the change list,
  paid even where the landing writes no entry and reads no file.
  It is a defect in code the project controls,
  and it is filed as [issue 6744](https://github.com/Aquaticats/Monochromatic/issues/6744).
- Every shape measured is inside the package's rule
  (`package/git-policy/cli/README.md`,
  "Latency requirements":
  the wrapper's time minus native Git's time is at most `max(5,000 ms, 2 x native time)`)
  except the commit past `MAX_CHANGES` with everything staged,
  which is outside it in four of eight passes.
  With the walk made cheap in an uncommitted build of the same release,
  that shape is inside it in six of six.
- The figures this page carried for the cost of the proof,
  and the 33.5 s and 34.9 s the record for issue 6546 reported,
  are withdrawn:
  the section "What was measured" says which,
  and the finding-by-finding section says why each could not stand.

What the owner's answer still decides,
in the section "The questions only the owner can answer":

- what a landing writes for a path the commit staged,
  where the staging index holds that path's stat data,
  and
- what a landing writes for a path where the staging index cannot be used.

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
for a commit that real Git built in a scratch repository
(a merge,
an amend,
a signed commit,
a change list past `MAX_CHANGES`),
every path that differs between the old and the new commit
(`src/native/index/index_reset_file_names_and_checksums.rs`,
`names_of`,
whose `IndexPaths::Derived` arm is the second case).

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

**A refresh through Git under the same lock is already paid.**
`keep_the_stat_data`
(`src/native/landing/service_land_follow.rs`)
asks `git update-index --refresh` about every entry outside the change list,
before the copy is installed,
so "then ask `git update-index --refresh`" is not a new kind of work.
The paths the reset wrote are left out of that question,
so a listed path whose entry already matched the commit and carries stale stat data is neither written nor refreshed.

**The proof's reading is bounded in bytes,
not in paths.**
`CONTENT_LIMIT` is 32 MiB for the whole landing
(`src/native/worktree/worktree_clean_content.rs`,
`CONTENT_LIMIT`),
and a file past what is left of it keeps the all-zero value
(`src/native/index/index_reset_worktree_stat_landing.rs`,
`record`).
So the proof's cost grows with the bytes of the written paths,
and a change list of many small files costs it almost nothing:
the measured `git commit -a` of 4,096 files read 48,045 bytes in all.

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
  the proof read 4,096 times,
  and the whole proof plus the reset came to 101 ms.
- A merge that lands a vendor drop,
  an amend,
  a rebase,
  or any commit real Git built,
  past `MAX_CHANGES` or not:
  the copy holds whatever the person had staged,
  so the read lands on every path of the commit the person had not staged,
  which is the whole of a vendor drop or an import.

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

Two conditions are in that sentence,
and the option that carries stat data needs both:
the contents of the path must match the tree being read
(so the index entry's object name must equal the landed commit's for that path),
and the index's stat must describe the file as it is now
(otherwise the entry is stale and the next command hashes the file anyway).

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

The eight passes,
in the order they ran (milliseconds):

```text
native Git    294   329   389   413   799   931  1107  1631
the wrapper  3271  3293  3309  3883  3903  4198  4279  4442
```

- the paired difference:
  **2,340 to 3,890 ms**,
  median 3,053 ms.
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

The eight passes,
in the order they ran (milliseconds):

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
and a gitlink `sub`.
That is 4,200 changed paths,
past `MAX_CHANGES` (4,096),
so the wrapper builds the commit with real Git in a scratch repository
and the landing's change list is derived from the two trees.
The record's change list also held a name that is not UTF-8;
this host's filesystem refused to create one
(`EILSEQ` on open,
from the run's own attempt),
so this shape has none.

The eight passes,
in the order they ran (milliseconds):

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

`tree_entries_at`
(`src/native/index/index_reset_tree.rs`) calls `entries_at` once for each name of the change list,
and each call starts at the root tree and reads and parses every tree on the way down
(`entries_at`,
`entries_of`).
`ObjectDatabase::read` holds no cache
(`src/native/repo_read/repo_read_odb.rs`,
`read`),
and `parse_tree` builds a fresh `Vec<TreeEntry>` with two `Vec`s per entry
(`src/native/repo_read/repo_read_tree.rs`,
`parse_tree`).
A name under one directory of N entries therefore costs one read and one parse of that directory's whole tree,
and a change list of N such names costs N parses of N entries:
4,096 x 4,099 = 16.8 million entries parsed for the `-a` shape,
which is what the counters read.

Its second cost is beside it:
`reset_paths`
(`src/native/index/index_reset.rs`) calls `selected` for every entry of the index against every name,
which is what `selected_calls=8,398,848` counts.

As the control that these two are what the time is made of,
the same release was built once with the walk changed in one way and nothing else:
each directory's tree is parsed once per walk and kept in a `HashMap` keyed by its object name.
Every count of work stayed the same
(`puts`,
the proof's calls and bytes,
`selected_calls`),
and only the parsing went away:
`tree_reads=2` and a walk of 599 ms for the `-a` shape,
623 ms for the staged shape.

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
What is left after the walk is the scan and the rest of the commit,
and the defect filed as issue 6744 is what stands between this landing and the rule's floor.

### What could not be measured

- Whether a merge,
  an amend,
  a rebase or an import costs the proof more than the shapes here.
  The proof's cost grows with the bytes it reads,
  and every shape here reads twelve-byte files;
  a vendor drop's files are larger,
  and the run did not make one.
- What the private index the client stages `-a` into holds.
  The service's own step list for a `-a` commit names one `git add` of 401 ms,
  so an index with the changed paths' blobs and stat data exists during the commit,
  and the run did not capture it before the service removed it.
  Whether its stat data equals the worktree files' in all nine fields is therefore open,
  and it is the premise the first option rests on.
- The record's 33.5 s and 34.9 s themselves.
  The record's build was a debug build at a load average of 123 to 186,
  its scratch has expired,
  and this release build under a load average of 12 to 38 measured the same shape at 2.8 to 7.6 s of landing.
  What the record's figure is compatible with is the walk at debug speed under that load,
  which is inference from the counters,
  not a re-measurement of it.
- Whether a packed tree changes the walk.
  A pack read may cache differently from a loose read,
  and every object of these fixtures is loose.
- How the shape behaves with `core.fsmonitor`,
  a sparse checkout or a split index,
  which the in-process update declines,
  and which the page says nothing else about.

## The defect this round filed

[Issue 6744](https://github.com/Aquaticats/Monochromatic/issues/6744) holds the walk and the scan,
with the counts above.
It is a defect in code the project controls,
not a decision for the owner,
so it is filed and not asked.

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
- The next command finds the entries clean and starts no Git for them
  (`SPEC.md`,
  "The next commit's staleness question finds the recorded entries clean and starts no Git for them").
- The differential controls compare the installed index against `git reset` byte for byte today,
  and this is the form they compare.

#### Cons

- The landing pays a read of a written path inside Git's `index.lock`,
  and the price is the bytes:
  4,096 files of twelve bytes cost 48,045 bytes read and hashed inside 101 ms,
  while a vendor drop of the same path count at a megabyte a file would read gigabytes.
- The bytes are read twice per changed path when the wrapper staged them itself,
  once for the object name and once for the proof.
- The cost grows with the bytes of the change list,
  and the shapes a person meets it in
  (a vendor drop,
  an import,
  an amend of a large tree) are the ones with the most bytes.

#### At the terminal

The person runs the commit,
and the shell returns when the last written file has been read and hashed.

```text
# the person's terminal, with the measurement above
$ git commit -a -m "edit four thousand files"
 4096 files changed, 4096 insertions(+), 4096 deletions(-)
# the landing reads 48,045 bytes in 101 ms of its own time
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
For the wrapper's own route that is the private index it built during the preparation;
for a commit real Git built it is the scratch index that Git staged into.
The landing would take the stat data from that index instead of proving the file again.

It would write that stat data only where **both** of Git's own conditions hold
(`git-read-tree(1)`,
"Single Tree Merge"):

- the staging index's object name for the path equals the landed commit's for that path
  (the contents of the path match the tree being read),
  and
- the file's `lstat` now reports exactly the nine fields the staging entry recorded
  (size,
  modification and change times to the nanosecond,
  device,
  inode,
  mode,
  user,
  group,
  and the change time's own second).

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
- It can miss an edit made inside the same second as the recorded stat data on a build whose comparison is to the
  second,
  which is what the Git installed here does
  (`read-cache.c`,
  `is_racy_stat`,
  and the gate read's probe 5).
  Git's own single tree merge misses it the same way,
  so the claim "nothing can be hidden that Git's own rule would not also hide" holds only with that limit named.

#### Pros

- A written path costs one `lstat` and no read,
  and the saving is the bytes the proof would have read:
  48,045 bytes on the measured `-a` shape,
  and everything a vendor drop's files hold.
- The entries stay clean for the next command,
  which is the property `SPEC.md` buys with the proof.
- It is Git's own rule,
  applied to a memory the wrapper already has.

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
- The racy rule has to be applied twice,
  once against the staging index's own time and once against the copy's,
  and the copy's times are already the live index's for that reason.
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
# today: the landing opens, reads and hashes all 4,096 files (48,045 bytes, 101 ms of its own time)
# with carrying: 4,096 lstat calls and no read, because the staging index already hashed every one of them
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

- The wrapper's own next command pays one hash a path,
  and native Git's next command pays a Git start and a hash a path,
  which is the cost `SPEC.md` names in its paragraph on the next commit's staleness question.
- A person who lands a vendor drop and then runs `git status` waits twice:
  once for the landing,
  once for the status.
  This option reverses the stat-data rule of the specification,
  which is the decision the second question asks about.
- The two index bytes the differential controls compare would change for every path a landing writes,
  so every control that asserts on stat data has to be restated.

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
  A refresh through Git under the lock is already paid today for the entries outside the change list
  (`src/native/landing/service_land_follow.rs`,
  `keep_the_stat_data`),
  so what is new here is a second one,
  after the lock.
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

Ranking:
C > A > D > E > F > B.

- **C over A**:
  both leave the next command clean entries,
  and C reaches them with one `lstat` a path where A reads and hashes every written file.
  A's price is the bytes of the change list,
  which is 48,045 bytes on the measured `-a` shape and grows with the files a vendor drop or an import carries;
  C's price is a field on the wire and in the journal,
  and it can do nothing where no staging index exists.
- **A over D**:
  A leaves the next command nothing to read and D hands it one hash a path plus one Git start,
  which is the trade `SPEC.md` records.
  The measured landing shows A's own read is small for small files (101 ms),
  so on this workload D buys less than the specification's price suggests,
  and on a vendor drop it buys the bytes back at the next command instead.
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

### Question 1: what a landing writes for a path the commit staged

**Header:**
landing stat data

**Question:**
When you run `git commit` through the wrapper,
its commit service finishes by rewriting the index entries of the
paths you committed so that `git status` shows them clean.
Each entry carries a record of the file's size,
inode and timestamps (its stat data) that lets Git skip reading the file next time.
Today the service writes that record only after it has opened the file,
read it and hashed it while it holds Git's index lock,
and it writes zeros where it cannot vouch for the file,
which makes the next command read the file instead.
That read is bounded by the bytes the commit changed:
a `git commit -a` of 4,096 twelve-byte files read 48,045 bytes in 101 ms of the landing's own time,
and a vendor drop's files would cost the bytes they hold.
The same measurement found a separate,
larger cost in the landing,
2,340 to 3,890 ms of paired difference over native Git for that commit,
which is a defect filed apart from this question as issue 6744.
What should the landing write for a path the commit staged?
Ranking:
carry the stat data the commit's own staging recorded > keep today's proof > write zeros.
Carrying reaches clean entries with one `lstat` a path and no read,
and the proof reaches the same clean entries at the price of the read,
so carrying ranks above it;
the proof leaves the next command nothing to read where zeros give it one hash and one Git start,
so the proof ranks above zeros,
and zeros win only where holding the lock for reads matters more than the next command.

**Options:**

1. **Carry staging stat data (Recommended)** How:
   for each path the commit staged,
   the landing writes the stat data the staging index recorded only when that
   index's object name for the path equals the landed commit's,
   and the file's current stat equals the recorded one in all nine fields;
   every other path gets zeros.
   Changes for good:
   the request or the journal names the staging index,
   two code paths exist (a request from an older release and a restart that lost the staging index have none),
   the controls that compare the installed index with `git reset` are restated,
   and the plan page's line that a landing never takes stat data from the capture is amended.
   Gives up:
   the second read as proof,
   so correctness rests on Git's own stat rule,
   as native `git commit` does,
   and on a build whose comparison is to the second an edit inside the recorded second is missed,
   exactly as Git's own single tree merge misses it.
   Example:
   after editing 4,096 files and running `git commit -a`,
   the landing's 4,096 opens,
   reads and hashes become 4,096 `lstat` calls (the 4,096 reads that stage the files stay),
   and the next `git status` prints nothing;
   a file you edited again after the commit was staged differs in `lstat`,
   gets zeros,
   and `git status` prints ` M` for it.

2. **Keep today's proof** How:
   unchanged;
   the landing reads and hashes each file it writes,
   records stat data only when the bytes equal the commit's (at most 32 MiB read per landing),
   and writes zeros elsewhere.
   Changes for good:
   nothing.
   Gives up:
   a read of every committed file that was not staged beforehand,
   inside the index lock,
   whose price is the bytes it reads.
   Example:
   the same `git commit -a` reads 48,045 bytes in 101 ms of the landing's own time,
   and the next `git status` prints nothing.

3. **Write zeros,
   skip proof** How:
   the landing writes all-zero stat data for every path it writes,
   as `git reset --no-refresh` does,
   and reads no file.
   Changes for good:
   reverses the stat-data rule in the package's specification.
   Gives up:
   clean entries after landing;
   the next command,
   and the wrapper's next commit,
   hash every landed path and start one Git.
   Example:
   after the same commit the first `git status` hashes 4,096 files;
   a file you edited since still shows as ` M` (checked with plain Git 2.56.1:
   a zero-stat entry for an edited file shows as modified).

### Question 2: what a landing writes where the staging index cannot be used

Asked only if the answer to question 1 is carrying.

**Header:**
no staging index

**Question:**
Carrying cannot apply to a path when the request came from an older release,
when a restarted service no longer has the staging index,
or when the landed commit is a replay of the staged one after the branch moved and its object name for
the path differs from the staged one.
What should the landing write for such a path?
Ranking:
prove by reading > write zeros.
Proving by reading reaches clean entries on these shapes at the price of keeping the proof and its five conditions;
zeros reach one code path but leave each such path for the next command to read,
with one Git start.

**Options:**

1. **Prove by reading (Recommended)** How:
   today's proof for those paths only.
   Changes for good:
   nothing beyond question 1.
   Gives up:
   the proof's code stays,
   and these shapes keep the read inside the lock.
   Example:
   a replayed `git commit -a` of 4,096 files reads them as today and leaves the next `git status` empty.

2. **Write zeros** How:
   zeros for those paths.
   Changes for good:
   the proof's code goes.
   Gives up:
   clean entries on these shapes.
   Example:
   after a restart that lost the staging index,
   the first `git status` hashes the landed paths.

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
  and that is what the two questions weigh.
- **Whether any of this should be a flag.**
  Adopted with the owner's veto open:
  no flag,
  and the ranking above says why F ranks below A and E.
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
and that the proof's bound is bytes rather than paths.

### Finding 6 (should fix): Option 1's premise is unverified on one route and conflicts with a recorded design line

**Partly answered.**
The conflict with the plan page's line is now stated in the option's cons,
with the sentence quoted.
The premise is verified for the wrapper's own route only as far as this:
the service's step list for a `-a` commit names one `git add` of 401 ms,
so an index holding the changed paths' blobs and stat data exists during the commit.
What the run did not do is capture that index before the service removed it,
so whether its stat data equals the worktree files' in all nine fields is open,
and "What could not be measured" says so.
The shapes real Git builds keep the read,
which is the second option's question.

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
which the specification already applies in bytes.
Running the proof in parallel inside the lock would shorten the 101 ms the proof costs on the measured shape,
which is not where the time goes.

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
