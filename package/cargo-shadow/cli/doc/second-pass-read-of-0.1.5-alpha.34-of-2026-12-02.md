Unapproved and non-final:
the owner declares completion.
This is the reader's own text,
committed on 2026-12-02 as the reader wrote it,
with the line breaks this repository's Markdown linter asks for and no other change.
The reader says in its last section what it did not read:
this read is not whole.
What was done about each finding is in the README of this package and in the decision record named there.

Second pass (same vendor),
not an independent review;
unapproved and non-final

FINDINGS:
0 High,
0 Medium,
3 Low

VERDICT:
DOES NOT MEET THE BAR

# Second-pass release read of `monochromatic-cargo-shadow` 0.1.5-alpha.34, against 0.1.5-alpha.33

Written at 2026-12-02 (plain `date` showed 22:58 -05:00 at the start).
Only the owner declares completion.
This is a second pass by a Claude model (Sonnet 5.5) on a release whose rounds were written by agents of the same vendor.
It is not an independent review,
and this read is INCOMPLETE in the ways listed under "What I did not read or run":
the README was not read whole,
and the earlier-reads page was not read.

## The tags read, and how I know each thing

Tags:
`monochromatic-cargo-shadow-v0.1.5-alpha.34` (`15218cefac`) and `monochromatic-cargo-shadow-v0.1.5-alpha.33` (`256951ca2c`).
Both were exported with `git archive <tag> package/cargo-shadow/cli package/dependency-catalog | tar --extract` into `export-alpha34` and `export-alpha33` of my scratch folder.
Every path and line below is a line of the file as the newer tag holds it,
read from the export.
"Reasoned" means I read source and traced it;
"Ran" means a read-only command showed it (`git archive`,
`diff`,
`rg`,
`sed --quiet`,
`gh issue view`,
plain `date`).
I ran no build,
no test,
no `cargo`,
no `mise`,
no `pnpm`,
no crate program,
no mount,
no `sudo`,
no `systemctl`,
and set no clock.
I fetched nothing from outside this machine;
every kernel fact below is from my own knowledge and is labelled so.
`gh issue view <n> --comments` printed nothing on this machine (0 bytes,
exit 0),
so I read the issues with `gh issue view <n> --json title,state,body,comments`.

The diff between the tags,
whole,
Ran (`diff --recursive --brief`,
then `diff --unified` of each file):
`Cargo.toml` and `Cargo.lock` change only the version;
`mise.toml` changes the `test` task (issue 6439);
`src/lib.rs` adds one `mod test_task_endings_tests;`;
`src/test_task_endings_tests.rs` is new (outline read,
not every line);
`src/lean_sizes.rs` is the mend of issue 6895 (read whole);
`src/lean_size_caps_tests.rs` adds the 6895 control and carries the 6903 change (diff read whole);
`README.md` changes (diff read whole,
every hunk);
three Markdown pages are new (the kept alpha.33 read,
the 6895 round page,
the 6903 round page;
the 6895 page read at its Step 3 to Step 5 and its headings,
the 6903 page not read).
`package/dependency-catalog` is identical between the tags.
Nothing else in `src` differs,
so the removal paths (`lean_removal/*`,
`lean_idle_trees/*`,
`lean_unit_removal.rs`,
`lean_run_records.rs`,
`lean_mounts/*`) are byte-identical to alpha.33.

Severity scale (the alpha.33 read's own,
which is the alpha.32 read's):
High is a wrong removal at no fault or one fault in a state a real account can be in without doing anything unusual.
Medium is a wrong removal at one fault or none in a state that needs something unusual of the account,
or a sentence that would make a person act wrongly.
Low is a sentence that says more or less than the code does,
or a wrong removal at one fault in a state this account cannot be in.
The bar counts a wrong removal at no fault or one fault whatever its severity.

## The answer to the bar's question

This release does not meet the bar,
by one finding,
L-1 below,
reasoned from source and not run.
L-1 is the file-shaped twin of L-1 of the alpha.33 read:
the measuring walk was mended for a mount of a directory and of another file system's entry below a directory,
and not for a file mounted over a unit's file.
It needs one fault (a file bind-mounted over a file of a unit) and one ordinary condition (the profile directory's own bytes under its cap by less than that file's size,
with units older than the grace period).
As with the alpha.33 read,
if the owner rules that a mount inside a build tree is no state the bar counts,
this read names nothing else at no fault or one fault and the verdict would read MEETS THE BAR.
I did not take that decision for the owner.

## Findings

Count:
High 0,
Medium 0,
Low 3.
Only L-1 counts against the bar.

### Low

#### L-1: the size walk still counts the bytes of a file mounted over a file, and the cap's figure and README say otherwise

Faults needed:
1.
The fault is a mount of a file over a file of a unit (`mount --bind <a file> <a unit's file>`),
the same one thing the alpha.33 read counted for a directory.

Where,
at the newer tag:
- `src/lean_sizes.rs:108` to `:111`:
  `let device: u64 = match fs::symlink_metadata(path) { Ok(found) => found.dev(), ... }`.
  The boundary is the device of the entry the walk was GIVEN.
- `src/lean_sizes.rs:131`:
  `if metadata.dev() != device { continue; }`.
- `src/lean_sizes.rs:134` to `:147`:
  only the `metadata.is_dir()` arm asks `crate::lean_mounts::a_mount_begins_at(&current)`.
- `src/lean_sizes.rs:156` to `:163`:
  the non-directory arm asks nothing:
  `if metadata.nlink() <= 1 || seen.insert(Identity { .. }) { total.bytes += count_bytes(&metadata); }`.
- `src/lean_unit_reader.rs:360` to `:367` (old layout):
  a unit's `paths` are `.fingerprint/<label>`,
  `build/<label>` and every file of `deps/` named `<name>-<hash>[.<ext>]` (`deps_by_hash`,
  `:312` to `:326`).
  So in the old layout a `deps` file IS the entry the walk is given,
  and its `device` is its own:
  the comparison at `:131` is vacuous for it,
  and nothing asks the kernel about a file.
- `src/lean_size_caps.rs:101` to `:114` sums `add_tree_bytes` over every path of every unit and incremental directory;
  `:116` returns no removal when `total <= cap_bytes`;
  `:121` `let over: u64 = total;` and `:134` print the same `total`,
  so the figure compared and the figure printed come from the one walk.

Trace,
Reasoned:
`lstat` of a file with a file mounted over it shows the mounted file (its size,
its device).
A file of another file system,
or of the same one,
mounted over `deps/libfoo-<hash>.rlib` is counted whole as a unit path.
A file of the same file system mounted over a file below a directory (a `.fingerprint` or `build` folder) is counted too,
because its device equals the directory's.
(A file of another file system below a directory is left by `:131`.)
The cap therefore weighs bytes that no removal of the unit frees:
the claim is `renameat_with(.., RenameFlags::NOREPLACE)` (`src/lean_removal/claim_into_trash.rs:173`),
which I expect the kernel to refuse for a mount point (EBUSY;
from my knowledge of `vfs_rename`,
not fetched,
not run).
The unit's other paths are claimed and removed;
the mounted file stays.
Units older than the grace period go on a figure that includes that file.

What is lost:
units older than the grace period (seven days) that a measure of the profile directory's own files would have kept:
compiler outputs,
which a build makes again.
Nothing the mount shows is deleted.
Has a real run met it:
no,
so far as the repository's records show;
the 6895 round names no file mount,
and its control mounts a directory and a tmpfs only (`src/lean_size_caps_tests.rs`,
`mount_bind` of a folder and `mount_a_tmpfs`).
It is an unusual state (a file mounted over a rustc artifact),
which is why it is Low;
by `SZ3` the state loses a rebuild.

Words that say more than the code:
`README.md:3026` to `:3033` ("The figure is the profile directory's own:
the walk that measures enters nothing a mount shows and nothing on another device than the entry it was given ...
so a cap weighs only bytes its own removals can free"),
the TSDoc of `add_tree_bytes` (`src/lean_sizes.rs:65` to `:84`,
"entering nothing the deletion walk leaves"),
and the round page's "The figure a cap weighs can only shrink,
so no cap evicts more than it did" (true as a comparison with alpha.33;
see "What holds up").

Also found while tracing it:
the device comparison at `:131` is covered by no control that fails without it.
The 6895 control's tmpfs folder is a mount root,
so `a_mount_begins_at` leaves it even if `:131` is deleted;
the comparison matters only for a file of another file system below a directory,
which no control builds.
That alone loses nothing today (one sentence by `SZ1` to `SZ3`).

Smallest mend:
ask `a_mount_begins_at` in the non-directory arm too,
before the file's bytes are counted (the kernel sets the mount-root attribute for a file bind mount as for a directory;
from my knowledge,
not fetched),
which costs one more `statx` per file;
one control:
a unit whose `deps` file has another file bind-mounted over it,
in the namespace the 6891 and 6895 controls already build,
asserting the cap's total does not include it.
If the owner prefers words (the state loses a rebuild and no run has met it),
the README sentence and the TSDoc say "no directory a mount shows and no entry of another device" and name a file mounted over a file as a limit;
by the alpha.33 read's own note a sentence does not move a one-fault state out of the bar.

#### L-2: the README says a file name "ends in" `toml`, `ts`, `rs` and the code reads an extension

Not a wrong removal,
so no fault count applies.
`README.md:3229` to `:3231` say the names that protect a volume or image are read from "every file below it whose name ends in `toml`,
`ts`,
`rs`,
`sh`,
`yml` or `yaml`".
The code calls `extension_is(path, known)` (`src/lean_container_references.rs:71`),
which is `path.extension() == wanted` (`src/lean_text.rs:64` to `:72`):
a file named `notes-ts` or `.toml` has no extension and is not read,
and `Foo.TS` is not read (a case-sensitive comparison).
Everything else of the new README paragraph matches the code:
six extensions (`:51`),
the `Containerfile` and `Dockerfile` prefixes (`:68`),
512 KiB with `<=` (`:54`,
`:118`),
nine skipped folders (`:38`,
`:180`),
no linked file (`:174`,
`entry.file_type()`).
A person who reads "ends in" can think a file protects a volume that does not;
a volume's contents cannot be made again.
No run has met it that I can find.
Mend (one sentence):
"whose extension is".

#### L-3: the README does not say that a host where the kernel cannot say leaves the size cap measuring only files

Not a wrong removal (it keeps),
so no fault count applies.
`README.md:3026` to `:3033` say that where the kernel cannot say whether a directory is the root of a mount the walk "counts it as one".
`a_mount_begins_at` answers `Mounted` for every refusal and for a mask without the attribute (`src/lean_mounts/is_a_file_system_mounted_there_now.rs:262` to `:266`,
`:332`),
and `src/lean_sizes.rs:145` asks it of every directory,
the entry the walk is given included.
So on such a host every unit path that is a directory (`.fingerprint/<label>`,
`build/<label>`,
an incremental folder) measures 0,
and the cap sees only the files that sit directly in `deps`;
a profile directory can then grow past its cap and nothing is evicted.
The deletion side of that host is said (`README.md:4025` to `:4036`,
the claim stays in the trash);
the cap side is not.
This host (kernel 7.3.6) is not such a host (one sample of this machine's kernel version only).
Nothing is removed wrongly;
the loss is a cap that does not hold.
Mend (one sentence,
by `SZ3`).

## States that need two or more faults

None is new in this release's code.
Limits the README should state,
and whether it does at the newer tag (each phrase found by `rg --fixed-strings`):
1. A file system mounted over an automount trigger when the pass read the mount table,
   which then expires during the pass,
   and whose daemon is then killed (two faults).
   Stated now:
   `README.md:2888` onward ("Two further states need two faults each and are stated here as limits",
   alpha.33 read's state 1).
   Mended in words by this release.
2. A mount point this account may search and not list (mode `0o111`) that no reading names,
   whose file system is away (two faults).
   Stated now in the same paragraph;
   the code matches (`src/lean_mounts/absence.rs:718` `holds_nothing` returns `false` when the listing is refused,
   and an empty listing is the only "nothing").
3. A lazy unmount inside the one instant between the last look and the rename:
   stated at `README.md:2749` ("the only way past both halves is a lazy unmount"),
   and the new sentence after it ("No state built reaches a wrong removal through that instant") is what the alpha.33 read's L-3 asked for;
   I read the sentence,
   not the page it cites.
4. A mount inside a journal folder between the journal's rename to `.done` and its removal (two faults):
   new in the README at `:1798` onward;
   the code is `fs::remove_dir_all(done)?` (`src/journal_done_marker.rs:134`),
   which asks no mount question,
   as the sentence says.
5. A mount made at the instant between the deletion walk's kernel question and its listing;
   a directory swapped for a link between its `lstat` and its `read_dir`:
   unchanged,
   still two faults each,
   still not in the README as such (the alpha.33 read's states 2 and 3;
   I did not re-check the README for them).

## The four states, counted

This release changed no code of the four states (`lean_clock*.rs`,
`lean_idle_trees/*`,
`lean_removal/*`,
`lean_podman_*` are byte-identical to alpha.33),
so no count changed:
1. The instant between a pass's last look and its rename,
   reached by a lazy unmount:
   unchanged;
   no state built is a wrong removal;
   the README now says so (`README.md:2749` onward).
2. A tree below a mount point whose file system leaves during a pass,
   on the arms where the question cannot be asked:
   unchanged (two faults for the refusal and mask arms;
   the automount arm is two faults,
   now stated).
3. The three clock states and the clock stepped back and forward:
   unchanged;
   the sentence at `README.md:3499` is still there.
4. A Podman volume removed by creation age and the clock:
   unchanged in code;
   the README now also says which files protect a volume (L-2 here is a wording slip in that new paragraph).

## What the alpha.33 read found, and what became of each

### L-1 of alpha.33 (size walk crosses a mount): mended for directories, not for a file mounted over a file
In code:
`src/lean_sizes.rs:131` leaves an entry on another device;
`:145` leaves a directory the kernel answers a file system is mounted at,
before its own bytes are counted.
The walk takes the root entry's device and asks the question of the root itself:
a directory root that is a mount root measures 0 (keeps more).
Where the kernel cannot say:
`a_mount_begins_at` answers "mounted",
so the walk takes the smaller figure (`:145`);
the consequence is L-3 here.
Same-fs bind mount of a directory:
left by `:145`,
not by `:131` (same device),
shown by the control's own assertion that the mount point has the unit's device.
A mount of another file system (a tmpfs):
left by `:131`,
and also by `:145` (it is a mount root).
A file mounted over a file:
not asked (L-1 here).
Figure compared and figure printed:
one walk (`src/lean_size_caps.rs:101` to `:121`,
`:134`).
Other measuring walks:
every caller of `add_tree_bytes` or `tree_bytes` is `lean_size_caps.rs:104`,
`:111` (the cap),
`lean_unit_removal.rs:125`,
`:129` (the dry run's printed bytes only;
a real run prints `delete_claimed`'s bytes,
`:224` to `:226`),
`lean_run_records.rs:265` (the records' own byte cap),
`lean_idle_trees.rs:455` and `lean_rustup_toolchains.rs:389` (printed bytes of a dry run).
I read each:
a smaller figure only keeps more or prints less;
none uses a figure as grounds to remove except the two caps,
and for those I showed the removed set can only be a prefix of what alpha.33 removed (the removal loop `lean_size_caps.rs:122` to `:133` stops when `total <= cap`;
the new `total` is the old one less excluded bytes,
and each unit's bytes shrink by its excluded part,
so a prefix that satisfied the old stop satisfies the new one).
The control (`a_mount_below_a_unit_is_counted_neither_by_the_size_cap_nor_by_its_figure`,
`src/lean_size_caps_tests.rs`) can fail:
without `:145` the bind mount adds a megabyte and a mount point's own size,
the total passes the cap,
and the older unit is removed (`outcome.units` is 1).
It would also pass if the walk measured nothing at all (no control shows a positive figure after the mounts);
that is fail-safe (it keeps).
I did not run it;
the round page says it was committed red in `fcde0096b9` and green after `21e8ba1de6` (a record,
not mine).

### L-2 of alpha.33 (which files protect a volume): mended in words, with one wording slip
The new paragraph at `README.md:3229` to `:3254` matches the code except "ends in" (L-2 here).

### L-3 of alpha.33 (what a host where the kernel cannot say costs): mended
`README.md:4025` to `:4036` says the claim stays in the trash,
nothing is freed,
the line names the one part that stayed,
and the sweep leaves it again.
Against the code:
the first directory the walk asks about is the claimed entry's own folder (`src/lean_removal/deletion_walk.rs:196` and `:208`),
and the sweep goes through `delete_claimed` again (`src/lean_removal/trash_sweep.rs:243`).
It matches.

## Walks of the crate beyond the mend

The 6895 round lists every walk (its Step 3) and the README lists them at `:4037` onward.
I ran my own searches over `src` (all names `read_dir`,
`remove_dir_all`,
`remove_dir`,
`remove_file`,
`rename`,
`symlink_metadata`,
`walk`,
`stack`,
`pending`) and compared:
the removals are `delete_entry` (`deletion_walk.rs:218`,
`:247`,
`:266`),
the one `remove_dir_all` of the journal (`journal_done_marker.rs:134`),
the empty trash `remove_dir` calls,
the timer file `lean_service_units.rs:260`,
the staging reaper `lean_progress.rs:583` and `rustup toolchain uninstall` / `podman` (programs I did not read).
I found no walk that removes and is missing from the round's list.
I opened `lean_build_trees/profile_directories.rs:146` to `:190` (it enters a mount as any folder,
as the README says;
a mount over a profile directory hides what is beneath it,
and what is beneath it is not removed because the deletion walk leaves the mount root),
and `src/crates.rs:143` to `:180` (a `read_dir` descent that removes nothing).
I did not open `list_trees.rs`,
`pin_sources.rs`,
`member_paths.rs`,
`implicit_members.rs` or `control_group_stop_listing.rs`;
I rely on the round page's account of them and on the README sentences,
and say so.

## What holds up

- The removal paths are byte-identical to alpha.33,
  so the alpha.33 read's account of the deletion walk stands:
  `deletion_walk.rs:187` (device),
  `:208` (kernel question before the mode is widened and before the listing),
  the claim by `renameat_with ... NOREPLACE` (`claim_into_trash.rs:173`),
  the identity checks before and after it.
- The mend only shrinks the figure,
  relative to alpha.33;
  no cap evicts more than it did (shown above for the caps;
  the other callers print).
- The accepted limits are still stated in the README at the newer tag:
  `README.md:2888` (the rule kept and the limit accepted),
  `:2926` ("a register it cannot read keeps nothing"),
  `:3499` (a machine whose `/proc/uptime` cannot be read),
  `:3986` (the interval a swapped path has to fit in),
  `:2749` (the lazy unmount instant);
  found by phrase,
  not re-read whole.
- The `test` task's endings (issue 6439):
  `mise.toml` returns 0,
  100,
  1 or 69 by the branches I read in the diff;
  `src/test_task_endings_tests.rs` reads the task's own script out of `mise.toml` and asserts the status and the ending line for a whole run,
  a degraded run that passed (69) and a degraded run with a failed test (100).
  I did not run it and read its outline only.
  The README states honestly that a 69 run was not reached on real hosts.
  This is not on a removal path.

## What I did not read or run, and why

- The README whole (4,847 lines at the newer tag).
  I read every hunk of its diff with two lines of context,
  and the lines named above by `rg`.
  I did NOT read the rest,
  so I cannot say no other sentence of the README says more or less than the code.
  I ran out of the read's context budget before the README,
  having spent it on the code that decides the verdict.
- The earlier-reads page (`second-pass-reads-of-the-alpha-releases-what-each-confirmed.md`) and `rg 'the bar'` over it:
  not read.
  I used the bar and the counting rule as the brief and the alpha.33 read state them.
  The statements "limits the project already accepted" above come from the alpha.33 read's list and the README phrases,
  not from that page.
- The 6903 round page and the body of issue 6439 beyond its first lines (the issue is still OPEN on this machine although the brief says merged as `0c133a35f1`;
  I report that and make nothing of it).
- Whole files of the removal paths:
  I relied on the byte-identity of those files to the ones the alpha.33 read read whole,
  and read afresh only `lean_sizes.rs`,
  `lean_size_caps.rs`,
  `lean_unit_removal.rs`,
  `lean_unit_reader.rs`,
  `lean_removal/claim_into_trash.rs`,
  `lean_removal/deletion_walk.rs` (`:165` to `:275`) and the mount question (`:200` to `:345`).
  What I opened that the alpha.33 read named as "not read at all":
  none;
  what I opened that it did not:
  the callers of the size walk in `lean_idle_trees.rs:435` to `:475`,
  `lean_rustup_toolchains.rs:375` to `:410` and `lean_run_records.rs:240` to `:340`,
  and `crates.rs`.
- Not run:
  no build,
  no test,
  no crate program,
  no mount;
  every "I expect" about the kernel (a mount point cannot be renamed;
  a file mount shows the mounted file to `lstat`) is from my knowledge,
  not fetched and not run.
- This machine's state:
  not sampled with `findmnt`;
  I made no claim from it except that the kernel here is 7.3.6 (from the environment line of my brief).
