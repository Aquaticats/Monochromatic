# Git's automatic maintenance holds and removes `objects/maintenance.lock` in a live repository, so a copy of it can fail on a file that goes

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/testing/fixture_repository_copy.rs` left the tree on 2026-12-08 in `0438c730a8`.

## Status

Diagnosed and worked around by the round for issue 6685,
whose first record is `4a2cc2525e` of 2026-11-28T19:20:44-05:00,
unapproved and non-final.
The controls that hold it are `testing/fixture_repository_copy_tests.rs` of the git wrapper,
and the rule that sends every fixture copy through one helper is in
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`.

The same window failed a listing control once,
in a whole container gate on 2026-11-22 (issue 6351):
`health::doctor::tests::the_doctor_changes_nothing_and_still_reports_an_earlier_releases_folder`
met `objects/maintenance.lock 0 bytes` in the listing it took before the doctor ran,
and found it gone from the listing it took after.
The round for issue 6351 answers that with workaround 4 below,
unapproved and non-final.

## Symptom

A test that copies a repository which something is still working in fails on a file it had just listed,
and passes on the next run:

```text
cp: cannot stat '/work/package/git-policy/cli/target/gate-fixtures/process-288179/native-binary-288179-0-merge-clean-index-conflict/wrapped/.git/objects/maintenance.lock': No such file or directory
```

That line is issue 6685's,
from a GitHub-hosted runner on 2026-11-28:
`merge_isolation::a_clean_index_conflict_is_native_gits` failed after 0.676 s in
`doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md`'s run `46196169797`,
and the same test passed in run `46198745678` and in this project's own gates.
The file is not one any test wrote:
Git's own automatic maintenance creates it and removes it again.

## Root cause

Every `git commit` ends by running automatic maintenance:

```c
/* builtin/commit.c:1965, Git 2.56.1 */
	run_auto_maintenance(the_repository, quiet);
```

What that runs is decided by configuration,
and by default it is a detached child of the command that started it:

```c
/* run-command.c:1956-1982 */
int prepare_auto_maintenance(struct repository *r, int quiet,
			     struct child_process *maint)
{
	int enabled = 1, auto_detach;

	if (repo_config_get_bool(r, "maintenance.auto", &enabled)) {
		int gc_threshold;
		if (!repo_config_get_int(r, "gc.auto", &gc_threshold))
			enabled = gc_threshold > 0;
	}
	if (!enabled)
		return 0;
	...
	if (repo_config_get_bool(r, "maintenance.autodetach", &auto_detach) &&
	    repo_config_get_bool(r, "gc.autodetach", &auto_detach))
		auto_detach = git_env_bool("GIT_TEST_MAINT_AUTO_DETACH", true);
	...
	strvec_pushl(&maint->args, "maintenance", "run", "--auto", NULL);
	strvec_push(&maint->args, quiet ? "--quiet" : "--no-quiet");
	strvec_push(&maint->args, auto_detach ? "--detach" : "--no-detach");
```

`git-config(1)` gives the first two defaults:
`maintenance.auto` "Defaults to true",
and `maintenance.autoDetach` "Defaults to true if both are unset,
meaning that the maintenance process will detach";
`git-gc(1)` gives `gc.auto`'s "The default value is 6700."

The run then takes a lock on the repository's object database before it decides whether any task is due:

```c
/* builtin/gc.c:1398-1411, the top of `maintenance_run_tasks` */
	char *lock_path = xstrfmt("%s/maintenance", r->objects->sources->path);
	enum auto_gc_hook_result auto_gc_hook_result = AUTO_GC_HOOK_UNDECIDED;

	if (repo_hold_lock_file_for_update(r, &lk, lock_path, LOCK_NO_DEREF) < 0) {
		/*
		 * Another maintenance command is running.
		 *
		 * If --auto was provided, then it is likely due to a
		 * recursive process stack. Do not report an error in
		 * that case.
		 */
		if (!opts->auto_flag && !opts->quiet)
			warning(_("lock file '%s' exists, skipping maintenance"),
				lock_path);
```

and removes it as the run ends:

```c
/* builtin/gc.c:1434 */
	rollback_lock_file(&lk);
```

The lock API opens `<path>.lock` with `O_CREAT|O_EXCL`,
so the file a person's copy meets is `<object database>/maintenance.lock`,
which `git-maintenance(1)` names only in prose:
"Each `git maintenance run` command takes a lock on the repository's object database".
Three facts follow,
and each was measured on 2026-11-28 with Git 2.56.1:

- the child's own command line is `git maintenance run --auto --quiet --detach`,
  recorded by Git's own `GIT_TRACE2_EVENT` log of two commits in a fresh repository;
- the file is `.git/objects/maintenance.lock`,
  opened `O_RDWR|O_CREAT|O_EXCL|O_CLOEXEC, 0666` and `unlink`ed again,
  read from `strace -f -e trace=openat,unlink,unlinkat` of `git maintenance run --auto --no-quiet --no-detach`;
- a run that finds the lock takes it as "another maintenance command is running",
  under `--auto` prints nothing and exits 0,
  and leaves the file it found in place.

So the commit that started the maintenance returns while its child still holds the lock,
and a copy of that repository can list `objects` with the lock in it and read `objects` after the lock is gone.
`cp --archive` has no mode that tolerates that,
and the whole copy fails on a file the copier had already decided to take.

## Verification

The version under test is `/usr/bin/git --version` = `git version 2.56.1`,
whose `v2.56.1` tag is commit `03b41523c576f26ad34085378717a0c1b287470f` in `git/git`.
The harness is one shell script,
run with a private `HOME`,
no system configuration and no global configuration,
so nothing of the person's own `git maintenance` schedule or `gc` thresholds is read:

```sh
# What: the child a commit starts, the file its run takes, and what a run does when the file is already there.
# Why: each answer is the producer's own record, not a reading of its documentation.
d="${HOME}/temp/agent/git-maintenance-probe"
mkdir --parents "$d/home" "$d/repo"
export HOME="$d/home" GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
unset DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
cd "$d/repo"
/usr/bin/git init --quiet --initial-branch=main
/usr/bin/git config user.name Probe
/usr/bin/git config user.email probe@example.invalid
printf 'one\n' > a.txt
/usr/bin/git add -- a.txt
GIT_TRACE2_EVENT="$d/trace2.json" /usr/bin/git commit --quiet --message=base
grep -o '"argv":\[[^]]*maintenance[^]]*\]' "$d/trace2.json"
strace -f -e trace=openat,unlink -o "$d/strace.txt" \
  /usr/bin/git maintenance run --auto --no-quiet --no-detach
grep -n 'maintenance' "$d/strace.txt"
: > .git/objects/maintenance.lock
/usr/bin/git maintenance run --auto --no-quiet --no-detach; echo "a run that met the lock exited $?"
test -f .git/objects/maintenance.lock && echo 'the file a person made is still there'
```

Patterns that work cleanly:

- `git maintenance run --auto --no-quiet --no-detach` in a quiet repository:
  exit 0,
  no output,
  and `objects` unchanged but for the lock that is created and removed inside the run;
- the same run while `.git/objects/maintenance.lock` exists:
  exit 0,
  no output,
  the file untouched;
- a copy of a repository nothing is working in:
  `cp --archive` and this repository's own copier both succeed and agree byte for byte.

Patterns that fail:

- `cp --archive` of a repository whose `objects/maintenance.lock` goes between the listing and the read:
  `cp: cannot stat '<...>/.git/objects/maintenance.lock': No such file or directory`,
  and the copy partial.
  What that rests on is the runner's own log line,
  quoted in "Symptom" and in the issue;
  this round did not make `cp` meet the window itself,
  and did not need to,
  because the same window in this repository's copier is what it did make,
  below.
- this repository's copier with its tolerance removed,
  run by this round on 2026-11-28:
  `the copy of ".../maintenance.lock" could not read ".../maintenance.lock"'s own entry: No such file or directory (os error 2)`,
  which is the same failure in its own words
  (the control `a_file_that_goes_between_the_listing_and_the_read_is_left_out` with `went()` answering `false`).

## Verified workarounds

1. **Leave the listed file out** (what this repository's controls do now):
   copy the tree with a walk of one's own that lists a directory and then reads each entry,
   and treat `ENOENT` on a listed entry as "it went",
   naming it and going on
   (`package/git-policy/cli/src/native/testing/fixture_repository_copy.rs`).
   Tradeoffs:
   the copy no longer fails,
   but it can take a repository that something is still changing,
   so it is only right where every writer stays below its threshold;
   below `gc.auto` (6700 loose objects),
   `maintenance.loose-objects.auto` (100),
   `maintenance.commit-graph.auto` (100 refs) and `maintenance.worktree-prune.auto` (1 registration)
   the only writer a fixture-sized repository has is the lock itself,
   which was measured here.
   It also does not reproduce `cp --archive`'s handling of hard links,
   extended attributes,
   ACLs or a foreign owner.
2. **Make the repository quiet first**:
   hold `<object database>/maintenance.lock` with `O_CREAT|O_EXCL`
   for as long as the copy runs,
   retrying while the file is there,
   because Git's own run skips silently when it meets the file (measured in section `Verified workarounds`).
   Tradeoffs:
   it bets on Git's lock path and on the lock being how a run announces itself;
   the held file sits inside the tree being copied,
   so the copy has to drop it from the copy;
   and the copy waits for a live run,
   which for a repository whose `gc` is due is as long as that `gc`.
3. **Turn automatic maintenance off in the fixture**:
   `maintenance.auto=false` in the fixture repository's own configuration.
   Tradeoffs:
   the fixture is then not the repository a person's Git makes,
   which matters here because controls read the fixture's configuration and because a fixture's commits are made
   by a commit service whose environment the test does not set,
   so an environment-only setting does not reach the writer.
   It also stops the maintenance a control may be about
   (`worktree_clone_add_route/add_index_tests.rs` is about the pruning such a run does).
4. **Compare after the run has given the lock up** (what the doctor's listing control does since the round for
   issue 6351):
   take the listing the command is compared against only once the run that holds the lock has ended,
   and take one listing while the control itself holds the lock,
   so the window is met on every run rather than once in a gate.
   The control takes the file with `O_CREAT|O_EXCL` and retries while a run holds it,
   because a run that meets the file skips its work and leaves the file where it is (measured in section `Verified workarounds`).
   Its fixture is made with automatic maintenance off
   (`test_support::repository_without_automatic_maintenance`).
   So the only writer of the lock there is the control,
   and no run can take it between the two listings.
   Tradeoffs:
   the comparison stays exact,
   so a command that writes one byte anywhere below the Git directory still fails it,
   including one byte into a lock the control holds;
   but a command that removed the lock the control planted would not be told from the control's own removal,
   and the listing the control takes while the lock stands is not the one it compares.
   The fixture differs from a repository a person's Git makes in that one setting,
   which every read of its configuration sees,
   so the fixture every other control takes (`repository()`) keeps a configuration that is exactly a person's,
   and a control whose subject is what such a run does keeps taking it.
   The listing control whose subject is a command's writing takes the quiet fixture
   (`stale_ref_locks_tests.rs`'s `leftovers` lists every lock below the Git directory for the same reason).
   Note 2026-12-24T05:46:00-05:00:
   that maker is gone.
   Every fixture's Git now reads one global configuration that turns automatic maintenance off
   (`package/git-policy/cli/src/the_real_git_and_the_stand_ins_a_control_starts/the_global_git_configuration_of_every_fixture.gitconfig`),
   so the tradeoffs of this item's last lines no longer hold:
   `repository()` keeps no setting of its own,
   and a control about such a run sets `maintenance.auto` in its repository.

## What does not work

- `cp --archive` has no mode that ignores a source file that goes;
  it reports `cannot stat` and exits nonzero.
- `rsync --archive` does tolerate it:
  `rsync(1)`'s exit values give `24` as "Partial transfer due to vanished source files".
  Nothing in this repository names it,
  and the gate image installs an explicit package list that does not either
  (`package/git-policy/cli/native-test-base.Containerfile`),
  so a control that used it would lean on whatever the base image happens to carry;
  it also copies hard links,
  extended attributes and ACLs only with further options.
- `git gc --auto` is not this lock:
  `git-maintenance(1)` says `git gc` "does not take the lock in the same way",
  and in the probe in section `What does not work` `git gc --auto` ran to exit 0 with the held file still there,
  so holding the file does not keep `git gc` away.
- Waiting for "no maintenance process" is a clock,
  not a seam:
  the child detaches (`maintenance.autoDetach`,
  default true),
  so between the commit's return and the child's own lock take there is nothing to find,
  and the failure happens in the other order anyway,
  with the lock present and then gone.

## Upstream filing decision

Nothing to file,
and nothing was posted.
Constraint 1,
upstream's fault:
no. Git documents that the run takes this lock and that concurrent runs skip,
and removing the lock at the end of the run is what keeps a second run from colliding.
The defect was ours:
a copy of a live repository with a tool that fails on a source file that goes.
Constraint 2,
could upstream fix it:
not applicable,
since there is nothing wrong to fix.
Constraint 3,
is our use case supported:
yes,
in the sense that matters:
Git's own commands tolerate a repository changing under them,
and its docs say a run may collide with another.
Constraint 4,
would the repository welcome a report:
not checked,
because constraint 1 already decides against filing.
Constraint 5,
is there a duplicate:
not searched,
for the same reason.
Constraint 6,
would a report be actionable:
it would ask Git not to remove the file it created,
which would leave a stale lock behind.
