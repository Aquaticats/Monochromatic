# mvm continues as before in its early stage

Decided by the owner on 2026-12-31 at about 03:53 -05:00,
in the question tool.
The page was **written by Claude**.

## What was asked

The owner had asked why `mvm` still cannot be called "good",
and what force keeps it changing so much.
Three ways were offered:

- Freeze and prove:
  no new places,
  only repairs of what a real run hits,
  and a place counts as good after 50 real runs without a failure of `mvm`'s own.
  This was recommended.
- Work only on the places in use.
- Continue as now.

## The answer

> Continue as now.
> I know this project is still in early stage and I'm not just running one coding agent at a time,
> so you can focus on mvm and chromapm and all the wrappers.

So defects are looked for and repaired in every place of `mvm`,
also where few real runs happen,
and new places may still be added.
The session that asked works on `mvm`,
`chromapm` and the wrappers.

## What was measured for the question

- 1,981 commits changed `package/mvm/cli` from 2026-12-01 to 2026-12-31,
  without merges.
  1,138 of them fell on 2026-12-25 and 2026-12-26.
  816 were repairs and 130 were features.
- The run records of `mvm` on the owner's computer held 5,474 runs:
  2,923 on Beam,
  2,482 on Google,
  48 at Amazon,
  7 on the Mac,
  5 on libvirt,
  5 on Hyper-V,
  4 in Beam containers and none in Windows Sandbox.
  A record holds the exit status of the command,
  so a red test counts there like a failure of `mvm`.
