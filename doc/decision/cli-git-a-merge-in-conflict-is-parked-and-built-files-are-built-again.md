# Git wrapper: a merge in conflict is parked and lands later, and built files are built again

Status:
accepted by the owner through the question tool on 2026-12-16,
recorded 2026-12-16T17:07:48-05:00.
Not built yet.

## What was asked

The owner,
on 2026-12-16:

> Also,
> make the wrapper don't blow up when running 2 merges at once,
> even if conflicts.

and,
after a merge had stood open in the main checkout from 16:58 to 17:01:

> Aren't you supposed to fix the wrapper?

A first question offered three endings of the session's own making.
The owner answered it with:

> Surely there are better ways?
> prior art?

## Prior art, read on 2026-12-16

- Jujutsu records a conflict in the commit:
  "the conflict will be recorded in the rebased commit and the rebase operation will succeed"
  ([First-class conflicts](https://docs.jj-vcs.dev/latest/conflicts/)).
  The same page says of sharing conflicts that
  "you probably shouldn't do if some people interact with your project using Git".
- GitButler stores a "conflicted" commit and goes on with the rebase
  ([Rebasing and Conflicts](https://docs.gitbutler.com/features/branch-management/merging)).
- GitHub's merge queue merges on temporary branches,
  and with "conflicts with the base branch,
  the pull request will be removed from the queue"
  ([Managing a merge queue](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/configuring-pull-request-merges/managing-a-merge-queue)).
- Zuul takes a change with a merge conflict out of its queue at once
  ([the commit that made it the default](https://opendev.org/zuul/zuul/commit/6736bebf616377ccb75cb8894bd0eb5fbf44edcc)).
- pnpm settles conflicts in its own lockfile:
  "If you have conflicts,
  run pnpm install and commit the changes"
  ([Working with Git](https://pnpm.io/git)).
- Tools that settle the text of a conflict (Mergiraf,
  Weave,
  the word pass after Jujutsu)
  are weighed in [the plan of November](../planning/cli-git-merge-auto-resolution.md),
  and the word pass is built.

## A real conflict in the main checkout

The owner chose "Park it,
land it later (Recommended)".
Its text,
whole:

> Like the merge queue at GitHub and Zuul.
> How it works:
> the wrapper works out the merge apart from the checkout.
> On a conflict,
> main and its files stay untouched;
> the merge is kept on a side ref,
> and the message names the files and the branch's worktree,
> where you resolve it.
> Once the branch merges cleanly,
> the next git command lands it by itself.
> The exit code is 1,
> so no script thinks it's in main.
> Pros:
> blocks nobody,
> gets forgotten by nobody,
> and most of it already exists.
> Cons:
> it lands later,
> triggered by someone else's command,
> with whatever is on the branch by then.

The question said that it is about the main checkout alone.
In a linked worktree a conflict stays open as Git leaves it.

Not chosen:
"Just refuse it",
which remembers nothing,
and "Record it in main",
which commits the files with their conflict markers.

## Built files in conflict

The owner chose "Rebuild them (Recommended)".
Its text,
whole:

> As pnpm does with its lockfile.
> How it works:
> a setting lists which files are built and by which task.
> If only those conflict,
> the wrapper merges the source code in a separate folder,
> runs the build there and takes the result into the merge.
> If the build fails,
> it counts as a real conflict.
> Pros:
> such conflicts disappear completely.
> Cons:
> the merge takes as long as the build (all nine plugins took just under two minutes today),
> the merge runs code from the branch,
> and it's new machinery in the wrapper.

Not chosen:
"Treat like any conflict" and "Take one side".

## What these answers stand beside

- "Manual merge should never fail too."
  and the rest of `package/git-policy/cli/SPEC.md`,
  "Merges and commits never fail",
  stand.
  The stop on "a content conflict no resolver settles" becomes the parking described here,
  in the main checkout.
- The answers of 2026-12-04 on a merge beside an open merge stand.
  The way a held merge lands later is the one to use.
- `git merge --abort` is refused today when any other file was edited since the merge stopped,
  although Git would keep that edit (issue 6993).
  That is mended whatever else is built.
