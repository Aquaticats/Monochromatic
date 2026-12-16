# Round 077 of 098: documentation issue verdicts

This file records the verdict,
evidence,
real-run status and loss class for the twenty open documentation issues of round 077 of 098,
read against `origin/main` at commit `6a0914b24b`.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

19 issues hold,
1 issue no longer holds,
and 0 issues cannot tell.

## Entries

### Issue 5155

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepCoordinator.kt:149`
still reads `*     onFlush = { PeakCacheStore.flush(ctx) },`.
The two callers pass an empty lambda:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepService.kt:200`
and `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakSweepWorker.kt:287`
both read `onFlush = { },`,
and no file in the tree defines `PeakCacheStore`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who copies the example writes a call to a type the package does not define,
so it cannot compile.

### Issue 5156

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PeakMeasurer.kt:4`
still reads ``// Why:      Keeps `measureTrackPeak` in the same package as the shared sweep code that calls it``,
and lines 111,
121 and 122 still name `NativeBridge.nativeMeasureTruePeak`,
`measureTrackPeak` and `measureTruePeakBlocking`.
The file declares only `warmTrack` at line 244 and `warmTrackBlocking` at line 270.
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/NativeBridge.kt:26`
and line 233 still name `nativeMeasureTruePeak`,
although its `external` declarations contain no such function.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the notes writes calls to declarations the package does not ship,
and the descriptor open attributed to `measureTruePeakBlocking` is in `warmTrackBlocking`.

### Issue 5157

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/androidTest/kotlin/dev/monochromatic/musicplayer/PeakSweepWorkerTest.kt:6`
still says the sweep remembers each peak in a shared cache file named `peaks.json`,
and line 9 still says it decodes through `android.media.MediaCodec`.
Line 345 of the same file says the decision cache now lives in Rust and there is no Kotlin cache.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the summary looks for a `peaks.json` cache and a MediaCodec decode path,
both of which are not there and which the test does not exercise.

### Issue 5158

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SafTreeSource.kt:244`
still reads ``//           (not a `List`), so we precompute the three columns once: the document``.
The `PROJECTION` array at line 261 lists five columns,
adding `Document.COLUMN_SIZE,` at line 291 and `Document.COLUMN_LAST_MODIFIED,` at line 292.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must read the array and the signature helper to learn what the two extra columns do,
because the note's count says they are not part of the projection.

### Issue 5159

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/LibraryRoot.kt:402`
still has the What block for `clear` above the KDoc and body of `warmUp` at lines 413 and 414,
while `clear` at lines 418 to 422 keeps only the placeholder KDoc.
`package/music-player/android-app/app/src/debug/kotlin/dev/monochromatic/musicplayer/ProductionScreenActivity.kt:726`
still has the What block for `sampleSearchPage` above the block for `sampleFirstRunActions` at line 733
and its function at line 743,
while `sampleSearchPage` at lines 892 to 894 carries only a one-line KDoc.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of `clear`,
`warmUp`,
`sampleSearchPage` or `sampleFirstRunActions` must look past a block
that describes another declaration to find the right explanation.

### Issue 5160

Verdict:
`holds`.
Evidence:
`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/SearchPage.kt:456` still reads
``// What:     `import androidx.compose.runtime.mutableStateOf` holds the field value, selection included.``.
Line 466 imports `androidx.compose.runtime.rememberUpdatedState`,
no line imports `mutableStateOf`,
and the field state is a `TextFieldState` with a note and import at lines 299 and 306.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader tracing the field state is sent to an import the file does not have
and may conclude the selection is still held by a string.

### Issue 5166

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/session.rs:252`
still reads ``/// `load_auto_play_on_select` reads the Auto-play on select setting;``
with line 253 `/// on when the file has none.`,
and lines 256 and 257 say a session file written before the setting existed must keep loading,
`with the setting off`.
`package/music-player/desktop-app/src/session_record.rs:134` and line 152 initialize `auto_play_on_select: true,`,
and `session_tests.rs:143` tests that it is on by default.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader cannot tell what an old file yields and must check the record defaults or tests
to learn that the setting loads on.

### Issue 5167

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/peak_swap.rs:97`
still reads ``// What:     `#[derive(Clone, Copy, Debug)]` auto-generates cheap copying and debug``
and line 98 says `Copy` is valid because both fields are plain numbers,
while line 107 has `#[derive(Clone, Debug)]` only.
The struct has four fields,
including `path: PathBuf` at line 140 and `decision: Decision` at line 147.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the comment and copies a result or assumes a two-number payload
writes code the type does not allow.

### Issue 5168

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/main.rs:287` still reads the doc line naming
``#[cfg(test)] #[path = "ui_binding_tests.rs"] mod ui_binding_tests;`` and the headless UI regression tests,
but no `mod ui_binding_tests` declaration or `ui_binding_tests.rs` file exists.
The block runs into the `use std::path::PathBuf;` doc at line 303 above the import at line 322.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader is told of a test module and file that are not there and that are not compiled,
while a plain import carries two pages of test documentation.

### Issue 5169

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/main.rs:892`
still reads ``// What:     `ui_led_rows::apply(&app);` derives measured cap row membership.``,
line 901 reads `// Derive every runtime LED pigment through OKLCH coordinates.`,
and line 903 reads `// Register settings persistence.`.
No call follows those comments before `let launcher = Launcher::new();` at line 915,
and no `ui_led_rows` module or file exists.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the comments looks for a `ui_led_rows` module and two setup calls that are not there,
so the documented setup does not exist.

### Issue 5170

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/queue.rs:134` still reads
`///  the load-order indices of the tracks playback walks right now (the current page for Off/WithinPage,`,
line 185 still reads ``///  `0` and unused for `Off`.``,
and lines 875 and 878 still describe behaviour in terms of `Off`.
`package/music-player/desktop-app/src/command.rs:83` declares the four current variants:
`Repeat`,
`InOrder`,
`ShufflePage` and `ShuffleAll`.
The count has fallen from seventeen mentions to four lines,
but retired mode names remain in the file.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who greps for `Off` or `WithinPage` finds no such variant
and must search the current enum for the right names.

### Issue 5174

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/settings_layout.rs:23`
still declares `pub const LIST_SPLIT_RATIO: f32 = 0.3636;`,
with its doc naming it the stock Settings `config_activity_embed_split_ratio`.
`package/music-player/desktop-app/src/settings_layout_tests.rs:22`
still reads `// The stock panes measure 0.3632 of the window;`
and adds that the list gets `LIST_SPLIT_RATIO` of it,
rounded to a pixel,
and the test at lines 24 to 28 compares against `LIST_SPLIT_RATIO` itself.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader checking where `0.3636` comes from must measure the stock panes or search the decision,
because the two comments disagree and the test cannot tell the values apart.

### Issue 5177

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/sweep_report.rs:30`
still writes the summary as `pub enum SweepReport { Measures { .. }, Progress { .. } }`,
while the enum at line 42 also declares `Unreadable` at line 63 and `RefreshDone` at line 70.
Line 137 lists eight field names for `SweepJob` while the struct at line 147 has eleven,
with `listed` at line 175,
`announce` at line 179 and `refresh_id` at line 182 omitted from the summary.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who trusts the summary misses the unreadable-file report,
the refresh completion,
the listed-only rule and the announce and refresh handshake the type carries.

### Issue 5179

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/truepeak.rs:19`
still reads `//!  See ../../../doc/handover/music-player-truepeak-core-integration.md.`.
From `package/music-player/desktop-app/src` three parent steps reach `package/`,
where `package/doc/handover/music-player-truepeak-core-integration.md` does not exist;
the document is at `doc/handover/music-player-truepeak-core-integration.md` at the repository root.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who follows the relative path lands on a document path that is not there.

### Issue 5180

Verdict:
`holds`.
Evidence:
Commit `5f23be8332` split `ui_screen.rs` and moved the functions into `ui_screen_update.rs`.
`package/music-player/desktop-app/src/ui_screen_update.rs:269` still has the What and Why block for
`set_now_playing` directly above the block for `reset_position` at line 275 and `fn reset_position` at line 281,
so `reset_position` still carries two blocks.
`set_now_playing` now has a second,
correct block at line 290 and its declaration at line 304,
but the misplaced block the issue names remains.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader searching for `set_now_playing`'s contract lands on `reset_position`
and must sort the two blocks to find which function each describes.

### Issue 5186

Verdict:
`no longer holds`.
Evidence:
Commit `4729cf796f` added the missing block.
`package/music-player/desktop-app/src/ui_overlays_model.rs:164` now reads `/// What:`,
line 165 reads
``/// `pub struct FeedbackRow { id, text, kind, action_label }` is one feedback message as the window shows it.``,
and the block gives the Why at lines 166 to 168 above the derive at line 174 and `pub struct FeedbackRow` at line 175.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The missing block was a documentation rule break that misled nobody,
and it is now present.

### Issue 5190

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/ui_files_tests.rs:35`
still reads ``/// `scratch_dir` makes an empty disposable folder under the system temp directory.``,
while line 43 builds the folder from `crate::test_scratch::scratch_root().join(format!(`.
`package/music-player/desktop-app/src/test_scratch.rs:1` says the fixtures are placed in the build directory
so no test writes under `/tmp`,
and line 15 says never the system temporary directory.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for leftover fixtures goes to the system temporary directory
and must read `scratch_dir` and `test_scratch` to find they are in the build directory.

### Issue 5192

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/track_entries_tests.rs:91` and line 101 still read
``// What:     `#[test]` marks the next function as a test case.``.
The same placeholder sentence appears 25 times in the file,
each time as the What of a different test case.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A sentence true of every test breaks the documentation rule but misleads nobody,
because the Why and the function name still state what each case checks.

### Issue 5193

Verdict:
`holds`.
Evidence:
The handler moved with commit `0414163ac9` to
`package/music-player/desktop-app/src/ui_keys_settings_and_search_actions.rs:97`,
which matches `Route::Player | Route::TemplateEditor` and at line 98 warns
`"Back was classified on a page that has no Back target"`.
The editor page does have a Back target:
`package/music-player/desktop-app/src/ui_focus_ring_pages_tests.rs:161` rings `TemplateEditor::back-stop`,
and `editor_back` is wired to Escape at line 103 of the handler file.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader who sees the warning on the editor page looks for a missing control
and must trace the editor page's focus ring and callbacks to find that the target and `editor_back` exist.

### Issue 5198

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/ui/preview/menu_preview.slint:1`
still reads ``// Preview windows for the track menu with the seven D7 actions for `Another Xronixle`.``,
and line 5 still reads `// Seven actions in Android order.`.
Each of the four preview windows lists six menu rows,
from `Play` at line 21 to `Move to trash` at line 26 in the first window.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader trusting the header counts six rows and must check the action enum and the other windows
to learn whether a seventh action is missing.
