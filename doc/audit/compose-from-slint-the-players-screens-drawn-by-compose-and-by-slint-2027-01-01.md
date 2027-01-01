# Each of the player's twenty generated screens drawn once by Compose and once by Slint, 2027-01-01

Unapproved and non-final.
Written by Pi (model Writer) on 2027-01-01.
Decided by none;
this is an audit record,
not a change to the player's screens.
The owner has not checked it.

Because the run's rented machine was lost and the wall-clock budget ran out before the full pair run finished,
this record is **partial**:
what follows is what was actually drawn and checked,
marked by its evidence,
and what was not measured is listed as not done below.

## What was built to make the comparison run

The bench is `package/compose-from-slint/cli.conformance`,
given the player's nineteen drawable components
from `package/music-player/desktop-app/ui/app_window.slint` in `examples-player/`
(`TrackListPane` is left out because the Android app draws that list itself,
as the brief says).
Each example carries the same invented content on both sides (folder "Lantern Harbour",
tracks "Bright Tide",
"Moss at Dusk",
"Quiet Engine",
"Paper Lantern") and is drawn at 411 by 891 logical pixels,
100 percent text,
light,
left to right.

Mends made only so the comparison itself runs:

- the bench learned per-example `variants` (one variant for these screens),
  `edition` (`1.20`)
  and `experimentalFeatures` (`internal-types`),
  and generates all screens of one Kotlin package in one generator run;
- `BenchFontHost.kt` answers the generated screens' font requests with the same Roboto Flex file and axes Slint uses;
- the bench keeps the cause,
  with stack trace,
  when Compose throws,
  and pairs repeated written ids by occurrence
  while ignoring the generated component-root ids Slint repeats for every instance
  (`package/compose-from-slint/cli.conformance/src/compare.ts`);
- once one case throws while composing,
  the following cases are drawn in a fresh Gradle run
  (`compose_batch.ts`);
  the renderer test task is never up to date (`renderer/app/build.gradle.kts`);
- the Slint side was run with `slint-viewer 1.20.0` built from the fork commit
  `0a499eeced5befb255fa4129d2a3e7a8a6afca16` with feature `mcp` (the stock 1.19.1 viewer rejects the player's
  `font-variations`);
  this build was made on the rented machine from the fork's source.

## The review's claims checked in the code

- "`AboutSlint` is an empty place on Android":
  true as written.
  `package/compose-from-slint/cli/src/writing_kotlin/tree.rs:377-378` and
  `element.rs:1231-1232` map Slint's `AboutSlint` to the empty placeholder;
  `LicensesPage.kt` therefore has `val aboutSlint = EmptyState()` and draws `Empty(state.aboutSlint)`.
  This is a known deliberate placeholder,
  not a new fault.
- "The Permissions page with its second row is being worked on elsewhere":
  the branch
  `feat/music-player-the-shared-permissions-page-holds-both-rows` exists in the repository.
  Its drawing was not part of the completed measurements below,
  so this record claims nothing about it.
- The handover's claim that the generator refuses no place in all twenty screens was confirmed for the
  single generator run over the nineteen components here:
  it wrote all nineteen without a refusal.

## Screens that do not draw at all

### `AppWindow` (observed)

Compose throws `java.lang.StackOverflowError` while composing the generated window;
`elements` is empty and no
picture is written.
The repeating stack frames are:

```text
examples.player.DeckAsAButtonState._init_$lambda$5 (DeckAsAButton.kt:152)
examples.player.DeckAsAButtonState._init_$lambda$76 (DeckAsAButton.kt:223)
examples.player.support.ItemState.withVerticalConstraints (Items.kt:350)
examples.player.support.ItemState.infoV (Items.kt:292)
```

Cause,
by file and line:
`package/music-player/desktop-app/ui/deck_as_a_button.slint:121` defines
`card-h: min(holder.preferred-height, root.card-room)`,
and
`:247` defines the content holder's `height: max(root.card-h, holder.preferred-height)`.
The generator writes that as `holder.height.bind { maxOf(cardH.value, holder.infoV(cardW.value).preferred) }`,
while `package/compose-from-slint/cli/support/Items.kt:332`,
inside `withVerticalConstraints` called by
`infoV` at `Items.kt:274`,
reads `height.value` before returning layout info.
Reading the holder's height therefore asks for `card-h`,
which asks for the holder's layout info,
which asks for
its height:
an endless loop.
The same generated code is written in `DeckAsAButton`,
so that screen is predicted to fail the same way;
it was not separately measured in a completed run.

Task (first in the list below):
**Stop the DeckAsAButton preferred-height recursion**.

### The other seventeen screens

Their Slint drawings all completed locally with the fork viewer (each 180 to 500 ms,
4 to 138 named elements).
Their Compose drawings were not obtained in a completed pair run before this run ended;
no claim about their differences is made here.

## What differs where both sides drew (observed)

### `CoverTopRow`

Both sides drew (picture beside this record).
The bench reported three differences,
and the pictures match to the eye:

- `open-glyph` (a `FolderOpenGlyph inherits Path`,
  `bars.slint:34,225`) is missing from Compose's named
  elements:
  `package/compose-from-slint/cli/support/Paths.kt:160-162` builds the Path's box with
  `alpha(state.opacity.value).slintSemantics(state).onSizeChanged { ... }` and never applies
  `slintTestTag(state)`,
  which `Drawing.kt:342-349` applies to rectangles,
  texts and boxes.
  Every written id on a `Path` is therefore absent from the Compose test-tag tree and cannot be found by a test,
  on every screen that draws a Path (the planning count names 15 of the 20 screens).
  The glyph itself is drawn in the Compose picture.
  Task:
  **Tag drawn Path elements with their written ids**.
- `trigger-stop` reports `value Slint=undefined Compose="Collapsed"`.
  `package/compose-from-slint/cli/support/Accessibility.kt:221-226` writes authored `accessible-expanded`
  into Compose `stateDescription` as the word "Collapsed"/"Expanded" and `:353-362` adds an expand/collapse action.
  The bench's Slint reader (`cli.conformance/src/slint_elements.ts`) does not read an expanded field,
  so the
  two sides are represented differently rather than compared.
  Task:
  **Keep accessible-expanded from adding a value difference**.
- The element-order line follows from the missing `open-glyph` entry.

### The other screens

Not measured in a completed pair run;
see not done.

## Mends in order, one task each

1. **Stop the DeckAsAButton preferred-height recursion** (AppWindow and DeckAsAButton do not draw).
2. **Tag drawn Path elements with their written ids** (Path ids missing from Compose tree,
   up to 15 screens).
3. **Keep accessible-expanded from adding a value difference** (every element with `accessible-expanded`).
4. **Draw Slint's AboutSlint placeholder in Compose** (LicensesPage,
   known already).

## Pictures

- `compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01-pictures/cover-top-row-slint-left-compose-right.webp`
  shows Slint's drawing on the left and Compose's on the right for `CoverTopRow` at 411 by 891,
  light,
  100 percent.

## What was run and what it answered

- Generator built on Beam from this branch:
  `pants --no-pantsd export-codegen //package/compose-from-slint/cli:build` succeeded;
  one run over all nineteen components with package `examples.player` succeeded.
- Fork viewer built on Beam from `0a499eeced5befb255fa4129d2a3e7a8a6afca16` (initial build failed on missing
  fontconfig headers;
  after `apt-get install libfontconfig1-dev ...` it built;
  a second build added `--features mcp`
  because the first viewer had no MCP server).
- Single-case bench run on Beam,
  commit `a6da2e43d3c`:
  `node package/compose-from-slint/cli.conformance/src/cli.ts --examples package/compose-from-slint/cli.conformance/examples-player/cover_top_row --output /root/bench-one --generator ...`
  drew both sides and reported the three differences above (`TIME cover_top_row slint=576ms compose=581ms`).
- Full nineteen-screen bench run on Beam was tried after the single case proved the renderer works:
  the first full attempt had its spot machine taken away (exit 121),
  and the second,
  with `--again-when-taken-away`,
  was still running when this run's wall clock ran out and was stopped.
  No full `report.json` for all nineteen screens exists,
  so this record does not pretend the list is complete.

## What was not done

- The full nineteen-screen pair drawing and report:
  the full run was not completed within this run;
  only `CoverTopRow` has both pictures and a completed comparison,
  and `AppWindow` has a complete Compose failure.
- Per-screen findings for the other seventeen screens,
  and looking at their enlarged pairs.
- Screen-reader,
  keyboard,
  200 percent text and right-to-left runs:
  only the 100 percent light left-to-right variant was set up.
- `java.lang.StackOverflowError` was observed on `AppWindow` only;
  `DeckAsAButton`'s failure is from the same generated
  binding in code,
  not from a separate completed run.
- The last rented machine (`compose-player-e81e0`) was checked gone with `mvm --backend beam destroy compose-player-e81e0`.
  No rented machine or process of this run was left behind.

## Disagreement with the brief

- The brief asked for the whole nineteen-screen comparison and a record grouping causes by screen;
  this record cannot honestly give that because the pair run did not finish.
  It gives the causes actually proved in code and in the one completed pair instead.
- `kwin_wayland` was never started by this run.

## One sentence a listener would understand

A listener would see no change yet:
the record names why two generated Android screens cannot be drawn at all,
that drawn Path icons lose their names to tests,
and that screen-reader expanded states are described differently,
with the rest of the nineteen screens waiting for a completed comparison run.
