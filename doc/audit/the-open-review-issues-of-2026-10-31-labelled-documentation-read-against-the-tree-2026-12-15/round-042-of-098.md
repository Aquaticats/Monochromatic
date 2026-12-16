# Round 042 of 098, open documentation review issues read against the tree of 2026-12-15

This file records the reading of 20 open issues labelled `documentation` from round 042 of 098,
each checked against the tree at `origin/main` (`1f7097afb2`,
2026-12-15).
It is unapproved and non-final.
A Pi run on the project's writer wrote it and nobody has checked it.
Each issue was read from the exported issue text of 2026-12-15;
no issue in this round carries comments,
so no `gh` call was made.
The named paths,
lines and symbols were read at `origin/main` with `git show` and `git grep`.
The run changed nothing in the repository and posted nothing to GitHub.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 3699

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/licenses_tests.rs:41` still carries the Why comment:
"Slint,
symphonia and twox-hash are compiled into every desktop binary.",
while line 47 still reads:
`for name in ["\nslint ", "\nsymphonia ", "\ntwox-hash ", "\nturso_core "] {`.
`package/music-player/desktop-app/Cargo.toml` lists no `turso_core` dependency;
its comments at lines 99 to 135 say Turso reaches the tree transitively through `truepeak-core`.
The issue's cited lines 34 and 40 moved to 41 and 47.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The loop on line 47 lists all four names beside the comment,
so a reader sees the asserted set and no command or path is wrong.

### Issue 3701

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/measure_tests.rs:31-32` still reads:
"`fn temp_cache(tag: &str) -> PathBuf`.
A fresh throwaway cache-file path."
and "Point the cache at disposable state,
never the real config dir.",
directly above the `sweep_job` doc block at lines 33 to 38 and `fn sweep_job` at line 39;
`fn temp_cache` stands at line 58 with no header block of its own,
only an inline comment at line 65.
The issue's cited lines 24 and 25 moved to 31 and 32.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The block is stranded layout;
the `sweep_job` doc block at lines 33 to 38 names its own function,
and no command or path is wrong.

### Issue 3705

Verdict:
`holds`.
Evidence:
The outer `paginate` pseudocode at `package/music-player/desktop-app/src/pagination.rs:435-443` still keys
a `Map` by a template string of group and label,
builds that key at line 439,
and returns at line 442 with `key.split(" ")[1]` as the label.
The Rust at lines 446 to 495 keys the map by `(group, sort_key(&label), label)`,
and line 531 maps `((_group, _key, label), entries)` to a page with no split.
The issue's cited lines 466 and 472 moved to 436 and 442.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader implementing the outer pseudocode sorts by raw label,
restoring the case-order bug line 34 avoids,
and truncates a folder label such as "My Music" at its first space.

### Issue 3707

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/peak_swap.rs:97-99` still says the attribute is
`#[derive(Clone, Copy, Debug)]` and that `Copy` is valid because both fields are plain numbers.
Line 107 is `#[derive(Clone, Debug)]`,
and lines 120 to 160 declare four fields (`generation`,
`path: PathBuf`,
`decision`,
`gain`);
line 111 still says the struct carries "the generation that was current when the worker spawned
plus the measured gain".
Line 590 still reads:
`if let Some(gain) = measure_and_store_gain(&path, &cache, fingerprint) { ... }`,
line 599 binds `Some(decision)`,
and lines 610 to 615 send `PeakGainResult { generation, gain: decision.gain, path, decision }`.
Line 687 still reads "`Some(decision.gain)`.
The decision already carries the gain.",
line 693 returns `decision.gain`,
and line 695 returns `Some(decision)`.
The issue's cited lines 95,
96,
105,
611,
620,
621,
709 and 717 moved to the lines above.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader copying the documented shapes writes a `Copy` or gain-only result
that misses the decision and path the row display reads.

### Issue 3709

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/peak_swap_tests.rs:153-154` still read
"`#[test]` marks the next function as a unit test."
and "The test runner discovers and runs it.",
directly above the `wait_until_ready` header at lines 155 to 157 and `fn wait_until_ready` at line 158,
which carries no `#[test]` attribute;
the same two lines stand correctly above `cached_track_gain` at line 109.
The issue's cited lines 137 and 138 moved to 153 and 154.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The stranded comment is layout;
the helper's own header at lines 155 to 157 names it,
and no command or path is wrong.

### Issue 3711

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/peak_swap_tests.rs:46-47` still reads
"Join a formatted filename" and "under the system temp directory.",
above line 49 `crate::test_scratch::scratch_root().join(format!(...))`;
`package/music-player/desktop-app/src/measure_tests.rs:65` still reads:
"build the path under the system temp dir.
Tail -> return.",
above line 67 `crate::test_scratch::scratch_root().join(format!(...))`;
`package/music-player/desktop-app/src/test_scratch.rs:1-2` and line 15 place the scratch root in the build directory,
never the system temporary directory.
The issue's cited lines 36,
37 and 51 moved to 46,
47 and 65.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comments name a directory that holds no fixture,
so a reader chasing leftover test state looks where the file is not.

### Issue 3713

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/peakcache_handle.rs:151` still reads
"Start the actor on the standard `peaks.db` location and return a handle.",
and line 224 still reads:
"Controller tests that never exercise the cache must not open or create the real `peaks.db`;".
`package/music-player/desktop-app/src/peakcache.rs:301` returns `Some(dir.join("decisions.db"))`.
The Gotcha paragraph the issue cites at `peakcache.rs:291` moved;
lines 285 to 298 now describe `decisions.db` as the file name.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The handle docs name a cache file that does not exist,
so a reader looking for the on-disk cache searches for `peaks.db` and misses `decisions.db`.

### Issue 3714

Verdict:
`holds`.
Evidence:
`doc/agent/triage-labels.md:6-41` still holds an HTML `<table>` with `<thead>`,
`<tbody>`,
`<tr>` and `<td>` rows for the five labels,
and line 44 still reads "use the corresponding label string from this table.".
Rule `MD5` at `AGENTS.md:1888-1889` reads "No tables (pipe or HTML);
use headings or lists.".
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The table renders for a reader and states the five labels accurately;
only rule `MD5` is broken.

### Issue 3715

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/peakcache_tests.rs:63-64` still reads
"A fresh throwaway path under the system temp dir,
tagged with pid + nanoseconds + `suffix`.",
while line 76 joins `crate::test_scratch::scratch_root()`;
`package/music-player/desktop-app/src/test_scratch.rs:1-2` places that root in the build directory.
The issue's cited lines 48 and 49 moved to 63 and 64.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comment names a directory that holds no fixture,
so a reader chasing leftover fingerprint fixtures looks where the file is not.

### Issue 3716

Verdict:
`no longer holds`.
Evidence:
Commit `8c1c7dca932668fc138bdfa116a27ebd01218740` ("docs(agent):
domain docs name where accepted decisions live") rewrote the page.
`doc/agent/domain.md:7-9` now reads:
"This repo intentionally does **not** maintain `CONTEXT.md`,
`CONTEXT-MAP.md`,
or new `doc/adr/` records.";
line 13 names
"the one early record that predates that practice stays at `doc/adr/0001-module-test-suite-primitive.md`",
and lines 25 to 28 ban creating "new `doc/adr/` records" while pointing accepted decisions to `doc/decision/`.
The issue's cited lines 7,
8,
9,
20,
21 and 22 moved to the text above.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The page now names the one tracked ADR and directs new decisions to `doc/decision/`,
so the document and the tree agree.

### Issue 3717

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/playback.rs:276` still reads:
"a directory expands to every file under it,",
and line 373 still reads "and return every file under it,".
Line 398 delegates `collect_dir_files` to `crate::scan_stream::scan_streaming`,
and `package/music-player/desktop-app/src/scan_stream.rs:236` keeps a path only when `is_audio_file(&path)` holds.
The issue's cited lines 290,
390 and 122 moved to 276,
373 and 236.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader told a folder expands to every file expects cover art,
a playlist or a text file to be queued
and finds them dropped.

### Issue 3719

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/playback.rs:133-136` still shows the `isAudioFile` pseudocode
with no AppleDouble test,
ending at line 135 `return AUDIO_EXTENSIONS.includes(ext);`.
The prose at line 122 says "True when the path's filename is not an AppleDouble sidecar
and its extension is in `AUDIO_EXTENSIONS`",
and line 148 runs `if is_apple_double_sidecar(path) { return false; }` first.
The issue's cited lines 132 and 148 moved to 122 and 148.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The pseudocode returns true for `._song.mp3` where the function returns false,
so a reader implementing from it admits sidecars.

### Issue 3721

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/playback_clock.rs:405` still reads
"Clear the drain flag once the track-end handoff was taken.",
and line 413 still shows `finishDrain(): void { this.draining = false; }`,
while `finish_drain` at lines 415 to 418 sets `self.drained_since = None;` at line 416
before `self.draining = false;`.
The issue's cited lines 359,
366 and 369 moved to 405,
413 and 416.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader reimplementing from the pseudocode drops the hold reset
and reopens a path where a later drain treats its hold as already elapsed.

### Issue 3722

Verdict:
`holds`.
Evidence:
`.agents/skills/project-code-review/PHILOSOPHY.md:86-90` still says
`The description is intentionally terse: "Review code."`,
that `code-review` is the skill name,
and that users invoke it via `/code-review`.
`.agents/skills/project-code-review/SKILL.md:2-3` reads
`name: project-code-review` and `description: Review code according to project standards`.
The issue's cited lines 93,
94,
96,
97 and 98 moved to lines 86 to 90.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader following `PHILOSOPHY.md` invokes `/code-review`,
a command that does not resolve,
and is told the skill's name and description are other than they are.

### Issue 3723

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/playback_tests.rs:26-27` still reads
"make and return a fresh throwaway directory under the system temp dir.",
and line 37 still reads "Build the path:
system temp dir + a name carrying the process",
while line 41 joins `crate::test_scratch::scratch_root()`;
`package/music-player/desktop-app/src/test_scratch.rs:1-2` places that root in the build directory.
The issue's cited lines 24 and 34 moved to 26,
27 and 37.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The comments name a directory that holds no fixture,
so a reader chasing leftover expand fixtures looks where the file is not.

### Issue 3724

Verdict:
`holds`.
Evidence:
`.agents/skills/android-emulator/SKILL.md:13-19` holds the `EMW` block with no blank line,
before the sentence "Launch fails:"
at line 18 and "stop and report the error."
at line 19,
so the block reads as one rule of 213 grapheme clusters and 34 words.
Rule `RLM` at `AGENTS.md:19-24` caps a rule at 50 words and 200 Unicode grapheme clusters,
both inclusive.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The block says the headful launch rule and its failure handling clearly;
only the length rule `RLM` is broken.

### Issue 3725

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/player_content.rs:80` still reads "The builder takes eight values,",
and the pseudocode type at lines 85 to 86 lists eight fields and no `measures`,
while line 111 declares `pub measures: HashMap<String, TrackMeasure>`
and line 190 passes `&input.measures` to `track_list_entries`.
The issue's cited lines 69,
75,
99 and 170 moved to 80,
85 to 86,
111 and 190.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader porting the documented contract drops `measures`
and the duration and peak columns the row display draws from it.

### Issue 3726

Verdict:
`holds`.
Evidence:
`.agents/skills/dum-dum-non-ts/SKILL.md` still carries the em-dash character in prose outside code fences:
line 48 reads "### Rule 1 — Simplest possible constructs",
line 93 reads "### Rule 2 — Comments on every concept-introducing line",
and line 289 reads "Two or three lines is fine — exhaustively name every symbol on the line".
The issue's cited lines 52,
104 and 361 moved to 48,
93 and 302;
`git grep` finds 22 such lines in the file.
Rule `WR2` at `AGENTS.md:1810-1813` bans em-dashes in prose.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The headings and sentences read the same with the dash;
the text only breaks rule `WR2`.

### Issue 3727

Verdict:
`holds`.
Evidence:
Prose still uses the ASCII ` -- ` substitute in all four files:
`.agents/skills/project-code-review/SKILL.md:246` reads
"- No `const x = function() {}` -- use a function declaration instead";
`.agents/skills/project-code-review/PHILOSOPHY.md:11` reads
"Background context fades as conversation length grows -- the agent remembers that rules exist";
`.agents/skills/source-audited-report/SKILL.md:219` reads:
"- No tables -- use nested headings or lists";
`.agents/skills/testing-practices/SKILL.md:128` reads
"- `describe` returns a promise -- use `await describe(...)` at the top level".
The issue's cited lines 226 and 131 moved to 219 and 128;
rule `WR2` at `AGENTS.md:1813` bans ASCII substitutes for em-dashes.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
Every sentence reads the same with the dash substitute;
the text only breaks rule `WR2`.

### Issue 3728

Verdict:
`holds`.
Evidence:
`package/music-player/desktop-app/src/refresh_test_support.rs:30` still reads
"`TempTree` is a unique folder under the system temporary directory
that is removed when it drops.",
while line 50 joins `crate::test_scratch::scratch_root()`;
line 130 still reads:
"true when this machine's temporary folder treats `a` and `A` as one name".
`package/music-player/desktop-app/src/test_scratch.rs:1-2` places that root in the build directory.
The issue's cited lines 10,
23 and 68 moved to 30,
50 and 130.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The doc and the case probe name the system temporary folder
that holds no fixture and whose filesystem is not the one the fixtures live on.
