# Git 2.56.1 removes a linked worktree without a force in nine unusual states, and deletes the unfinished operation's marks with it

Note 2026-12-16T23:25:58-05:00:
`doc/troubleshooting/git-worktree-remove-deletes-an-unfinished-bisect-log.md` left the tree on 2026-11-29 in `1beea32388`.
`package/git-policy/cli/src/native/worktree/worktree_clean.rs` is now `package/git-policy/cli/src/running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/worktree_clean.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `3bfda14f60`.
`package/git-policy/cli/src/native/worktree/worktree_clean_a_removals_proof_tests.rs` is now `package/git-policy/cli/src/extra_working_folders_for_one_project/reading_attribute_files_and_proving_removal_cleanliness/worktree_clean_a_removals_proof_tests.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `3bfda14f60`.
`package/git-policy/cli/src/native/worktree/worktree_landed_removal.rs` is now `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_landed_removal.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `3bfda14f60`.
`package/git-policy/cli/src/native/worktree_copying/a_worktrees_cleanliness_sentence.rs` is now `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/a_worktrees_cleanliness_sentence.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `9cc7df8f05`.

Unapproved and non-final:
the catalogue in "The nine states Git removes without a force,
measured on 2026-11-29" is this record's own run of its harness,
the source trace was read at the tag it names,
the project's own answer is quoted from its decision record,
and no reviewer outside the sessions that wrote it has read this.

This file was called `doc/troubleshooting/git-worktree-remove-deletes-an-unfinished-bisect-log.md`
until 2026-11-29,
in the commit that carries this paragraph,
and the title it carried then was:

```text
# Git's `worktree remove` deletes a worktree with an unfinished bisect, and its `BISECT_LOG`
```

The unfinished bisect is the first of the nine states,
and the section "Symptom" that follows is that state's own.

## Symptom

A linked worktree has an unfinished bisect and is otherwise untouched.
Two commands show that:

```console
$ git -C <feature> bisect start
$ git -C <feature> symbolic-ref --quiet HEAD
refs/heads/feature
```

`BISECT_LOG` exists in the worktree's own Git directory,
`HEAD` still names the branch,
and no file of the checkout changed.
Removing that worktree then deletes it,
its registration and the log,
with exit `0` and nothing on standard error or standard output:

```console
$ git -C <main> worktree remove <feature>
exit=0
$ test -e <feature> ; echo $?
1
$ test -e <common>/worktrees/feature/BISECT_LOG ; echo $?
1
```

`--force` is not needed and changes nothing:
the unforced form in section `Symptom` is the one that deleted the log.

The log is not the first file a bisect leaves.
`git bisect start` writes `BISECT_START`,
then `BISECT_NAMES`,
and only then opens `BISECT_LOG` (measured 2026-11-11 with Git `2.56.0` on a fixture under `strace`:
the process was killed at its first `openat` of the log,
and the worktree's own Git directory then held `BISECT_START` and `BISECT_NAMES` and no log,
with `HEAD` on `refs/heads/feature` and an empty `git status --porcelain`).
A bisect interrupted that way is the same state to every check that reads a worktree:
clean,
on its branch,
and holding no log.

The bisect is one of nine states,
and a caller sees the same three things in the other eight:

- `git status --porcelain` in the worktree prints nothing,
- `git worktree remove <path>` prints nothing and exits `0`,
- the worktree,
  its registration under the common Git directory and every mark the unfinished operation left there are gone.

The catalogue in "The nine states Git removes without a force,
measured on 2026-11-29" gives each state,
the line `git status` printed for it,
and what the removal took with it.

## What the measure shows, and the boundary of the claim

Measured 2026-11-11 with Git `2.56.0` on a fixture repository under `/var/mnt/encrypted/temp` whose worktree was not a btrfs subvolume.
Only this was measured about `git worktree remove`:

- `git worktree remove` without `--force` removed a worktree whose only unusual state was `BISECT_LOG`;
- it printed no diagnostic and exited `0`,
  so nothing told the caller that an operation was unfinished;
- `git bisect start` left `HEAD` on `refs/heads/feature`,
  so the worktree was not detached.

No Git source was read on this host,
so this record does not claim which Git function decides it.
The measured boundary is what matters to a caller:
the removal judges a worktree it can see as clean,
and an unfinished bisect keeps every file and every reference as it was,
so the clean-looking state and the unfinished operation are the same state.

The wrapper's own clean check does treat a bisect as an unfinished operation (`package/git-policy/cli/src/native/worktree/worktree_clean.rs`,
the `IN_PROGRESS` list,
which names `BISECT_START` and `BISECT_LOG`),
but that check only decides whether the wrapper destroys the subvolume itself:
a worktree it cannot prove clean is handed to Git,
and Git removes it as measured in section `What the measure shows, and the boundary of the claim`.
So neither removal route refused,
and the log went with the worktree.

### The nine states Git removes without a force, measured on 2026-11-29

The harness is a POSIX shell script run as `sh nine-states-compact.sh <root>`,
where the root does not exist yet.
It builds one throwaway repository per state with the standing Git,
reached as plain `git` with `PATH=/usr/bin:/bin`,
so the `git` it runs is `/usr/bin/git` and not this repository's wrapper;
it reads `git status --porcelain --ignore-submodules=none` inside the worktree,
lists the names the worktree's own Git directory holds,
and then runs `git worktree remove <slot>` without a force.
Everything it writes is inside the root it is given.
Its text is:

```sh
#!/bin/sh
# What: builds one throwaway repository per unusual worktree state with the standing Git,
# and asks `git worktree remove` of each without a force,
# printing what the worktree's Git directory held, what `git status` said, and what the removal did.
# Why: a reader with Git 2.56.1 and a POSIX shell reproduces every line of this catalogue.
# Run: sh nine-states-compact.sh <root>, where <root> does not exist yet.

set -u
root=$1
PATH=/usr/bin:/bin
HOME=$root/home
export PATH HOME
GIT_CONFIG_NOSYSTEM=1
GIT_TERMINAL_PROMPT=0
GIT_SEQUENCE_EDITOR=/bin/true
export GIT_CONFIG_NOSYSTEM GIT_TERMINAL_PROMPT GIT_SEQUENCE_EDITOR
mkdir -p "$HOME"
git --version

shape() {
  name=$1
  dir=$root/$name
  mkdir -p "$dir"
  repo=$dir/repo
  slot=$dir/slot
  registration=$repo/.git/worktrees/slot
  if [ "$name" = a-head-of-a-reftable-repository ]; then
    git init -q --initial-branch=main --ref-format=reftable "$repo"
  else
    git init -q --initial-branch=main "$repo"
  fi
  git -C "$repo" config user.name 'A Measurer'
  git -C "$repo" config user.email 'measurer@example.invalid'
  for body in one two three; do
    printf '%s\n' "$body" > "$repo/f.txt"
    git -C "$repo" add f.txt
    git -C "$repo" commit -q -m "$body"
  done
  case "$name" in
    an-unborn-head) git -C "$repo" worktree add -q --orphan -b unborn "$slot" ;;
    *) git -C "$repo" worktree add -q --no-track -b feature "$slot" ;;
  esac
  case "$name" in
    a-bisect)
      git -C "$slot" bisect start > /dev/null
      git -C "$slot" bisect bad HEAD > /dev/null
      git -C "$slot" bisect good main~2 > /dev/null
      ;;
    an-assume-unchanged-entry)
      git -C "$slot" update-index --assume-unchanged f.txt
      printf 'edited\n' > "$slot/f.txt"
      ;;
    a-skip-worktree-entry)
      git -C "$slot" update-index --skip-worktree f.txt
      printf 'edited\n' > "$slot/f.txt"
      ;;
    a-status-that-hides-untracked-files)
      git -C "$repo" config status.showUntrackedFiles no
      printf 'hidden\n' > "$slot/hidden.txt"
      ;;
    a-held-index-lock) printf '' > "$registration/index.lock" ;;
    a-rebase-stopped-at-an-exec-step)
      git -C "$slot" rebase --interactive --exec /bin/false main~1 > /dev/null 2>&1
      ;;
    an-unpopulated-gitlink | a-populated-gitlink)
      mkdir -p "$dir/inner"
      git init -q --initial-branch=main "$dir/inner"
      git -C "$dir/inner" config user.name 'A Measurer'
      git -C "$dir/inner" config user.email 'measurer@example.invalid'
      printf 'inner\n' > "$dir/inner/i.txt"
      git -C "$dir/inner" add i.txt
      git -C "$dir/inner" commit -q -m inner
      git -C "$repo" -c protocol.file.allow=always submodule add -q "$dir/inner" sub
      git -C "$repo" commit -q -m 'a gitlink'
      git -C "$repo" worktree remove --force "$slot" > /dev/null 2>&1
      git -C "$repo" worktree add -q --no-track -B feature "$slot"
      if [ "$name" = a-populated-gitlink ]; then
        git -C "$slot" -c protocol.file.allow=always submodule update --init -q
      fi
      ;;
    a-modified-tracked-file) printf 'edited\n' > "$slot/f.txt" ;;
    an-untracked-file) printf 'new\n' > "$slot/new.txt" ;;
    an-intent-to-add-entry)
      printf 'intent\n' > "$slot/i.txt"
      git -C "$slot" add --intent-to-add i.txt
      ;;
  esac
  printf '=== %s\n' "$name"
  case "$name" in
    a-head-of-a-reftable-repository | an-unborn-head)
      printf "the worktree's own HEAD file: %s\n" "$(cat "$registration/HEAD")"
      printf 'git symbolic-ref HEAD: %s\n' "$(git -C "$slot" symbolic-ref HEAD)"
      ;;
  esac
  if [ "$name" = an-unborn-head ]; then
    git -C "$slot" rev-parse --verify --quiet HEAD > /dev/null
    printf 'git rev-parse --verify --quiet HEAD: exit %s\n' "$?"
  fi
  printf 'its Git directory: %s\n' "$(ls -A "$registration" | tr '\n' ' ')"
  printf 'git status --porcelain --ignore-submodules=none: %s\n' \
    "$(git -C "$slot" status --porcelain --ignore-submodules=none | tr '\n' ' ')"
  git -C "$repo" worktree remove "$slot" > "$dir/said" 2>&1
  status=$?
  printf 'git worktree remove: exit %s: %s\n' "$status" "$(cat "$dir/said")"
  printf 'removed: %s\n\n' "$(test -e "$slot" && echo no || echo yes)"
}

for state in a-bisect an-assume-unchanged-entry a-skip-worktree-entry an-unpopulated-gitlink \
  a-head-of-a-reftable-repository an-unborn-head a-status-that-hides-untracked-files \
  a-held-index-lock a-rebase-stopped-at-an-exec-step \
  a-modified-tracked-file an-untracked-file an-intent-to-add-entry a-populated-gitlink; do
  shape "$state"
done
```

Run 2026-11-29T23:27:16-05:00 to 2026-11-29T23:27:18-05:00,
where `git --version` printed `git version 2.56.1`.

Each removal below printed nothing on standard output and nothing on standard error,
and each of the nine left no registration behind:

1.  a bisect in progress,
    its tree clean:
    `BISECT_START`,
    `BISECT_NAMES`,
    `BISECT_LOG`,
    `BISECT_TERMS`,
    `BISECT_EXPECTED_REV` and `BISECT_ANCESTORS_OK` stood in the worktree's Git directory,
    `git status --porcelain` printed nothing,
    the removal exited `0`,
    and the worktree,
    the registration and the six files were gone;
2.  a tracked file edited behind `git update-index --assume-unchanged`:
    `git status --porcelain` printed nothing,
    the removal exited `0`,
    and the edit went with the worktree;
3.  a tracked file edited behind `git update-index --skip-worktree`:
    the same three readings,
    and the edit went with the worktree;
4.  a gitlink whose submodule was never initialised:
    the registration held no `modules` directory,
    `git status --porcelain` printed nothing,
    the removal exited `0`;
5.  a `HEAD` kept in a reftable store:
    the worktree's own `HEAD` file held `ref: refs/heads/.invalid`,
    its Git directory held `reftable`,
    `git status --porcelain` printed nothing,
    the removal exited `0`;
6.  an unborn `HEAD`,
    added with `git worktree add --orphan`:
    the worktree's own `HEAD` file held `ref: refs/heads/unborn`,
    `git rev-parse --verify --quiet HEAD` exited `1`,
    `git status --porcelain` printed nothing,
    the removal exited `0`;
7.  one untracked file with `status.showUntrackedFiles=no`:
    `git status --porcelain` printed nothing,
    the removal exited `0`,
    and the untracked file went with the worktree;
8.  an `index.lock` written into the registration by hand:
    `git status --porcelain` printed nothing,
    the removal exited `0`,
    and the lock was gone with the registration;
9.  an interactive rebase stopped at a failing `--exec` step,
    its tree clean:
    `rebase-merge` stood in the worktree's Git directory,
    `git status --porcelain` printed nothing,
    the removal exited `0`.

Four states in the same run are the control,
the states where that same question answers "dirty":

- a modified tracked file:
  ` M f.txt`,
  the removal exited `128` with `fatal: '<slot>' contains modified or untracked files, use --force to delete it`;
- an untracked file:
  `?? new.txt`,
  the removal exited `128` with the same message;
- an intent-to-add entry:
  `A i.txt`,
  the removal exited `128` with the same message;
- a populated gitlink,
  whose registration holds `modules`:
  `git status --porcelain` printed nothing and the removal exited `128` with `fatal: working trees containing submodules cannot be moved or removed`.

So the silence on the nine is the removal's silence and not the harness's:
the same harness reads a difference where Git's question says one.

Two further readings from the same run are worth keeping:

- A worktree of a reftable repository is not told apart by its `HEAD` file:
  `git symbolic-ref HEAD` there answers `refs/heads/feature` while the file holds the placeholder.
  A check that reads that file sees a worktree whose head names nothing.
- Every removal that happened took the worktree's registration with it,
  so the common Git directory keeps no record afterwards of what the unfinished operation was or which commit a bisect had reached.

The round on issue 6689 measured the same nine with Git `2.56.1` on 2026-11-28,
one throwaway repository per shape,
and its report's section "The finding:
nine shapes Git removes without a force that this proof refuses" counts them in the same order.
That report and its logs are in that round's scratch folder,
which expires;
the controls it merged are named in "Which of the nine the wrapper refuses,
and the owner's answer of 2026-11-29".

## Root cause: one question, and one byte of its answer

Read at `git/git` commit `03b41523c576f26ad34085378717a0c1b287470f`,
which is the commit the tag `v2.56.1` peels to,
in a clone of `git/git` taken on 2026-11-29.

`git worktree remove` without `--force` asks one question and then deletes:

```c
	if (file_exists(wt->path)) {
		if (!force)
			check_clean_worktree(wt, av[0]);

		ret |= delete_git_work_tree(wt);
	}
	/*
	 * continue on even if ret is non-zero, there's no going back
	 * from here.
	 */
	ret |= delete_git_dir(wt->id);
```

That is `builtin/worktree.c:1463` to `builtin/worktree.c:1473` in `remove_worktree` (`:1425`).
`check_clean_worktree` first asks whether the tree holds a submodule,
and then runs `git status --porcelain --ignore-submodules=none` at the worktree and reads **one byte** of its output:

```c
	ret = xread(cp.out, buf, sizeof(buf));
	if (ret)
		die(_("'%s' contains modified or untracked files, use --force to delete it"),
		    original_path);
```

That is `builtin/worktree.c:1400` to `builtin/worktree.c:1403`,
with `char buf[1];` at `:1376` and the arguments at `:1390` to `:1392`.
A worktree whose `git status --porcelain` prints nothing is clean to this command,
whatever else stands in it,
and the deletion that follows takes the whole registration,
because the next call removes `worktrees/<id>` itself (`:1473`).

The comment above that function states the assumption and doubts it:

```c
/*
 * Note, "git status --porcelain" is used to determine if it's safe to
 * delete a whole worktree. "git status" does not ignore user
 * configuration, so if a normal "git status" shows "clean" for the
 * user, then it's ok to remove it.
 *
 * This assumption may be a bad one. We may want to ignore
 * (potentially bad) user settings and only delete a worktree when
 * it's absolutely safe to do so from _our_ point of view because we
 * know better.
 */
```

That is `builtin/worktree.c:1361` to `builtin/worktree.c:1371`.
Each of the nine is a state where that assumption holds and the doubt is right:

- **a bisect in progress**:
  the porcelain printer walks the changed,
  untracked and ignored entries and nothing else (`wt_shortstatus_print`,
  `wt-status.c:2293` to `wt-status.c:2300`).
  The operation's marks are read into the status structure by `wt_status_get_state` (`wt-status.c:1925`),
  which no porcelain line carries without `--branch`.
- **an assume-unchanged entry**:
  the index marks the entry and the differ trusts the mark,
  so the file is never read (`diff-lib.c:246`,
  `read-cache.c:412`).
- **a skip-worktree entry**:
  the same places skip the entry altogether (`diff-lib.c:229`,
  `read-cache.c:410`).
- **an unpopulated gitlink**:
  `validate_no_submodules` (`builtin/worktree.c:1250` to `:1290`) dies only when the registration holds a `modules` directory or when a gitlink's path answers as a populated submodule (`is_submodule_populated_gently`,
  `submodule.c:295`),
  and an unpopulated gitlink is in neither case;
  the last line it can die with is `builtin/worktree.c:1289`.
- **an unborn `HEAD`**:
  `git worktree add --orphan` only runs `git symbolic-ref HEAD <ref>` (`make_worktree_orphan`,
  `builtin/worktree.c:409` to `:423`,
  the call at `:416`),
  so with an empty index and no untracked file there is nothing for the question to print.
- **a `HEAD` in a reftable store**:
  the worktree's own `HEAD` file is written as a placeholder,
  `write_file(path.buf, "ref: refs/heads/.invalid")` (`refs_create_refdir_stubs`,
  `refs.c:2202` to `:2208`,
  called for a worktree at `builtin/worktree.c:453`),
  and the references live in the reftable store,
  which the status question reads as usual.
- **a status configured to hide untracked files**:
  `wt_status_collect_untracked` returns before it looks at the tree when `s->show_untracked_files` is false (`wt-status.c:648` to `:649`),
  so the file that setting hides is never listed.
- **a held `index.lock`**:
  the lock is no part of the question,
  and `git status` takes the index lock for writing only when it has something to write (`repo_hold_locked_index(r, &lock_file, 0)` at `wt-status.c:2794`),
  so the answer is the ordinary one and the lock is deleted with the registration.
- **a rebase stopped at an `edit`,
  `break` or failing `--exec` step with a clean tree**:
  `rebase-merge/` stands in the Git directory and the index equals the commit it stopped on,
  so the question prints nothing.

Git's documentation states the same rule in one sentence,
without naming a state that reaches it:

```text
Remove a worktree. Only clean worktrees (no untracked files and no
modification in tracked files) can be removed. Unclean worktrees or ones
with submodules can be removed with `--force`. The main worktree cannot be
removed.
```

That is `Documentation/git-worktree.adoc:142` to `:147` at the same commit,
whose `--force` entry repeats it at `:192`:
"`remove` refuses to remove an unclean worktree unless `--force` is used."

What this record claimed before it read the source stands and is now superseded:
the section "What the measure shows,
and the boundary of the claim" says "No Git source was read on this host,
so this record does not claim which Git function decides it."
Git's function is `check_clean_worktree`,
and the sentence it decides is the one quoted from its own comment.

### The readings, and where each was opened

Every `path:line` in "Root cause:
one question,
and one byte of its answer" is a reading of `git/git` at commit `03b41523c576f26ad34085378717a0c1b287470f`,
which is the commit the tag `v2.56.1` peels to.
Each link in section `The readings, and where each was opened` carries the line its reading starts at,
and each was opened in `agent-browser` on 2026-11-29 before it went into this record.
The links are `kernel.googlesource.com` rather than `github.com` because `github.com` answered that browser with its own 503 page for every attempt of that evening,
and the service serves the same commits.

- [`builtin/worktree.c#n1361`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1361):
  the comment over `check_clean_worktree`.
- [`builtin/worktree.c#n1376`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1376):
  `char buf[1];`,
  one byte of room for the answer.
- [`builtin/worktree.c#n1400`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1400):
  the one-byte read of `git status`'s output.
- [`builtin/worktree.c#n1402`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1402):
  the refusal's message.
- [`builtin/worktree.c#n1425`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1425):
  `remove_worktree`,
  the command's own body.
- [`builtin/worktree.c#n1463`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1463):
  the deletion of the worktree's files,
  which follows the question.
- [`builtin/worktree.c#n1473`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1473):
  the deletion of the registration,
  which takes the marks.
- [`builtin/worktree.c#n1250`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1250) and [`#n1289`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n1289):
  `validate_no_submodules` and the only line it dies with.
- [`builtin/worktree.c#n409`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n409):
  `make_worktree_orphan`.
- [`builtin/worktree.c#n453`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/builtin/worktree.c#n453):
  the refdir stubs a worktree of a reftable repository gets.
- [`refs.c#n2202`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/refs.c#n2202):
  `refs_create_refdir_stubs`,
  which writes the placeholder `HEAD`.
- [`diff-lib.c#n229`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/diff-lib.c#n229) and [`#n246`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/diff-lib.c#n246):
  `run_diff_files` skipping a skip-worktree entry and trusting an assume-unchanged one.
- [`read-cache.c#n410`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/read-cache.c#n410) and [`#n412`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/read-cache.c#n412):
  `ce_match_stat_basic` doing the same two things.
- [`wt-status.c#n648`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/wt-status.c#n648):
  `wt_status_collect_untracked` returning early.
- [`wt-status.c#n1925`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/wt-status.c#n1925):
  `wt_status_get_state`.
- [`wt-status.c#n2293`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/wt-status.c#n2293):
  `wt_porcelain_print`.
- [`wt-status.c#n2794`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/wt-status.c#n2794):
  the index lock `git status` takes only when it has something to write.
- [`submodule.c#n295`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/submodule.c#n295):
  `is_submodule_populated_gently`.
- [`Documentation/git-worktree.adoc#n142`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/Documentation/git-worktree.adoc#n142) and [`#n192`](https://kernel.googlesource.com/pub/scm/git/git/+/03b41523c576f26ad34085378717a0c1b287470f/Documentation/git-worktree.adoc#n192):
  the manual's `remove` entry and its `--force` entry.

## What the wrapper does

The landed sweep,
the one removal nobody asked for,
keeps a worktree whose own Git directory holds any file whose name starts with `BISECT_`,
beside the marks of the other unfinished operations (`package/git-policy/cli/src/native/worktree/worktree_landed_removal.rs`,
`BISECT_MARK_PREFIX`).
Every file a bisect keeps in that directory is named under that prefix,
and `git bisect reset` removes every one of them (a fixture had none left after the reset),
so a kill between any two writes of a bisect keeps the worktree it happened in.
The line the person reads names the file that stands there:

```text
monochromatic-git-policy-cli: left the worktree <feature> in place, though its branch refs/heads/feature is now on main:
a bisect is unfinished there, and its BISECT_NAMES is still in the worktree.
Remove it with `git worktree remove <feature>` when nothing there is yours.
```

A person's own `git worktree remove` is still Git's own command and still deletes the log:
the wrapper forwards it,
and Git's refusal covers files,
not operation marks.
Finish or abandon the bisect first,
which consumes that log:

```console
git -C <feature> bisect reset
```

### Which of the nine the wrapper refuses, and the owner's answer of 2026-11-29

This repository's wrapper asks more than Git's question,
and on `main` before 2026-11-28 it refused all nine.
The round on issue 6689 measured that with the same nine fixtures and merged the refusals' own words as `d79b498537` (2026-11-28T20:34:29-05:00),
each refusal naming the kind that stopped the proof and a command that clears that kind.
One of its sentences,
built for the skip-worktree kind at `package/git-policy/cli/src/native/worktree_copying/a_worktrees_cleanliness_sentence.rs:104` and `:107`:

```text
the worktree at the slot `{slot}` holds an entry the index marks skip-worktree ({reason}), so Git lists no change to that path whatever the file holds
clear the flag on that entry with `git -C {slot} update-index --no-skip-worktree` and run the removal again
```

The owner then gave the choice between following Git in all nine,
in four or in none,
and the answer is recorded in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "A worktree removal follows Git without a force in four states":

> a round makes the removal go without a force in the four states where the files are clean and only Git's state is unusual:
> mid-bisect,
> a rebase stopped with a clean tree,
> an unborn `HEAD`,
> a reftable `HEAD`.
> The grouping into four and five is my own reading of the nine,
> not a measurement.
> The other five stay refused.

A second round,
merged as `768f810981` (2026-11-29T13:06:35-05:00),
made the removal pass in those four where their files are clean,
and its controls hold that behaviour now,
in `package/git-policy/cli/src/native/worktree/worktree_clean_a_removals_proof_tests.rs`:
`a_bisecting_worktree_whose_files_are_clean_is_proven_clean`,
`a_rebase_stopped_on_a_clean_tree_is_proven_clean`,
`an_unborn_worktree_holding_no_file_is_proven_clean` and `a_worktree_of_a_reftable_repository_is_proven_clean`.
Each of them first asserts that stock Git removed a twin worktree without a force,
which is the observation this record's harness makes on its own.
Each also has a second control that must still refuse,
where a changed or untracked file stands in the same state.

The five that stay refused keep their kinds and their sentences,
and one force passes them.

This record did not run those controls.
The two rounds ran them and their reports record the runs and their red-first order;
the controls are in the repository,
and reading them is what the paragraph in section `Which of the nine the wrapper refuses, and the owner's answer of 2026-11-29` rests on.

## Verified workarounds

Each of these was run on a fixture of the same shape in the run of 2026-11-29T23:10:42-05:00,
with the same environment,
the same standing Git and the same fixtures build as the catalogue's harness.

### Finish or abandon the operation, then remove the worktree

```console
$ git -C <feature> bisect reset
$ git -C <repo> worktree remove <feature>
exit=0
```

Measured:
`git bisect reset` exited `0`,
left `HEAD ORIG_HEAD commondir gitdir index logs refs` in the registration with no `BISECT_*` file,
and the removal that followed exited `0`.
What it costs:
the operation is over,
which is the point,
and its state is gone on purpose.
A person who wanted the bisect finished has to finish it first,
and `git bisect reset` also checks out the branch the bisect started from.
The same shape holds for `git rebase --abort`,
`git cherry-pick --abort` and `git revert --abort`.

### Save what the operation knows before it is removed

```sh
git -C <feature> bisect log > bisect-log-aside.txt
```

Measured:
the command exited `0` and printed seven non-empty lines naming the bad commit,
the good commit and the two `git bisect` calls that made the bisect.
What it costs:
it records only what the log holds.
A bisect killed before it opened `BISECT_LOG`,
which the section "Symptom" measures,
leaves nothing to save,
and a redirection writes nothing to say so.

### Clear the index flag, so the change the flag hides becomes visible

```console
$ git -C <feature> update-index --no-assume-unchanged <path>
$ git -C <feature> status --porcelain
 M f.txt
```

Measured:
`git ls-files -v` printed `h f.txt` for the assume-unchanged entry and `S f.txt` for the skip-worktree one,
which is where the flag is visible before the removal;
after `git update-index --no-assume-unchanged` the status line became ` M f.txt` and the removal exited `128` with Git's own message.
What it costs:
it changes the index the person asked Git to trust,
and it says nothing about the file's content until the status is read again.
`git update-index --no-skip-worktree <path>` is the same step for the other flag.

### Ask for the untracked files the configuration hides

```console
$ git -C <feature> status --porcelain --untracked-files=all
?? hidden.txt
$ git -C <feature> ls-files --others --exclude-standard
hidden.txt
```

Measured under `status.showUntrackedFiles=no`:
`git status --porcelain` and `git status --porcelain --untracked-files=no` both printed nothing,
while `--untracked-files=all` printed `?? hidden.txt` and `git ls-files --others --exclude-standard` printed `hidden.txt`.
What it costs:
this is the caller's own check,
run in place of the question the removal asks,
and it covers untracked files alone.
A file edited behind an index flag stays invisible to it.

### Take the loss on purpose, with one force

```console
$ git -C <repo> worktree remove --force <feature>
exit=0
```

Measured:
one force removed a worktree holding an edit (` M f.txt`) and one holding a populated submodule,
both exiting `0`.
What it costs:
nothing is kept.
The edit was readable before the call and was gone with the worktree after it,
and the registration that would have named the operation went with it.

## What does not work

### Relying on `git worktree remove` to refuse an unfinished bisect

Measured in section `Relying on git worktree remove to refuse an unfinished bisect`:
the unforced removal exits `0` and takes the log,
so a caller that only forwards the removal keeps no record of where the bisect stopped.
Git's own clean-worktree refusal answers for modified,
staged and untracked files,
which a bisect leaves alone.
The same held for a bisect that never opened its log:
with `BISECT_START` and `BISECT_NAMES` in place and no log,
`git worktree remove` exited `0` and took both files and the registration (measured 2026-11-11).

### Relying on a detached `HEAD` to show the bisect

`git bisect start` alone leaves `HEAD` on the branch.
Only a `git bisect good|bad` moves it,
so a check that looks for a detached `HEAD` sees an ordinary checkout.

### Reading `BISECT_LOG` alone as the mark of an unfinished bisect

The log is the last file written,
so a bisect killed before that open leaves `BISECT_START` and `BISECT_NAMES` and no log.
A guard that asks only for the log sees a clean checkout on its branch and takes the worktree,
and the person loses which branch the bisect came from and which commits it covered.
The wrapper's landed sweep did exactly that until 2026-11-11:
a fixture with those two files and no log lost the worktree and both files to a wrapped `git merge` whose branch landed.

### Reading `BISECT_LOG` as the person's own note

It is the file Git writes and reads,
so it is also what `git bisect reset` consumes.
Copying it aside keeps the record,
but removing the worktree with it in place is the loss this record is about.

### Relying on `git worktree list` to show an unfinished operation

Measured on a mid-bisect worktree:
`git worktree list --porcelain` printed the worktree's path,
the line `HEAD <sha>` and the line `detached`,
and nothing about the bisect.
The marks stand in the worktree's own Git directory,
which the listing does not read.

### Reading the registration after a removal that succeeded

Measured:
a refused removal left the registration standing with `HEAD ORIG_HEAD commondir gitdir index logs refs`,
so a caller can still read it;
a removal that succeeds ends with `delete_git_dir` and leaves nothing to read.
A caller that means to report what an operation was has to read the registration before the removal,
not after it.

### Expecting the removal to refuse a worktree whose files are clean

Measured nine times in one run:
the only question is whether `git status --porcelain` prints a byte,
so every state whose files are clean is removed whatever else it holds.
The four that do refuse hold an edit,
an untracked file,
a staged entry or a populated submodule.

## Upstream filing decision

Nothing is filed.
This subsection is the audit the skill asks for whether or not anything is,
and the draft is kept for the owner,
who decides about filing.

### What was searched, and when

`gh` version 2.106.0,
on 2026-11-29 at the times named:

- 2026-11-29T23:03:40-05:00:
  `gh search issues --repo git/git` with eight queries (`worktree remove`,
  and the same with `assume-unchanged`,
  `skip-worktree`,
  `unborn`,
  `reftable`,
  `bisect`,
  `index.lock`,
  `check_clean_worktree`) printed nothing at all for every one of them,
  and `gh api repos/git/git --jq .has_issues` answered `false`:
  the GitHub mirror of Git has no issue tracker,
  so that search could never have found a report.
- 2026-11-29T23:05:23-05:00:
  `gh search issues` across all of GitHub with `check_clean_worktree` and with `worktree remove assume-unchanged` matched no report against Git itself;
  the nearest hits are third-party tools that wrap the command.
- 2026-11-29T23:03:54-05:00:
  `gh search prs --repo git/git` with five queries (`worktree remove`,
  `worktree remove clean`,
  `check_clean_worktree`,
  `worktree remove unborn`,
  `worktree remove reftable`) found four pull requests,
  none of them about this question.
- Git's reports live on the mailing list,
  and `https://lore.kernel.org/git/?q=check_clean_worktree` was read in `agent-browser` at 2026-11-29T23:07:26-05:00,
  because the site answers an automated fetcher with a challenge page and serves a browser.
  That search found the series named in section `What was searched, and when`.
- 2026-11-29T23:07:12-05:00:
  `gh api repos/git/git/commits?path=builtin/worktree.c&per_page=15` shows the last commit touching that file on `master` is `52e324c8d6` (2026-09-10T12:36:16Z),
  a merge about `worktree add`,
  so nothing about this question has landed.

`.out-of-scope/` was read before any of this:
it holds ten exemptions (Bun,
cargo workspaces,
Claude Code and Codex upstreams,
JSR,
Lightning CSS,
low-impact TypeScript formatting,
a module monolith,
a Pi context question,
a terminal-title fork and project references),
and none of them names Git or a worktree.

### What upstream already has

A series is in flight that refuses two of the nine.
`jm/worktree-rebase-bisect-checked-out` is five commits,
last posted as v5 on 2026-11-11,
and its first commit is `worktree remove: refuse a worktree in the middle of an operation`.
Its message says the thing this record measured:

```text
of that operation lives in the worktree's own $GIT_DIR, so it is lost
with the worktree.
```

and it treats as unclean a worktree in the middle of a rebase,
a `git am` session,
a bisect,
a cherry-pick or a revert.
That covers the first and the ninth of this record's nine,
where the tree happens to be clean:
a bisect in progress and a rebase stopped at an `edit`,
`break` or failing `--exec` step.
The series does not speak about the other seven:
an assume-unchanged entry,
a skip-worktree entry,
an unpopulated gitlink,
an unborn `HEAD`,
a `HEAD` in a reftable store,
an untracked file under `status.showUntrackedFiles=no`,
and a held `index.lock`.

Junio Hamano's `What's cooking in git.git (Nov 2026, #11)` of 2026-11-29 22:27 UTC lists the series with the status `Needs review.`,
and his reply of 2026-11-13 asks for a helper that returns an error rather than one that dies,
which the author answers with a plan for a separate series on top of this one.
The report the series carries is `Reported-by: D. Ben Knoble`.

### The six constraints

1.  Is it really upstream's fault?
    Yes for the seven,
    with the caveat that matters:
    Git's own comment calls the question's parity with `git status` an assumption "may be a bad one",
    and four of the seven are states where a change stands in a file that a user-set index flag hides from that question.
    It is not a wording defect:
    the removal's question is too narrow for the states its own documentation invites a person to be in.
2.  Can upstream fix it?
    Yes,
    and the in-flight series is the proof of the shape:
    a check that reads the worktree's own Git directory before the removal,
    returning an error that the caller dies with.
    Nothing in it needs an architectural change.
3.  Are they supporting this use case?
    Git documents `worktree remove` for a clean worktree and says nothing about a worktree mid-operation,
    which is the gap the series fills.
    The rebase and bisect states are exactly the ones the project itself added to `worktree list` and `branch` output,
    so the states are ones it knows about.
4.  Would the repository welcome our contribution?
    No.
    `Documentation/SubmittingPatches:571` to `:597` at commit `03b41523c576f26ad34085378717a0c1b287470f` has a section "Use of Artificial Intelligence (AI)",
    and it says:
    "To avoid these issues,
    we will reject anything that looks AI generated,
    that sounds overly formal or bloated,
    that looks like AI slop,
    that looks good on the surface but makes no sense,
    or that senders don’t understand or cannot explain."
    A patch or a report from this session would be written by a model,
    and the policy asks a contributor to certify the origin of the contribution under the Developer's Certificate of Origin.
    This constraint fails,
    and it fails whatever the other five say.
5.  Will they likely fix it?
    Two of the nine,
    likely:
    the series is in `seen`,
    marked `Needs review`,
    with maintainer engagement and a reporter named.
    The other seven have no stated plan and no stated non-goal;
    the silence is not a refusal.
6.  Have we prototyped a minimal fix compatible with their architecture?
    No,
    and this is not the "not yet" the skill treats as an incomplete audit.
    Constraint 4 fails,
    so a patch from here would be rejected on its origin;
    and the seven need a decision only upstream can make,
    such as whether the removal should ignore `status.showUntrackedFiles` that the same comment says it honours on purpose.
    The prototype that could be written without that decision is the two-commit shape the in-flight series already has,
    so there is nothing to add to it.

### The risk to whoever would post

An account posting to `git@vger.kernel.org` is visible to everyone on the list and in the archive,
and Git's own contribution policy says an AI-looking submission is rejected,
which makes a post from this session the likeliest way to have its author judged a slop generator on a list the project reads closely.
No vouch or blocklist system is involved that this record found,
but the policy is explicit and the archive is permanent.
A reproduction,
a source trace and a working fix all lower that risk and none removes it,
and constraint 4 fails here regardless.
So this record recommends nothing and files nothing:
filing is the owner's decision.

### Draft, not to be filed as it stands

The draft is a reply to the in-flight series rather than a new report,
because the series already says what Git does and why;
what it would add is the seven states the series leaves.

~~~md
Subject: Re: [PATCH v5 1/5] worktree remove: refuse a worktree in the middle of an operation

Seven more states are removed without --force while a worktree's files are clean,
and they are not the ones this series names:

- a tracked file edited behind `git update-index --assume-unchanged`;
- the same behind `git update-index --skip-worktree`;
- a gitlink whose submodule was never initialised;
- an unborn `HEAD` from `git worktree add --orphan`;
- a `HEAD` in a reftable store;
- an untracked file under `status.showUntrackedFiles=no`;
- a held `index.lock` in the worktree's registration.

Measured with v2.56.1, one throwaway repository per state, `check_clean_worktree`'s own question asked at each:
`git status --porcelain --ignore-submodules=none` prints nothing for all seven,
`git worktree remove` exits 0, and the worktree's registration and its marks are gone.
The four states where that question prints something (an edit, an untracked file, an intent-to-add entry, a populated submodule)
are refused, which is the control for the readings above.

They divide into two kinds. Three are states where something stands hidden from the question:
an index flag on an assume-unchanged or a skip-worktree entry, and a configuration that stops the untracked listing.
The other four are states that question was never about:
an unpopulated gitlink, an unborn `HEAD`, a `HEAD` in a reftable store, and a held lock.

Would the series be the place to name the first group?
Checking for an entry the index flags as assume-unchanged or skip-worktree is a few lines in the same place,
and it needs no opinion about user configuration.
~~~
