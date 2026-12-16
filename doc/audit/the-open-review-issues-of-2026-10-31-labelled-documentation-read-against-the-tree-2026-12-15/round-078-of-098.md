# Round 078 of 098 documentation review with loss classes

This file records the verdict and loss class of the 20 open `documentation` review issues of round 078 of 098.
It reads them against `origin/main` at commit `6a0914b24b` on 2026-12-15.
A Pi run on the project's writer pool wrote it,
and nobody has checked it;
it is unapproved and non-final.

## Counts

- 20 `holds`.
- 0 `no longer holds`.
- 0 `cannot tell`.

## Entries

### Issue 5200

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/ui/search.slint:2` still reads:
"places the page and supplies the inset that keeps content clear of the crease,
so this component draws only";
lines 64 to 65 still say:
"The inner caller sets it to half the crease plus the standard 16 px inset,
and the cover leaves it at 16 px."
The only `SearchPage` construction at `ui/app_window.slint:587-606` sets no `content-start-x`;
`ui/preview/search_preview.slint:73` alone sets 39 px,
in a preview.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The page draws its correct 16 px default,
and only two comments describe a caller that does not exist.

### Issue 5201

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/ui/theme.slint:22` still carries the comment "Menus and search header surface",
while `ui/menu.slint:62` and `ui/search.slint:144` both set `background: Theme.canvas;`.
The only UI use of `Theme.surface-high` today is `ui/name_tip.slint:17`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The rendered surfaces are unchanged,
and the comment only names consumers that no longer read the token.

### Issue 5205

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/ui/template_editor.slint:419`,
`:501` and `:572` set `font-family: "Noto Sans Mono";`,
while the only tracked font under `ui/fonts/` is `InterVariable.ttf`.
`README.md:1418` still says:
"The template editor's code fields keep `Noto Sans Mono`."
It names no bundled face or recorded stand-in.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
On a machine without Noto Sans Mono the editor falls back to a platform family,
so the fixed-pitch columns the layout assumes draw misaligned.

### Issue 5207

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/controller/command_dispatch.rs:59` still reads:
"`Command::OpenPaths { paths, play } => { ... }`.
STRUCT-variant",
and `src/engine.rs:282` and `:485` still say the picker thread pushes `OpenPaths`.
The real variant is `OpenRoot { root, select, play }` at `src/command.rs:118` to `:134`,
matched at `command_dispatch.rs:69`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows either comment writes against a variant that no longer exists,
and gets code that does not compile.

### Issue 5210

Verdict:
`holds`.
Evidence:
`HANDOVER.macos-perceptual-check.md:99` and `HANDOVER.windows-toolchain-and-check.md:134` still read:
"Drag the **volume** slider down and up."
`HANDOVER.macos-perceptual-check.md:85` and `HANDOVER.windows-toolchain-and-check.md:120` say:
"The window **title bar** shows the track path while playing."
`ui/app_window.slint:79` records that no in-app volume control exists (D43),
and `:28` titles the window with the cleaned `deck-title`,
not a path.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The runbook asks a person to drag a control that does not exist,
and it states a window title result that differs,
so the check cannot be carried out or verified as written.

### Issue 5211

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/controller/command_dispatch.rs:346` still reads:
"`Command::Restore { tracks, current, position, volume, shuffle, repeat_track } => { ... }`."
Line 347 says "all six saved fields",
and the pseudocode at line 354 uses the same six names.
`Command::Restore` at `src/command.rs:362` to `:410` carries five fields:
`root`,
`selected`,
`position`,
`volume` and `playback_mode`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the comment expects a saved track list and separate shuffle and repeat fields the
command no longer carries,
and writes pseudocode that does not compile.

### Issue 5212

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/command.rs:329` still reads:
"Set the shuffle mode (off / within-page / all)."
Line 333 names `{ kind: "setShuffle"; mode: PlaybackMode }`;
`controller/command_dispatch.rs:332` repeats "Set the shuffle mode.",
and line 337 uses `setShuffle` and a `shuffle` update.
`PlaybackMode` at `src/command.rs:83` to `:93` has four values:
`Repeat`,
`InOrder`,
`ShufflePage` and `ShuffleAll`.
The arm at `command_dispatch.rs:341` emits `Update::PlaybackMode(mode)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment names a three-state shuffle control and message and update names that do not exist,
and it omits Repeat,
so a reader following it gets wrong modes and identifiers.

### Issue 5214

Verdict:
`holds`.
Evidence:
`HANDOVER.macos-perceptual-check.md:42` and `HANDOVER.windows-toolchain-and-check.md:77` still say:
"the 56-test suite stay green".
`HANDOVER.windows-toolchain-and-check.md:71` still says:
"56 lib tests pass".
`git grep -c '#\[test\]' origin/main -- package/music-player/desktop-app/src/` counts 2,057 `#[test]`
functions in 141 files.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader comparing the runbooks with a suite run sees a count more than thirty times larger,
and must search to learn whether the runbooks were re-run after the suite grew.

### Issue 5215

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/mise.toml:490` still reads:
"lands in the real ~/.config/music-player."
`src/identity.rs:127` has `CONFIG_APPLICATION: &str = "musicplayer"`,
and `README.md:225` says `~/.config/musicplayer`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader debugging a stale session follows the comment to a folder that does not exist.

### Issue 5216

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/command.rs:853` to `:854` still reads:
"`AudioUnavailable { reason }` says the engine could not open any audio output,
so playback runs silently."
With no producer,
`pump_audio` returns false at `controller_audio_playback.rs:365` to `:367`,
and `tick_playback` returns false at `controller_audio_track_end.rs:423` to `:425`.
`controller_position_tests.rs:553` pins no position and no hand-off.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment says playback runs silently while the transport never advances,
so a reader relying on it expects progress the code never makes.

### Issue 5218

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/double_shift_tests.rs:190` to `:191` still names
`the_right_shift_key_counts_the_same_as_the_left_one_through_the_same_inputs`,
and comments that the window maps both Shift keys to the same inputs.
`ShiftInput` at `src/double_shift.rs:29` to `:42` carries no key field,
and `src/ui_keys.rs:420` feeds one generic `ShiftInput::ShiftDown` after `is_shift_key` at `:242`
to `:243` accepts both codes.
A separate predicate test exists at `ui_keys_tests.rs:82` to `:84`,
but the named double-shift test uses only the generic variant.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The test reports green for right Shift while its input type cannot tell the keys apart,
so the coverage its name claims is not checked by it.

### Issue 5220

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/audio_meter_tests.rs:70` to `:74` is named
`reporter_reads_the_first_time_and_skips_quiet_intervals`.
It passes `MeterSnapshot::default` straight as the read function,
and makes one call asserting `first.is_none()`.
It never observes whether a closure ran,
and makes no second call inside a quiet interval;
a separate test at `:78` to `:89` covers the interval skip.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The test reports green for two properties it cannot observe,
giving false assurance about first-read and quiet-interval behaviour.

### Issue 5225

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-katex/README.md:7` still reads:
"Every member of its default export throws `KatexNotInstalledError`,
and nothing ever renders."
`package.json:4` ends:
"Every member throws and nothing renders."
The Members section at `README.md:40` to `:54` says only functions throw when called,
and the `ParseError` constructor throws,
while `KatexNotInstalledError` is the error class.
`index.cjs:38` to `:39` records that reading a member never throws,
because `lib/html.js` reads `katex.renderToString` at load.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Someone relying on the opening summary gets the behaviour backwards:
reading a member is allowed,
and is the very thing the shim must permit.

### Issue 5226

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-katex/index.d.cts:27` still has
`declare function throwingMember(...args: unknown[]): never;`.
Line 29 has `declare const katex: {`,
and neither has a TSDoc block;
only `KatexOptions`,
`KatexNotInstalledError` and `ParseError` at lines 1 to 25 are documented.
`index.cjs:38` to `:43` already documents `throwingMember` in JSDoc.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Missing TSDoc on two declarations breaks a documentation rule and misleads nobody about behaviour.

### Issue 5228

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-node-domexception/README.md:12` to `:14` still says the substitution
keeps `fetch-blob`'s import working.
`package.json:4` names `fetch-blob` and `node-fetch` as consumers.
`pnpm-lock.yaml` today has no `fetch-blob` or `node-fetch` entry;
its only `node-domexception` lines are the override at `:487` and this package's importer block at `:4690`.
The pause commit `e26035dbb2` removed the last workspace consumers on 2026-05-25.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The README and description present live consumers that are absent,
so a reader must trace the lockfile to learn that the override is dormant.

### Issue 5231

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-node-domexception/README.md:16` still reads:
"See `TROUBLESHOOTING.dependencies.md` for the audit trail".
No tracked file has that name,
and the audit lives at `doc/troubleshooting/dependencies.md:567`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The only pointer to the audit trail names a path that is not there.

### Issue 5232

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-node-domexception/index.d.cts:1` to `:4` still contains only:
`declare const _: new(`,
`message?: string,`,
`name?: string,`,
`) => Error;`,
and line 5 has `export = _;`.
No TSDoc block exists anywhere in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The missing TSDoc breaks a documentation rule and misleads nobody about the value's behaviour.

### Issue 5235

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-proper-lockfile/README.md:149` still reads:
"See `TROUBLESHOOTING.dependencies.md` for the audit trail,".
No tracked file has that name,
and the audit lives at `doc/troubleshooting/dependencies.md:1243`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The only pointer to the audit trail names a path that is not there.

### Issue 5238

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-readable-stream/README.md:3` to `:4` still reads:
"API-compatible shim for `readable-stream@3.x` and `readable-stream@4.x`",
with no scope note.
`package.json:9` to `:20` exposes only `"."`,
five `./lib/_stream_*.js` paths and `./package.json`.
`doc/decision/readable-stream-shim.md:291` to `:295` records the other internal paths as intentionally omitted.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A consumer deep-importing any other upstream `lib` path gets `ERR_PACKAGE_PATH_NOT_EXPORTED` instead of the module.

### Issue 5239

Verdict:
`holds`.
Evidence:
`package/pnpm-override/shim-readable-stream/README.md:18` to `:19` still says `Stream.Readable`
inherits the getter-only `promises` accessor from the legacy `Stream` prototype,
and quotes `TypeError: Attempted to assign to readonly property`.
On node `v26.15.0` here,
`promises` is an own getter on the `Stream` function,
`Stream.prototype` and `Readable.prototype` have none,
and assigning gives `TypeError: Cannot set property promises of function Stream(opts) { ... } which has only a getter`.
`index.cjs:6` to `:13` still carries the working `Object.defineProperty` workaround.
Real run:
`met by a run`.
Lost while it stays:
`a wrong result`.
A maintainer following the explanation checks a prototype that holds no such property,
and searches for an error string Node never prints,
and the wrong result costs more than the search time alone.
