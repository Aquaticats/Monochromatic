# Round 064 of 098 documentation issues with classes

This file classifies the 20 open `documentation` issues of round 064 of 098
against the tree at `origin/main` `0a151b042b` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it,
and nobody has checked it.
Each verdict rests on the quoted text read with `git show`,
`git grep` and `git ls-tree` at `origin/main`.

## Counts

- `holds`:
  19
- `no longer holds`:
  0
- `cannot tell`:
  1

## Entries

### Issue 4470

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core/.cargo/mutants.toml:41` reads:
"the semantic newline flag the matcher reads is built separately at classes.rs:62.".
`package/forbidden-strings/core/src/dfa/classes.rs:62` reads:
"so the transition table can be `num_states * nclasses` wide instead of `* 256`.".
The build site stands at `package/forbidden-strings/core/src/dfa/classes.rs:184`:
`class_newline.push(b == b'\n');`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A maintainer verifying the mutation proof from the pointer lands on doc-comment prose
and must search the file for the real build site.

### Issue 4474

Verdict:
`cannot tell`.
Evidence:
The issue's finding is that "row 012's what-field" names this trigger:
`a bounded repeat of a class, linear in the bound`.
No tracked file at `origin/main` carries that wording,
so the row's text cannot be read in the tree.
The code constants it cites stand:
`package/forbidden-strings/core/src/parse/repeat.rs:76` reads:
`pub(crate) const REPEAT_CAP: usize = 1024;`.
Line 251 reads `if count > REPEAT_CAP {`.
`package/forbidden-strings/core/src/group.rs:90` reads:
`const GROUP_DFA_CAP: usize = 6_000;`.
`package/forbidden-strings/core/src/build.rs:148` reads:
`const ENGINE_DFA_CAP: usize = 20_000;`.
What is missing is the review row that holds the what-field and its wording.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The offending wording lives in an external review row and no repository document states the trigger.

### Issue 4475

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.bench/README.md:13` and `:14` still read:
"Both engines compile the same secret-detection pattern set (chosen from the dialect overlap,"
and "so no intersection or complement).".
`package/forbidden-strings/core.bench/src/main.rs:8` reads:
"then feeds our scanner the `&`/`~` versions and `regex` the complement-stripped versions and".
`package/forbidden-strings/cli/data/builtin-rules.txt:856` still holds:
`/(?:BUILD_[0-9]{6})&~(BUILD_000000)/`.
`package/forbidden-strings/core.bench/src/rules.rs:42` loads `[BUILTIN_RULES, APPEND]`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The README says the raced set has no intersection or complement while the bench feeds `&`/`~`
rules to one engine and complement-stripped operands to the other,
so a reader trusting it gets a wrong account of the benchmark.

### Issue 4477

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.bench/src/corpus.rs:53` reads:
"the same walk the scanner uses,".
`package/forbidden-strings/core.bench/Cargo.toml:40` reads:
"# corpus is the exact file set that scanner would process (honors `.gitignore`,".
`package/forbidden-strings/cli/src/walk.rs:318` reads:
`// What:     Union with paths read from this working tree's own Git`,
and line 319 reads:
``//           index via `gix-index` to recover tracked files the walker``.
`corpus.rs:60` to `:70` calls only `WalkBuilder` with no index union.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader trusting the manifest and module doc believes the bench corpus equals the scanner's file set,
while tracked-but-ignored files silently stay outside the bench corpus.

### Issue 4481

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/core.fuzz/mise.toml:55` reads:
`// only to the first dir), committed seeds/<target> second. Explicit corpus`.
Line 59 reads:
``mkdirSync(`seeds/${target}`, { recursive: true })``.
Line 74 reads:
`# the first dir), committed seeds/<target> second. Both dirs are created up front`.
`.gitignore:299` reads:
`# Fuzzing scratch corpora; committed seeds live in tracked seeds/<target>/ siblings`.
`git ls-tree -r --name-only origin/main -- package/forbidden-strings/core.fuzz` lists no seed file,
while the mirror tracks 51 files under `package/forbidden-strings/cli.fuzz/seed/<target>/`
and `package/forbidden-strings/cli.fuzz/mise.toml:74` creates `seed/${target}`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader looking for the promised committed seeds under `core.fuzz/seeds` finds none
and must search the mirror package to learn that seeds live under the singular `seed/` path.

### Issue 4482

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli.fuzz/src/generators.rs:595` and `:596` read:
`/// Registers the generator unit tests (sidecar;`
and `///  the fuzz crate does not lint them).`.
`package/forbidden-strings/cli.fuzz/src/rules_list.rs:134` reads:
`// Registers the oracle's controls (sidecar, lint-exempt).`.
`package/forbidden-strings/cli.fuzz/mise.toml:32` runs:
`cargo clippy --release --all-targets -- --deny warnings`,
whose `--all-targets` includes the library with `cfg(test)`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The comments say the sidecar tests escape lint,
so a contributor must read the package's clippy task to learn that `--all-targets` lints them.

### Issue 4483

Verdict:
`holds`.
Evidence:
`package/forbidden-strings/cli.fuzz/tsconfig.json:4` reads:
`// The sidecar has no package.json of its own; its script imports the scanner's snapshot modules in ../cli/bin, so`.
A tracked `package/forbidden-strings/cli.fuzz/package.json:3` in the same directory reads:
`"name": "@monochromatic-dev/forbidden-strings-cli.fuzz",`,
and line 8 carries `"@monochromatic-dev/config-typescript": "workspace:*"`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader reasoning about the `rootDir` reason must read the manifest beside the config
to learn that the sidecar does have a `package.json` of its own.

### Issue 4599

Verdict:
`holds`.
Evidence:
`package/ide/app/Cargo.toml:63` still reads:
`# device (src/gpu_tile.rs, doc/planning/ide-vello-text.md design C).`,
with no note of the move.
No file `package/ide/app/src/gpu_tile.rs` exists.
`package/ide/app/src/native.rs:177` reads `mod gpu_tile;`,
and the module stands at `package/ide/app/src/native/gpu_tile.rs` with `src/native/gpu_tile/` siblings.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The manifest comment cites a source path that is not there,
so a reader following it finds nothing instead of the GPU text module.

### Issue 4600

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:3187` reads:
"Native code hands the window one number per materialized line (`State::line_marks`,"
and line 3188 reads "set in `rows::window::present`),".
`git grep line_marks origin/main -- package/ide/app` finds only that README line.
The real handover is `package/ide/app/src/native/rows/window.rs:81`:
`window.set_row_marks(ModelRc::from(Rc::clone(&placement.mark_model)));`,
backed by `package/ide/app/ui/app.slint:219` `in property <[int]> row-marks;`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader grepping for `line_marks` finds no symbol
and must rediscover the row-marks property and setter from scratch.

### Issue 4601

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:1783` reads:
"The first click at the bottom of `build.unit.test.ts` (window of 1080 by 1880 logical px)",
and line 3502 reads:
"(`build.unit.test.ts` in a window of 1080 by 1880 logical px:".
Both citations carry no path and no file of that name exists under `package/ide`.
The fixture lives at `package/css/cli/src/build.unit.test.ts`,
whose full path `doc/troubleshooting/typescript-7-inlay-hints-outside-the-requested-range.md:17` records.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
A reader of the IDE README alone cannot resolve the bare filename
and must search the repository for the fixture that carries the measurement.

### Issue 4602

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:3723` reads:
"The densest slice measured (the whole text selected and every line a match) renders completely at 1,024 rows and"
and line 3724 reads:
"blank at 2,048 (`src/native/minimap_dense_tests.rs`),".
`package/ide/app/src/native/minimap_dense_tests.rs:244` records:
"eight chunks (4096 rows) still drew every inked pixel and twelve (6144 rows) came out blank,",
and the positive control at line 247 takes the whole slice.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader budgeting Vello buffer sizes from the README expects blanks at four chunks
when the cited measurement has eight chunks rendering completely and twelve blank.

### Issue 4603

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:3897` reads:
"one render of four dense chunks is blank as the positive control,".
`package/ide/app/src/native/minimap_dense_tests.rs:247` defines:
`fn one_render_of_every_dense_chunk_comes_out_blank()`,
drawing `chunks.len()` chunks and its comment at line 244 records:
"eight chunks (4096 rows) still drew every inked pixel and twelve (6144 rows) came out blank,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader running the described four-chunk control finds it drawing ink while the real control is the whole slice,
so the test inventory in the README misstates what the guard does.

### Issue 4604

Verdict:
`holds`.
Evidence:
`package/ide/app/README.md:4263` to `:4265` read:
"in the measurement of 2026-10-25 an event waited a median of 110 to 120 ms for the thread"
"(`doc/troubleshooting/slint-flickable-wheel-jump-outruns-the-tile.md`,",
and:
`section "A press during a far wheel jump"),`.
The troubleshooting document's headings include "A hover request after a far wheel jump",
has no section named "A press during a far wheel jump",
and holds no 110 ms press-wait figure.
`doc/handover/slint-ide-0x.md:8361` and `:9491` record:
"so a press is handled a median of 110 to 121 ms after it was sent".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The citation points at a section that does not exist and rounds 121 ms to 120,
so a reader following it cannot find the evidence and reads a wrong upper figure.

### Issue 4606

Verdict:
`holds`.
Evidence:
`package/ide/app/mise.toml:1029` reads:
`arg "<project>" help="Disposable project directory below the system temporary directory"`,
and `package/ide/app/task.ts:1523` repeats the same text.
`package/ide/app/bin/inspect-cadence.ts:51` sets:
`const disposableRoot = join(homedir(), 'temp', 'agent');`.
Line 54 rejects anything else with:
`'The project must be a disposable directory below ' + disposableRoot`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A user following the printed usage passes a directory below `/tmp` and the driven script rejects it.

### Issue 4607

Verdict:
`holds`.
Evidence:
`package/ide/app/task.ts:1390` reads:
`// IDE_NATIVE_PROJECT and IDE_NATIVE_FILE open an existing disposable project instead of the generated fixture.`.
Line 1392 reads:
`// system temporary directory is still required, so a session never points real servers at a real project.`.
Line 1399 guards the value with:
`if (!project.startsWith(realpathSync(join(homedir(), 'temp', 'agent')) + sep))`
and throws naming `join(homedir(), 'temp', 'agent')`.
The original `package/ide/app/mise.toml:897` and its `tmpdir()` guard at line 904 agree with each other,
so only the `task.ts` comment is stale.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A developer following the comment supplies a directory below the system temporary directory
and the guard beneath it rejects that value.

### Issue 4608

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/frame_trace.rs:117` reads:
`// A window takes one event hook, so the wheel turns the window learns the end of an ease from come through it too.`,
above `window.window().on_winit_window_event` at line 120 and `wheel::note_event(&shared, event);` at line 122.
The reason still stands in `package/ide/app/src/native/wheel.rs:154` and `:155`:
`and gives the end of an ease to nobody;`
and `the event hook sees every turn,`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The garbled comment cannot be read as English,
so a reader must inspect the wheel module to recover why the wheel rides the window's one event hook.

### Issue 4609

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/language/surface.rs:202` reads:
`/// function popup(window, state, position: number, text: string, note: boolean, pointer: boolean): Shown`,
while the function at lines 204 to 210 takes five parameters ending in `flags: (bool, bool),`
and line 211 destructures `let (note, pointer) = flags;`.
Line 283 reads `/// function dismiss(window: AppWindow, shown: Shown): Shown`,
while the function at lines 285 to 289 takes a third parameter `reason: &str,`
and line 308 logs `reason`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader using the pseudocode as the call shape passes separate `note` and `pointer` arguments
or omits `reason`,
and neither call matches the function.

### Issue 4612

Verdict:
`holds`.
Evidence:
`package/ide/app/src/native/wrap_resize_tests.rs:976` reads:
"// At scale 3 the tile of 1,000 columns by 6,000 rows is about 70 MB,
past the bound and under the worker's limit.".
Its own dimensions give 1,000 times 6,000 times 4 bytes,
24 MB,
not 70 MB.
The test at lines 978 to 982 sets scale 3 and line 998 changes the width to 700,
where `package/ide/app/src/shaped_text/limit.rs:89` adds `RASTER_MARGIN` `24.0`,
so the raster has 2,172 columns rather than 1,000.
The test's own expectations still pass,
so only the comment's dimensions and byte total are wrong.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The wrong dimensions sit in an internal test comment whose assertions never read them
and no command or instruction changes.

### Issue 4613

Verdict:
`holds`.
Evidence:
The test moved at commit `c84648c902`.
It now stands at `package/ide/app/tests/minimap/bands_the_picture_keeps.rs:69`,
which reads:
`// A view 12,000 px tall: its track is 12,000 px, 15.6 bands of the text's 768 px at a sixth`.
Line 67 sets `let step = 768.0;` and line 73 asserts `free.len() > 20`,
while `package/ide/app/src/minimap/geometry.rs:351` says the bands are `step` logical pixels tall,
counted from the top of the text.
At the sixth scale the track shows 72,000 text pixels,
`93.75` bands of 768 px,
not `15.6`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The test assertions do not use the comment's figure and pass,
so only the comment's arithmetic is wrong.

### Issue 4614

Verdict:
`holds`.
Evidence:
`package/ide/app/src/runtime/embedded.rs:103` to `:105` read:
"`binary_search_by` halves the sorted list each step and returns",
"`Ok(index)` when found or `Err(insertion point)` when not;",
and "`.ok()` keeps only the index".
The body at lines 136 to 146 is a manual halving loop:
`while low < high` with `match files[middle].path.cmp(path)`,
and it never calls `binary_search_by` or `.ok()`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The doc names a standard-library call the body does not contain,
so a reader must inspect the loop to learn the actual implementation.
