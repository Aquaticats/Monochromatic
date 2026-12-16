Note 2026-12-15T19:44:05-05:00:
`package/hall-monitor/daemon` is now `package-paused/hall-monitor/daemon`
(paused 2026-11-16).

This file records the verdicts,
evidence,
real-run status,
and lost-while-it-stays class for the 20 open `documentation` issues of round 075 of 098,
read against today's `origin/main` tree at commit `6a0914b24b`.
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 4987

Verdict:
`holds`.
Evidence:
`package/file-manager/app/src/model.rs:175-189` documents `close_column` as "the \"close column\" bulk gesture" and says "bulk-close is required early",
and `model.rs:191-205` documents `close_right_of` with "one gesture clears the tail".
`git grep` finds calls only in `package/file-manager/app/src/model_tests.rs:141` and `:152`,
while `package/file-manager/app/src/strip.rs:347` wires only per-pane `close_pane`,
and `package/file-manager/variant-electron/src/strip.ts:6-7` says both bulk gestures are not ported.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Users must close accumulated panes one at a time because no key,
gesture,
or menu reaches either documented bulk method.

### Issue 5004

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-qt/README.md:27` now reads "Builds against the system Qt6 (6.11.1)."
and `package/file-manager/variant-qt/mise.toml:2` reads "# builds against the system Qt6 (6.11.1),
whose -devel packages (qt6-qtbase-devel,".
The issue's own probe reported host `qmake6 -query QT_VERSION` as 6.11.2 and built the package against it;
a probe today reports `6.12.1`.
Real run:
`met by a run`.
Lost while it stays:
`time`.
The present-tense statements name a Qt version the host does not have,
so a reader must check the installed toolchain to learn the version actually used.

### Issue 5010

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-gtk-sticky/src/strip.rs:103-104` declares `generation: Cell<u64>` and `:216-219` says `next_generation` exists because "newer reads supersede stale snapshots";
`package/file-manager/app/src/types.rs:97` says "the generation lets a newer read supersede a stale snapshot".
Yet `strip.rs:374-375` passes the counter to the synchronous read and consumes the snapshot at once,
and `git grep` for `.generation` finds only writes plus the test assertion in `package/file-manager/app/src/fs_tests.rs:71`,
no comparison.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The docs promise a supersession mechanism no code performs,
so a reader trusting it builds on a check that does not exist.

### Issue 5014

Verdict:
`holds`.
Evidence:
`package/file-manager/variant-gtk-sticky/README.md:36-37` reads "Up/Down move the list selection inside the focused pane;"
and "Enter (or a single click) opens the selected entry".
`doc/troubleshooting/gtk4-listview-keyboard-activation.md:82-83` says "Selection and focus are independent;
arrow keys move focus into and between rows".
`package/file-manager/variant-gtk-sticky/src/pane.rs:130-141` creates a `SingleSelection` and calls `scroll_to` with `FOCUS | SELECT`,
and no code reads the selection to choose what to activate.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README's interaction instruction describes selection-driven activation that the code and its troubleshooting write-up reject.

### Issue 5021

Verdict:
`holds`.
Evidence:
`package/hall-monitor/daemon/src/infra/notification.ts:20` documents `@param summary - LLM-generated analysis summary shown in the notification body`.
`package/hall-monitor/daemon/src/cycle.ts:128` assigns `const result = await analyze(sets,)` and `:155` passes the whole value as `await sendNotification(result,)`.
`package/hall-monitor/daemon/src/analyze.ts:36-39` requires the response to describe each capture,
state reasoning,
and end with "FINAL LINE must be exactly:
VERDICT:
PRODUCTIVE or VERDICT:
UNPRODUCTIVE".
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The user must search a multi-paragraph notification full of capture description for the verdict line the notification exists to convey.

### Issue 5023

Verdict:
`no longer holds`.
Evidence:
commit `ea7bc2122e` removed the contradictory two-line comment and the inline interval loop from `package/hall-monitor/daemon/src/index.ts` and moved the wait to `package/hall-monitor/daemon/src/daemon-loop.ts`.
Today `index.ts:160-164` calls `runDaemonLoop` with `intervalMs: INTERVAL_MS` from `index.ts:35`,
and `daemon-loop.ts:87-116` builds the timer from `ms` with no such note;
`git grep` finds no "tight spin" or "Not needed because" text.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The contradictory comment is gone,
so nothing stands and nobody is misled.

### Issue 5029

Verdict:
`holds`.
Evidence:
`package/ide/app/src/language/toolchain/parse.rs:40-45` documents that the pinned shape is "checked in full:
the exposure directory leads `pathDirs` and every linked binary of `bins` sits in it".
The body at `:61-69` checks only that `exposureDir` is non-empty and relative,
`:76-80` checks only that each `bins` value is a string,
and `:81-98` filters `pathDirs` for absolute existing directories without tying any member to the others.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc promises a whole-shape check the body never makes,
so a caller trusting it accepts mismatched directories for the confined PATH.

### Issue 5036

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/language.rs:309-310` says dropping the worker "stops every server and waits up to about a second",
and `close` at `:319-326` drops the worker and joins its thread.
`package/ide/app/src/language/worker.rs:119` sets `SHUTDOWN_GRACE` to one second and `:129` sets `REAP_GRACE` to two seconds,
waited at `:421` and `:598`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The stated bound omits the reap wait,
so a reader who sees a close take two or three seconds must investigate a hang that is behaving as designed.

### Issue 5038

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/minimap/picture.rs:43-44` says "A frame period of a display at 50 Hz or more is shorter than this wait,
so the picture is drawn by a frame of the scroll before the wait ends."
and `:50` sets `FRAME_WAIT` to `Duration::from_millis(20)`;
at 50 Hz the frame period is exactly 20 ms,
not shorter.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment's boundary claim is false at 50 Hz,
so a reader relying on it expects a scroll frame the wait does not guarantee.

### Issue 5039

Verdict:
`holds`.
Evidence:
`package/ide/app/src/minimap/geometry.rs:81-83` says "CodeGlance Pro's `MIN_VIEWPORT_HEIGHT` is 20 (below it the box has square corners);
it sets no floor,
so a box over a 50,000 line text would be a fraction of a pixel and disappear."
and `:89` declares `pub const MIN_BOX: f32 = 20.0;`,
which `geometry.rs:209` applies as a floor with `.max(MIN_BOX)`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The explanation contradicts itself about whether 20 is a floor,
so a reader must search the computation and upstream meaning to recover why the constant exists.

### Issue 5040

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/wrap_annotation_tests.rs:223-225` describes a test's presses and hover and ends mid-clause on "hover treats the block as over no character,"
directly above helper `row_of_line` at `:228`,
whose own sentence follows at `:226-227`.
The test at `:251` keeps only the fragment "and the line below keeps its rows."
at `:249`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The test's description is split onto a helper and a subjectless fragment,
so a reader must read the bodies to learn what the helper and test do.

### Issue 5041

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/tile_stack_tests.rs:89-92` says "Black text,
red selected text:
the two inks differ,
so every selected glyph run is clipped."
directly above the title-rows sentence at `:93-95` and `const TITLE_ROWS: usize = 32;` at `:96`,
while `const RED_SELECTED: CodeColors` at `:98` has no doc block of its own.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The two descriptions sit in one TSDoc block above the constants and mislead nobody about behaviour.

### Issue 5042

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/tall_selection_tests.rs:9-10` reads "as tall as the texture it cost about 36,700 slots per row on a tile 1113 by 8160 pixels,
and from 58 selected rows on the tile came out blank (all texels zero)."
with no subject for the first clause and the 58-row threshold worded backwards;
the fixed buffer of 2,097,152 slots holds 57 rows of that cost,
and the 58th passes it.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader must re-derive the slot arithmetic to recover why the test selects 100 rows.

### Issue 5060

Verdict:
`holds`.
Evidence:
`package/ide/app/tests/syntax_support/mod.rs:50-54` comments that `SCOPES.iter().position(|name| ...)` scans the list with a closure and that `.expect("...")` extracts the index.
The body at `:62-69` instead declares `let mut found_index = None;`,
walks `SCOPES.iter().enumerate()`,
sets it,
breaks,
and expects afterwards.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The comment describes an equivalent expression while the code uses a manual loop,
so it breaks the description rule without changing any result.

### Issue 5064

Verdict:
`holds`.
Evidence:
`package/ide/app/tests/runtime_cli.rs:3` reads `/// Capture the real helper's output without invoking a shell or a GUI.`
and sits directly on the use item at `:4`,
`use std::process::Command;`,
below the module doc at `:1`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
A TSDoc sentence on a use item is misplaced documentation that misstates no behaviour.

### Issue 5068

Verdict:
`holds`.
Evidence:
`package/ide/app/bin/inspect-find-reference.ts:22` declares `interface FindRow { name: string; found: boolean }`,
which `:23` uses for `results: FindRow[]`,
while `:76` pushes `{ ...item, found, selected: selection.toString(), startUtf16: selection.anchorOffset, endUtf16: selection.focusOffset }`;
the only assertions at `:88-89` read `found`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The declared output type omits the fields the script records,
so a reader sees an incomplete record and an assertion on offsets fails to type-check.

### Issue 5069

Verdict:
`holds`.
Evidence:
`package/ide/app/bin/inspect-watch-limit.ts:221` says "The longest backoff step after one minute under the limit is 32 s;
an expansion change would retry at once."
and `:222` waits 70,000 ms.
`package/ide/app/src/change_watch/limit.rs:31` sets `LONGEST_LIMIT_RETRY` to `Duration::from_secs(64)`,
which `:78` caps the doubling wait at,
so a minute under the limit can leave a 64 s wait.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment states half the real backoff cap,
so a reader shortening the wait on its word makes the control flaky.

### Issue 5079

Verdict:
`holds`.
Evidence:
`package/ide/app/src/bin/ide-scripted-lsp/script.rs:93-95` documents `Step` as "What the server does with one inlay-hint or pull-diagnostics request"
and `:251-253` documents `pull_steps` as "What each pull-diagnostics request gets".
`package/ide/app/src/bin/ide-scripted-lsp/server/requests.rs:104-119` returns only for `Step::Silent` and sends the same full one-item result for every other step,
while `inlay.rs:104-136` applies all variants to hints.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A test scripting `empty`,
`hold`,
`modified` or `failed` for a pull silently receives the full result instead of the response it asked for.

### Issue 5080

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:146` says "They are the first two of the 56 px line-number gutter."
and `:149` says "Source text and selection rectangles start at `W+57`."
The same document at `:3162` says a file of fewer than 1000 lines gets a 58 px gutter,
and `package/ide/app/ui/app.slint:288-298` computes `gutter-width` as `6px + mark-advance + mark-gap + number-width + number-gap` with at least three digits.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The divider and source-origin figures are two pixels narrower than the gutter the document measures and the markup computes,
so a reader or test author derives the wrong text origin.

### Issue 5081

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:1791` says "`a_view_inside_the_answered_lines_sends_no_request` and five more tests in `src/native/language/hint_skip_tests.rs`".
That file has seven skip and coverage tests at `:272`,
`:292`,
`:320`,
`:350`,
`:369`,
`:391` and `:408`,
plus the press test at `:459`,
eight `#[test]` functions in all;
the sentence counts six while seven cover the skip rules.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The stated test count is short,
so a reader auditing that rule by name is given the wrong size of its suite.
