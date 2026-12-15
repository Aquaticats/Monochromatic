# Round 054 of 098 documentation issues, dated 2026-12-15

This file records the verdicts on 20 open documentation issues of round 054 of 098,
read against the repository at `origin/main` on 2026-12-15.
It is unapproved and non-final:
a Pi run on the project's writer wrote it and nobody has checked it.

## Counts

- `holds`:
  19
- `no longer holds`:
  1
- `cannot tell`:
  0

## Entries

### Issue 4153

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/momoa-rust-unpaired-surrogate.md:134` still opens the verification scope
with `mise run test:momoa-surrogate:control` under `~/temp/agent`,
and lines 148,
175,
183,
240,
259 and 271 name `mise run fetch`,
`mise run test:safe-instrumented` and `mise run test:upstream`.
No tracked `mise.toml` at `origin/main` defines any of those tasks,
and the Reconstruct section at line 308 gives the container command shape
but not the task definitions.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The verification commands exist in no tracked manifest,
so a reader who runs them gets a task-not-found failure.

### Issue 4154

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/momoa-rust-unpaired-surrogate.md:355`,
`:379`,
`:408` and `:567` still cite `rust/src/parse.rs:326-348` for the `u` arm,
the conversion and the suggested fix location,
while the excerpt at line 554 shows `char::from_u32_unchecked` inside `rust/src/parse.rs:326-351`.
The new-issue draft at line 551 still cites `rust/src/readers.rs:91-113`
for the hexadecimal check.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The cited range omits the unsafe call at line 349,
so a reader following the citations gets the wrong code span.

### Issue 4155

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/morph-compact.md:27` reads "The morph-compact half is filed",
while line 384 is headed "Draft upstream issue (DO NOT FILE without revalidating the five constraints)",
line 446 reads "All five constraints hold."
and line 447 reads "The draft below is fileable;".
The only URL in the file is the plugin repository link at line 658,
and no section links a filed issue or walks the contribution-welcome constraint.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The opening paragraph states a filing that the artifact section marks unfiled,
so a reader relying on the record gets a wrong status.

### Issue 4156

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/morph-compact.md:444` calls the draft diff the full diff,
but the draft fence puts `-            "command":` at line 557 and line 568,
with the replacement text on an unprefixed continuation line.
The single-line copy at lines 612 and 621 keeps each command on one prefixed line,
so the draft hunk cannot apply as printed.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who copies the draft Suggested fix patch gets a hunk that cannot apply,
unlike the single-line copy at line 612.

### Issue 4160

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-android-mediastore-last-modified-column.md:110` reads
"`PlayerHost.kt:626` starts it at every process start".
In `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/PlayerHost.kt` at `origin/main`,
line 660 is the `pageMeasurePasses(` call inside `LaunchedEffect`,
and line 665 is the `read = { batch -> TrackMeasures.readMeasures(context, batch) }` binding.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The document credits the read binding with starting the pass,
so a reader following the citation looking for the caller gets an argument entry,
not the call at line 660.

### Issue 4161

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-android-mediastore-last-modified-column.md:315` to `325`
gives session 3 rows `928, 2,728, 0, 0, 0` against exceptions `941, 2,729, 0, 9, 0`,
so the fourth window has nine exceptions and zero rows.
Line 338 still reads
"The windows with 0 are the starts at which the pass had already finished before the 12-second mark,".
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The recited explanation says every zero-row window had a finished pass,
which the nine exceptions in a zero-row window contradict,
so a reader gets a wrong account of that window.

### Issue 4162

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-android-pauses-instead-of-ducking-for-notification-sounds.md`
has level-two headings at lines 3 (`Symptom`),
11,
30,
43,
70 (`Fix`) and 80 (`Not verified`),
with no Verification,
What does not work or Upstream filing decision section.
The Fix section at line 70 names no tradeoff for lowering the volume to a fifth,
rather than pausing.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The document misses required sections and a stated tradeoff,
which breaks the record-shape rule while its facts check out and nobody is misled.

### Issue 4163

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-desktop-text-looks-larger-than-android-at-the-same-size.md:1177`
to `1188` still says to write the five sizes as plain lengths,
at `ui/bars.slint:353` and `385`,
`ui/folders.slint:311`,
`320` and `333`,
and `ui/tracks.slint:379`,
adding that no `Theme` token carries them.
At `origin/main`,
`package/music-player/desktop-app/ui/text_size.slint:9` to `15` defines the four sizes
as `TextSize` properties,
and `ui/bars.slint:393`,
`ui/folders.slint:336` and `ui/tracks.slint:389` read `TextSize.pane-title`,
`TextSize.group-heading` and `TextSize.track-title`;
the cited layout lines carry no size value.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
A reader who edits the listed layout lines changes no size,
because the values now live in `ui/text_size.slint`,
so the recorded workaround gives a wrong result.

### Issue 4164

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-desktop-text-looks-larger-than-android-at-the-same-size.md:55`
cites `ui/theme.slint:142` to `147` for the sizes,
and lines 57 to 60 print only `body-large`,
`body-medium`,
`body-small` and `title-large` without an abridgement note.
At `origin/main`,
`package/music-player/desktop-app/ui/theme.slint:152` to `157` defines six tokens
including `title-medium` and `label-large` at lines 156 and 157,
and line 388 of the document compares the app's labels with `label-large`.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The excerpt silently omits two tokens from its cited range,
and a later sentence uses the dropped `label-large`,
so a reader must search the theme file for its definition.

### Issue 4165

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-linux-ci-prerequisites.md` has level-two headings at lines 3 (`Scope and evidence`),
12,
39,
67 and 107,
and no Symptom,
Root cause,
Verification,
Verified workarounds,
What does not work or Upstream filing decision section.
The symlink workaround at lines 31 to 33
and the forwarder workaround at lines 56 to 57 appear inside incident narratives,
and name no tradeoff.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The record carries four incident narratives without the required sections or tradeoffs,
a record-shape rule break whose facts check out and which misleads nobody.

### Issue 4166

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-linux-ci-prerequisites.md:25` and `:26`
state `hostEnv()` supplies `LIBCLANG_PATH: '/usr/lib64'`,
lines 50 and 51 attribute the nested winit default to `backend_select.rs`,
and line 55 attributes `E2E_COMPOSITOR` to `config.ts`,
each as a bare file name with no line number and no quoted excerpt.
Line 86 of the same document gives line numbers for two stack frames.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The three source claims name files without lines or excerpts,
so a reader must search each file to check the claims.

### Issue 4167

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-linux-ci-prerequisites.md:17` still cites bindgen `0.72.1` only as `lib.rs:616`,
and line 29 cites clang-sys `1.8.1` only as `build/common.rs:266`;
neither carries a repository,
tag,
commit or selection link.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
The external-tool citations name no repository,
tag or link,
so a reader must search for the source to re-read the cited lines.

### Issue 4168

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-linux-watcher-test-failures.md:44` names the macOS issue `#1064`
as a bare number,
lines 83 to 85 name `#1079`,
`#1080` and `#1081` the same way,
and line 106 names `#1073`;
the file names no repository or URL for any of them.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
Five tracker numbers have no repository or link,
so a reader must search for each entry and can land on the wrong tracker.

### Issue 4169

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-linux-watcher-test-failures.md:108` ends with
"No external-tool defect or upstream filing is established by these application-test results."
as the last sentence of the Open diagnosis section at line 89.
The file has no Upstream filing decision section and no constraint walk.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The right outcome is stated without the required filing-decision subsection and constraint walk,
a record-shape rule break that misleads nobody.

### Issue 4170

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-windows-build-and-test.md:82` cites notify through the comment
`// notify-8.2.0/src/windows.rs:448-449`,
line 95 cites `windows.rs:284-290` with no crate or version,
line 377 cites `i-slint-backend-winit` 1.18.1 and `frame_throttle.rs:51-58`,
with a commit in prose but no link,
and line 391 cites `src/platform_impl/windows/monitor.rs:190`,
with no repository or version.
The file holds no URL for any of these excerpts.
Real run:
`a reader's observation`.
Lost while it stays:
`time`.
None of the four external excerpts carries a repository or selection link,
so a reader must search for the source to re-read them.

### Issue 4171

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/music-player-windows-build-and-test.md:259` to `263` reports 1383 tests run,
1382 passed and 1 skipped,
counting the skipped case inside the run total,
while lines 267 to `272` report 1383 tests run as 1377 passed,
4 failed,
2 killed and 1 skipped,
whose four outcomes sum to 1384.
`doc/decision/music-player-windows-linkers.md:144` to `145` gives 1383 tests run and 1377 passed,
with no skipped token,
and `doc/troubleshooting/depot-native-nextest-completion.md:120` prints a run total equal to passed,
with skipped beside it.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The two summaries use opposite counting conventions and at least one number is wrong,
so a reader relying on the counts gets a false result.

### Issue 4172

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mutation-test-rsync-cache-churn.md:20` to `34`
cites `package/mutation-test/cli/src/container/worktree.ts:73-89` for a full-tree copy,
and prints `await spawn('rsync', [...]` with `--archive` and `--delete`.
At `origin/main`,
`worktree.ts:90` reads:
"There is no `--delete`:
the work tree is a fresh tmpfs,
so nothing exists to delete.",
`rsyncSourceArgs` starts at line 100,
and line 104 passes `--files-from=...`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The Root cause excerpt prints two flags the shipped path does not use,
and contradicts the comment at line 90 about `--delete`,
so a reader following the citation gets the wrong code and invocation.

### Issue 4174

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/mvm-libvirt-flatpak-only-host.md:75` pins the Root cause source to commit `3871dd434`,
and lines 81,
97,
173,
186 and 257 cite `package/mvm/cli/src/virsh.ts:30`,
`create.ts:178`,
`domain-xml.ts:221`,
`domain-xml.ts:273` and `virsh-wait.ts:35`.
At commit `3871dd434` those files stand under `package/cli/mvm/src/`;
at `origin/main` line 30 of `package/mvm/cli/src/virsh.ts` is `import {`,
and `virsh-wait.ts:39` sets `DEFAULT_AGENT_TIMEOUT_MS = 300_000`,
where the document names `:35` with `15_000`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The post-move paths and pre-move commit cannot both resolve,
so a reader following the citation gets a missing path at the pinned commit,
or different code at head.

### Issue 4175

Verdict:
`no longer holds`.
Evidence:
`doc/handover/mvm-flatpak-libvirt.md:781` now holds the heading `## What the human must do for the MCP server`.
The cross-reference at `doc/troubleshooting/mvm-libvirt-flatpak-only-host.md:20` lands on a real heading;
that heading has stood since commit `a6726cdaea` added the handover on 2026-10-05.
The other two references land on `Host bridges` at `doc/handover/scanner-native-verification.md:839`,
and `File transfer route` at `doc/handover/mvm-flatpak-libvirt.md:349`.
Real run:
`a reader's observation`.
Lost while it stays:
`nothing a user meets`.
The named heading exists at line 781,
so the cross-reference resolves and nobody is misled.

### Issue 4176

Verdict:
`holds`.
Evidence:
`doc/troubleshooting/nano-spawn-environment-inheritance.md:96` and `:97`
describe the private harness only as freezing tracked auto-mode files at `68e7ce538a`,
and running against `native-release-LytMAt`;
lines 104 to 106 open with `cd "${HOME}/temp/agent/pi-mimo-preparation-failure-20261018"`,
and `mise run snapshot-verification 68e7ce538a test:native:process-network`.
The document never says how that scratch tree is built or where the artifact lived,
and no tracked `mise.toml` at `origin/main` defines `snapshot-verification`.
Real run:
`a reader's observation`.
Lost while it stays:
`a wrong result`.
The harness changes into a directory no checkout holds and names an artifact only by label,
so a reader running the commands fails and cannot repeat the run.
