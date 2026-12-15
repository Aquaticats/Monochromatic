# Round 020 of 098 review issues, documentation label, with classes

This file records the verdict,
evidence,
real-run state and loss class for the 20 open `documentation` issues of round 020 of 098,
read against `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it
and nobody has checked it.
Every entry was decided by reading `origin/main` files and history;
nothing in the repository was changed and no GitHub command was run because every
issue in round 020 shows `Comments: 0`.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 2717

Verdict:
`holds`.
Evidence:
`doc/audit/em-dash.md:1278` still reads
"The monorepo already has [file-enforcer](../../package/dev-script/file-enforcer)",
and `package/dev-script/file-enforcer` does not exist at `origin/main`
(its replacement is `package/file-enforcer/core`).
A scan of the file against `origin/main` finds 110 relative link targets missing,
and the header notes at lines 5 to 35 only map package moves at
the top rather than carrying an in-place note at each link.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who clicks a dead link must search for the moved path,
though the header mapping usually tells them where it went.

### Issue 2725

Verdict:
`holds`.
Evidence:
`package/done/app/src/client/component/task-detail-render.ts:71` still
reads `const { elements, refs } = buildTaskDetailTree({ task, isCreate: false, styles: [] });`
while line 22 of the same file declares `readonly styles: string;`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Copying the example into code fails type checking because the type expects a CSS string rather than an empty array.

### Issue 2727

Verdict:
`holds`.
Evidence:
`package/done/app/src/client/lib/task-card.ts:4` still reads
"Unlike other web components that live in `components/`" while the folder is `src/client/component/`.
`package/done/app/src/client/new-task-dialog.ts:8` still says
"the blank task template (18 fields)" while `emptyTask` at lines 40 to 52 initializes 11 fields.
`package/done/app/src/client/component/setting-group.ts:121` still has `text: 'connect?',` as the action-slot label.
`package/done/app/src/client/component/task-detail-autofill.ts:54` to 59 still restates the tags,
locations,
priority and complexity shape inline
although `MetadataState` is exported at `package/done/app/src/client/component/task-detail-types.ts:68`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Two readers are affected:
the shipped `connect?` label is visible to users,
and the wrong path and field count misstate the codebase.

### Issue 2732

Verdict:
`holds`.
Evidence:
`package/done/app/PLAN.md:357` still says "attachments,
settings,
reminders not started",
while line 1902 says "1.3 (tasks + settings done;"
and line 1635 says the settings screen has "no API route,
no DB persistence".
`package/done/app/src/lib/db/settings.ts:37,61,90,111` exports `getSetting`,
`setSetting`,
`deleteSetting` and `getAllSettings`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
An implementer following section 1.3 redoes settings persistence that already exists.

### Issue 2733

Verdict:
`holds`.
Evidence:
`package/done/app/PLAN.md:36` still says
"CSS files use `@mixin`/`@apply` syntax processed by `@monochromatic-dev/build-css`."
The package has no `.css` files and its `package.json` names no `build-css` dependency,
while `package/done/app/src/client/mixins.ts:4` says
"Replaces the PostCSS `@mixin`/`@apply` pipeline with plain TypeScript".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The overview describes a build pipeline the package no longer has,
and a reader building against it looks for a dependency and syntax that are gone.

### Issue 2734

Verdict:
`holds`.
Evidence:
`package/done/app/SPEC.md:257` has `description: string | null`,
line 263 has `reminders: Reminder[]` and line 267 has `attachments: Attachment[]`.
`package/done/app/src/lib/types.ts:74` has `readonly description?: string;`
and line 80 has `readonly reminders: readonly string[];`;
no `Attachment` or `Reminder` type and no `attachments` field exist in the type.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Anyone coding against the SPEC gets types that do not compile against the
canonical `Task` shape shared by server and client.

### Issue 2736

Verdict:
`holds`.
Evidence:
`package/done/app/PLAN.md:1265` still says `returns 429 when exceeded` under the `**done**` heading for section 4.1.
`package/done/app/src/lib/ai/client.ts:168` to 173 returns a
`{ ok: false, error: 'Rate limit exceeded: try again in a moment' }` result instead of a status,
and `package/done/app/src/server/api/ai-autofill.ts:283` to 288 maps any
failure to `Response.json({ tags: [], locations: [] },)` with implicit status 200.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A client relying on the done-marked contract cannot distinguish rate limiting from a genuine empty suggestion.

### Issue 2738

Verdict:
`holds`.
Evidence:
`package/done/app/TODO.figma-audit.md:117` still says "The tags chip uses a muted red color."
and line 123 says "The `# tag` chip color (muted red) already matches".
`package/done/app/src/client/lib/task-card-styles.ts:109` defines only `.chip`,
line 119 defines the only red rule `.chip.blocked`,
and `package/done/app/src/client/lib/task-card.ts:110` to 111 renders the
tags chip as `class: 'chip'` with no tag modifier or inline color.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The audit certifies a chip color that no rule applies,
so an implementer told it already matches leaves the visual mismatch unfixed.

### Issue 2739

Verdict:
`holds`.
Evidence:
`package/music-player/design/README.md:158` cites
`doc/planning/music-player-search-filename-comparison.md` relative to the repo root,
and line 280 cites `package/music-player/design/evidence/gboard-geometry.md` fully qualified,
while line 282 and the surrounding references use the package-relative
form such as `evidence/selected-search-crease-geometry.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader inside the package cannot resolve the repo-root and fully
qualified references by the surrounding convention and must search for each target.

### Issue 2740

Verdict:
`holds`.
Evidence:
`package/music-player/design/device-metrics.md:11` opens a raw `<table>`
and line 46 closes it,
holding the published hardware figures that rule `MD5` requires as headings or lists.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The figures are still readable;
only the Markdown form departs from rule `MD5`.

### Issue 2742

Verdict:
`holds`.
Evidence:
`package/music-player/design/device-metrics.md:164` gives the camera as a
79px-diameter circle centred at `(1987.5, 80)` and line 170 says
"Its edge sits approximately 20.41dp from the right screen edge."
With radius 39.5 the circle's right edge is 2027px,
leaving 49px,
and 49 divided by 2.4375 is 20.10dp,
not 20.41dp.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Anyone deriving the questionnaire hardware overlay from the figure gets the wrong camera inset.

### Issue 2743

Verdict:
`holds`.
Evidence:
`package/music-player/design/device-metrics.md:100` cites
`google-pixel-9-pro-fold-1.jpg` and line 116 cites `gsmarena_052.jpg`,
neither of which exists anywhere under `origin/main`.
`package/music-player/design/HANDOFF.md:1330` names the latter only at
`<a path under the home folder>` outside the repository.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot recover the measurement basis from a clone and must repeat
or search for the measurements.

### Issue 2744

Verdict:
`holds`.
Evidence:
`package/music-player/design/material-3-compliance.md:492` and 493 still
require in the Acceptance boundary "a centered 24dp spacer" and
"a 426dp physical right-half crop containing 12dp of spacer and the 414dp detail pane",
while the supersession note at lines 40 to 50 declares "a fixed 24dp empty visual gap is not required".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader executing the checklist re-imposes geometry that E2 superseded.

### Issue 2745

Verdict:
`holds`.
Evidence:
`package/music-player/design/material-3-compliance.md:366` to 376 still lists the light ratios 4.532,
5.794,
6.124,
3.868 and 5.500,
and line 381 says "The package validator recalculates every `onSurface` and `onSurfaceVariant` pairing".
Recomputing those pairings from the recorded light role files gives 4.541,
5.776,
6.135,
3.864 and 5.482 for `questions/evidence/cover-round-wallpaper-roles-light.json` and 4.573,
5.776,
6.092,
3.853 and 5.502 for `questions/evidence/cover-round-coral-roles-light.json`,
matching none.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The recorded contrast ratios cannot be reproduced from any role set the repository holds.

### Issue 2746

Verdict:
`holds`.
Evidence:
`package/music-player/design/decisions.md:177` still records `muted #8E8894 annotations (6.2:1 on black` and passes AA,
while WCAG relative-luminance computation for `#8E8894` on `#000000` gives 6.10:1.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The recorded contrast figure disagrees with the arithmetic it cites.

### Issue 2747

Verdict:
`holds`.
Evidence:
`package/music-player/design/decisions.md:172` still lists
`row selected #332F3F the currently playing row` in B3 with no supersession marker,
while `decisions.md:1227` to 1231 records D42:
"The current track's soft neutral container resolves from Android's
generated `surfaceContainerLow` role per environment instead of a fixed hex".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A rebuilder following the B3 palette paints the current row with the rejected fixed hex instead of the generated role.

### Issue 2748

Verdict:
`holds`.
Evidence:
`package/music-player/design/decisions.md:722,1506,1617,1642,1867` still
cite evidence by full `package/music-player/design/...` repo-relative paths,
while nearby references in the same document use package-relative
forms such as `evidence/search-matching-acceptance-ledger.md`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must try two path bases to resolve evidence references in one document.

### Issue 2749

Verdict:
`holds`.
Evidence:
`package/music-player/design/decisions.md:1106` cites `<a path under the home folder>`,
lines 3014 and 3032 cite `<a path under the home folder>`,
and line 3174 cites `<a path under the home folder>`,
and none of those paths is tracked in the repository.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A clone cannot recover the evidence behind D34,
D109 or D112,
so a reader must repeat the measurement to verify those decisions.

### Issue 2750

Verdict:
`holds`.
Evidence:
`package/music-player/design/open-questions.md:52` to 56 still presents
`questions/settings-pane.html` as the completed Settings-pane study that "It draws D11's two remaining rows",
and lines 1018 and 1019 still say it is a 24-view publication "with two rows after D84 and D85".
`package/music-player/design/decisions.md:2239` states D86 withdraws the
two-row study and line 2256 records D87 leaving the Settings page empty.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the live backlog concludes the Settings pane still has two toggle rows that decisions D86,
D87,
D129 and D132 removed or replaced.

### Issue 2751

Verdict:
`holds`.
Evidence:
`package/music-player/design/open-questions.md:771` still heads the section "The scan indicator,
settled:
scan-F (D26)",
and line 1013 still presents D26's scan indicator as a current 32-view light/dark publication.
`package/music-player/design/decisions.md:2918` records D107,
which says "the player screen draws no analysis indicator and reserves no space for one",
and `open-questions.md` holds no mention of D107.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader designs an in-app scan indicator that D107 forbids.
