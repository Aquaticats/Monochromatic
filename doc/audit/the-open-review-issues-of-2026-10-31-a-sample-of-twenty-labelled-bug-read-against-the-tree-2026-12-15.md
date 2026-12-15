# The open review issues of 2026-10-31: a sample of twenty labelled bug read against the tree

This is a reading of twenty open issues labelled `bug` against the tree at `origin/main` `d49a2ab2e6` (`2026-12-15T10:30:37-05:00`),
made to measure what share of the 3,964 issues filed by the 2026-10-31 repository review still holds and so to size the pass the owner chose on 2026-12-15.
The sample is twenty issues labelled `bug`,
drawn at random with a fixed seed from the 3,615 whose cited paths all still stand:
2545,
2582,
2698,
2719,
2728,
2863,
3061,
3410,
3439,
3484,
3553,
3680,
3862,
3989,
4644,
4780,
4998,
5322,
5674, 6047.
Each issue was read with `gh issue view` and its cited code or document was read at that commit;
a few claims were checked by a real invocation,
named in the issue's own section.
No repository code or document was changed for this reading,
and nothing was posted to GitHub.
This document is unapproved and non-final;
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- Findings that still hold: 20.
- Findings that no longer hold: 0.
- Findings that cannot be told: 0.
- Issues whose own evidence records a real run meeting the state:
  1 (issue 2582,
  a Firefox page load in a Playwright run and in desktop Firefox).
- Issues resting on a reader's observation: 19.
  Issue 2863 records a host reproduction of Node's closed-pipe behaviour,
  not a run of the CLI.
- Issues whose state my own probe met during this reading:
  2 (issue 2545 and issue 6047),
  and one (issue 2582) where a probe confirmed the dangling STAT at the current `hb-subset-wasm` version.
- Turns per issue,
  counted as the turns in which I read that issue's text or checked its cited code or probe,
  with the single bulk-fetch of all twenty counted for each and setup and write-up turns for none:
  median 4,
  largest 15 (issue 2582,
  whose probe took several failed attempts to initialise).

## 2545: path tokenizer: implicit M repetition emitted as M, splitting contours

### Verdict

Holds.
`package/typeface/aquaticat/src/parse-svg.ts:337` still handles every coordinate pair after an `M` as another `M` (`commands.push({ type: currentCmd, ... })` at line 359),
where SVG reads extra pairs after a moveto as implicit linetos.
A real invocation of `parseSvgPathD('M10 10 20 20')` returned two `M` commands,
at `(10, 10)` and `(20, 20)`.

### Real run or reader's observation

A reader's observation,
and the issue itself says it is latent:
the fixture holds no multi-pair `M`.
No font build has met the contour split the issue describes.

### What is lost

Nothing a user meets today.
If a glyph path with a compact multi-pair `M` enters the font source,
the glyph would render with two contours instead of one.

### Turns taken

7.

## 2582: font subsetting: missing STAT drop keeps dangling STAT name IDs, Firefox logs console errors on every page load

### Verdict

Holds.
`package/ssg/aquati.cat/src/build/subset-fonts.ts:379` still calls `subset()` with only `text` and `layoutFeatures`,
with no `dropTables: ['STAT']`;
`package/wc/app/src/subset-fonts.ts:258` has the drop.
The dependency moved from `hb-subset-wasm` 0.4.0 to 0.5.0 (catalog `pnpm-workspace.yaml:140`,
lock `pnpm-lock.yaml:296`),
so I probed the installed 0.5.0 on the same `fonts-source/inter.woff2` (`sha256` `693b77d4f32ee9b8bfc995589b5fad5e99adf2832738661f5402f9978429a8e3`,
matching the troubleshooting doc):
a default `subset()` at `layoutFeatures: '*'` still leaves a `STAT` table with 5 dangling name IDs of 16 references (298,
299,
300,
301,
302),
and `dropTables: ['STAT']` removes the table.
The build subsets `inter.woff2` at `package/ssg/aquati.cat/src/build/subset-fonts.ts:315`.

### Real run or reader's observation

A real run met the state,
by the issue's own evidence:
`doc/troubleshooting/hb-subset-stat-dangling-nameids.md` records Firefox 151.0 under Playwright 1.61.1 and user-observed desktop Firefox logging `STAT: Invalid nameID: 298` and `Table discarded` on a page load using a subset of this font.
That run used the wc workaround path,
not the aquati.cat build directly;
the same font bytes and the same `hb-subset-wasm` pipeline link them,
which my probe confirmed.

### What is lost

A wrong result a user meets in Firefox's console:
two error-level messages on every page load,
and a `STAT` table the sanitizer discards,
so the shipped font is not a conformant variable font.
Text still renders and no work is lost.

### Turns taken

15.

## 2698: meter.rs: TruePeakMeter::new(0) is pub-constructible but feed panics on modulo zero

### Verdict

Holds.
`package/music-player/truepeak-core/src/meter.rs:257` is still a public `new` with no zero guard,
and `feed` still computes `(self.cursor + 1) % self.channels` at line 331;
a first sample also indexes its empty `win` vector at `push`,
so a zero-channel meter panics either way.

### Real run or reader's observation

A reader's observation;
no run is cited.
Every in-repo caller (`resolve.rs`,
`probe.rs`,
`meter_tests.rs`,
the bench) passes a channel count from a source or spec,
and the guarded entry points return silence for zero.

### What is lost

A wrong result (a panic instead of a typed error) only for an external caller of the public type who passes zero channels;
nothing a user meets through the repository's own paths today.

### Turns taken

4.

## 2719: task-detail: shadow-root click listener re-added on every configure, duplicating task creation

### Verdict

Holds.
`package/done/app/src/client/component/task-detail.ts:134` `configure()` still builds the content and attaches a fresh `click` listener to `this.#shadow` at line 247 without removing the previous one.
`package/done/app/src/client/new-task-dialog.ts:179` calls `detail.configure` inside `openPanel()` on every open,
and the single `action` listener at line 113 posts to `/api/tasks` for each `save` event.
The issue names an intermediate `#render()`;
the same attachment now sits directly in `configure()`.

### Real run or reader's observation

A reader's observation:
a static trace of the two files,
with no run of the page cited.

### What is lost

A wrong result a user meets:
after opening the create panel more than once,
one save dispatches several `action` events and creates duplicate tasks,
losing the user's clean task list.

### Turns taken

4.

## 2728: styles-tokens: --medium is defined as var(--medium), a cycle that invalidates every gray placeholder and empty-state color

### Verdict

Holds.
`package/done/app/src/client/styles-tokens.ts:69` still defines `'--medium': 'var(--medium)'` while `'--gray-medium': '#888'` at line 33 is unaliased,
and `cssVar` in `package/hyperscript/core/src/css/values.constructors.ts` still emits `var(--name)` unchanged.

### Real run or reader's observation

A reader's observation:
the self-reference is read from the token file;
no browser run is cited or was made here.

### What is lost

A wrong result a user meets:
input placeholders and the `.empty` empty-state lose their gray and fall back to inherited color.

### Turns taken

4.

## 2863: index: stdout writes have no EPIPE handling; piping to head crashes the CLI

### Verdict

Holds.
`package/git-clone-size/cli/src/index.ts:178` still writes each snapshot through a bare `process.stdout.write` in the main loop,
and the package's source sets no `process.stdout` error handler and no `EPIPE` handler (`pack-bytes.ts` handles errors only on its own child processes).

### Real run or reader's observation

A reader's observation of the CLI,
with the issue recording a host reproduction of a Node write loop piped to `head -1` (`Error: write EPIPE`),
not a run of this CLI.

### What is lost

A wrong result a user meets when piping the JSONL stream to `head` or an early-exiting consumer:
an unhandled error event and a crash stack in place of a clean exit,
losing the remainder of the stream and the user's time.

### Turns taken

6.

## 3061: pane: preview body label is empty for non-UTF-8 filenames

### Verdict

Holds.
`package/file-manager/variant-gtk-sticky/src/pane.rs:275` and `package/file-manager/app/src/pane.rs:317` both still build the preview body label from `path.file_name().and_then(std::ffi::OsStr::to_str)`,
while `package/file-manager/app/src/fs.rs:75` names rows with `to_string_lossy`.

### Real run or reader's observation

A reader's observation:
the two call sites are read from source,
with no file-manager run cited.

### What is lost

A wrong result a user meets in a narrow case:
for a file whose name is not valid UTF-8,
the preview pane shows a blank filename while the listing row shows its lossy name and the header shows the path.

### Turns taken

4.

## 3410: two-size-ratio: MIN_BASE_MS Math.max floors are dead code behind the earlier throw

### Verdict

Holds.
`package/test-harness/core-expect/src/two-size-ratio.ts:292` throws when `base.bestMs < MIN_BASE_MS`,
so the `Math.max(base.bestMs, MIN_BASE_MS)` at line 309 and the `Math.max(baseWorstMs, MIN_BASE_MS)` at line 509 cannot change their inputs,
while the comments beside them still claim the floor protects against a clock-floor base.

### Real run or reader's observation

A reader's observation:
control flow read from source,
no run cited.

### What is lost

Nothing a user meets:
the ratio computation is unaffected.
Misleading comments cost a maintainer time.

### Turns taken

4.

## 3439: has_text contract: CDATA branch sets has_text unconditionally, contradicting the documented non-whitespace requirement

### Verdict

Holds.
`package/xml-edit/core-rust/src/parse.rs:276` still sets `has_text = true` on every CDATA section,
including empty or whitespace-only ones,
while the plain-text branch sets it only after a non-whitespace byte is seen.
`package/xml-edit/core-rust/src/document.rs:112` still documents the non-whitespace contract,
and `package/xml-edit/core-rust/src/edit_content.rs:147` still refuses `append_child` with `MixedContent` when `has_text` is true.

### Real run or reader's observation

A reader's observation:
the two branches and the refusal condition are read from source;
no XML-edit run is cited.

### What is lost

A wrong result a user meets:
an element whose only content is whitespace-only or empty CDATA reads as text-bearing,
so appending a child to it is refused with `MixedContent`;
the documented field contract is also wrong for that source.

### Turns taken

6.

## 3484: rehype-highlight: getLanguage's comment claims a per-iteration string cast for the case where className entries may be numbers in the hast spec, but 'const name = cls;' performs no conversion, so a nu

### Verdict

Holds.
`package/ssg/aquati.cat/src/lib/rehype-highlight.ts:145` to `148` still carries the comment claiming a per-iteration string cast above `const name = cls;` and `name.startsWith(LANGUAGE_PREFIX)`,
with no `String(...)` conversion or narrowing.

### Real run or reader's observation

A reader's observation:
the function is read from source,
and the issue cites no run producing a numeric class entry.

### What is lost

Nothing a user meets today;
if a hast `className` entry reaches the plugin as a number,
the site build would throw `TypeError` on `startsWith`,
and the comment would mislead whoever reads it next.

### Turns taken

4.

## 3553: ctx-b.dc.html: caption and catalog say eight menu items; the card renders seven

### Verdict

Holds.
`package/music-player/design/candidates/ctx-b.dc.html:30` still captions the card as "eight items in three groups",
`package/music-player/design/candidates.md:110` repeats it,
and the card still renders seven rows between lines 20 and 28 (Play,
Start shuffle from here,
File details,
Re-analyse true peak,
Show in file manager,
Copy filename,
Move to trash) split 2+2+3 by the two dividers.

### Real run or reader's observation

A reader's observation:
the rows of a static HTML file and the catalog text were counted.

### What is lost

Nothing a user meets;
anyone comparing the designed menu against the shipped menu starts from a wrong item count,
which costs time.

### Turns taken

4.

## 3680: src/dialog_backend.rs: executable_on_path checks existence only, not the executable bit, so a broken zenity suppresses the missing-chooser warning

### Verdict

Holds.
`package/music-player/desktop-app/src/dialog_backend.rs:60` to `75` still documents the search as "the same search the shell does",
while `resolve_on_path` at lines `93` to `104` returns the first path whose `candidate.is_file()`,
with no mode or executable-bit check;
the test at `package/music-player/desktop-app/src/dialog_backend_tests.rs:26` still writes its `zenity` stub without making it executable and asserts it is found.

### Real run or reader's observation

A reader's observation:
the search and the test are read from source;
no run with a non-executable `zenity` on `PATH` is cited,
and the existing test pins the weaker behavior.

### What is lost

A wrong result a user meets:
with a non-executable or broken `zenity` first on `PATH`,
the Open button skips the `NO_DIALOG_MESSAGE` warning and silently does nothing,
costing the user time.

### Turns taken

5.

## 3862: inbox autodetect control: inert focusable button wraps a non-focusable toggle

### Verdict

Holds.
`package/done/variant-postcss/src/client/inbox-suggested.ts:91` to `100` still renders a `button` holding a `span` labelled `autodetect` and a `toggle-switch`,
and nothing in the package attaches a listener to that button;
`toggle-switch.ts` in the same client listens only for `click` (line 110) and sets no key handler,
role or tabindex.

### Real run or reader's observation

A reader's observation:
the markup and listener sites are read from source;
no browser run is cited.

### What is lost

A wrong result a user meets:
clicking the visible `autodetect` text does nothing,
and a keyboard user cannot operate the control at all while the focusable button answers Enter and Space with nothing.

### Turns taken

7.

## 3989: cache write: concurrent field writes race on the read-merge-rename and lose sibling fields

### Verdict

Holds.
`package/dependency-catalog/cli-cube/src/cache.ts:313` still reads the existing file,
spreads one field over it and renames the temp file into place,
with no lock or serialisation in the file or its `write` path.
`package/dependency-catalog/cli-cube/src/probe.ts:351` still runs `probeLanguages` and `probeLastCommit` in one `Promise.all`,
and both write different fields of the same `_repo.json` key:
`languages` at `probe-fields.ts:311` and `pushed_at` at `probe-fields.ts:398`.

### Real run or reader's observation

A reader's observation:
the write path and the concurrent call sites are read from source;
no run catching a lost field is cited.

### What is lost

Time and quota,
not work:
a lost field is re-fetched on a later run,
spending GitHub and registry requests,
while the user sees the same eventual catalog.

### Turns taken

6.

## 4644: destroy.ts: destroyAll feeds unsanitized listVms names into a recursive rm, skipping the validateName gate the single-VM path enforces

### Verdict

Holds.
`package/mvm/cli/src/destroy.ts:390` calls `validateName` in `destroy`,
but `destroyAll` at line 419 loops over `listVms()` names and calls `destroyOne` with no check;
`destroyOne` at line 302 joins the name under `VMS_DIR` through `machineFolder` (`package/mvm/cli/src/vm-folder.ts:68`),
and `removeMachineFolder` at `vm-folder.ts:298` removes that path with `{ force: true, recursive: true }`.
`listVms` in `package/mvm/cli/src/virsh.ts:481` strips the `mvm-` prefix from every line that starts with it,
so a domain named `mvm-..` would yield `..` and resolve the folder to the parent of `vms`.

### Real run or reader's observation

A reader's observation:
the issue notes that libvirt's acceptance of dot segments in a domain name was not verifiable in the offline review;
no run with such a domain is cited.

### What is lost

Work,
in the state described:
one `destroyAll` would recursively remove the whole parent of the VM folders,
but only if a libvirt domain with a traversal name exists outside mvm's own creation path;
nobody has met that state.

### Turns taken

9.

## 4780: config.ts: validateName is called only on import, so boot/sync/status/config accept traversal names and interpolate them into paths and PowerShell

### Verdict

Holds.
`validateName` is defined at `package/vmsync/cli/src/config.ts:172` and called only at `package/vmsync/cli/src/import.ts:244` plus the export from `index.ts`.
`bootKvm` at `package/vmsync/cli/src/boot.ts:157` passes the name straight to `vmDir` and `readConfig`,
and `bootHyperv` builds `vmsync-${name}` at line 294 and interpolates it into PowerShell at line 308.

### Real run or reader's observation

A reader's observation:
call sites and the interpolation are read from source;
no run of a traversal name is cited.

### What is lost

A wrong result and a security exposure a user can meet:
`vmsync boot "../evil"` resolves a data directory outside the managed tree,
and on Windows a name carrying `$` or `$(...)` is interpolated into the generated script.

### Turns taken

4.

## 4998: strip.ts: relayout silently defaults an unvisited pane to row zero and silently abandons the walk on an empty pop

### Verdict

Holds.
`package/file-manager/variant-electron/src/strip.ts:250` to `252` still breaks the walk when `stack.pop()` returns `undefined` inside a `stack.length > 0` loop,
and line 278 still assigns `rows.get(pane.id) ?? 0` to any pane the walk did not visit;
no throw replaces either fallback.

### Real run or reader's observation

A reader's observation:
the walk and its fallbacks are read from source;
no run producing either state is cited.

### What is lost

Nothing a user meets today:
both fallbacks serve states the loop logic says cannot occur.
If a layout bug did produce an unvisited pane,
two panes would silently share row zero with overlapping rails and the defect would cost debugging time while hiding itself.

### Turns taken

4.

## 5322: oxlint-test-import: three case manifests export `./ts` to a `src/index.ts` that does not exist

### Verdict

Holds.
`package/test-fixture/oxlint-test-import/case/asset-dist/package.json:8`,
`case/buildless/package.json:7` and `case/standard/package.json:11` still map `"./ts"` to `"./src/index.ts"`,
and none of those three `src` folders holds an `index.ts` (listed files:
`glyph.ts` and a test;
`thing.ts` and a test;
`parse.ts`,
`fixture.data.ts`,
`test-support.ts` and two tests).
The `src-entry` case still holds its `index.ts` and `electron` still uses a `./ts/*` wildcard.

### Real run or reader's observation

A reader's observation:
three manifests and three directory listings were checked.

### What is lost

Nothing a user meets:
the fixture advertises a source channel with no module behind it,
and every own-subpath import the cases exercise travels through that dangling target,
which costs a maintainer time.

### Turns taken

3.

## 5674: library modules: diagnostics use raw console.warn instead of tagged loggers

### Verdict

Holds.
Raw `console.warn` remains at `package/dependency-catalog/cli-cube/src/cache.ts:218`,
`package/dependency-catalog/cli-cube/src/probe-fields.ts:241`,
`:320` and `:432`,
and `package/dependency-catalog/cli-cube/src/probe-transitive.ts:86`,
while `index.ts` exports `createCache` and `probeAll`,
so those diagnostics run inside a library consumer's process.

### Real run or reader's observation

A reader's observation:
the warn sites and the exports are read from source;
no consumer run is cited.

### What is lost

A wrong result a library consumer meets:
unexpected diagnostics on their stderr;
no work or user data is lost.

### Turns taken

4.

## 6047: scratch-parent.ts: set-but-empty XDG_CACHE_HOME yields a relative scratch parent, breaking the absolute-path contract

### Verdict

Holds.
`package/wg/cli-quicker/src/scratch-parent.ts:49` to `51` still uses `process.env.XDG_CACHE_HOME ?? defaultCacheHome`,
so a set-but-empty variable yields `''`.
A real invocation of `scratchParent()` from a disposable empty directory with `XDG_CACHE_HOME=` returned the relative path `monochromatic-dev/wg-quicker` and created `monochromatic-dev` in that working directory.
`package/search-fetch/core/src/scratch-parent.ts:48` has the same `??` pattern,
as the issue records.

### Real run or reader's observation

A reader's observation in the issue;
my own probe run met the relative-path result at the current tree.

### What is lost

A wrong result a user meets outside a project:
the scratch parent is created in the caller's working directory,
and `mkdtemp` under it fails when that directory is unwritable.

### Turns taken

5.
