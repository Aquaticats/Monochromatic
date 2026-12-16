# Round 039 of 098 documentation issues: verdicts and classes

This file records the verdict,
evidence,
whether a real run met the state,
and the loss class for the twenty `documentation` issues of round 039 of 098,
read against `origin/main` at `1f7097afb2` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `holds`: 19.
- `no longer holds`: 1.
- `cannot tell`: 0.

## Entries

### Issue 3552

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:97` and `:369` still read `<td>426×883</td>`,
while `package/music-player/design/candidates/dbtp-a.dc.html:21` still sets `width:434px`,
and `:41` still declares `$preview` with `1420` by `760`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The catalog names a size no mockup renders,
so a reader gets a wrong size for the trio.

### Issue 3554

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:110` still reads `Re-analyse, Move to trash` with no D113 supersession note,
while `package/music-player/design/decisions.md:3212` records D113,
and `package/music-player/android-app/README.md:704` says there is no rescan or re-analysis key.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The chosen row still names a menu action the product removed,
so a reader following the catalog gets a wrong menu.

### Issue 3556

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:799` and `:801` still describe fold-b as "early split with a tweakable ratio",
and fold-c as "deck spanning the full width",
while `package/music-player/design/candidates/fold-b.dc.html:60` calls it `one column, just bigger`,
and `fold-c.dc.html:42` says "hinge-aligned halves".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The catalog gives readers descriptions that match neither superseded mockup.

### Issue 3557

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:343` and `:344` still describe the chosen light-c row with a visible `outlineVariant` rail line,
a white vertical center spacer,
and a white picker/transport divider,
while `package/music-player/design/candidates/light-c.dc.html:37` has a white rail border,
`:30` has a `surface-dim` window,
and `:149` says "white divider only at the rail seam".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
An implementer building the chosen light theme from the row gets a layout the chosen mockup does not render.

### Issue 3558

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:457` and `:458` still say D34 makes the vertical center spacer and horizontal picker/transport divider white,
while `package/music-player/design/candidates/light-c.dc.html:37` renders only the white rail border,
and `:149` says "white divider only at the rail seam".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The settled-baseline paragraph instructs implementers to add white spacers and a divider the chosen artifact omits.

### Issue 3559

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates/rows-c.dc.html:74` still says `C: two lines, 48px rows`,
while `:17` gives `padding:9px 14px`,
and `:20` and `:21` use 14.5px and 12px text with a 2px margin.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The issue calls this informational only,
and the touch target still exceeds 48dp.

### Issue 3560

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:780` and `:785` still read `<td>860×~540</td>`,
while `package/music-player/design/candidates/scan-b.dc.html:48` declares a preview of `900` by `480`,
`scan-d.dc.html:45` declares `900` by `620`,
and both files use `height:100vh` with no 860px frame.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The catalog gives scan-b and scan-d a size their files contradict.

### Issue 3561

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates/scan-ef.dc.html:32` still renders the line as a `flex:0 0 4px` row with a full-height fill,
while `:91` says "a 2dp determinate line",
and `package/music-player/design/candidates.md:511` says "2dp bottom-edge line".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The issue calls this informational only,
and scan-E is the rejected variant whose reservation argument is unaffected.

### Issue 3562

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates/settings-a.dc.html:18` and `:22` and `:26` still render the three removed switch rows,
`:29` keeps the closing sentence,
and `:31` presents "three rows" as current,
while `package/music-player/design/candidates.md:127` to `:130` records D84 and D85 and D86 removing them,
and `:951` to `:952` still calls settings-a one of the settled surfaces.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the catalog into the file sees a fully superseded settings pane presented as settled and current.

### Issue 3563

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates/settings-b.dc.html:20` and `:27` and `:34` still render the prefix and resume and analysis switches,
and `:43` still presents "three switches in three boxes",
while `package/music-player/design/candidates.md:933` to `:936` records no D84 or D86 supersession.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader revisiting settings-b finds deleted switches presented as current with no warning in either place.

### Issue 3564

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates/tabletop-b.dc.html:54` has only the overlay `HINGE FALLS HERE`,
`tabletop-c.dc.html:59` only `SEAM: ROWS STEP AROUND IT`,
with no caption bar,
while `tabletop-a.dc.html:58` carries a `TABLETOP A:` caption.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Opening tabletop-b or tabletop-c does not name the variant or its verdict,
so a reader must search `candidates.md` for the descriptions.

### Issue 3565

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates/artists.js:41` still says "The library is ~1000 folders",
while its code builds 1,250 names (verified by importing `ARTISTS`),
`package/music-player/design/candidates.md:703` says "~1,218 folders (artists.js)",
and `package/music-player/design/candidates/unf-b.dc.html:137` displays the real total.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The recorded counts contradict the 1,250 folders the fixture generates and the mockups display,
so a reader gets a wrong count.

### Issue 3566

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:647` and `:648` still describe unf-f with "optional 2-letter bucket chips" and "~one screen max",
while `package/music-player/design/candidates/unf-f.dc.html:92` filters by single letter,
and `:118` says "no sub-buckets" and "C = 72 names ≈ 2 screens".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The catalog describes a pre-removal picker variant rather than the checked-in unf-f,
so a reader gets a wrong picker description.

### Issue 3567

Verdict:
`holds`.
Evidence:
`package/music-player/design/candidates.md:604` to `:607` still ends the unf-h row with "**Current best unfolded screen.**",
while `:474` to `:476` gives unf-j the same title and says "Supersedes unf-h and unf-i",
and `:530` marks unf-i "Superseded by unf-j."
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Two rows claim to be current and the stale one is unf-h,
so a reader scanning the table can take the superseded screen as current.

### Issue 3568

Verdict:
`holds`.
Evidence:
`.agents/skills/dum-dum-non-ts/SKILL.md:347` still has the comment `// // No 1:1 equivalent — TS gives you` with an em-dash,
and `:493` and `:591` keep em-dashes in example comments too.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The example comments break the repository's no-em-dash style rule and mislead nobody into a wrong result.

### Issue 3569

Verdict:
`holds`.
Evidence:
`package/electron-infra/core/src/atomic-json.ts:42` still carries a `@mutates value` tag whose reason is that `JSON.stringify` may invoke record accessors or proxy traps,
with the same tag at `wayland-test.ts:120` and `:205` and `wayland-state.ts:197`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The tags document read-only accessor or proxy-trap calls and name an absent runtime mutation,
a contract rule issue with no user-visible effect.

### Issue 3573

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/historical-extension-and-migration.md:10` still says "The historical native document link now resolves from this archive directory",
while `:27` and `:64` link to `../native/README.md` and `../native/review-input-verification.md`,
and `git ls-tree` finds no tracked files under `package/pi-plugin/auto-mode/native/`;
`:121` also names `test:native:decision-fallback`,
which no package `mise.toml` or `package.json` defines.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Both links point at missing files and the named task cannot run,
so a reader following the record gets a missing path and a failing command.

### Issue 3574

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/planning/ground-up-rebuild-review.html:248` still reads `Release this call. after the freshness check.`,
`:256` reads `Recovery and authorization. are not established here.`,
and `:264` reads the fragment `Explicit publication request. supplies matching approval.` with the break shown.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The SVG descriptions break sentences mid-clause,
so screen-reader users hear garbled text.

### Issue 3575

Verdict:
`holds`.
Evidence:
`package/pi-plugin/auto-mode/doc/planning/ground-up-rebuild.md:439` and `:564` still cite Pi `1.3.0`,
`:565` to `:567` still give line numbers 366 and 374 and 411,
`:736` still cites `extensions/runner.js:889`,
and `:1704` still gives a `pi-agent-core@1.3.0_undici@8.12.2` path that does not exist,
while `pnpm-lock.yaml:9851` pins `@earendil-works/pi-coding-agent@1.10.0`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the citations against the installed Pi lands on wrong lines and a nonexistent path.

### Issue 3577

Verdict:
`no longer holds`.
Evidence:
commit `4db44a2f1c` rewrote the spool description,
and `package/pi-plugin/bash-poke/README.md:45` now shows `[complete output: /path/to/project/node_modules/.monochromatic/bash-poke/pi-bash-poke/6f1c....log]`,
with `:60` to `:62` naming the `node_modules/.monochromatic/bash-poke/pi-bash-poke/` location or the `XDG_CACHE_HOME` fallback,
matching `src/spool.ts:82`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The old README named a spool location below the OS temp directory that the code never uses,
so a user looking there finds no output.
