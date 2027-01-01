# What a person sees when a clone is declined, and what the same add says after the change

Unapproved and non-final:
the owner declares completion.
Recorded 2026-12-02 for issue 6886 by the round whose branch is
`fix/git-policy-cli-issue-6886-an-add-whose-clone-is-declined-reads-as-an-add-that-succeeded`.

The requirement it answers is the owner's of 2026-12-02
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The run a clone limit is judged against"):
"Both,
and the wrapper shouldn't look to the user as if the op didn't succeed,
the wrapper should say what it did and still successfully do what the user asked."

## How the two runs were made

One `c3-16-flex` machine,
rented for this round and destroyed at its end.
The crate was built there by the round's own checks,
and the add of each reason then ran through that build as the image's own account,
with the environment the crate's own controls give a run:
the build's path first on `PATH` as the fixture's `bin/git`,
a home of the fixture's own,
`GIT_CONFIG_NOSYSTEM=1`,
and a journal socket nobody listens at.
Each fixture is a repository of eight tracked files of about twenty bytes,
committed,
with the edits named under each reason below.
The three reasons are the three limits of `worktree_clone_rung_limits`,
and the filesystem decides which of them a source can meet:
a source with changes is judged by the whole-tree size,
a clean one by the mean tracked file,
and both only where the filesystem gives that limit a value.

- The two size limits were run on a loop-mounted XFS filesystem this round made on the machine
  (4 GiB sparse image,
  `mkfs.xfs -m reflink=1`,
  mounted at a folder of the machine's own),
  because btrfs gives them no value,
  and the image's own root is ext4,
  which never clones.
- The changed-path cut was run on the machine's preparation's btrfs filesystem,
  which is where that limit is the only one a source meets.

The run's own script is the one that made these fixtures and started the adds;
it is kept with the round's logs,
and its lines are the commands quoted here.

## Reason 1: the tree is too small for a copy of a source with changes

The person edits one tracked file,
and the tree's eight files come to 152 bytes.

What a person saw before the change,
standard error's three lines and standard output's one:

```text
Preparing worktree (new branch 'topic')
monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because the clones would copy 152 bytes of the tracked files of <source repo>, below the 762000000 a tree with changes needs on ZFS for the clone to be quicker than Git's own checkout.
monochromatic-git-policy-cli: copied 0 ignored filesystem entries from "<source repo>" into 1 new worktree.
```

```text
HEAD is now at <commit> a small tracked tree
```

The exit status was 0,
the new worktree stood at the source's commit,
Git's status there was empty,
and the source registered it.

What the same add says after the change:

```text
Preparing worktree (new branch 'topic')
monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because copying the tracked files of <source repo> would have been slower than Git writing them: they come to 152 bytes, and a copy needs 762000000 bytes or more to be quicker (an edge measured on ZFS).
monochromatic-git-policy-cli: copied 0 ignored filesystem entries from "<source repo>" into 1 new worktree.
```

The exit status was 0 again,
and the worktree was whole the same way.

## Reason 2: the mean tracked file is too small for a copy of a clean source

Nothing is edited,
and the eight files average 19 bytes.

Before the change:

```text
monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because the tracked files of <source repo> average 19 bytes each, below the 2600 a source with no tracked change needs for the clone to be quicker than Git's own checkout.
```

After the change:

```text
monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because copying the tracked files of <source repo> would have been slower than Git writing them: they average 19 bytes a file, and a copy needs 2600 bytes a file or more to be quicker (an edge measured on ZFS).
```

Both runs exited 0 and left the same whole worktree.

## Reason 3: too many changed paths for a copy, whatever the filesystem

Three of the eight tracked files are edited,
and the cut is two.

Before the change:

```text
monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because 3 of the 8 tracked files of <source repo> have changes, more than the 2 changed paths this rung still clones a source with, so Git's own checkout writes the worktree.
```

After the change:

```text
monochromatic-git-policy-cli: Git's own checkout wrote this worktree, because copying the tracked files of <source repo> would have been slower than Git writing them: 3 of its 8 tracked files have changes, and a copy needs no more than 2 of them changed to be quicker.
```

Both runs exited 0 and left the same whole worktree.

## What the three before-lines said, read as a person reads them

Each was already an account rather than a failure:
the lead says who wrote the worktree,
in the past tense,
and the add exited 0.
What each lacked,
and what the change answered:

- The thing not done was never named:
  "the clones would copy",
  a plural the wrapper never explains,
  and "this rung still clones a source with",
  where a rung is a step of the wrapper's ladder and never the person's.
- The second number carried no unit,
  and one sentence said the copy would be quicker "on ZFS" while the source sat on XFS,
  so it named a filesystem the person did not have.
- The cut's sentence ended by saying again who wrote the worktree,
  in the present tense,
  after the lead had said it in the past.

## What this record does not show

- The line under `--quiet`,
  which prints nothing by design (`SlowRoute::tell`).
- The journal entry's fields,
  which carry the same words;
  the crate's own control of the executable's target holds the journal for the snapshot route,
  and no control holds it for a declined clone.
- The conversion fence's own decline and a snapshot that could not be finished,
  which reach Git's checkout through `explain_decline` and `explain_failure`,
  and keep their own sentences.
