# Owner answers of 2026-12-26: which packages pause, and which two retire

Every answer here is the owner's,
given through the question tool.
The proposal and the measurements behind it were **Written by Claude**.

## What the owner asked and answered

The owner asked:
"Which packages should we pause,
which packages can we pause?"

- Pause now (2026-12-26T22:59:43-05:00):
  "File manager and Electron (Recommended)",
  "pi-plugin/auto-mode (Recommended)"
  and "done/variant-postcss (Recommended)",
  all three.
- `ide/app` and `terminal/app` (the same time):
  "Keep ide active but pause terminal.
  I have very recent plans for IDE."
- The Qt and Electron variants of the file manager (the same time):
  "Retire both (Recommended)".
- `watch-restart/cli` (2026-12-26T23:03:06-05:00),
  after the owner asked "What about watch-restart ?":
  "Pause it (Recommended)".

## What that means for each package

Paused,
so moved to `package-paused/` and given no work until the owner brings it back:

- `file-manager/app` and `file-manager/variant-gtk-sticky`
- `electron-infra/core` and `electron-infra/app-counter`
- `pi-plugin/auto-mode`
- `done/variant-postcss`
- `terminal/app`
- `watch-restart/cli`

Retired,
so moved to `package-deprecated/` with a note in the README and without a publication at npm:

- `file-manager/variant-qt`:
  GTK4 was chosen over Qt on 2026-07-08
  ([the toolkit exploration](../handover/file-manager-toolkit-exploration.md)).
- `file-manager/variant-electron`:
  the plan leaves stacks with a bundled browser out
  ([the file manager plan](../planning/file-manager.md)).

`ide/app` stays active.
Its container images started from the images of `terminal/app`,
so the IDE gets complete images of its own before the terminal moves.

## Why these

The measurements are of 2026-12-26,
over the 90 days before it.

- No active package depended on any of them,
  by the manifests of pnpm and Cargo.
- The three packages that use Electron took about 6% of the recorded time of the package tests in CI.
- `terminal/app` took 489 of the 4,621 recorded seconds of the Rust lint in CI.
- The README of `pi-plugin/auto-mode` says that its implementation is stopped while its rebuild plan is reviewed.
- `done/variant-postcss` is a copy of `done/app` for comparison,
  so the same corrections were made twice.
- The one user found for `watch-restart/cli` was the development server of `desktop-daemon/editord`,
  which is paused.

## The further packages, asked one by one

The owner asked to be asked about each package that maybe could and should pause.
The answers came at 2026-12-26T23:12:04-05:00.

- On `done/app`,
  `rss/app` and `doodle-widget/app`:
  "I think part of the problem is that we (and even me with myself) can't agree the conditions for pausing.
  I'm unlikely to work on these in the next 30 days but likely in the next 360 days.
  Shall we sort that out first?"
- Pause:
  `vmsync/cli`,
  `vm-builder/cli`,
  `runtime-error/bun`,
  the cost-dismissal recorders,
  and `pi-plugin/vercel-token-pass`:
  "But say pi-plugin/vercel-token-pass is approved and final,
  and I'm unlikely to go back to vercel token pass unless there are huge changes at vercel."
- "Keep all of these active":
  `mutation-test/cli-unused-export`,
  `mutation-test/cli` and `git-policy/cli.mutation`;
  the fuzz tests of the forked libraries,
  `upstream-fork/deepmerge-ts.fuzz` and the packages of the Windows Firewall program.
- "N/A",
  which decides nothing,
  so these stay active:
  `syllable-break-demo/app`,
  `wc/app`,
  `typeface/aquaticat`,
  `cloudflare-worker/rand`,
  `figma/kiwi`,
  `figma/to-penpot`,
  `intellij-plugin/islands-black`,
  `rgffplay/cli`,
  `android-exempt-unused/cli`,
  `backup-path/cli`,
  `llm/token-count`,
  `open-code-review-issue/cli` and `llm/image-diff`.
- Named in the questions,
  not chosen,
  so these stay active:
  `dependency-catalog/cli-cube`,
  the DSH plugins,
  `git-clone-size/cli`,
  `array-at/core`,
  `function-arity/core`,
  `throws/core`,
  `pipe/core`,
  `observable/core` and `dom/core`.

## The conditions, and how the packages sort by them

The four states and their conditions are in
[when a package is active, quiet, paused or deprecated](when-a-package-is-active-quiet-paused-or-deprecated.md).
The owner's answers behind them,
of 2026-12-26 between 23:15 and 23:21 (UTC-05:00):

- A package that will probably rest for 30 to 360 days:
  "Mark it quiet in its own README."
- A package that is still in use:
  "No,
  at most quiet (Recommended)".
- Packages with costly checks:
  "Treat all the same;
  and in the last 3 questions the ones I picked are for sure paused."
- A package nobody expects to return to:
  "My impression is deprecations are permanent?
  What do you think?",
  then
  "And should deprecations really be treated as permanent?
  Don't just agree,
  tell me why and prior art and feel free to disagree.",
  and after the reasons
  "Not expected back,
  but reversible (Recommended)".
- `file-manager/app`,
  `terminal/app` and `pi-plugin/auto-mode`:
  "None of these:
  pause all three (Recommended)".
- `watch-restart/cli`,
  `done/variant-postcss` and `electron-infra`:
  "None of these:
  pause all three (Recommended)".
- Every other package the questions named and the owner had not picked to pause:
  "Make them all quiet."
- `pi-plugin/vercel-token-pass`:
  "Deprecate it (Recommended)",
  in place of the earlier pick to pause it.

So these are quiet,
each by a note in its README:
`done/app`,
`rss/app`,
`doodle-widget/app`,
and every package listed with "N/A" or as not chosen in the section "The further packages,
asked one by one".

These were paused besides the ones in "What that means for each package":
`vmsync/cli`,
`vm-builder/cli`,
`runtime-error/bun`,
and the cost-dismissal recorders,
which are the `cost-dismissal` packages of `claude-code-plugin`,
`pi-plugin` and `dsh-plugin`.
`pi-plugin/vercel-token-pass` was deprecated.

## What the move showed

- The search of the manifests missed one tie:
  the screen reader test of `nested-wayland-session/cli` opens an Electron window,
  and got Electron only through `electron-infra/core`.
  That package now names `electron` itself.
- `package-paused/README.md` now asks for a search of tests and images too.
- The published CV links to `package/file-manager/app`.
  A README stays at that address and points to the new folder,
  because copies of the CV are already out.
