# Owner answers of 2026-12-29 on two releases, three issues and the backup of branches

This page was **written by Claude** from the answers in the question tool.
The questions were put in the question tool and answered on 2026-12-29 at 05:04 (-05:00).
Each answer is quoted as chosen;
nothing was edited or added by the owner.

## Release and install Git wrapper 0.6.1-alpha.151

Answer:
`A: Release and install (Recommended)`.
The option said that the commit service from this version on deletes saved copies of discarded changes after 30 days,
or sooner when they total more than one gibibyte,
and that a copy deleted this way cannot be brought back.
Not chosen:
`B: Release, keep the old copies` and `C: Not yet`.

## Release and install the next cargo-shadow

Answer:
`A: Release and install (Recommended)`.
The version is 0.1.5-alpha.73:
its cleanup also clears old build files inside a checkout by their age.
Not chosen:
`B: Not yet`.

## Back up a branch that follows another name

Asked:
whether the automatic push also backs up a branch such as the one
`git worktree add -b my-branch <folder> origin/main` makes.
It follows `main`,
so a plain `git push` refuses it with `push.default` unset,
and the automatic push left it out the same way.

Answer:
`A: Push under its own name (Recommended)`.
The option's words were:

```text
my-branch goes to origin/my-branch, never to main. What the branch follows stays as it is.
Con: it differs from what a plain "git push" does, and GitHub gets more branches.
```

Not chosen:

- `B: Only at a new worktree`,
  which would have made new worktree branches follow nothing.
- `C: Leave it as it is`.

It goes the same way as the answer of 2026-11-16 on a branch with no upstream
([owner answers of 2026-11-15 to 2026-11-16](cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md)).

## Close issues 6435, 1829 and 6446

Answer:
`A: Close all three (Recommended)`.
They were closed the same morning with a comment that quotes the answer.
