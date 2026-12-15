# Review of round 076 of 098: the open `documentation` issues, their verdict and their loss class

This file holds the verdict,
the evidence,
how a real run met the state,
and the loss class of the 20 open `documentation` issues of round 076 of 098,
read against `origin/main` at commit `6a0914b24b` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer pool wrote it,
and nobody has checked it.
The issue text is the export of 2026-12-15 at `round-076-of-098.md`;
no issue was changed or posted to.

## Counts

- `holds`:
  20
- `no longer holds`:
  0
- `cannot tell`:
  0

## Entries

### Issue 5082

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:4964` still reads "The library tests in `change_watch/reconcile_tests.rs` drive the watch limit with a fake kernel",
and `package/ide/app/README.md:4970`,
`:4975` and `:4978` name `change_watch/server_watch_tests.rs`,
`change_watch/server_scan_tests.rs` and `language/watched_files_tests.rs` without the `src/` prefix.
The heading "Change-watching checks" at `package/ide/app/README.md:4934` and the lines that follow it state no base folder for those paths,
while `package/ide/app/README.md:4936` names `tests/change_watch.rs` with its directory.
The four library tests live only under `package/ide/app/src/change_watch/` and `package/ide/app/src/language/`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who opens any of the four paths from the package root finds no file,
and the brief counts a path that is not there as a wrong result.

### Issue 5083

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:4730` reads "ripgrep lists files in 1549 folders,",
a count given with no date,
commit or measured session,
and `package/ide/app/README.md:4731` calls it
"the count the IDE would watch for a server with the repository as its project.".
`package/ide/app/src/search_process.rs:59` still holds the `RIPGREP_SETTINGS` line with `'--no-config'` that the count comes from.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The sentence states a count of this repository's folders as current where the issue measured 1837 on 2026-10-31,
so a reader who sizes a watch budget from it uses a wrong number.

### Issue 5090

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core` still holds 1,277 occurrences of
"In TS you'd write (pseudocode)" across 88 files,
for example `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/DisplayPath.kt:12`
and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/FeedbackQueue.kt:5`.
`.agents/skills/dum-dum-non-ts/SKILL.md` still requires the block above every concept-introducing line,
and no package convention or lint rule limits it.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The blocks duplicate the compiled Kotlin line by line,
the issue cites no block that is stale or contradicts its code,
and the rule they break misleads nobody about the app's behaviour.

### Issue 5108

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerContent.kt:244` to `:247` documents
`creaseWidthPx`,
`tabletopBandPx` and `onDeckHeight` on `playerContent`,
and `:308` and `:378` document `onDeckHeight` on `coverLayout` and `unfoldedLayout`,
so `model`,
`pickerOpen`,
`actions` and `modifier` of `playerContent` (`:251`) carry no `@param`.
`widthDp` of `isCoverLayout` (`:228`),
`model`,
`pickerOpen`,
`actions` and `dark` of `coverLayout` (`:311`),
`model`,
`actions`,
`canvas` and `creaseWidthPx` of `unfoldedLayout` (`:381`),
`color` of `seamLine` (`:441`),
and `dark` of `canvasColor` (`:460`) and `seamColor` (`:476`) carry no `@param`,
and the file holds no `@returns`.
Nothing at `unfoldedLayout` states the unit of `creaseWidthPx` or that `pickerOpen` is ignored there;
the `core/SettingsPaneSplit.kt` KDoc the issue cites still states the unit on its own `@param creaseWidthPx`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must read the body of each of those functions to learn what its parameters mean and in which unit the crease is passed.

### Issue 5120

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/core/FolderIndexTest.kt:166` reads
"`@Test fun rootLevelTracksGoToUnfiledLast()` checks the Unfiled entry" above `fun rootLevelTracksGoToTheirLetterEntriesLast` at `:175`,
and `:210` names `noUnfiledEntryWhenNoTrackSitsAtRoot` above `noLetterEntryWhenNoTrackSitsAtRoot` at `:219`.
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/core/FolderRailTest.kt:310`
names `accentedLeadingLetterKeepsItsOwnCellAsTheJsModelDoes`,
and `:318` reads "Verifies an accented leading letter gets its own cell and ties keep first-seen order"
above `accentedLeadingLetterSharesItsBaseLetterCell` at `:320`,
whose assertion at `:323` expects `listOf("O")`.
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/core/SearchResultsTest.kt:244`
names `unfiledTracksAreSearchedByTitle` above the case
`looseTracksAreSearchedByTitleAndShowTheirLetterFolder` at `:253`,
and `:295` names `unfiledGroupIsNotAFolderResult` above `letterFolderOfLooseTracksIsNotAFolderResult` at `:305`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The `FolderRailTest` What line,
Why line and KDoc state a folding rule that the case's own assertion contradicts,
so a reader who trusts the text believes the rail keeps an accented leading letter in a cell of its own.

### Issue 5125

Verdict:
`holds`.
Evidence:
159 tracked `.kt` files sit under `package/music-player/android-app/app/src/test/kotlin`,
and 122 of them carry "In TS you'd write (pseudocode)" while 37 do not.
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/SessionStoreAutoPlayTest.kt:1`
still starts at `package`,
and its sibling `SessionStoreTemplateTest.kt:1` still opens with the What,
Why and pseudocode block.
`.agents/skills/dum-dum-non-ts/SKILL.md` states no exemption for test files.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Two documentation conventions for identical test code are a style difference that misleads no reader about the app's behaviour.

### Issue 5126

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/TrackMenuPopupModelTest.kt:198` still reads
"Confirms the seven actions each have a different glyph name."
The enum at `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/core/TrackMenuAction.kt:47` to `:97`
declares six entries,
and the same test file says six at `:122` ("Confirms each of the six actions maps to its named glyph.")
and lists six flags at `:50`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who trusts the KDoc searches the menu for a seventh action that does not exist and must recount the entries to learn the real breadth of the check.

### Issue 5127

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/test/kotlin/dev/monochromatic/musicplayer/core/SearchMatcherTest.kt:392` still declares
`fun highlightCountsSurrogatePairsAsOneCodePoint()`,
and its What line at `:383` repeats the name,
while the Why line at `:384` reads "The range must count UTF-16 units,
so a two-unit character shifts the offset by two",
the KDoc at `:390` says the highlight shifts by two UTF-16 units,
and the assertion at `:393` expects `SearchHighlight(3, 6)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The test name states the opposite of what its assertion pins,
so a reader who trusts the name believes the app counts code points where the shipped rule counts UTF-16 units.

### Issue 5135

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/rust/src/service.rs:327` still reads "`write_tx: UnboundedSender<Write>`."
and the field line at `:336` is `write_tx: UnboundedSender<Mutation>,`,
while the pseudocode at `:334` says `writeTx: Sender<Write>;` and the class block at `:312` says `writeTx: Sender<Write>`.
The `Write` header at `:174` reads "`struct Write { fingerprint: u64, decision: Decision }`."
while the struct at `:184` also carries `applied: Option<oneshot::Sender<()>>` at `:219`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who plans from the doc block expects a separate `Write` queue and no write acknowledgement,
while removals share the queue and a write can be acknowledged through `applied`.

### Issue 5136

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/rust/Cargo.toml:44` still reads
"# `audio` feature is off by default and pulls api-level-26 (the app targets 35)."
`package/music-player/android-app/app/build.gradle.kts:88` now reads `targetSdk = 37`,
and the comment at `:67` states the same target as the owner's Pixel 6 level.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The note states a platform level two behind the build file that owns it,
so a reader checking whether the audio feature's API floor still fits reads a wrong target level.

### Issue 5137

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/kotlin-rust-boundary.md:4` still says
"SUPERSEDED on 2026-06-21 by `../PROPOSAL.shared-core.md`.",
and `package/music-player/android-app/kotlin-rust-boundary.md:106` reads "Measured inventory from the source tree,".
Its list still says "35 files under `app/src/main/kotlin`."
at `:110`,
"11 files under `app/src/test/kotlin`."
at `:112`,
"3 files under `app/src/androidTest/kotlin`."
at `:114` and "9 files under `rust/src`."
at `:116`,
all undated.
The tree at `origin/main` holds 166 `.kt` files under `app/src/main/kotlin`,
159 under `app/src/test/kotlin`,
7 under `app/src/androidTest/kotlin` and 16 files under `rust/src`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who wants the current file counts must recount the tree,
because the historical figures are four to five times below it and carry no date or commit.

### Issue 5143

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/CONTEXT.md:27` and `:28` still define track identity as
"A content URI (a SAF document URI or a MediaStore item URI),"
and "not a filesystem path.",
while `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/Track.kt:21` lists
"`content://media/...` URI,
a SAF document URI,
or a bare filesystem path" and
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/TrackTags.kt:49`
still branches on `if (uri.startsWith("/")) {`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The glossary of record rules out a form that the track type's field summary and the tag reader both accept,
so a reader gets one of the two rules wrong.

### Issue 5144

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/CONTEXT.md:35` and `:36` still define Live Updating as
"a re-scan on app foreground and at launch,"
and "not a real-time watcher.".
`package/music-player/android-app/README.md:951` still reads
"The system library follows a `ContentObserver` on the MediaStore audio collection,",
with `:952` adding that a folder-grant library is read again when the app returns to the front and both go through one debounced rescan.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The glossary's entry omits the MediaStore observer trigger that the README documents,
so a reader who takes the glossary as the rule concludes that no change notification is involved.

### Issue 5145

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/CONTEXT.md:48` still reads "it is resolved to the ON_RESUME re-scan above,",
a relative position that names no section or entry heading.
The Live Updating entry it means stands at `package/music-player/android-app/CONTEXT.md:33`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The pointer names the entry that does stand next in the file today,
so the wording departs from rule `WR5` and misleads nobody.

### Issue 5146

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/AnalysisNotification.kt:154` still reads
"/** Framework media icon,
because the app ships no drawable resources of its own.
*/".
The package tracks four drawables under `package/music-player/android-app/app/src/main/res/drawable/`,
including `ic_stat_analysis.xml`,
and `AnalysisNotification.kt:114` sets `.setSmallIcon(R.drawable.ic_stat_analysis)`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated reason names a fact about the tree that the repository contradicts in the same file,
so a reader who trusts it believes the app ships no drawables and cannot tell why a shipped action icon was not used.

### Issue 5147

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/DECISION.peak-sweep-parallelism.md:47` still ends the memoization list with "`PeakCacheStore.kt`).",
and no note gives the current owner or a move date.
No file named `PeakCacheStore.kt` is tracked;
the cache now lives in `package/music-player/android-app/rust/src/peak_cache.rs`,
as `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweep.kt:262`
records ("The cache moved into Rust").
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The record sends a reader to a file that is not in the tree,
and the brief counts a path that is not there as a wrong result.

### Issue 5151

Verdict:
`holds`.
Evidence:
353 KDoc blocks under `package/music-player/android-app/app/src/main/kotlin` still read
"Defines ... for this music-player component",
followed by "the TypeScript-oriented notes above explain its source and use."
For example `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/MainActivity.kt:731`,
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerController.kt:176`
and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/RustEngine.kt:265`.
Each restates the member's name and points at the notes by relative position,
which `WR5` bans.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The blocks restate each member's name,
break `WR5` and state nothing false about the code,
so nobody is misled.

### Issue 5152

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/HANDOVER.peak-sweep-optimization.md:17` reads
"the remaining gap needs the hot-versus-not-hot skip described below,",
`:34` reads "see below):",
`:38` reads "See the validation below.".
`:273` reads "`measure_windowed_peak`'s accuracy is covered by the full-library ffmpeg miss check above;".
The headings that hold those passages are "The lever to under 20 minutes:
skip non-hot tracks" at `:153`,
"Result" at `:20`,
and "Gotchas" at `:281`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Four pointers in a 300-line handover give a reader no heading to search by,
so finding the accuracy evidence means scanning the file for the named passage.

### Issue 5153

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/DECISION.peak-sweep-parallelism.md:30` still reads
"Update of 2026-10-13 (the decision above stands;",
a positional pointer to the "Decision" heading at `:17` that names no section.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The pointer names the section that stands next in the file today,
so the wording departs from rule `WR5` and misleads nobody.

### Issue 5154

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt:18` still reads
"already-measured track is a cheap `PeakCacheStore` hit that the next pass",
and `:36` reads "`PeakCacheStore`,
`LibrarySource`,
and `Track` are all siblings",
while no type named `PeakCacheStore` is tracked in that package.
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweep.kt:262`
records that the cache moved into Rust.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The header sends a reader to a class that is not in the tree for the skip check,
so a reader who trusts it looks in Kotlin for what lives in Rust.
