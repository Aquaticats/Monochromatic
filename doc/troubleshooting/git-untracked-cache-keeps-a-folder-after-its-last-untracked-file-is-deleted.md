# Git 2.56.1 untracked cache keeps listing `?? pkg/b/` after the folder's last untracked file is deleted while only ignored files remain

Written by Claude,
unapproved and non-final.
This page records what was reproduced and read;
the draft for the Git project in it has not been sent.
Only the owner may send anything to the Git project.

## Symptom

With `core.untrackedCache=true`,
a repository has an untracked folder `pkg/b` holding `pkg/b/settings.ini` and an ignored file `pkg/b/target/out`.
`git status --short` lists `?? pkg/b/`.
Deleting `pkg/b/settings.ini` leaves only the ignored file.
`git status --short` still lists `?? pkg/b/` for as long as the untracked-cache extension stays in the index.
`git ls-files --others --exclude-standard` prints nothing,
and `GIT_OPTIONAL_LOCKS=0 git -c core.untrackedCache=false status --short` prints nothing.
A new file put in `pkg/b` is seen,
so no work is lost;
the harm is that tools refusing a dirty worktree refuse over a path that no longer exists.
This repository's reproduction script was run on 2026-12-27 with Git 2.56.1 and again in a small fixture repository (`pkg/b` with `ignored/out` plus `settings.ini`,
warmed by `git status`,
then `settings.ini` deleted after a 1.1 s sleep:
`git status --short` printed `?? pkg/b/`,
`git ls-files --others --exclude-standard` printed nothing,
and `GIT_OPTIONAL_LOCKS=0 GIT_DISABLE_UNTRACKED_CACHE=1 git status --short` printed nothing):

```sh
# the script in this repository's troubleshooting record
T=/home/user/temp/agent/untracked-cache-keeps-a-folder-2026-12-27; mkdir --parents $T/home $T/run; chmod 700 $T $T/run; cd $T || exit 1
export HOME=$T/home XDG_RUNTIME_DIR=$T/run GIT_CONFIG_NOSYSTEM=1; unset DBUS_SESSION_BUS_ADDRESS
git --version | grep -v '^{'
git init --quiet repo 2>&1 | grep -v '^{' | head -2; cd repo; git config user.name x; git config user.email x@example.invalid; git config core.untrackedCache true
printf 'target/\n' > .gitignore; mkdir -p pkg/a; echo 1 > pkg/a/kept.txt; git add -- .gitignore pkg/a/kept.txt 2>/dev/null; git commit --quiet --message first -- .gitignore pkg/a/kept.txt 2>&1 | grep -v '^{' | head -2
mkdir -p pkg/b/target; echo x > pkg/b/target/out; echo s > pkg/b/settings.ini
git update-index --untracked-cache 2>&1 | grep -v '^{'
for i in 1 2 3; do git status --short 2>/dev/null | grep -v '^{' | sed "s/^/before $i: /"; sleep 1.1; done
rm pkg/b/settings.ini; sleep 1.1
for i in 1 2; do echo "after $i, with the cache: [$(git status --short 2>/dev/null | grep -v '^{' | tr '\n' ' ')]"; done
echo "ls-files --others: [$(git ls-files --others --exclude-standard 2>/dev/null | grep -v '^{' | tr '\n' ' ')]"
echo "without the cache, not written: [$(GIT_OPTIONAL_LOCKS=0 git -c core.untrackedCache=false status --short 2>/dev/null | grep -v '^{' | tr '\n' ' ')]"
echo NEWFILE; echo n > pkg/b/new-work.txt; echo "a new file in it is seen: [$(git status --short 2>/dev/null | grep -v '^{' | tr '\n' ' ')]"
rm pkg/b/new-work.txt; mkdir pkg/c pkg/c/target; echo x > pkg/c/target/o; sleep 1.1; git status --short >/dev/null 2>&1; sleep 1.1; echo n > pkg/c/new-work.txt; echo "a new file beside ignored ones only is seen: [$(git status --short 2>/dev/null | grep -v '^{' | tr '\n' ' ')]"
```

## Root cause

Read in Git's source at commit `b8df996a24bc06948c56486b388fbc1434fcb18b` (master,
first batch of the 2.99 cycle,
2026-12-24;
the same functions are in 2.56.1).

`dir.c:2542` `valid_cached_dir()` validates only the directory it is asked about:

```c
if (!untracked->valid ||
    match_stat_data_racy(istate, &untracked->stat_data, &st))
```

([dir.c:2542-2570](https://github.com/git/git/blob/b8df996a24bc06948c56486b388fbc1434fcb18b/dir.c#L2542-L2570)).

For a directory shown as one untracked name,
`treat_path_fast()` (`dir.c:2415`) returns `path_recurse` for a cached child directory and `path_untracked` for a cached untracked name (`dir.c:2425-2439`),
and `read_cached_dir()` (`dir.c:2616-2638`) walks both the cached child directories and the cached `untracked` names without checking whether the child directory still holds an untracked file.
`read_directory_recursive()` writes the parent cache's untracked name at `dir.c:2687-2690`:

```c
case path_untracked:
        if (dir->flags & DIR_SHOW_IGNORED)
                break;
        dir_add_name(dir, istate, path->buf, path->len);
        if (cdir->fdir)
                add_untracked(untracked, path.buf + baselen);
        break;
```

([dir.c:2670-2702](https://github.com/git/git/blob/b8df996a24bc06948c56486b388fbc1434fcb18b/dir.c#L2670-L2702)).
`treat_directory()` (`dir.c:2087-2185`) recurses into a non-excluded untracked directory with `check_only` to decide whether it is empty or all ignored,
and the child cache stores its own directory entry `pkg/b` with `valid=1` and `recurse=1`;
but the parent `pkg` cache also stores `b/` in its `untracked` list.
After `settings.ini` is deleted,
the child `pkg/b` stat changes and is invalidated on the next status,
so the walk finds only the ignored file,
but the parent `pkg` stat did not change and its cached `untracked` entry `b/` is emitted again at `dir.c:2625-2630` ([dir.c:2616-2638](https://github.com/git/git/blob/b8df996a24bc06948c56486b388fbc1434fcb18b/dir.c#L2616-L2638)).
Invalidation by path (`invalidate_one_component`,
`dir.c:3995-4040`) clears ancestors only when an index path changes;
a filesystem deletion inside the child does not clear the parent's cached `untracked` name.
`untracked_cache_invalidate_stale_dirs()` (`dir.c:4070-4125`,
called from `read-cache.c:3111`) also invalidates only the stale child itself,
not the parent's cached name.
The cache keeps this contradiction until an index write drops or rewrites the extension.

## Verification

- Version:
  Git 2.56.1 on the workstation (real invocation),
  and source reading at `b8df996a24bc06948c56486b388fbc1434fcb18b`.
  A 2.98 build was not tested here;
  the same code path stands in the master source clone.
- Working catalog:
  a repository with no `core.untrackedCache`,
  or with the extension removed by `git update-index --no-untracked-cache`:
  deleting `settings.ini` makes `git status --short` empty at once.
- Failing catalog:
  with `core.untrackedCache=true`,
  `settings.ini` and an ignored file in `pkg/b`,
  a warm `git status`,
  then deletion of `settings.ini`:
  `git status --short` prints `?? pkg/b/`;
  `git ls-files --others --exclude-standard` prints nothing;
  `git -c core.untrackedCache=false status --short` prints nothing.
- A status with `--untracked-files=all` prints nothing after the deletion,
  in the same repository with the cache made by `normal`,
  and with a repository made with `status.showUntrackedFiles=all` and the cache made by `all`;
  it does not meet the stale line.
- A status with the cache took 2.0 s and the same without the cache 11.6 s with cold directories (0.3 s warm) in the main checkout on 2026-12-27 at 01:21;
  the second look therefore asks `ls-files --others --exclude-standard -z -- <listed folders>` only,
  which lists no files for a stale folder and the new file for a real one.
- Isolated folder:
  `pkg/c` holding only ignored `target/o` was never listed as untracked before its first untracked file was created;
  once a real untracked file is added there,
  it is listed at once.
- A new file written into the stale `pkg/b` is listed as `?? pkg/b/` and `git ls-files --others --exclude-standard --directory --no-empty-directory` prints `pkg/b/`;
  no work is hidden.

## Verified workarounds

- Read status without the cache when a dirty answer would refuse:
  `GIT_OPTIONAL_LOCKS=0 git -c core.untrackedCache=false status --short` or `GIT_OPTIONAL_LOCKS=0 GIT_DISABLE_UNTRACKED_CACHE=1 git status --short`.
  Tradeoff:
  that run does a full untracked walk and is slower on large worktrees;
  `--no-optional-locks`/`GIT_OPTIONAL_LOCKS=0` keeps the index untouched.
  This repository's wrapper and `mvm` take a cheaper second look only over `?? <folder>/` entries,
  asking one `ls-files --others --exclude-standard -z --` with literal pathspecs over those folders;
  a failed question keeps the first answer.
- Clear the extension once with `git update-index --no-untracked-cache` (and optionally `--untracked-cache` again).
  Tradeoff:
  it rewrites the user's index and costs one full scan;
  `core.untrackedCache=true` adds it back on the next read.
- Ask for `--untracked-files=all` instead of the default normal mode,
  which bypasses the cached collapsed-directory answer.
  Tradeoff:
  it lists every file under untracked folders and can be much slower on large trees.

## What does not work

- Running plain `git status` again does not heal it:
  the cache stays valid because the parent directory's stat is unchanged.
- `git ls-files --others --exclude-standard` is not enough as a check:
  it already prints nothing and cannot tell a stale folder from a clean tree until a real file appears.
- `git check-ignore` does not answer whether the folder still has an untracked file.
- `GIT_OPTIONAL_LOCKS=0` alone keeps the stale extension alive;
  it prevents the index write that might repair it.

## Upstream filing decision

Draft for the owner;
**do not file as-is** and nothing was sent.
Constraint 1 (upstream's fault):
yes,
`dir.c`'s cached `untracked` entry outlives a child directory's invalidation.
Constraint 2 (upstream can fix):
yes,
clear or revalidate the parent's untracked entry when a recursed child is invalidated;
no architectural impossibility.
Constraint 3 (supporting the use case):
yes,
`core.untrackedCache` is documented for `git status` and the status code is its main use.
Constraint 4 (welcome contribution):
unknown,
not tested with maintainers.
Constraint 5 (testable reproduction):
yes,
the shell fixture under [Verification](#verification) is deterministic with a 1.1 s sleep.
Constraint 6 (owner decision):
not yet;
this page's draft stays here and only the owner may send it.

```text
Subject: untracked cache keeps "?? pkg/b/" after the last untracked file in pkg/b is deleted

With core.untrackedCache=true, a directory pkg/b holding an untracked file
pkg/b/settings.ini and an ignored file pkg/b/target/out is listed as "?? pkg/b/".
After deleting pkg/b/settings.ini (only the ignored file remains), git status
continues to print "?? pkg/b/" for as long as the UNTR extension lives.
git ls-files --others --exclude-standard and
git -c core.untrackedCache=false status print nothing.

In dir.c, read_cached_dir() replays the parent pkg cache's untracked entry "b/"
after read_directory_recursive() has invalidated and re-walked the child pkg/b
when its stat changed; the parent pkg stat is unchanged, so its cached name is
not cleared. invalidate_one_component() and untracked_cache_invalidate_stale_dirs()
do not remove that parent untracked name.

Reproduction (Git 2.56.1, Linux):
  git init repo && cd repo
  git config core.untrackedCache true
  printf 'target/\n' > .gitignore
  mkdir -p pkg/a pkg/b/target
  echo 1 > pkg/a/kept.txt
  echo x > pkg/b/target/out
  echo s > pkg/b/settings.ini
  git add .gitignore pkg/a/kept.txt && git commit -m first
  sleep 1.1; git status --short   # ?? pkg/b/
  sleep 1.1; rm pkg/b/settings.ini; sleep 1.1
  git status --short              # still ?? pkg/b/ (bug)
  git ls-files --others --exclude-standard  # prints nothing

A second status with -c core.untrackedCache=false or
GIT_DISABLE_UNTRACKED_CACHE=1 prints nothing; a new file in pkg/b is seen.
```
