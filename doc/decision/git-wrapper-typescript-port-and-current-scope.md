# The Git wrapper TypeScript port and its current scope

## Accepted plan at 2026-11-07T22:23:31-05:00

Codex checked the saved Claude exchange and `git show 2272421751d`.
The question asked,
"Move the wrapper package's TypeScript to Rust,
and when?"
It described [the reviewed plan][plan] and said
"It has eleven choices,
and "accept the recommendations" answers them all."
The owner chose "After the layout move (Recommended)".
That option explicitly said
"Lift the pause once the layout move's steps 2 to 6 land (after tokio T10 to T13),
and accept the plan's recommendations."

The approval is recorded in the November handover commit.
The [split handover][split] records the owner's declaration that the split was finished on 2026-12-10.
[Issue 6261](https://github.com/Aquaticats/Monochromatic/issues/6261) closed on 2026-12-15.
The layout condition has been met.
The approval of the plan includes the following choices.

- Add a Rust engine beside the TypeScript in `package/mutation-test/cli-cargo-mutants`.
- Give separate responsibilities to `cli.container-tests`,
  `cli.mutation`,
  `cli.e2e` and `cli.bench`.
- Use the shared [program runner](../../package/starting-and-watching-programs/core-rust/README.md).
- Use separate executable helpers for hooks and editors in the end-to-end harness.
- Link the wrapper library for the wrapper's names and conventions.
- Keep Mulberry32 and the FNV-1a derivation so recorded seeds still replay.
- Include the TypeScript in `package/git-policy/cli.fuzz`.
- Exercise the new readers with fuzz targets in the existing fuzz package.
- Commit a fixed set of seeds and the TypeScript reports before removing scenarios.
- Parse the new flags with `clap`.
- Retarget the type and unit test tasks at the Rust checks and nextest suites.
  Retire the TypeScript-only lint and format tasks with their last users.

## Current scope at 2026-12-21T21:00:57-05:00

After the current package inventory was reported,
the owner said "Port all in 6360".
This means all TypeScript in `package/git-policy/cli`,
including the later additions,
and the [plan's][plan] work on the fuzz sidecar and the shared mutation engine.
Keep the other projects using the existing TypeScript engine working.
Keep tests and callers working during the change.
The current task system is [Pants][pants].
The reference to Mise in the historical plan no longer describes a live task file.

The [mutation campaign pause][pause] remains independent.
The [native Windows and Mac hold][hosts] did too,
until the owner ended it on 2026-12-25.
Porting the code does not by itself start a campaign.
The accepted proof procedure requires a stable comparison before removing the old implementation.
The [current implementation record][progress] names checks,
open choices and coverage limits.
This entry records no acceptance of any new implementation.

## Fixed concurrent suite inputs at 2026-12-21T21:03:03-05:00

The owner chose
"A.
Use three seeds,
0,
1 and the largest unsigned 32-bit value.
This covers both limits and the old example but samples fewer schedules.
(Recommended)"

Run both implementations with `0`,
`1` and `4294967295`.
These are the lower bound,
the prior reference seed and the inclusive upper bound of the parser.
An omission or a changed scenario verdict needs an explanation and a control.
This choice does not change the separate hold on mutation campaigns.

[plan]: ../planning/git-policy-cli-typescript-to-rust.md
[split]: ../handover/the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md
[pants]: owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
[pause]: https://github.com/Aquaticats/Monochromatic/issues/6359
[hosts]: ownership-of-mvm-git-pi-chromapm-and-the-shadows.md
[progress]: ../planning/git-wrapper-rust-port-current-work.md
