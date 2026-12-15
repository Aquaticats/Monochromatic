# Verdicts and loss classes for round 044 of 098 of the repository review

This file records the verdict,
evidence,
real-run status and loss class for each of the twenty open review issues of round 044 of 098 labelled `documentation`,
read against `origin/main` at commit `1f7097afb2`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
The issue texts were read from the export of 2026-12-15,
and the code and documents were read from `origin/main` at the commit named in the second sentence.

## Counts

- 18 issues `holds`
- 2 issues `no longer holds`
- 0 issues `cannot tell`
- 0 issues `met by a run`
- 20 issues `a reader's observation`
- 0 issues `work`
- 6 issues `a wrong result`
- 4 issues `time`
- 10 issues `nothing a user meets`

## Entries

### Issue 3760

Verdict:
`holds`.
Evidence:
`doc/decision/font-subsetting.md:182` still opens a raw `<table>` element in the section
`### Output sizes after migration (2026-05-12)` at line 180,
with rows such as `doc/decision/font-subsetting.md:193` reading `<td>inter.woff2</td>`
through `doc/decision/font-subsetting.md:217` reading `</table>`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The table renders correctly and only breaks rule `MD5`,
and misleads nobody.

### Issue 3761

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/track_entries.rs:258` documents
`fn supporting_line_for(display_path, supporting_line)`,
`:290` documents `fn row_for(row, current_index, supporting_line)`,
`:315` documents `fn entry_for(item, current_index, supporting_line)`,
and `:346` documents `pub fn track_list_entries(folder, current_index_in_library, supporting_line)`,
while the real signatures at `:270`,
`:299`,
`:325` and `:358` each take `measures: &HashMap<String, TrackMeasure>`,
and the pseudocode at `:267`,
`:297`,
`:323` and `:354` repeats the omission.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following the documented signature calls a function that does not exist and misses
the measure lookup the code passes down.

### Issue 3762

Verdict:
`holds`.
Evidence:
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-compose.md:479` reads `1. Split repos:`
and `:521` reads `10. Every Android assemble prints ...`,
with every marker padded by one space instead of the four-column field rule `MD2` requires.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The marker padding is a Markdown style rule and misleads nobody.

### Issue 3763

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/track_measure.rs:180` still gives the pseudocode
`const measureFromDuration = (secs: number | null): TrackMeasure => ({ durationSecs: secs, ... })`,
while the Rust at `:184` reads `duration_secs: duration_secs.and_then(valid_duration)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A port written from the pseudocode keeps zero and non-finite lengths the Rust drops.

### Issue 3764

Verdict:
`no longer holds`.
Evidence:
commit `9bd54516b0` regenerated repository and homepage metadata in every `package.json`,
so `package/const/core/package.json:32` now reads `"url": "https://github.com/Aquaticats/Monochromatic.git"`,
and a search of
`package/**/package.json` on `origin/main` finds zero files with the no-s org and 227 with `Aquaticats`;
older `doc/planning/depot-complete-coverage-manifest.json` and `doc/audit/` evidence JSON still
quote the historical no-s addresses.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The package metadata now names the live org,
so nothing awaits a reader here.

### Issue 3765

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/truepeak.rs:54` and `:55` document the import as
`default_policy, resolve_decision, resolve_full_scan` and call them "the two resolvers" at `:60`,
but the real import at `:71` through `:79` pulls `probe_inputs_from_file` and `resolve_decision_for`,
and the pseudocode at `:68` repeats `resolveDecision`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader importing the documented `resolve_decision` gets the non-bucket resolver and silently
loses the provenance behaviour.

### Issue 3767

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/ui_files_tests.rs:35` still says `scratch_dir` makes the folder
"under the system temp directory",
while `:43` builds it from `crate::test_scratch::scratch_root().join(...)`,
and `package/music-player/desktop-app/src/test_scratch.rs:11` through `:15` says that root is in the build directory,
"never the system temporary directory".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The documented location is a path that is not there,
so a reader hunting fixtures under `/tmp` finds nothing.

### Issue 3768

Verdict:
`holds`.
Evidence:
`package/rss/app/TODO.index.md:41` still opens a raw `<table>` with `<td>**Critical**</td>` at `:52`,
and `package/rss/app/TODO.configuration.md:14` opens a raw
`<table>` whose `<tbody>` starts at `:23` with ``<td>`FETCH_INTERVAL_MS`</td>`` at `:25`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Both are TODO documents whose HTML tables break rule `MD5` and mislead nobody.

### Issue 3769

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/ui_menu_model_tests.rs:46` names the test
`every_row_but_the_shuffle_row_shows_its_shortcut_on_windows_and_linux`,
while the assertion at `:52` through `:55` expects `vec!["Enter", "", "", "Ctrl+Shift+E", "Ctrl+Shift+C", "Delete"]`,
leaving both the shuffle row and the details row empty.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The menu behaviour is right and only the test's name undercounts the exceptions,
so no user meets it.

### Issue 3775

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/README.md:14` still links `dprint.md#bug-4-learning-rusts-canonical-compact-html-conflicts-with-repository-formatting-policy`
while `doc/troubleshooting/dprint.md:298` is headed
`## Bug 4: Learning Rust HTML conflicts with repository formatting policy`;
the Quick Links entries at `README.md:439`,
`:445`,
`:451`,
`:455`,
`:457`,
`:459`,
`:467`,
`:471` and `:473` all still point at anchors that none of today's target headings produce,
for example `:439` to `testing.md#duplicate-describe-blocks-causing-missing-or-misattributed-test-output` against
`doc/troubleshooting/testing.md:9` ``## Bug 1: Duplicate `describe` names at the same scope produce ambiguous error chains``.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Every stale anchor jumps the reader to the file top,
so the reader must search the file for the section.

### Issue 3777

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/dprint-exec.md:247` links
`oxlint.md#bug-1-type-aware-resolves-the-wrong-tsconfigjson-from-monorepo-root`,
while `doc/troubleshooting/oxlint.md:8` is headed
``## Bug 1: `--type-aware` resolves the wrong `tsconfig.json` from monorepo root``,
whose anchor keeps the two leading hyphens of the rule name.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The link lands at the file top,
so the reader must search for the section.

### Issue 3778

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/config.ts:135` still gives the example
`const config = loadRunConfig({ appDir: '/work/app', home: '<a path under the home folder>', overrides: {}, },);`,
while the parameter type at `:144` through `:149` declares
`readonly defaultCompositorPath: string` as a required property.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the example gets a type error for the missing required property.

### Issue 3779

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/narrow-session.ts:3` still says "Its checks cover the picker,
Escape,
and the Settings editor page",
while `:425` calls `await checkNarrowClickThrough({` at the end of the session.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader scanning the module doc misses the click-through check and must read the code to find it.

### Issue 3781

Verdict:
`no longer holds`.
Evidence:
commit `1d8fad71b3` replaced em dashes in the troubleshooting documents,
and `doc/troubleshooting/pi-extensions-pi-tui-rename.md:294` now reads
``### Harness: failing scenario (no `@mariozechner/pi-tui` present)``,
and `:325` reads ``### Harness: passing scenarios``;
a search for the em-dash character in that file finds none.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The dash rule violations are gone,
so nothing awaits a reader here.

### Issue 3783

Verdict:
`holds`.
Evidence:
The Title Case headings remain today,
for example `doc/troubleshooting/performance.md:1` `# Performance Troubleshooting & Optimizations`,
`doc/troubleshooting/typescript.md:73` `## Type Predicate Assignment Errors`,
`doc/troubleshooting/README.md:41` `### [Dependencies & Package Management](dependencies.md)`,
`doc/troubleshooting/dependencies.md:561` `## Package Management Warnings`,
`doc/troubleshooting/aws-cloudfront-mirror.md:1208` `#### Chain CloudFront through Fastly`
and `doc/troubleshooting/podman-non-tty-short-name-resolution.md:352` `### Bypass Podman for SingleFile`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Heading capitalisation is a style rule `MD6` and misleads nobody.

### Issue 3784

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/control.ts:4` and `:5` still enumerate the commands as `key ctrl press`,
`type hello`,
`click 10 20 left`,
`screenshot file`,
`move 2 2` and `quit`,
while `package/music-player/desktop-e2e/src/dialog-session.ts:209` sends
`await session.send('windows',);` and `package/nested-wayland-session/cli/src/window_list.rs:64`
formats `index=N app-id=... title=... focused=true|false` records.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting the summary misses the `windows` command and must search the code for it.

### Issue 3785

Verdict:
`holds`.
Evidence:
Bold-label bullets remain,
for example `doc/troubleshooting/fearless-simd-1-0-narrow-avx512-gate.md:73` `- **Version and provenance:**`,
`doc/troubleshooting/mutation-test-rsync-cache-churn.md:149` `- **Upstream fault:**`
and `doc/troubleshooting/toml-eslint-parser-default-version.md:113` `- **Upstream fault:**`,
each with the label on the bullet rather than a heading and prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The bullet layout is a Markdown structure rule `MD6` and misleads nobody.

### Issue 3789

Verdict:
`holds`.
Evidence:
The ALL CAPS prose remains at,
for example,
`doc/troubleshooting/synthetic-request-body-size-cap.md:166` `NEVER BEFORE IT.`,
`doc/troubleshooting/translation-repair-unread-signals-recorded-outcomes-without-causes-the-four-walls.md:309`
`THE INVARIANT THE FIX MUST NOT BREAK,`,
`doc/troubleshooting/dsh-session-unknown-event-type-refusal.md:79`
``so every `Session.append` event is a REQUIRED event.``,
`doc/runbook/translation-repair-corpus-pass.md:393` `ALWAYS KILL AND RELAUNCH,`,
`doc/runbook/translation-repair-corpus-pass-checks-after-the-run-exits.md:55` `A RUN ALWAYS SHIPS (the owner,`
and `doc/runbook/ios-iphone-x-voiceover-sweep.md:221` `MUST:`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Capitalised emphasis breaks rule `WR3` and misleads nobody.

### Issue 3791

Verdict:
`holds`.
Evidence:
The cited `doc/troubleshooting/README.md` lists at lines 524 through 527 are now padded,
but the unpadded form still stands in other `doc/troubleshooting` documents:
a search for `^[ ]*[0-9]+\. [^ ]` on `origin/main` under `doc/troubleshooting/*.md` finds 755 lines,
for example `doc/troubleshooting/a-cgroup-gives-its-files-up-one-at-a-time-before-its-directory-goes.md:139`
`1. Every file answers.` and `:143` `2. The directory is gone before the first read.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Marker padding is a Markdown style rule `MD2` and misleads nobody.

### Issue 3792

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-e2e/src/states-library.ts:62` still describes
"one folder of two one-second tracks that share a prefix",
while `:59` sets
`const FOLDER_TRACK_SECONDS = 3;` and both folder tracks at `:89` and `:97` write `seconds: FOLDER_TRACK_SECONDS`;
the three loose files at `:104`,
`:111` and `:118` are the `seconds: 1` ones.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader sizing waits or title expectations from the doc assumes one-second folder tracks where
the fixture writes three-second tracks.
