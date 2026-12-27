# file-manager-electron

> **Deprecated** since 2026-12-26.
> The file manager's plan leaves stacks with a bundled browser out,
> so nobody expects to come back to this variant.
> [What deprecated means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#deprecated).

Sticky-flow prototype of the Niri-like file manager.
The GTK original (`package/file-manager/app`) positions panes on fixed canvases and
re-implements scroll-following ("lanes"),
clamping,
and collision avoidance in a 400-plus-line layout engine.
This prototype renders the same pane model as normal-flow HTML and lets two CSS declarations
(`overflow: auto` on the strip,
`position: sticky` on each pane) do all of that work.
No script does layout work during scrolling;
a passive scroll listener only mirrors state.

The full derivation and the behavioral differences against the original are recorded in
`doc/audit/file-manager-sticky-flow.md`.

## How the layout works

- One scroller (`.strip`,
   a flex row with `overflow: auto`) owns both scroll axes.
- Each column is a plain block stack of `.rail` wrapper divs.
  Wrapper heights and margins are numbers computed once per model change (`src/bands.ts`):
  a pane's rail spans from its own grid row down to its deepest direct child's bottom edge,
  the same rectangle as the GTK original's green `Y6L` lane.
- Each pane is `position: sticky; top: 0` inside its rail.
  The browser pins it to the scroller top while its rail passes,
   and releases it when the rail's end pushes it off.
- Non-overlap is structural:
   rails are normal-flow siblings,
   and the tidy tree layout
  (`src/strip.ts`,
   a TypeScript port of the original's `model.rs`) guarantees the flow margins between them are never negative.
- A directory pane builds its first 200 rows before the first render pass
  and appends the remaining rows in later turns of 500,
  so a folder with many entries does not hold the first picture for every row.

## Interaction model

- Up/Down move the selection inside the focused pane;
   Enter opens it
  (directory entries descend,
   file entries open a preview pane).
- Click descends as well;
   Ctrl+click forces a duplicate pane instead of dedup-and-focus.
- Left/Right move focus to the top pane of the adjacent column.
- Backspace (or the × control) closes the focused pane;
   children of a closed pane become roots,
   matching the original.
- Strip shortcuts apply only inside the strip listing context:
   native interactive or editable controls own their keys,
   so Enter and Space activate a focused close button once,
   unless the control opts in with `data-strip-shortcuts`.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/file-manager/variant-electron:<task>`.

The unit tests run against the built artifacts:
the pane model,
band-geometry and sort order from `dist/app`,
the strip keyboard dispatch,
the DOM reconciliation and the stylesheet minima,
and the main-process listing confinement from `dist/main`.

## Pure Wayland verification

The boundary test builds a throwaway fixture directory tree,
launches the app inside a headless nested compositor,
with none of the desktop's variables,
drives it purely with compositor keyboard input,
and polls the state file the main process mirrors renderer
state into (`MONOCHROMATIC_FILE_MANAGER_ELECTRON_STATE_PATH`),
which the main process writes through the shared `writeJsonFileAtomically` of
`@monochromatic-dev/electron-infra-core` that its bundle inlines.
The decisive assertions are `rootPinned: true` while `scrolledDown: true` (sticky is
actually sticking) and `overlapCount: 0` (flow actually prevents overlap).
A screenshot with the rail debug tint (`MONOCHROMATIC_FILE_MANAGER_ELECTRON_DEBUG_TINT`)
is captured for visual comparison against the GTK original's `Y6L` lane overlays.

## Speed

The window is ready when it shows the root folder it was asked for and answers its first input,
the pane strip showing the entered folder.
`test.wayland` times its processor time against an empty Electron window in the same compositor,
in turns,
through `expectFirstUseWithinTimesOfAnEmptyWindow` of `@monochromatic-dev/electron-infra-core`.
Processor time is the scheduler count of every live thread of every process in the app's process group,
so the clock's waiting on a loaded runner does not stretch it.
Five runs on unchanged code on Google Cloud c3-highcpu-4 (4 vCPUs,
8 GiB) in asia-south2-a on 2026-12-26
took 1.21,
1.20,
1.21,
1.18 and 1.20 times the empty window,
with rounds from 1.13 to 1.26 times and fastest turns from 435.7 to 462.5 ms against 368.5 to 380.8 ms.
`test.wayland` fails when the app takes more than 1.815 times.

## Environment variables

- `MONOCHROMATIC_FILE_MANAGER_ELECTRON_ROOT`:
   directory the first root pane lists
  (defaults to the home directory).
   Listing requests are confined under it.
- `MONOCHROMATIC_FILE_MANAGER_ELECTRON_STATE_PATH`:
   when set,
   the main process mirrors renderer state into this JSON file for boundary tests.
- `MONOCHROMATIC_FILE_MANAGER_ELECTRON_DEBUG_TINT`:
   when set,
   rails render with the green debug outline for screenshots.
