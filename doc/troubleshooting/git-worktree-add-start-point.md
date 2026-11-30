# Git 2.55.0 and 2.56.1 `worktree add` can start at another commit, and a branch made from `origin/main` tracks `main`

> Scratch-path note:
> `/tmp/agent` paths in this document are historical.
> Use `~/temp/agent` for current work.

This record holds two traps of `git worktree add`,
which a wrapper or a person driving it meets in the same two commands.
The start-point sections were written from a round of 2026-10-18 on Git 2.55.0 and 2.56.0.
The tracking-default sections were added 2026-11-29 from Git 2.56.1,
after a worktree branch's first commit was pushed to `main` twice in two days.

## Symptom

### Git 2.56.0 branch-option recurrence

On 2026-10-18,
creating the Depot graph research worktree with `git worktree add --branch` failed before creation.
Git `2.56.0` returned exit `129` and the exact diagnostic:

```text
error: unknown option `branch'
```

Fresh `git worktree add --help` lists `-b` and `-B` without a long branch-option spelling.
The corrected `-b` form created the isolated worktree at the explicit frozen commit.
A parser-only invocation without a destination reproduced the diagnostic without creating another worktree.
Use the documented short option here;
do not derive a long option from the separate `git branch` command's name.

### Start-point selection

A caller wants to copy ignored files from an existing worktree into every worktree created by
`git worktree add`.
The intuitive rule is that a fresh worktree starts from the invoking worktree's branch,
so both worktrees have the same tracked paths and a copied ignored path cannot collide with a tracked destination path.

That rule is correct for this form:

```console
git worktree add -b <new-branch> <path>
```

It is not a property of every accepted `worktree add` form.
These commands can select another commit,
an existing branch,
a detached commit,
a remote-tracking branch,
or an unborn branch:

```console
git worktree add <path> <commit-ish>
git worktree add -b <new-branch> <path> <commit-ish>
git worktree add --detach <path> <commit-ish>
git worktree add --guess-remote <path>
git worktree add --orphan -b <new-branch> <path>
```

Even the no-start-point `-b` form can encounter an ignored destination entry.
Git runs the shared `post-checkout` hook in the new worktree after checkout,
and that hook can create the same ignored path before a wrapper begins copying.

The rejected reading was too broad:
a target branch may track a source-ignored path only when the accepted command selects a different tree.
For the intended no-start-point `-b` form,
the source and destination tracked trees begin at the same commit.
Only hook output,
a concurrent writer,
or another post-checkout mutation can create a differing destination entry in that form.

## Root cause

The source trace uses Git tag `v2.55.0`,
commit `e9019fcafe0040228b8631c30f97ae1adb61bcdc`.
The tracking-default subsection that follows uses tag `v2.56.1`,
commit `03b41523c576f26ad34085378717a0c1b287470f`,
and every link in it opens the line range it quotes.

### Git chooses `HEAD` only when no commit-ish argument exists

`builtin/worktree.c:859` maps the optional positional commit-ish to `branch`.
An omitted value becomes `HEAD`,
while an explicit value is retained:

```c
path = prefix_filename(prefix, av[0]);
branch = ac < 2 ? "HEAD" : av[1];
used_new_branch_options = new_branch || new_branch_force;
```

For `-b` and `-B`,
Git then creates or resets the requested branch at that selected value.
`builtin/worktree.c:932-950` invokes the internal branch command and replaces the checkout target with the new branch:

```c
} else if (new_branch) {
	struct child_process cp = CHILD_PROCESS_INIT;
	cp.git_cmd = 1;
	strvec_push(&cp.args, "branch");
	if (new_branch_force)
		strvec_push(&cp.args, "--force");
	if (opts.quiet)
		strvec_push(&cp.args, "--quiet");
	strvec_push(&cp.args, new_branch);
	strvec_push(&cp.args, branch);
	if (opt_track)
		strvec_push(&cp.args, opt_track);
	if (run_command(&cp))
		return -1;
	branch = new_branch;
```

The corresponding contract in `Documentation/git-worktree.adoc:195-201` is explicit:

```text
With `add`, create a new branch named _<new-branch>_ starting at
_<commit-ish>_, and check out _<new-branch>_ into the new worktree.
If _<commit-ish>_ is omitted, it defaults to `HEAD`.
```

Therefore `git worktree add -b fresh <path>` starts at invoking `HEAD`,
but `git worktree add -b fresh <path> old` starts at `old`.

### The convenience form can choose an existing or remote branch

Without `-b`,
`-B`,
or an explicit commit-ish,
Git derives a branch name from the destination basename.
`builtin/worktree.c:766-785` returns an existing branch or,
when remote guessing is enabled,
a unique tracking branch:

```c
static char *dwim_branch(const char *path, char **new_branch)
{
	int n;
	int branch_exists;
	const char *s = worktree_basename(path, &n);
	char *branchname = xstrndup(s, n);
	struct strbuf ref = STRBUF_INIT;

	branch_exists = !check_branch_ref(&ref, branchname) &&
			refs_ref_exists(get_main_ref_store(the_repository),
					ref.buf);
	strbuf_release(&ref);
	if (branch_exists)
		return branchname;

	*new_branch = branchname;
	if (guess_remote) {
		struct object_id oid;
		char *remote = unique_tracking_name(*new_branch, &oid, NULL);
		return remote;
	}
	return NULL;
}
```

`builtin/worktree.c:887-895` applies that derivation when the command has only a path:

```c
} else if (ac < 2) {
	/* DWIM: Guess branch name from path. */
	char *s = dwim_branch(path, &new_branch_to_free);
	if (s)
		branch = branch_to_free = s;
	new_branch = new_branch_to_free;
```

`Documentation/git-worktree.adoc:91-98` documents the same split:
a missing basename branch is created from `HEAD`,
but an existing basename branch is checked out instead.
`Documentation/git-worktree.adoc:215-225` documents that `--guess-remote` or `worktree.guessRemote` can base the new
branch on a matching remote-tracking branch.

### Checkout hooks run before wrapper post-processing

After creating and checking out the linked worktree,
Git deliberately clears its cleanup marker before running `post-checkout`.
A hook failure leaves the new worktree in place.
`builtin/worktree.c:592-622` shows the ordering and sets the hook working directory to the new path:

```c
if (opts->checkout &&
    (ret = checkout_worktree(opts, &child_env)))
	goto done;

is_junk = 0;
FREE_AND_NULL(junk_work_tree);
FREE_AND_NULL(junk_git_dir);

done:
/* ... */
if (!ret && opts->checkout && !opts->orphan) {
	struct run_hooks_opt opt = RUN_HOOKS_OPT_INIT_FORCE_SERIAL;

	strvec_pushl(&opt.env, "GIT_DIR", "GIT_WORK_TREE", NULL);
	strvec_pushl(&opt.args,
		     oid_to_hex(null_oid(the_hash_algo)),
		     oid_to_hex(&commit->object.oid),
		     "1",
		     NULL);
	opt.dir = path;

	ret = run_hooks_opt(the_repository, "post-checkout", &opt);
}
```

A cli-git copy phase that runs after real Git returns therefore observes hook-created ignored files.

### Git aliases can hide worktree creation from literal argv classification

Git receives the alias name as its initial command and expands it internally.
`git.c:368-455` looks up the first argument,
splits a non-shell alias,
and replaces that argument with the expansion:

```c
alias_command = args->v[0];
alias_string = alias_lookup(alias_command);
/* ... */
count = split_cmdline(alias_string, &new_argv);
/* ... */
/* Replace the alias with the new arguments. */
strvec_splice(args, 0, 1, new_argv, count);
```

A wrapper that checks only whether its raw subcommand is literally `worktree` cannot detect every worktree created by
real Git.
Shell aliases are broader still because Git executes their command through a shell.
Outcome-based detection must compare the effective repository's registered worktrees before and after forwarding.

### `worktree add` creates the branch with `git branch`, whose default tracks a remote-tracking start point

`git worktree add -b` does not create the branch itself.
It runs `git branch <new> <start>` as a child process,
and passes `--track` or `--no-track` on only when the invocation carried one:

```c
/* builtin/worktree.c:979-992, git/git at v2.56.1 */
	} else if (new_branch) {
		struct child_process cp = CHILD_PROCESS_INIT;
		cp.git_cmd = 1;
		strvec_push(&cp.args, "branch");
		if (new_branch_force)
			strvec_push(&cp.args, "--force");
		if (opts.quiet)
			strvec_push(&cp.args, "--quiet");
		strvec_push(&cp.args, new_branch);
		strvec_push(&cp.args, branch);
		if (opt_track)
			strvec_push(&cp.args, opt_track);
```

The two options exist on this command and are passed through verbatim,
so what a caller leaves out is what `git branch` decides:

```c
/* builtin/worktree.c:850-852, git/git at v2.56.1 */
		OPT_PASSTHRU(0, "track", &opt_track, NULL,
			     N_("set up tracking mode (see git-branch(1))"),
			     PARSE_OPT_NOARG | PARSE_OPT_OPTARG),
```

`git branch` takes its tracking mode from the repository's configuration,
and that value starts as "track a remote-tracking start point":

```c
/* builtin/branch.c:1069, git/git at v2.56.1 */
	track = cfg->branch_track;

/* environment.c:775, git/git at v2.56.1 */
	cfg->branch_track = BRANCH_TRACK_REMOTE;
```

That default is the setting Git documents as `branch.autoSetupMerge`:
"This option defaults to `true`.",
and its `simple` value is the one that would leave this branch untracked:
"automatic setup is done only when the starting point is a remote-tracking branch
and the new branch has the same name as the remote branch."
For this command the same default is spelled out where the options are described:
"When creating a new branch,
if _<commit-ish>_ is a branch,
mark it as "upstream" from the new branch.
This is the default if _<commit-ish>_ is a remote-tracking branch."

The branch is then given that upstream whenever `create_branch` has a start point to track,
and for `simple` the same function drops the tracking when the two names differ:

```c
/* branch.c:678-679, git/git at v2.56.1 */
	if (real_ref && track)
		setup_tracking(ref.buf + 11, real_ref, track, quiet);

/* branch.c:327-341, git/git at v2.56.1 */
	if (track == BRANCH_TRACK_SIMPLE) {
		/*
		 * Only track if remote branch name matches.
		 */
		const char *tracked_branch;
		if (!skip_prefix(tracking.srcs->items[0].string,
				 "refs/heads/", &tracked_branch) ||
		    strcmp(tracked_branch, new_ref))
			goto cleanup;
	}
```

So the trap is not a mistake in the command this file is about:
`git worktree add -b <branch> <path> origin/main` is `git branch <branch> origin/main` plus a checkout,
and `git branch` is documented to give that branch the upstream it started from.
What that upstream then means at push time is a second,
separate default.
`Documentation/config/push.adoc` says `simple` "is the default since Git 2.0",
and that under it "the current branch must also have an upstream tracking branch with the same name."
The refusal that follows is `die_push_simple`,
reached from the `simple` arm of the push setup:

```c
/* builtin/push.c:258-266, git/git at v2.56.1 */
	switch (cfg->push_default) {
	default:
	case PUSH_DEFAULT_UNSPECIFIED:
	case PUSH_DEFAULT_SIMPLE:
		if (!same_remote)
			break;
		if (strcmp(branch->refname, get_upstream_ref(*flags, branch, remote->name)))
			die_push_simple(branch, remote);
		break;
```

Its last paragraph is advice about this very trap,
and Git prints it only while `branch.autoSetupMerge` is not `simple`:

```c
/* builtin/push.c:169-175, git/git at v2.56.1 */
	if (cfg->branch_track != BRANCH_TRACK_SIMPLE)
		advice_automergesimple_maybe = _("\n"
				 "To avoid automatically configuring "
				 "an upstream branch when its name\n"
				 "won't match the local branch, see option "
				 "'simple' of branch.autoSetupMerge\n"
				 "in 'git help config'.\n");
```

Git's own advice therefore names the setting,
and does not change the default,
which keeps every program that reads the upstream ref on the old meaning.

## Verification

The installed executable reported:

```console
$ /usr/bin/git --version
git version 2.55.0
```

All state-changing probes ran in disposable repositories under `/tmp/agent`.

### Start-point catalog

The harness created two commits,
kept branch `old` at the first commit,
and invoked each worktree form from the second commit.
The relevant command sequence was:

```console
/usr/bin/git -C "$repo" worktree add --quiet -b fresh "$fixture/fresh"
/usr/bin/git -C "$repo" worktree add --quiet "$fixture/existing" old
/usr/bin/git -C "$repo" worktree add --quiet -b based-old "$fixture/based-old" old
/usr/bin/git -C "$repo" worktree add --quiet --detach "$fixture/detached" "$first"
```

Observed object IDs were:

```text
source=440ce058aba55201dbdf5f866eeb9351990c7003
fresh-no-start=440ce058aba55201dbdf5f866eeb9351990c7003
existing-branch=ec53718411d934b68a01871682b0373ad725e625
new-at-explicit-old=ec53718411d934b68a01871682b0373ad725e625
detached-explicit-old=ec53718411d934b68a01871682b0373ad725e625
```

Forms verified to start at invoking `HEAD`:

- `git worktree add -b fresh <path>` with no commit-ish;
- `git worktree add --detach <path>` with no commit-ish.

Forms verified to select another commit:

- `git worktree add <path> old`;
- `git worktree add -b based-old <path> old`;
- `git worktree add --detach <path> <old-oid>`.

Documented forms that do not promise invoking `HEAD`:

- a path-only invocation whose basename is an existing branch;
- a path-only invocation with `--guess-remote` or `worktree.guessRemote`;
- `--orphan`,
   which creates an unborn branch.

### The tracking default of a remote start point

A worktree is made from the branch `main` on the remote,
and the branch it creates takes `main` as its upstream,
with no option asking for that:

```console
$ git worktree add -b docs/topic ../wt origin/main
Preparing worktree (new branch 'docs/topic')
branch 'docs/topic' set up to track 'origin/main'.
HEAD is now at 75f7471 first commit
```

A commit on that branch then meets Git's refusal when it is pushed with no refspec,
because `push.default` is unset and Git's default is `simple`:

```text
fatal: The upstream branch of your current branch does not match
the name of your current branch.  To push to the upstream branch
on the remote, use

    git push origin HEAD:main

To push to the branch of the same name on the remote, use

    git push origin HEAD

To choose either option permanently, see push.default in 'git help config'.

To avoid automatically configuring an upstream branch when its name
won't match the local branch, see option 'simple' of branch.autoSetupMerge
in 'git help config'.
```

A caller that reads the branch's upstream instead of asking Git to push it does what the upstream names:
a push under `push.default=upstream` moves the commit to `main`,
with no merge and no refusal:

```text
$ git -c push.default=upstream push --porcelain origin
To ../remote.git
 	refs/heads/docs/topic:refs/heads/main	75f7471..aa342bf
Done
```

Both blocks are from the harness in "The harness",
with its fixture paths shortened to `../wt` and `../remote.git`,
run on this machine on 2026-11-29 with Git 2.56.1
(`/usr/bin/git`,
not this repository's wrapper).

#### The harness

Run on 2026-11-29 in a `systemd-run --user --scope --slice=agent-work.slice` scope with `MemoryMax=1G`,
`CPUQuota=25%`,
`TasksMax=256`,
`IOWeight=1` and `RuntimeMaxSec=300`,
as `sh harness-worktree-add-tracking-default.sh <empty-root-dir>`.
It starts `/usr/bin/git`,
this machine's real Git 2.56.1,
and never this repository's wrapper,
whose own half of the same trap is a record of this repository;
it also sets a throwaway `HOME` and `GIT_CONFIG_NOSYSTEM=1`,
so no configuration of this machine reaches it.
Run once as written,
its whole output is the record's evidence;
an identical run at 2026-11-29T23:13:25-05:00,
after this record's branch merged `origin/main` at `ad2fd65d5d` (2026-11-29T23:11:20-05:00),
printed the same forms and the same endings,
with new fixture commit hashes.

```sh
#!/bin/sh
# Harness for the record "a worktree branch made from a remote branch tracks it".
# Runs real Git only (/usr/bin/git), never this repository's wrapper, in a throwaway
# home and a throwaway bare remote, both under the run's scratch folder.
# Usage: harness-worktree-add-tracking-default.sh <empty-root-dir>
set -u

GIT=/usr/bin/git
root=$1

export HOME="$root/home"
export GIT_CONFIG_NOSYSTEM=1
export GIT_AUTHOR_NAME=fixture
export GIT_AUTHOR_EMAIL=fixture@example.invalid
export GIT_COMMITTER_NAME=fixture
export GIT_COMMITTER_EMAIL=fixture@example.invalid
unset GIT_DIR GIT_WORK_TREE GIT_CONFIG

say() { printf '\n### %s\n' "$*"; }
run() { printf '$ %s\n' "$*"; "$@" 2>&1; printf '[exit %s]\n' "$?"; }

mkdir -p "$HOME" "$root/remote.git" "$root/seed"
"$GIT" -C "$root/remote.git" init --bare --quiet --initial-branch=main
"$GIT" init --quiet --initial-branch=main "$root/seed"
printf 'first\n' > "$root/seed/file.txt"
"$GIT" -C "$root/seed" add file.txt
"$GIT" -C "$root/seed" commit --quiet --message 'first commit'
"$GIT" -C "$root/seed" remote add origin "$root/remote.git"
"$GIT" -C "$root/seed" push --quiet origin main

"$GIT" clone --quiet "$root/remote.git" "$root/work"
cd "$root/work" || exit 1

say 'the command that made the trap'
run "$GIT" worktree add -b docs/topic "$root/wt-tracked" origin/main

say 'what upstream the created branch has'
run "$GIT" -C "$root/wt-tracked" config --get branch.docs/topic.remote
run "$GIT" -C "$root/wt-tracked" config --get branch.docs/topic.merge
run "$GIT" -C "$root/wt-tracked" rev-parse --abbrev-ref '@{upstream}'

say 'the same command with --no-track'
run "$GIT" worktree add --no-track -b docs/untracked "$root/wt-untracked" origin/main
run "$GIT" -C "$root/wt-untracked" config --get branch.docs/untracked.merge
run "$GIT" -C "$root/wt-untracked" rev-parse --abbrev-ref '@{upstream}'

say 'the same command under branch.autoSetupMerge=simple'
run "$GIT" -c branch.autoSetupMerge=simple worktree add -b docs/simplename "$root/wt-simple" origin/main
run "$GIT" -C "$root/wt-simple" rev-parse --abbrev-ref '@{upstream}'

say 'the same command under branch.autoSetupMerge=false'
run "$GIT" -c branch.autoSetupMerge=false worktree add -b docs/nomerge "$root/wt-false" origin/main
run "$GIT" -C "$root/wt-false" rev-parse --abbrev-ref '@{upstream}'

say 'a start point that is a local branch'
run "$GIT" worktree add -b docs/from-local "$root/wt-local" main
run "$GIT" -C "$root/wt-local" rev-parse --abbrev-ref '@{upstream}'

say 'a detached worktree from the same remote branch'
run "$GIT" worktree add --detach "$root/wt-detached" origin/main
run "$GIT" -C "$root/wt-detached" symbolic-ref --short HEAD

say 'one commit in the trapped worktree, then a plain push'
printf 'work\n' > "$root/wt-tracked/work.txt"
"$GIT" -C "$root/wt-tracked" add work.txt
"$GIT" -C "$root/wt-tracked" commit --quiet --message 'the work a person meant for a branch of its own'
run "$GIT" -C "$root/wt-tracked" status --short --branch
run "$GIT" -C "$root/wt-tracked" push --dry-run

say 'the same push under push.default=upstream, which Git documents as the central-workflow setting'
run "$GIT" -C "$root/wt-tracked" -c push.default=upstream push --porcelain origin
run "$GIT" -C "$root/remote.git" log --format='%h %s' refs/heads/main

say 'pushing the same commit to a branch of its own name instead'
run "$GIT" -C "$root/wt-tracked" -c push.default=current push --porcelain origin

say 'an explicit --track from a local start point'
run "$GIT" worktree add --track -b docs/from-local-tracked "$root/wt-local-tracked" main
run "$GIT" -C "$root/wt-local-tracked" config --get branch.docs/from-local-tracked.remote
run "$GIT" -C "$root/wt-local-tracked" config --get branch.docs/from-local-tracked.merge
run "$GIT" -C "$root/wt-local-tracked" rev-parse --abbrev-ref '@{upstream}'
printf 'work\n' > "$root/wt-local-tracked/second.txt"
"$GIT" -C "$root/wt-local-tracked" add second.txt
"$GIT" -C "$root/wt-local-tracked" commit --quiet --message 'a commit on a branch tracking the local main'
run "$GIT" -C "$root/wt-local-tracked" -c push.default=upstream push --porcelain origin
run "$GIT" -C "$root/wt-local-tracked" -c push.default=upstream push --porcelain

say 'git switch --create from the same remote branch, with and without --no-track'
run "$GIT" -C "$root/work" switch --create docs/switched origin/main
run "$GIT" -C "$root/work" config --get branch.docs/switched.merge
run "$GIT" -C "$root/work" switch --create docs/switched-notrack --no-track origin/main
run "$GIT" -C "$root/work" config --get branch.docs/switched-notrack.merge

say 'branch.autoSetupMerge=simple written into the repository instead of passed with -c'
run "$GIT" -C "$root/work" config branch.autoSetupMerge simple
run "$GIT" -C "$root/work" config --get branch.autoSetupMerge
run "$GIT" worktree add -b docs/configsimple "$root/wt-configsimple" origin/main
run "$GIT" -C "$root/wt-configsimple" rev-parse --abbrev-ref '@{upstream}'
run "$GIT" -C "$root/work" config --unset branch.autoSetupMerge

say 'repairing the tracking of an existing worktree branch'
run "$GIT" -C "$root/wt-tracked" branch --unset-upstream docs/topic
run "$GIT" -C "$root/wt-tracked" config --get branch.docs/topic.merge
run "$GIT" -C "$root/wt-tracked" rev-parse --abbrev-ref '@{upstream}'
run "$GIT" -C "$root/wt-tracked" push --dry-run

say 'what the local and the remote branches hold at the end'
run "$GIT" -C "$root/work" for-each-ref --format='%(refname:short) %(objectname:short)' refs/heads
run "$GIT" -C "$root/remote.git" for-each-ref --format='%(refname:short) %(objectname:short)' refs/heads
```

#### Forms whose created branch has no upstream

Each query named beside a form is `git rev-parse --abbrev-ref '@{upstream}'` in the new worktree.

- `git worktree add --no-track -b docs/untracked <path> origin/main`
  answers `fatal: no upstream configured for branch 'docs/untracked'` and exits 128;
  `git config --get branch.docs/untracked.merge` exits 1 and prints nothing.
- `git worktree add -b docs/simplename <path> origin/main` under `branch.autoSetupMerge=simple`,
  passed with `-c` and also written into the repository,
  answers the same for `docs/simplename`
  and for `docs/configsimple`,
  whose creation prints no `set up to track` line.
- `git worktree add -b docs/nomerge <path> origin/main` under `branch.autoSetupMerge=false` answers the same.
- `git worktree add -b docs/from-local <path> main`,
  whose start point is a local branch,
  answers the same.
- `git worktree add --detach <path> origin/main` creates no branch at all:
  `git symbolic-ref --short HEAD` exits 128 with `fatal: ref HEAD is not a symbolic ref`.
- `git switch --create docs/switched-notrack --no-track origin/main` leaves
  `branch.docs/switched-notrack.merge` unset (`git config --get` exits 1).

#### Forms whose created branch tracks its start point

- `git worktree add -b docs/topic <path> origin/main` gives `branch.docs/topic.remote` = `origin`
  and `branch.docs/topic.merge` = `refs/heads/main`.
- `git switch --create docs/switched origin/main` gives `branch.docs/switched.merge` = `refs/heads/main`.
- `git worktree add --track -b docs/from-local-tracked <path> main` gives
  `branch.docs/from-local-tracked.remote` = `.` and `branch.docs/from-local-tracked.merge` = `refs/heads/main`,
  so the upstream is the repository's own `main` rather than a remote branch.

#### What each ending looks like when the commit is pushed

- With `push.default` unset,
  `git push --dry-run` exits 128 with the message quoted in "The tracking default of a remote start point",
  which names both `git push origin HEAD:main` and `git push origin HEAD`.
- With `push.default=upstream`,
  `git -c push.default=upstream push --porcelain origin` exits 0 and prints
  `refs/heads/docs/topic:refs/heads/main	75f7471..aa342bf`;
  the remote's `refs/heads/main` then holds
  `aa342bf the work a person meant for a branch of its own` above `75f7471 first commit`.
- With `push.default=current`,
  the same commit goes to a branch of its own name:
  `*	refs/heads/docs/topic:refs/heads/docs/topic	[new branch]`.
- With the upstream at the repository's own `main`,
  as the `--track` from a local start point makes it,
  `git -c push.default=upstream push --porcelain origin` exits 128 with
  `fatal: You are pushing to remote 'origin', which is not the upstream of` and the rest of that sentence,
  and a push naming no remote exits 1,
  refused by the fixture's own `receive.denyCurrentBranch`:
  `remote: error: refusing to update checked out branch: refs/heads/main`.
- After `git branch --unset-upstream docs/topic`,
  `git push --dry-run` exits 128 with `fatal: The current branch docs/topic has no upstream branch.`
  and names `git push --set-upstream origin docs/topic`.

#### How often a push has moved this repository's `main`

The reflog of `refs/remotes/origin/main` in this worktree holds 6,169 entries
(`git reflog show --date=iso --format='%H %gD %gs' origin/main | wc -l`,
read 2026-11-29T22:14:29-05:00),
of which 5,959 read `update by push`;
153 of those moved `main` to a single-parent commit that is not on `origin/main`'s first-parent chain today.
The oldest entry is `2026-10-30T23:38:51-04:00`,
and the two commits in "The two commits on `main` that this record was owed for" are among the 153.
The reflog records arrivals and not their cause,
so 153 counts arrivals of that shape and not 153 confirmed mistakes.
It was computed once,
with the four `git` calls quoted here and one `awk` pass:
`git rev-list --first-parent origin/main`,
`git rev-list --parents origin/main`,
`git reflog show --date=iso --format='%H %gD %gs' origin/main`,
and those two lists compared line by line.

### The two commits on `main` that this record was owed for

Two commits reached `origin`'s `main` without a merge step,
and the handover names the tracking default as why
(`doc/handover/cli-git-rust-implementation.md`,
"What the morning of 2026-11-29 meets first";
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"Committing"):

- `dec59bb259`,
  `fix(git-policy-cli): build against jiff 1.0, which renamed Zoned to ZonedDateTime`,
  committed 2026-11-29T05:22:28-05:00 and seen in the remote-tracking ref's reflog at 2026-11-29T05:22:31-05:00;
- `55acf10414`,
  `ci(hosted-runner-container-gate-trial): one push-triggered job runs the wrapper container gate on a hosted runner`,
  committed 2026-11-28T17:04:06-05:00 and seen in that reflog at 2026-11-28T17:04:08-05:00.

Measured in this worktree on 2026-11-29T22:52:45-05:00:
neither commit is the tip of any branch or tag
(`git for-each-ref --points-at <commit>` printed nothing for each),
both are ancestors of `origin/main`,
and neither is on its first-parent chain
(`git rev-list --first-parent origin/main | grep -c '^<commit>$'` printed `0` for each).
Each is a single-parent commit,
and each was the tip of an entry that `git reflog show origin/main` reads as `update by push`,
so a push moved `main` onto it rather than a merge on a branch being merged in.

The repository's own rules already forbid what makes this happen:
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`
says a branch made from `origin/main` without `--no-track` takes `main` as its upstream,
and that a wrapper from before that fix pushes such a branch to `main`,
while one with the fix refuses and names both commands instead.
The wrapper's own half of the defect is this repository's and was fixed by the round on issue 6715;
the half recorded here is Git's,
and it is what this file is for.

### Hook-created collision catalog

A separate fixture committed `.gitignore` with `ignored.txt`,
placed `source-local` in the source worktree's ignored file,
and installed this shared `post-checkout` hook:

```sh
#!/bin/sh
printf 'hook-local\n' > ignored.txt
```

After `git worktree add --quiet -b fresh <path>`,
the destination contained:

```text
destination ignored.txt: hook-local
```

The destination and source still had the same tracked commit.
The differing ignored entry came from the hook,
not from target-branch history.

### Alias-created worktree catalog

A fixture configured this ordinary Git alias:

```console
/usr/bin/git -C "$repo" config alias.newwt 'worktree add -b aliased'
```

The raw invocation contained no literal `worktree` token:

```console
/usr/bin/git -C "$repo" newwt "$wt"
```

Git created the linked worktree and `symbolic-ref --short HEAD` printed:

```text
aliased
```

## Verified workarounds

### Restrict guaranteed same-tree copying to no-start-point branch creation

A wrapper can recognize `git worktree add -b <new-branch> <path>` with no commit-ish,
record invoking `HEAD` before forwarding,
and compare it with the destination `HEAD` after Git succeeds.

```console
source_oid=$(/usr/bin/git rev-parse HEAD)
/usr/bin/git worktree add -b topic ../topic
created_oid=$(/usr/bin/git -C ../topic rev-parse HEAD)
test "$source_oid" = "$created_oid"
```

Tradeoff:
this guarantee excludes explicit start points,
existing-branch worktrees,
remote guessing,
and orphan worktrees.

### Query the created worktree instead of inferring its tree

For every successful `worktree add`,
a wrapper can resolve the created path and ask real Git for its actual `HEAD` and tracked paths before copying.
This supports explicit start points and existing branches without pretending they match the source.

Tradeoff:
the copy algorithm needs a collision policy when source and destination tracked trees differ.
An orphan worktree has no commit OID,
so it needs an explicit absence state rather than a failed assumption.

### Treat post-checkout output as existing destination state

Run copying only after real Git and its `post-checkout` hook return.
Accept byte-identical entries,
but do not overwrite a differing entry without an explicit settled policy.

Tradeoff:
a collision can be reported only after Git has created the worktree,
because the hook does not run until checkout is complete.
Git itself intentionally retains that worktree when the hook fails.

### Keep a new branch off its start point's upstream

#### Create the branch with `--no-track`

```console
$ git worktree add --no-track -b docs/topic <path> origin/main
Preparing worktree (new branch 'docs/topic')
HEAD is now at 75f7471 first commit
```

Measured:
no `set up to track` line,
`branch.docs/topic.merge` unset,
and `git rev-parse --abbrev-ref '@{upstream}'` exiting 128 with
`fatal: no upstream configured for branch 'docs/topic'`.
Tradeoff:
the branch then has no upstream at all,
so the ordinary `git push` refuses too until it is pushed by name once (measured in
"Repair a branch that already tracks `main`"),
and `git status` no longer says how far the branch is from `main`,
which is the behaviour wanted here and a loss where a branch really does follow a differently named upstream.

#### Create it with `git switch --create <branch> --no-track <start>`

`git switch --create docs/switched-notrack --no-track origin/main` was measured to leave
`branch.docs/switched-notrack.merge` unset.
Tradeoff:
the same as `--no-track` on `worktree add`,
and it applies only to a branch made outside a new worktree.
This repository's rules make it the habit for any branch the worktree did not come with
(`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"Committing").

#### Make the default compare names with `branch.autoSetupMerge=simple`

```console
$ git config branch.autoSetupMerge simple
$ git config --get branch.autoSetupMerge
simple
```

Measured:
after that,
`git worktree add -b docs/configsimple <path> origin/main` prints no
`set up to track` line and leaves the upstream unset,
while a creation whose names match still tracks,
which is the case a person does want.
Tradeoff:
it is repository configuration,
so it changes every branch creation by every tool in that clone,
and it does nothing for a branch made before it was set.
It is also the setting Git's own refusal advice names,
so a person who follows that advice lands here.

#### Repair a branch that already tracks `main`

```console
$ git branch --unset-upstream docs/topic
$ git rev-parse --abbrev-ref '@{upstream}'
fatal: no upstream configured for branch 'docs/topic'
```

Measured:
`branch.docs/topic.merge` is then unset and `@{upstream}` exits 128,
and `git push --dry-run` exits 128 with `fatal: The current branch docs/topic has no upstream branch.`,
while naming `git push --set-upstream origin docs/topic`.
Tradeoff:
a plain push therefore fails until the branch is published by name,
so a repair that stops at the configuration leaves the person unable to push at all;
the repair and the first by-name push belong together.

#### At a consumer's boundary, compare the tracked name with the branch's own

Git's `simple` already does this (`builtin/push.c:258-266`),
and this repository's wrapper now does the same instead of pushing to whatever the upstream names
(`package/git-policy/cli/README.md`,
"a branch with an upstream is pushed to it,
and a branch whose upstream has another name is not pushed").
Tradeoff:
it protects only pushes that go through that consumer;
a person's `git push` under `push.default=upstream`,
and any other tool that reads the upstream ref directly,
are unaffected.

## What does not work

### Assume every `worktree add` starts at invoking `HEAD`

The explicit commit-ish,
existing-branch,
remote-guessing,
detached,
and orphan forms disprove this rule.
It is safe only after classifying the accepted argv shape.

### Dismiss all collision handling for the no-start-point `-b` form

Matching tracked trees remove the target-history collision,
but the verified `post-checkout` fixture still creates a differing ignored destination file.
A concurrent process can do the same between checkout and copying.

### Trigger only on a literal `worktree add` argv sequence

The verified `newwt` alias creates the same worktree without exposing `worktree add` to a wrapper's initial argument
parser.
Literal classification misses aliases and any other forwarded command that creates a linked worktree as a side effect.

### Copy before Git creates the worktree

Git normally expects to own worktree creation and checkout.
Pre-populating the path can make native creation fail,
and it cannot account for files produced by checkout or `post-checkout`.

### Overwrite destination entries unconditionally

This can erase hook output or dirty a worktree whose selected commit differs from the source.
It also removes the evidence needed to diagnose which producer created the collision.

### Rely on `push.default=simple` to stop every push of a branch that tracks `main`

It stops a plain `git push`,
and that is the ending the record shows in "What each ending looks like when the commit is pushed".
It stops nothing else:
measured,
the same commit went to `main` under `push.default=upstream`,
and a consumer that reads the upstream ref and pushes there itself never asks `simple` at all,
which is what this repository's commit service did before the round on issue 6715.
`push.default` is a property of the pushing repository,
so it also cannot be set by the tool that creates the worktree.

### Set `push.default=current` everywhere instead of tracking the one branch

Measured,
that setting sends the commit to `refs/heads/docs/topic`,
which is right for this branch.
Tradeoff:
it moves where every branch of that repository pushes,
including branches whose upstream is deliberately another name,
so it trades one branch's wrong upstream for a repository-wide change of meaning.
Changing one branch's tracking costs one command and touches nothing else.

### Expect `worktree add` to have a per-worktree answer for the tracking default

`branch.autoSetupMerge` is repository configuration (`Documentation/config/branch.adoc`),
read once per repository into `branch_track` (`builtin/branch.c:1069`),
and the command passes only `--track` or `--no-track` through to `git branch`
(`Documentation/git-worktree.adoc:238-243`).
So there is no way to give one worktree a different default;
the per-invocation lever is `--no-track`.

## Upstream filing artifact

### Upstream filing decision

The `.out-of-scope/` inventory contains no Git or generic version-control exemption.
Searches of open and closed GitHub issues and pull requests in `git/git` for
`worktree add HEAD start point` returned no matching thread.
Git development primarily uses its mailing list,
but no report is warranted because the observed behavior matches the documented contract.

The filing constraints resolve as follows:

1.  **Is it really upstream's fault?**
    No.
    Git documents each start-point form and its `post-checkout` ordering is deliberate.
2.  **Can upstream fix it?**
    Not applicable as a defect.
    Changing all forms to start at invoking `HEAD` would remove documented selection features.
3.  **Are they supporting this use case?**
    Yes.
    `Documentation/git-worktree.adoc` specifies branch creation,
    explicit commit-ish selection,
    remote guessing,
    detached worktrees,
    and orphan worktrees.
4.  **Would the repository welcome our contribution?**
    No for an AI-produced filing or patch.
    `Documentation/SubmittingPatches:500-524` permits careful AI guidance but says content that looks AI-generated will
    be rejected.
    The project otherwise accepts mailing-list patches under its contribution process.
5.  **Will they likely fix it?**
    No fix is requested.
    The behavior is intentional and no matching tracker item was found.
6.  **Have we prototyped a compatible minimal fix?**
    Not applicable.
    There is no upstream defect to patch;
    the consumer wrapper must classify command forms and post-checkout state.

Nothing should be filed upstream.
There is no defect report or additive comment to draft.

### Upstream filing decision for the tracking default

Treated as a separate question from the start-point decision,
because it is a different behaviour with a different answer.

The channel first.
`gh api repos/git/git` answers `{"has_issues":false}`,
so `git/git` takes no GitHub issue and a report would go to Git's mailing list.
That makes the searches that follow evidence of two different things:
a search under `--repo git/git` can only turn up a mirror-side artifact,
because the tracker is closed,
while a search across GitHub finds whether the same finding is already written down anywhere,
which is what the duplicate rule is about.

Searches run from this worktree on 2026-11-29,
with what each returned:

- `gh search issues --repo git/git --state open --limit 15 'worktree add tracking upstream'`
  and the same query with `--state closed`:
  no row.
- `gh search issues --repo git/git --state open --limit 15 'autoSetupMerge'`
  and the same query with `--state closed`:
  no row.
- `gh search issues --repo git/git --state open --limit 15 '"upstream branch of your current branch does not match"'`
  and the same query with `--state closed`:
  no row.
- `gh search prs --repo git/git --state open --limit 15 'worktree no-track'`
  and the same query with `--state closed`:
  no row.
  Pull requests do have a tracker here,
  so this row carries weight where the issue rows do not.
- A positive control,
  so that an empty answer means something:
  `gh search prs --repo git/git --state closed --limit 5 'worktree'` returned five pull requests,
  and `gh search issues --limit 5 'autoSetupMerge'` returned rows in other repositories.
- Work in progress on the code path:
  `gh search prs --repo git/git --limit 10 'autoSetupMerge'` returned
  git/git#2145 ([pull 2145](https://github.com/git/git/pull/2145)),
  open since 2025-12-27,
  which moves the setting into repository settings and changes no behaviour,
  and git/git#2450 ([pull 2450](https://github.com/git/git/pull/2450)),
  closed 2026-11-28,
  which lets `inherit` track a remote-tracking start point.
  `gh api 'repos/git/git/commits?path=builtin/worktree.c&per_page=5'`
  returned five merges and fix-ups from 2026-08-27 to 2026-09-10,
  and the same query on `branch.c` returned commits from 2026-10-13 to 2026-11-01.
  So the key is being edited,
  by work that changes the options around it and not its default.
- The comparable public report is another tool's:
  [elifarley/hug-scm#357](https://github.com/elifarley/hug-scm/issues/357),
  opened 2026-10-30,
  records the same default and the same two repair layers for a wrapper around Git,
  with the same table of creation paths.
  It is evidence that the trap is understood elsewhere,
  not a thread to join under `git/git`.

The mailing list's own search was not run from this machine.
`lore.kernel.org` answers an automated fetch with Anubis's proof-of-work page,
"Making sure you're not a bot!",
and getting past a check the operators put there against bots is not something this record does.
A reader with a browser session on the list should run that search before anyone files;
the tracker search and the GitHub-wide search in this subsection are what this record could run.

`.out-of-scope/` holds eleven files,
none about Git or version control
(`bun-install.md` and `cargo-workspace.md` among them),
so no exemption applies.

The six constraints,
each with the evidence beside it:

1.  Is it upstream's fault:
    no,
    as a defect.
    Creation from a remote-tracking start point is documented to set the upstream
    (`Documentation/git-worktree.adoc:238-243`),
    the configuration value that governs it is documented with its five settings
    (`Documentation/config/branch.adoc:1-17`),
    and the refusal Git prints names the setting that avoids the trap
    (`builtin/push.c:169-175`).
    A caller that treats `@{upstream}` as the place to push is the part at fault,
    and that half is this repository's,
    fixed in its wrapper.
2.  Can upstream fix it:
    it could,
    by tracking only when the names match,
    which is what `simple` already does when chosen.
    It would change the meaning of a documented default for every user,
    so this is a product decision and not an impossibility.
3.  Are they supporting this use case:
    yes.
    The convenience it exists for is documented,
    and its own equivalent command spells `--track`
    (`Documentation/git-worktree.adoc:73-80`),
    which is what makes the trap the price of a documented convenience.
4.  Would the repository welcome our contribution:
    no. `Documentation/SubmittingPatches:572-598` (tag `v2.56.1`) says
    "we will reject anything that looks AI generated,
    that sounds overly formal or bloated,
    that looks like AI slop" and asks for content the sender understands and can explain.
    The same file at tag `v2.55.0` places that section a few lines earlier,
    which is why "Upstream filing decision" quotes a different range.
5.  Will they likely fix it:
    no. No fix is requested here,
    the documented default is `true` and the tracker shows no movement on it,
    and the recent work on the key is about `inherit` and about moving the setting.
6.  Have we prototyped a compatible minimal fix:
    not applicable.
    Nothing here is proposed for upstream:
    the fix belongs in the consumer that reads the upstream ref,
    and this repository has made it.

The risk to a poster,
recorded because every filing decision names it:
Git's own contribution rules say AI-assisted or AI-looking content is rejected,
so a filing of this record would put the poster's account in front of maintainers
who have written that such a report is not wanted;
the work recorded here is thorough,
and that does not make the report welcome.
Filing is the owner's decision,
and nothing was filed.
No draft is kept:
there is no defect to report,
and the two layers of remedy are already written down in another project's issue.
