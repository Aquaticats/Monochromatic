This file records the verdict,
evidence,
real-run status and user-cost class for the 20 `documentation` review issues of round 043 of 098,
read against the repository tree at `origin/main`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- 20 `holds`
- 0 `no longer holds`
- 0 `cannot tell`

Total: 20.

## Entries

### Issue 3729

Verdict:
`holds`.
Evidence:
`package/caught-value/core/README.md:10-12` still promises diagnostic text through `Symbol.toPrimitive`,
`toString`,
or `valueOf`,
and `package/caught-value/core/mise.toml:36` still runs only `caught-value-text.unit.test.ts` and `caught-value-stack.unit.test.ts`.
Those two suites define only `toString` at `package/test-harness/core/src/caught-value-text.unit.test.ts:51` and `package/test-harness/core/src/caught-value-stack.unit.test.ts:52`;
neither mentions `Symbol.toPrimitive` or `valueOf`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The documented conversion paths work today through `String(value)`,
and no run has observed a regression;
only future coverage is missing.

### Issue 3730

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/scale_library_tests.rs:386` still reads `type SyntheticLibrary = { artists: number; names: string[]; paths: string[]; tracks: Track[] };` in the TSDoc pseudocode.
The struct at `:388-395` declares only `artists` and `names`,
`:404` defines `paths` as a method,
and the file has no `tracks` member.
The module header at `:5` still says `build_library` makes the relative names and absolute paths,
which the later `paths` method does instead.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who ports the documented type gets nonexistent `paths` and `tracks` fields,
so the instruction yields the wrong data shape.

### Issue 3733

Verdict:
`holds`.
Evidence:
The 22 prose lines with the two-hyphen separator are still present:
`doc/audit/resharp-fuzz-2026-06-11/README.md:45`,
`:51`,
`:94`,
`:195`,
`:379`;
`bug-07-default-vs-hardened-findall-differ.md:11`;
`bug-08-ismatch-findall-inconsistent.md:11`;
`bug-11-ldfa-reverse-forward-null-mismatch.md:171`,
`:174`,
`:177`;
and `dotnet-adjudication.md:53`,
`:57`,
`:60`,
`:64`,
`:68`,
`:80`,
`:87`,
`:90`,
`:92`,
`:107`,
`:121`,
`:123`.
For example,
`doc/audit/resharp-fuzz-2026-06-11/dotnet-adjudication.md:53` still reads `bug-05 -- CRASHES.`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The two-hyphen mark is punctuation style forbidden by rule `WR2`,
and it changes no fact or instruction.

### Issue 3734

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/scale_tests.rs:157-158` still says `screen_state` builds the state `with every track measured`,
and `:183-186` still caps `measured_count` in debug builds at `all_paths.len().min(200_000)`
while release builds use `all_paths.len()`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the comment expects a million measures in the debug state
and reaches a wrong conclusion about the measured map's size.

### Issue 3735

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bug-06-compile-cliff-analysis.md:83-84` still splits `rust-regex 1.` from `x (byte-level UTF-8,` across two lines,
and `:96-97` still splits `- .` from `NET RegexOptions.NonBacktracking (SRM lineage):`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The hard wraps break rule `MD8` and insert visible gaps in two product names,
but they state no false fact and mislead nobody about the engines.

### Issue 3736

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/scan_stream_tests.rs:2` still says each case walks a throwaway tree under `the system temp directory`,
while both builders at `:16` and `:224` join `crate::test_scratch::scratch_root()`.
`package/music-player/desktop-app/src/test_scratch.rs:1-2` says that root sits in the build directory
so no test writes under `/tmp`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader chasing leftover scan fixtures searches the system temporary directory instead of the build directory
and must repeat the search in the right place.

### Issue 3739

Verdict:
`holds`.
Evidence:
`doc/audit/resharp-fuzz-2026-06-11/bench-compile-vs-match.md` still uses bold-label bullets and bold-led paragraphs,
for example `:177` `- **Fresh process per compile measurement** (5 invocations each).`,
`:210` `- **Count parity** as a correctness check on every match cell:`,
`:384` `**The cold cliff saturates**`,
and `:683` `- **Engine choice is invisible at scan time behind the literal prefilter**`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The bold labels break rule `MD6` layout only,
and the same facts remain readable without misleading anyone.

### Issue 3740

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/search_index_batch.rs:95` still documents
`fn push_word_start_keys(norm: &str, local: u32, firsts: &mut Vec<char>, pairs: &mut Vec<(char, char)>, ...)`.
The real function at `:102-105` is `word_start_keys` and takes only `norm`,
`firsts` and `pairs`;
the caller at `:218-224` adds `local_id` itself when pushing into `by_first` and `by_pair`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
Code written to the documented name and parameter list fails to resolve or compile,
which costs more than the grep search the stale name also causes.

### Issue 3742

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/search_index_rank.rs:18` still shows `.slice(0, 501)` in the module pseudocode.
`package/music-player/desktop-app/src/search_results.rs:41` sets `SEARCH_RESULT_LIMIT: usize = 500`,
`package/music-player/desktop-app/src/search_index_query.rs:402` calls `select_best(self, candidates, SEARCH_RESULT_LIMIT)`,
`:409` sets `truncated: total > SEARCH_RESULT_LIMIT`,
and `package/music-player/desktop-app/src/search_index_top.rs:52` sets `TRACK_KEEP: usize = 500`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A port of the pseudocode keeps 501 rows instead of 500
and disagrees with the real truncation and truncated-flag boundary.

### Issue 3744

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/search_matcher.rs:262` still shows `searchTerms` using `.split(/\s+/)`,
while `:267` splits on `is_regex_whitespace`.
The function at `:171` and `:173-175` accepts only the six ASCII characters space,
tab,
newline,
vertical tab,
form feed and carriage return,
and the module doc at `:25` says query splitting uses that ASCII set.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A TypeScript port of the pseudocode splits on non-ASCII spaces such as U+2028
that the app keeps inside a term,
so it returns different matches and highlight positions.

### Issue 3746

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/search_page_model.rs:427` still lists only `result`,
`current_track_index` and `is_playing`,
and the pseudocode at `:435` still takes `(r, idx, playing)`.
The real function at `:437-442` takes a fourth parameter,
`auto_play_on_select: bool`,
and `:447-451` uses it to choose between the play and select labels for a non-current track.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader ports the three-argument function and loses the documented auto-play label branch,
so the port returns the wrong action text.

### Issue 3748

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/search_results_oracle.rs:115` still gives `parentContextFor` as
`path.includes("/") ? path.slice(0, path.lastIndexOf("/")) : null`.
The implementation at `:117-124` returns `None` whenever the parent is empty,
so a root path such as `/Track.flac` yields `None` rather than the empty string the pseudocode returns.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A port stores an empty-string parent for a root-level track,
so its absent-parent check fails and its output disagrees with the index answer.

### Issue 3750

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/search_service.rs:405` still says `drop` stops the worker and waits for it,
and `:409` calls `self.shutdown()`.
`shutdown` at `:378-381` says it stops the worker,
the warmer and the streamer and waits for all three,
and `:390-398` sends `Stop` to all three and joins every handle.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the Drop doc gets a wrong model of which threads stop and how long dropping blocks,
which can change their cleanup reasoning.

### Issue 3751

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/sweep_report.rs:30` still sketches `SweepReport` as `Measures` and `Progress`,
and `:39` still gives a two-kind TypeScript union.
The enum at `:42-76` has four variants:
`Measures`,
`Progress`,
`Unreadable` at `:64`,
and `RefreshDone` at `:71`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who ports the two-variant type drops the unreadable report and the refresh-done handshake
and writes a match that is not exhaustive against the real enum.

### Issue 3752

Verdict:
`holds`.
Evidence:
The wrong `Aquaticat` org links remain at `doc/decision/remove-stylelint.md:101`,
`doc/decision/rust-dependency-catalog.md:6`,
`:152`,
`:154`,
`:155`,
`doc/decision/test-all-equal-matcher.md:120`,
and `doc/decision/toml-edit-ci-scope.md:165-166`.
For example,
`doc/decision/remove-stylelint.md:101` reads `[issue]: https://github.com/Aquaticat/Monochromatic/issues/587`,
and no move note stands beside it.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The link names an org that does not match the remote,
so a reader following it does not reach the named issue without finding the current org.

### Issue 3753

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/sweep_report.rs:137` still lists eight fields for `SweepJob`,
and the pseudocode at `:145` omits `gate` as well.
The struct at `:147-182` has eleven fields,
including `gate` at `:161`,
`listed` at `:175`,
`announce` at `:179` and `refresh_id` at `:182`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader of the doc alone misses the changed-files mode,
the peek announcements and the refresh handshake,
so a port or match over the job has the wrong shape.

### Issue 3754

Verdict:
`holds`.
Evidence:
The seven vet reports still contain em-dashes and en-dashes in prose,
with the same total of 44 matching lines:
`vet-compose-mp.md` 5,
`vet-android-e2e.md` 1,
`vet-compose.md` 1,
`vet-kotlinx-fuzz.md` 11,
`vet-slint-rust.md` 19,
`vet-slint-testing.md` 4 and `vet-tauri.md` 3.
For example,
`doc/decision/ios-iphone-x-vet-report/vet-compose-mp.md:465` reads `framework { isStatic = true } — confirmed);`,
and `doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-kotlinx-fuzz.md:75` reads
`- kotlinx.fuzz.engine/.../KFuzzEngine.kt:6-36 — clean engine SPI`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The dashes are punctuation style forbidden by rule `WR2`,
and the surrounding statements remain accurate and clear.

### Issue 3755

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/template_format_tests.rs:187` still says
`A bare letter is always a time part, and only text between apostrophes is kept as written.`
The test at `:194-195` still asserts `format_seconds(275.0, "m min")` equals `"4 4in"`,
keeping the bare unknown letters `i` and `n` as written.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the universal Why line predicts the wrong output for a format containing an unknown bare letter.

### Issue 3756

Verdict:
`holds`.
Evidence:
The listed decision docs still use single-asterisk italics in prose,
for example `doc/decision/ios-iphone-x-vet-report/vet-onsen.md:341` `*macOS*`,
`doc/decision/kotlin-android-kopia-pcloud-vet-report/vet-kotlinx-fuzz.md:137` `*user's*`,
`doc/decision/pi-context-management.md:179` `*manage*`,
and `doc/decision/prefer-readonly-result-provenance.md:53` `*during*`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The italics break the bold-only emphasis rule `WR3`
and do not alter any meaning or mislead a reader.

### Issue 3757

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/theme_roles_declaration.rs:307` still says
`Pure white, not tinted: its chroma is 0, so the accent leaves it white.`,
above `on_primary: accent(1.0, 0.0, 0.0)` at `:308`.
`package/music-player/desktop-app/src/theme_roles.rs:360` still computes accent chroma as
`(spec.chroma * terms.scale).max(terms.accent_chroma_floor)`,
`package/music-player/desktop-app/src/theme_roles_derivation.rs:135-138` sets that floor to
`gray_tint_ceiling(&spec)` unless the root is completely neutral,
and `theme_roles_declaration.rs:323` gives the light scheme a gray ceiling of 0.0193.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the comment adds another white accent below lightness 1.0 and gets a tinted color,
because the white outcome depends on gamut clipping and not on the chroma being 0.
