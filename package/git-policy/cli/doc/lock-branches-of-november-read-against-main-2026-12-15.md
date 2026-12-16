# The November lock branches read against main, 2026-12-15

A Pi run wrote this page.
Nobody has checked it.
Unapproved and non-final:
the run that wrote it is a Pi run on a writer pool,
it changed no code,
built nothing and ran no test,
and the owner declares completion.
This report cites no owner acceptance,
rejection or requested edits.

Tried since with the installed 0.6.1-alpha.107,
on 2026-12-15:
with `GIT_DIR` naming an ordinary folder that holds `Cargo.lock`,
`yarn.lock` and `index.lock`,
`git status`,
`git add` and `git fetch` left every file.
The trial had no record of an ended holder,
so it does not show the case with one.

## What this page answers

Each unmerged branch of November 2026 that worked on a lock a killed Git left,
or on the folder that records its holder,
is answered against `main` of 2026-12-15 for four questions,
and sorted into one of four kinds:

- on `main`,
  in this or another form;
- decided against,
  or overtaken by a later design;
- missing,
  and either a real run met the state or work can be lost;
- missing,
  and neither.

The line numbers in `package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md`
are as read at the worktree's base commit `368f225b48`.
Local `main` moved by nine commits while this page was written (`5e28a4b2da`);
its added lines in both files fall after every cited line,
so the cited lines did not move.

## How the reading was done

- `git log`,
  `git show`,
  `git diff`,
  `git merge-base --is-ancestor`,
  `git rev-list --left-right --count` and `git branch --contains`
  for each branch against `main`.
- `rg` over `package/git-policy/cli/src`,
  `package/git-policy/cli/doc`,
  `package/git-policy/cli/SPEC.md`,
  `package/git-policy/cli/README.md`,
  `doc/decision`,
  `doc/handover`,
  `doc/planning` and `doc/troubleshooting`
  for each behaviour and each decision phrase.
  Long listing files (`.tsv`,
  `.txt` evidence lists) were left out of the doc searches.
- `gh issue list --repo Aquaticats/Monochromatic --state open --search <words>`
  and `gh issue list --state all` for related issues,
  and `gh issue view` for 6414,
  6427,
  6466,
  6468 and 6923.
- The branch test counts in the lists are the brief's:
  the names each branch adds,
  looked for on `main` of 2026-12-15.
- Nothing was built,
  no test was run,
  no package was installed,
  and no file outside this page was changed.
- The page was checked with the repository Markdown linter,
  which reported no findings.
- No synthetic host load was generated.
  No process,
  service or unit was left running by this run.

## The branches, measured

- `fix/git-policy-cli-lock-a-killed-git-left-is-cleared-on-a-volume-where-births-are-equal-by-a-record-the-wrapper-wrote`,
  tip `f4b1fdf476` (2026-11-14T21:05:48-05:00),
  19 commits ahead of `main` and 26584 behind,
  merge base `74cd4d458b`,
  18 files,
  3447 insertions and 56 deletions;
  0 of its 28 test names stand on `main`.
- `fix/git-policy-cli-abandoned-lock-is-cleared-in-the-repository-a-commands-own-options-name`,
  tip `8fc019140e` (2026-11-16T09:37:54-05:00),
  4 commits ahead of `main` and 27180 behind,
  merge base `e7474d6803`,
  8 files,
  675 insertions and 60 deletions;
  0 of its 8 test names stand on `main`.
- `fix/git-policy-cli-lock-a-killed-git-left-is-recorded-and-cleared-for-a-reference-lock-end-to-end`,
  tip `3cede80340` (2026-11-16T15:04:31-05:00),
  51 commits ahead of `main` and 25777 behind,
  merge base `6111863db9`,
  28 files,
  7271 insertions and 88 deletions;
  0 of its 57 test names stand on `main`.
- `fix/git-policy-cli-lock-holders-folder-of-a-repository-is-accounted-for-by-the-controls-that-count-what-a-command-left`,
  tip `0746af9337` (2026-11-16T13:49:49-05:00),
  39 commits ahead of `main` and 25789 behind,
  merge base `15fced6b22`,
  37 files,
  6331 insertions and 321 deletions;
  0 of its 39 test names stand on `main`.
- `fix/git-policy-cli-watch-for-a-killed-gits-lock-costs-a-git-start-nothing-that-grows-with-the-folders-under-the-git-directory`,
  tip `f6dce5b9f7` (2026-11-18T22:13:51-05:00),
  55 commits ahead of `main` and 25777 behind,
  merge base `6111863db9`,
  28 files,
  7356 insertions and 88 deletions;
  0 of its 58 test names stand on `main`.

The first,
third and fifth branches are one chain:
`f4b1f476` is an ancestor of `3cede80340`,
and `3cede80340` is an ancestor of `f6dce5b9f7`.
The second and fourth branches are separate lines.
The fourth branch was reviewed under issue 6427 (closed on 2026-12-03);
the second was named by no issue.

## Piece one: the watcher and the per-lock record (branches one, three and five; last round `f6dce5b9f7`)

### What the chain does

- Branch one (`f4b1f476`) opens an inotify watch on a Git directory and every folder below it
  before a Git that may take a lock starts,
  records each lock whose PID file names its own child as one pinned file under
  `<common-git-dir>/cli-git-lock-holders/pinned/`,
  and clears an index lock when the pin holds the standing inode,
  the PID file still names the recorded number,
  and the Git the record names is gone.
- Branch three (`3cede80340`) adds reference locks and the wrapper's ladder steps,
  watches every start that may take a lock,
  and makes the sweep and clearance safe against lost event queues,
  nested folders and re-entry.
- Branch five (`f6dce5b9f7`) is the last round of the chain:
  it opens only the lock directories a Git start needs,
  publishes only pins still owed by the watcher,
  reports fresh takes before retiring old pins,
  and exercises watched runners in reference namespaces.

### Does `main` do this today? Yes, in another form

The outcome the chain exists for is on `main`:
a lock a killed Git left is cleared where the lock and its PID file carry the same birth stamp,
on a record the wrapper wrote,
for `index.lock` and for reference locks.

- Commit `c9502c823f` (2026-11-30,
  merged into `main` by `8783f35f11`) adds the equal-stamp arm:
  `evidence_of_the_pid_file` in
  `package/git-policy/cli/src/waiting_your_turn_to_change_git_files/clearing_the_locks_left_by_processes_that_have_ended/abandoned_lock_proving.rs`
  lines 419 to 434 answers `Evidence::PidFileAtTheLocksStamp`
  when the PID file beside the lock has the lock's own birth stamp
  and a record of this repository names that number;
  line 309 uses it in `clear_one_against`.
- The record is the per-process record already on `main`,
  written before the first Git of a command starts:
  `lock_holder_records.rs`
  (`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/the_proof_that_says_which_process_holds_a_lock/lock_holder_records.rs`)
  lines 113 to 132 and 327 to 348.
  It names the wrapper's own process (`self`) and each Git it starts (`child`),
  with its birth identity.
- The rule and its limit are in `package/git-policy/cli/SPEC.md` lines 17086 to 17115
  (heading "The lock files a killed command left,
  and the record that proves its holder gone") and in `package/git-policy/cli/README.md` lines 6298 to 6312:
  "or it carries **the lock's own birth stamp** and a record of this repository names the number."
  (`SPEC.md:17093`).
- Controls on `main`:
  `an_index_lock_a_killed_merge_left_is_cleared_when_its_births_are_one_stamp`
  (`binary_killed_holder_lock_tests.rs:658`),
  `every_lock_file_a_killed_command_can_leave_is_cleared_on_the_same_proof`
  (`binary_killed_holder_lock_tests.rs:855`),
  `a_reference_lock_a_killed_wrapped_git_left_is_cleared_by_the_next_command`
  (`binary_stale_ref_lock_tests.rs:472`),
  and `a_lock_whose_file_system_records_no_birth_time_is_kept_and_named`
  (`binary_killed_holder_lock_tests.rs:707`).

What is not on `main` is the mechanism of the chain:

- No file of `main`'s `package/git-policy/cli/src` holds `lock_watch`,
  `lock_bindings`,
  `OwnLineBeforeBecomingGit`,
  a `pinned/` folder,
  a `.hold` name or a `.lock-path` name;
  `rg -n 'inotify|IN_Q_OVERFLOW|IN_CLOSE_WRITE|IN_CREATE|lock_bindings|lock-path|\.hold'`
  over that folder returns nothing,
  and `git ls-files package/git-policy/cli | grep -E 'lock_watch|lock_bindings|cli-git-lock-holders/pinned'`
  returns no file.
- `main` does not watch lock folders;
  it writes one record per process before the first Git starts
  and reads that folder once for a whole pass
  (`SPEC.md:17374`:
  "The record folder is read **once for the whole pass**").

### Did the project decide for or against it?

The project decided for the outcome and chose a different proof.
The brief of issue 6414,
`doc/handover/briefs-written-by-rounds-2026-11-30/handover-open-issues-of-the-git-wrapper-from-6404-to-6436-are-triaged-and-a-brief-is-written-for-each-that-is-ready/6414-a-killed-gits-lock-is-cleared-where-both-births-are-equal.brief.txt`
lines 90 to 106,
told its round to read the held branch at `f6dce5b9f7`
and listed "a hard link to the lock's PID file standing in for the two stamps,
as the held branch's design of 2026-11-14 had it" among the designs to drop or keep.
Its commit `c9502c823f` says:
"The equal stamp is now decided by the record the same proof already reads:
a command of this repository writes down every Git it starts,
with the birth identity it started,
before that Git can take a lock".
`SPEC.md` lines 17248 to 17261 record the held branch's design by name and price it:
the branch "watches the lock folders before every Git start and writes one record per take" (`f6dce5b9f7`,
2026-11-18T22:13:51-05:00),
at "a Git start of 1.04 times this one with 3,000 folders below a Git directory,
and at 350.88 ms against 1.06 ms here from a Git's death to the wrapper's exit with 100 locks";
line 17261 adds that "An earlier tip of that branch also named a live writer's lock with
an `rm` command on every later command."
Issue 6414 is closed (2026-12-02T10:48:49Z).
Its comment of 2026-12-02T10:48:48Z says the equal birth stamp now decides under a record,
cites `8783f35f11`,
and names the controls above.

### Is there an open issue for it?

No.
`gh issue list --repo Aquaticats/Monochromatic --state open --search 'killed Git lock'`
and the searches `'lock watcher git policy'`,
`'lock_watch'` and `'abandoned lock'` return no open issue for this clearing;
the open results are unrelated held-branch or other-package issues.
Issue 6414 is closed.
Issue 6923 (open) is about the cost and cleanup of the lock-holder record folder,
not about this clearing.

### Sort

**On `main`,
in another form.**
The goal (clearing a killed Git's lock where both birth stamps are equal,
by a record the wrapper wrote) is on `main` through `c9502c823f` and `8783f35f11`.
The inotify watcher and per-lock pin of the chain were not merged;
`SPEC.md:17248-17261` records their design and price as the alternative main did not take.

## Piece two: locks cleared for the repository the command's options name (branch two, tip `8fc019140e`)

### What the branch does

Four commits:
`783eaee174` (clear a killed Git lock in the repository the command names),
`d77ea5d17d` (a `-C` command clears the lock of the repository it names),
and two style commits.
It adds `lock_pass_repository.rs` with `git_directory_of_command_in`,
which resolves the repository the way Git will:
the leading `-C` chain,
then `--git-dir` or `--bare`,
then `GIT_DIR`,
then discovery from the directory the chain ends in.
It exposes `SelectedRepository` and `selected_repository` in `repository_selection.rs`,
and calls `meet_the_locks_of_the_repository(git_dir)` from `entry.rs` instead of the working-directory repository.

### Does `main` do this today?

No.
On `main` the lock pass never receives the command's arguments.
`git_directory_of_this_command` in
`package/git-policy/cli/src/waiting_your_turn_to_change_git_files/clearing_the_locks_left_by_processes_that_have_ended/abandoned_locks.rs`
lines 594 to 613 takes `environment` and `start` only,
returns `working.join(value)` for the last `GIT_DIR` in the environment,
and otherwise calls `git_directory_of(working)`.
It reads no `-C` chain and no `--git-dir` option.
Its two callers,
`deciding_what_one_git_command_does_the_run_and_the_steps_it_drives.rs` lines 237 and 241
(`package/git-policy/cli/src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/`),
pass `environment` and `start`,
and `package/git-policy/cli/src/main.rs` line 150 fills `start` with `StartDirectory::read_from_the_process()`.
`meet_the_locks_of_the_working_directory` and
`meet_the_optional_locks_of_the_working_directory` (`abandoned_locks.rs:654-671` and `690-712`)
therefore search the repository of the working directory,
never a repository a `-C` or `--git-dir` names.
`rg` over `package/git-policy/cli/src` finds no `selected_repository`,
`SelectedRepository`,
`git_directory_of_command` or `lock_pass_repository`.
`repository_selection.rs` on `main` has only `from_global_options`,
`of_paths`,
`of_identity` and `without_repository_selection`.

### What happens to a person without it, and can work be lost?

A command started in one repository and naming another with `-C` or `--git-dir`
that meets a lock a killed Git left in the named repository is not repaired before its own Git starts:
the pass searched the repository the command was started from,
wrote this process's record there,
and cleared locks there.
The started Git then refuses with its own `File exists` (exit 128),
and the lock in the named repository stays until a command is run there
or a person removes it by hand.
No loss of a person's data was shown;
the command fails and the lock stays.

A real run met the state:
the branch's commit `783eaee174` says "Measured through the built wrapper on disposable repositories:
the `-C` and `--git-dir` forms ended `git add` with exit 128 and `File exists` before,
and with the lock cleared and the add at exit 0 after".
Its control `a_dash_c_command_clears_the_lock_of_the_repository_it_names`
(`package/git-policy/cli/src/native/binary/binary_killed_holder_lock_tests.rs` on the branch,
added by `d77ea5d17d`) records the same before-state in its doc
("With the call site back to the working directory repository the same control
fails at exit 128 and clears the wrong lock,
which is the failure the probe measured before the change").
No record on `main` was found:
searched `doc/decision`,
`doc/handover`,
`doc/troubleshooting` and `package/git-policy/cli/doc` with `rg` for `ordinary folder`,
`names another repository`,
`--git-dir`,
`GIT_DIR`,
`lock` and `named repository` combinations,
and read the branch commit messages for the same terms.
`gh issue list` searches returned no issue for it.

### Did the project decide for or against it?

Not found.
`rg` for `-C`,
`--git-dir`,
`GIT_DIR`,
`abandoned lock`,
`lock pass` and `named repository` over `doc/decision`,
`doc/handover`,
`package/git-policy/cli/doc`,
`package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md`
finds no decision for or against this resolution.
The pass's own doc comment still says the pass meets "the locks of the repository the working directory is in" (`abandoned_locks.rs:640-652`),
which is the old behaviour and not a decision about the branch.
`SPEC.md:18228` says the stale reference-lock notice before a forwarded `fetch` or `push`
does not cover "a command that names its repository with `--git-dir`
or any global option other than `-C`";
that is another path (it says `-C` is covered there) and does not settle the abandoned-lock pass.

### Is there an open issue for it?

No.
Searches on `--state open`:
`'git -C lock'`,
`'abandoned lock'`,
`'lock pass repository proof'`,
`'abandoned lock repository proof'` and `'lock repository command names'` return no issue for this state;
`--state all --search '"--git-dir" lock'` returns no matching issue.
Issue 6923 is about record reading cost and is not this state.

### Sort

**Missing,
and a real run met the state.**

### The smallest part of the branch that would make the state safe

Commit `783eaee174`'s resolver and its call site:
`lock_pass_repository.rs` (`git_directory_of_command_in`),
`selected_repository` and `Selection` in `repository_selection.rs`,
called from the entry with the command's arguments,
environment and start directory,
so both `meet_the_locks_of_the_working_directory` and `meet_the_optional_locks_of_the_working_directory` receive the repository the command will work in.
The later style commits (`5060b3d479`,
`8fc019140e`) are not needed for the state.
Branch four also carries an equivalent resolver
(`repository_a_command_works_on` and `CommandRepository`,
commits `4c6be86db0` and `176843af97`),
which could serve the same call site;
branch two's resolver is the smaller part.

## Piece three: the lock-holders folder and the pass that reads it (branch four, tip `0746af9337`)

The branch's 39 commits serve separable concerns,
and they end in different kinds,
so they are read in three parts.

### Part three A: where and when a record is written, and the folder with the last record

Commits `1f0eeba980`,
`dc1eba8fe7`,
`6ca6e6dfde`,
`429503238b` and `b1ff4d7dde`
(among others) change the record folder's life:
the record is written immediately before the process becomes Git
and under the repository the command works on,
never under the repository its working directory happens to belong to;
a command that starts no Git writes no record and makes no folder;
the pass removes the folder with the last record it held;
and a command that ends without becoming Git sweeps its own record,
so a refused commit leaves its repository as it found it.

#### Does `main` do this today?

No.
On `main` a record is written for every command that meets the lock pass,
in the repository the pass resolved by working directory or `GIT_DIR`,
before the command is planned:
`note_this_command_in_the_repository` (`abandoned_locks.rs:628-636`)
calls `record_this_process` (`lock_holder_records.rs:327-330`),
and `meet_the_locks_of_the_working_directory` and
`meet_the_optional_locks_of_the_working_directory` call it at lines 665 and 706.
The folder is never removed when empty:
`rg -n 'remove_dir|rmdir|AT_REMOVEDIR'` over `lock_holder_records.rs`,
`lock_holder_record_reads.rs` and `publishing_entries_in_one_open_folder.rs` finds no folder removal,
and `remove_entry` (`publishing_entries_in_one_open_folder.rs:190-196`) unlinks one name only.
`main`'s own controls expect the folder after a start and after another command:
`binary_root_mode_name_tests.rs` lines 11 to 14,
47 and 163-165
(marker written by every start that reached the entry),
`binary_repository_naming_commit_tests.rs` lines 257 to 262 and 311
(the naming control skips `HOLDER_FOLDER`),
and `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` lines 522 to 545
("Every start of this program writes one record per process ... and the next start
of any command in that repository removes the records of the processes that have ended").
Issue 6923 records the real state:
`1,756,015` files in `.git/cli-git-lock-holders` at 2026-12-05T01:08-05:00 in the main checkout
(`doc/handover/questions-for-the-owner.md` lines 275 to 334).

#### What happens, and can work be lost?

A command that names another repository with `--git-dir` or `-C`,
or a refused commit,
leaves a `cli-git-lock-holders` folder and a record
in the repository the command was started in instead of leaving none.
That is litter,
not lost work.
A real run met it:
the branch's commit `1f0eeba980` says "the folder was made by every command in the repository of the working directory,
a refused commit included and a command that worked on a repository it only named included,
so it was litter in a persons checkout and the service_no_manager and
repository_naming_commit controls failed over it".
Main closed that failure by changing the controls instead (next section);
no `main` file was found that names the wrapper's placement as the defect,
and the record of the failure is the branch's commit message and the closed issues 6466 and 6468.

#### Did the project decide for or against it?

Main's recorded course chose a different design,
so this part is overtaken by a later design.
Commit `1a1dc33874` (2026-11-25,
"fix(git-policy-cli):
two controls stop counting the wrapper's own record as a change to a repository",
closing 6466 and 6468) says:
"Every wrapper command writes `cli-git-lock-holders/<pid>.<digest>` there before its first Git since `74b1a8c0a0`,
and a later command's pass removes it once every process it names is gone,
so neither control was measuring what the command did".
`how-to-write-this-packages-code-and-tests.md` lines 524 to 541 say:
"Every start of this program writes one record per process under
`<common git dir>/cli-git-lock-holders/<pid>.<digest>`...
A control of a migrated tree therefore does not assert that the checkout's `.git` is untouched,
and does not treat that folder as a person's entry".
`doc/handover/questions-for-the-owner.md` lines 331 to 334 say:
"The session chose D.
It adds no command and no new deletion rule:
it is the removal the code already decides,
reached at last."
`doc/planning/git-policy-cli-cleans-up-after-its-own-worktrees.md` lines 260 to 275 say
the folder is "Removed by the sweep that ends the lock pass ...
a record whose holders are all gone and whose numbers stand beside no lock goes.
Event:
any command that takes a lock."
The later design keeps the single folder in the common Git directory,
drains its records in bounded windows
(`MOST_ENTRIES_READ` 512,
`lock_holder_record_reads.rs:68`,
commits `b7adbbde89` and `16024d92ff`),
and treats the folder as expected bookkeeping.
No record names the branch,
but this later course settles the state the branch's first commit set out to remove.

#### Is there an open issue for it?

Issue 6923 (open) covers the record folder's reading cost and the removal of records that already stand;
its 2026-12-15 comments record the rr-cache and record-folder walk fix and the remaining record count.
Issues 6466 and 6468 are closed.
No open issue asks for the folder to be removed with its last record or for a command that starts no Git to write none.
Searches:
`'lock holder folder'`,
`'lock-holder folder'`,
`'lock holder records remove'`,
`'lock-holder folder'` and `'locked folder'` on `--state open`.

#### Sort

**Decided against,
or overtaken by a later design.**
Main kept the record folder as expected bookkeeping and chose a bounded-window sweep;
it did not adopt the branch's write-only-before-becoming-Git or remove-the-folder design.

### Part three B: the proof that a folder is a Git directory, exact lock candidates, and every root

Commits `176843af97` (locks cleared only inside a Git directory Git itself answers for),
`ef75984fae` (control:
a folder named as the Git directory that is no repository gets no pass),
`a748b49421` (the pass touches only names Git locks;
every record is read;
plain-file opens),
`4c6be86db0` (one answer names every directory a lock can lie in),
`cd5df5603c` (only a real folder under `worktrees` is a worktree;
every worktree index lock is a candidate),
`e3afaa7218` (a HEAD the proof cannot parse whole;
a walk that says when it could not see),
`c1a802efb6` and `43bc2fcee0` (HEAD read as Git's own repository check;
a detached object looked up without opening a pack),
with the controls `27f7016343` and `c3820a2e3c`,
build `git_directory_proof.rs` (`prove_git_directory`),
`CommandRepository` and `repository_a_command_works_on` in `git_directory_roots.rs`,
the exact candidate table in `abandoned_locks.rs`,
and `folder_below_proven`,
which refuses a link in any component of a root.

#### Does `main` do this today?

No.
`main`'s `git_directory_of_this_command` accepts a `GIT_DIR` value as it stands
(`abandoned_locks.rs:594-613`) with no `HEAD`,
object-store or `commondir` proof.
`walked` (`abandoned_locks.rs:261-316`) walks the `git_dir` and common-directory roots with `std::fs::read_dir`,
descends every real directory below them,
and calls any file whose name ends in `.lock` and not `~pid.lock` a lock candidate
(lines 304 and 327 to 329).
It has no proof that the folder is a repository Git answers for.
It reads no `GIT_COMMON_DIR`,
`GIT_INDEX_FILE`,
`GIT_SHALLOW_FILE` or `GIT_OBJECT_DIRECTORY`:
`rg` over the lock pass and record folders finds none of those names.
`rg` for `prove_git_directory`,
`git_directory_proof`,
`folder_below_proven`,
`CommandRepository`,
`repository_a_command_works_on` and `lock_candidates_in` over `package/git-policy/cli/src` returns nothing.
There is no test on `main` named for a non-repository `GIT_DIR`
or for a lock beside an alternate index.

#### What happens to a person without it, and can work be lost?

A command whose `GIT_DIR` names an ordinary folder is given a record folder there:
`note_this_command_in_the_repository` makes `<folder>/cli-git-lock-holders` and writes a record,
and the pass walks that folder and judges any file whose name ends in `.lock` with a matching `~pid.lock`.
Removal on `main` still requires a record of that folder naming the dead number:
`proved_gone_among` returns `None` when `identities.is_empty()`
(`lock_holder_record_reads.rs:427-434`,
and `proved_gone` at lines 294 to 309).
So a person's `<name>.lock` in a folder with no record naming its number stays.
But the folder is no longer empty:
this command,
and any earlier command naming that folder as `GIT_DIR`,
writes records there,
and a later `~pid.lock` naming a dead recorded number satisfies the proof.
Work can be lost there:
the removal deletes a lock file outside any repository Git accepts.
A lock beside an alternate index (`GIT_INDEX_FILE`) or a shallow file (`GIT_SHALLOW_FILE`) is not searched at all,
so a killed Git's lock there stays,
and the person's command fails until the file is removed by hand.
A link at the `GIT_DIR` path is followed by `std::fs::read_dir` of the root;
a link among the worktree entries is not followed on `main`
because `entry.file_type()` reports a symbolic link rather than a directory.

A real run met the state on the branch:
commit `176843af97` says "`--git-dir` naming an ordinary folder was believed,
so a wrapped `git status` deleted a person's `refs/…lock` from a folder Git then refused as no repository,
and a link at `.git/worktrees` sent the same pass into a folder outside every repository";
commit `cd5df5603c` says "a link in worktrees deleted a person file outside the repository".
Those are records on the branch,
not files on `main`.
No file in `doc/decision`,
`doc/handover`,
`doc/troubleshooting` or `package/git-policy/cli/doc` records this state (searched for `GIT_DIR`,
`ordinary folder`,
`no repository`,
`folder named as the Git directory` and `link` near lock terms);
the branch control `a_folder_named_as_the_git_directory_that_is_no_repository_gets_no_pass`
(added by `ef75984fae`) is not on `main`.
The branch's run used `--git-dir`,
which `main`'s pass ignores;
`main`'s pass reaches the same class through `GIT_DIR` in the environment.

#### Did the project decide for or against it?

Not found.
Searched `doc/decision`,
`doc/handover`,
`doc/troubleshooting`,
`package/git-policy/cli/SPEC.md`,
`package/git-policy/cli/README.md` and `package/git-policy/cli/doc`
for `prove_git_directory`,
`GIT_DIR`,
`ordinary folder`,
`no repository`,
`folder named as the Git directory` and `lock candidates`;
no decision names this proof or refuses it.
Issue 6427 (closed 2026-12-03T00:14:57Z) recorded the branch's review state:
"Lock holders:
a detached name is looked up as a loose file and then in each pack index;
HEAD is read as Git's own repository check so a reftable repository counts."
Its closure comment says the routing sized the issue as one stated sentence
(a process older than the worktree) and that "Nothing else is owed for this issue".
It neither merged nor refused the branch.
The removal of the sweep's dependence on the walk's completeness
(`258521d7c1`,
2026-12-06) is a later main choice that gives up
"a lock below the walk's depth or entry bound whose PID file names a dead number"
for the sake of shrinking the record folder;
it does not settle the repository proof.

#### Is there an open issue for it?

No.
`--state open` searches for `'GIT_DIR lock cleanup folder'`,
`'lock pass repository proof'`,
`'abandoned lock repository proof'`
and `'lock walk non-repository'` return no issue for this proof.
Issue 6923 (open) is the record folder's reading cost and record removal,
not the repository proof.
Issue 6427,
which carried the branch's review state,
is closed.

#### Sort

**Missing,
and work can be lost.**

#### The smallest part of the branch that would make the state safe

Commit `176843af97`'s proof and its call site:
`prove_git_directory` in `package/git-policy/cli/src/native/repo_read/git_directory_proof.rs`
(HEAD read as Git reads it,
the object store and reference folder,
or `commondir`),
resolved to real paths,
and `folder_below_proven` so every root is reached without a link,
checked before any record is written or any lock candidate is judged.
With that proof,
a folder Git refuses as no repository gets no pass and no record.
The exact candidate table of `a748b49421` is the next smallest part:
it stops a real Git directory's other `*.lock` files (a person's file or another
program's) from being judged as Git locks.

### Part three C: record-folder hardening, and the child's own line before exec

Commits `ee5b9c11a9`,
`b1ff4d7dde`,
`e3afaa7218`,
`429503238b` and `cd5df5603c` make every open in the record folder a plain-file open relative to one opened folder,
never follow a link at the folder or file,
let a record that cannot be written warn instead of failing the command,
have the Git child write its own line between `fork` and `exec` so no instant exists
at which a wrapper Git holds a lock with no record,
read the records before the lock walk,
and read a record again just before unlinking it,
removing it only while it is the same file with the same length.

#### Does `main` do this today?

The plain-file and one-folder parts are on `main` in another form,
from main's own repairs (`1ea95502cb`,
`a96c2e0b18`,
`96498fcef2`,
`b7adbbde89`,
`16024d92ff`):

- `lock_holder_records.rs` lines 361 to 410:
  `open_folder`,
  `create_new_entry`,
  an append with `OFlags::WRONLY | OFlags::APPEND | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::NONBLOCK`,
  and a refusal unless `metadata.is_file() && metadata.nlink() == 1`.
- `lock_holder_record_reads.rs` lines 194 to 224 and 317 to 346:
  the reading holds the opened folder,
  opens each name relative to it without waiting or following a link,
  lists at most `MOST_ENTRIES_READ` (512) names,
  and calls `statat` with `AtFlags::SYMLINK_NOFOLLOW` before `remove_entry`.
- A record that cannot be written does not fail the command:
  `record_this_process` and `record_a_child_started` ignore the `note` result
  (`lock_holder_records.rs:327-330` and 342 to 348),
  and `SPEC.md:17052-17055` says
  "If it cannot leave evidence,
  the Git command can still proceed."
- `doc/troubleshooting/git-holder-records-in-replaced-or-linked-folders.md`
  records the replacement and linked-folder defects and names these repairs.

Three race details are not on `main`:

1. The Git child's own line between `fork` and `exec`.
   `main` has no `OwnLineBeforeBecomingGit` and no `pre_exec` in its Git-start code;
   `run_real_git_naming` notes the child in the parent after `spawn` returns
   (`starting_git_with_the_callers_arguments.rs:405-410`),
   and `run_real_git` hands `NoChildRecorded` (line 328).
   A kill in the window between the child's start and that parent note
   leaves a lock whose PID file names a child no record names.
   On this volume the lock and PID file then carry equal stamps,
   so `evidence_of_the_pid_file` finds no record and keeps the lock;
   the person's command fails on `File exists` until the file is removed by hand.
   No work is lost:
   the commit path keeps a commit it cannot land.
2. Reading a record again with its same length before unlink.
   `main`'s sweep checks the inode and that it is a regular file
   (`lock_holder_record_reads.rs:337-346`),
   not the bytes or length;
   `SPEC.md:17049-17051` states "The check and removal are separate.
   A replacement between them or a reused inode can escape that check."
   In `main` the child line is appended by the parent while the parent lives,
   so a live writer's record is already protected by its own `self` line;
   the branch's longer record re-read is missing.
3. Reading the records before the lock walk.
   `main`'s `clear_abandoned_locks` calls `walked(roots)` first
   (`abandoned_locks.rs:440`) and then reads the records inside `clear_locks_against_records` (line 383);
   the sweep uses the standing locks from that earlier walk.
   A lock taken after the walk and its record gone is left unexplained by a later pass.
   The branch's order (read records,
   then walk) is missing.

No file on `main` records a real run meeting any of those three;
the controls are on the branch only
(`a_wrapper_killed_between_starting_a_git_and_naming_it_leaves_that_git_named`,
`a_record_a_live_child_appended_to_after_the_reading_is_not_removed`,
`a_lock_made_after_the_records_are_read_is_cleared_and_its_record_is_used`).
Work is not lost;
a lock stays and a command fails until the file is removed.

#### Did the project decide for or against it?

For the plain-file repairs,
main merged its own versions
(`1ea95502cb`,
`a96c2e0b18`,
`96498fcef2`,
`b7adbbde89`);
`doc/troubleshooting/git-holder-records-in-replaced-or-linked-folders.md` says
"The source repairs `1ea95502cb` and `a96c2e0b18` together"
and lists what remains open ("The removal check and unlink are separate operations").
For the sweep's completeness condition,
commit `258521d7c1` (2026-12-06) records the later choice:
the sweep no longer runs only where the walk saw every folder,
which gives up a lock below the walk's bound whose PID file names a dead number.
No decision was found on the three race details.

#### Is there an open issue for it?

Issue 6923 (open) covers the bounded record reading and the records that already stand.
No open issue was found for the child line before exec,
the record re-read,
or the order of the record read and the lock walk.
Searches:
`'lock holder records remove'`,
`'lock watcher git policy'`,
`'abandoned lock'` and `'lock holder folder'` on `--state open`.

#### Sort

- Record-folder plain opens,
  link refusal and write failure:
  **on `main`,
  in another form.**
- Child's own line before exec,
  rereading the record with its length before unlink,
  and reading the records before the lock walk:
  **missing,
  and neither.**
  No main record shows a real run meeting them and no work is lost:
  the lock stays and the command fails until the file is removed.

## Summary of the kinds

- Piece one,
  the chain of branches one,
  three and five with last round `f6dce5b9f7`:
  **on `main`,
  in another form**
  (`c9502c823f`,
  merged by `8783f35f11`;
  the watcher and pin design is not on `main`,
  and `SPEC.md:17248-17261` records it as the priced alternative).
- Piece two,
  branch two `8fc019140e`:
  **missing,
  and a real run met the state**
  (the `-C` and `--git-dir` probe in `783eaee174`;
  the smallest safe part is `783eaee174`'s resolver and its call site).
- Piece three A,
  branch four `0746af9337`,
  folder placement and removal with its last record:
  **decided against,
  or overtaken by a later design**
  (`1a1dc33874`;
  `questions-for-the-owner.md:331-334`;
  `clean-up` page lines 260 to 275).
- Piece three B,
  branch four `0746af9337`,
  proof of a Git directory,
  exact candidates and roots:
  **missing,
  and work can be lost**
  (branch records `176843af97` and `cd5df5603c`;
  smallest safe part is `176843af97`'s `prove_git_directory` and `folder_below_proven`).
- Piece three C,
  branch four `0746af9337`,
  record-folder hardening:
  plain opens and write failure **on `main`,
  in another form**;
  the child's own line,
  the record length re-read and the record-before-walk order **missing,
  and neither**.

## Open questions and what was not checked

- No build or test was made for this page.
  Every claim about what the wrapper does at run time rests on the source lines cited,
  the branch and main commit messages,
  the controls named,
  or the issue comments named;
  none rests on a run by this session.
- The branch test counts are the brief's,
  not recounted here.
- The claim that `main`'s lock pass reaches the non-repository folder class through
  `GIT_DIR` and not through `--git-dir` rests on reading `abandoned_locks.rs:594-613`:
  the pass receives no arguments.
  A run of `GIT_DIR=<ordinary folder> git status` on a built wrapper was not made.
- Whether the reviewer's `refs/…lock` deletion on the branch's earlier tree still needs
  a record naming the dead number was not re-run on `main`;
  the reading above says `proved_gone_among` requires one.
- `gh issue list` searches return fuzzy matches;
  the searches above were read one by one for relevance to the lock pass.
- Nothing here deletes,
  renames or resets a branch,
  merges into `main`,
  publishes a release,
  dispatches a workflow,
  or edits `doc/decision/`.
- No process,
  service or unit started by this run was left behind.
