# music-player-desktop-e2e

Keyboard end-to-end runner for the desktop music player.
It hosts the release binary of `package/music-player/desktop-app` in a nested Wayland compositor,
presses every shortcut as a real key event through the compositor's control socket,
and reads what happened from the app's own `ui_state` log lines,
from screenshots,
from files and from the nested clipboard.

## Run it

The desktop app's task builds the release binary and then calls this package's command:

```sh
# shell
pants --no-pantsd export-codegen //package/music-player/desktop-app:test.e2e
```

The command can also run alone against an existing release build.
It looks for `target/release/music-player` in the current directory,
or in the directory named by `--app-dir`:

```sh
# shell, from the repository root
node package/music-player/desktop-e2e/src/cli.ts --app-dir package/music-player/desktop-app
```

`--program` names the program itself,
for bytes unpacked from a packed release file rather than a build under the app directory:

```sh
# shell, from the repository root
node package/music-player/desktop-e2e/src/cli.ts --program /tmp/unpacked/music-player-0.2.0-linux-x64/bin/music-player
```

The run is headless:
the compositor renders without any display,
so nothing appears on the desktop.
A person who wants to watch passes `--visible` (or sets `E2E_VISIBLE=1`),
which opens a nested window in the current graphical session:

```sh
# shell, from the repository root, in a graphical session
node package/music-player/desktop-e2e/src/cli.ts --app-dir package/music-player/desktop-app --visible
```

The output has one `PASS`,
`FAIL` or `SKIP` line per check,
then a table and a summary such as `<passed> passed, 0 failed, 1 not injectable; <seconds> s`.
The command exits with a non-zero status when a check fails or a safety stop ends the run.
Run it alone:
it refuses to start while another run of this suite is active.

## What the suite needs

- With `--visible` only,
  a graphical session (`WAYLAND_DISPLAY`) for the nested compositor to open its window in.
  A headless run needs no display and a GPU render node,
  or `E2E_GPU=software` (see "Headless by default").
- PipeWire with `pw-dump` and `pactl`,
   a systemd user session with `systemd-run` and `systemctl`,
   `pgrep`,
   ImageMagick (`magick`),
   Tesseract (`tesseract`),
   `wl-paste`,
   and an ordinary user for the read-only folder checks:
   as root those two checks are skipped,
   because root can write into a folder whose bits forbid writes.

### On a GitHub runner

The release job `desktop-e2e` runs the suite on `ubuntu-24.04` as the runner's ordinary user,
against the Linux x64 program unpacked from the packed release file that job built.
The push check `music-player-desktop-e2e` runs the same setup program in its Pants-task mode once a night when something
it reads changed since its last green night,
never on a push or a request,
building the program with `//package/music-player/desktop-app:test.e2e` and forwarding these variables into its task.
`package/monorepo-task/core-exec/src/music-player-desktop-e2e-job.ts` makes what it needs there:

- Ubuntu packages the suite reads:
  PipeWire,
  its Pulse bridge and WirePlumber,
  the PipeWire,
  ALSA,
  Wayland,
  xkbcommon,
  Fontconfig,
  FreeType,
  EGL and GL libraries,
  `dbus` and `dbus-user-session`,
  `fonts-noto-cjk`,
  `imagemagick`,
  `tesseract-ocr`,
  `wl-clipboard`,
  `procps`,
  `ffmpeg`,
  `zenity` and `xdg-user-dirs`.
  Ubuntu's ImageMagick package ships `convert` and `identify` without `magick`,
  so the job puts a `magick` wrapper first on the suite's `PATH`.
- A systemd user session:
  GitHub's Ubuntu runner starts a job with no logind session,
  so the step enables linger for its own user and waits for `/run/user/<uid>/bus`,
  then probes `systemd-run --user`.
- The nested compositor `monochromatic-nested-wayland-session`,
  downloaded from its `cargo:monochromatic-nested-wayland-session` row of `chromapm.lock.json`:
  the row gives the version,
  address and SHA-256,
  which are checked;
  no version is typed in the job.
- PipeWire with a null sink that is made the default,
  whose presence is read back from `pactl list short sinks`.
- Software rendering:
  the suite runs with `E2E_GPU=software`,
  because a GitHub runner has no render node the suite may use.

Anything that does not come up ends the step red with a `SETUP FAILED:` line,
never as a skipped suite.
The full suite took 298 s (4 min 58 s) on a rented machine (152 passed,
0 failed,
1 not injectable);
the measured minutes and the trial runs are in
[the release decision](../../../doc/decision/music-player-release-runs-the-desktop-app-through-its-checks.md).
- The nested compositor `monochromatic-nested-wayland-session`,
  installed by `pants --no-pantsd run //:chromapm.install` (`cargo:monochromatic-nested-wayland-session` in `chromapm.lock.json`),
  or any executable named by `E2E_COMPOSITOR`.
  The run starts the first `monochromatic-nested-wayland-session` on `PATH`,
  which the checkout's `PATH` finds in `.cache/chromapm-bin`,
  whatever its version:
  the runner pins no version,
  and the path it uses is absolute,
  because the compositor's systemd unit does not get the task's `PATH`.
  The path is used as found:
  the toolchain's link is a launcher that picks the locked version by the name it was started under.
  Before 2026-12-02 the run asked `mise where`,
  which stopped working when the toolchain moved its installs out of mise.
  Before it starts,
  the run asks the compositor for `--version` and requires 0.6.0 or newer for a headless run (`FIRST_VERSION_WITH_HEADLESS_GPU_CHOICE` in `src/compositor-version.ts`,
  the first version with `--headless` together with `--gpu` and `--list-gpus`) and 0.4.0 or newer for a visible one (`FIRST_VERSION_WITH_RUNNER_CONTROLS`,
  the first version with the controls below);
  a newer version,
  including a pre-release build,
  is always accepted.
  An older version,
  or output with no version,
  is refused with a plain message that names `pants --no-pantsd run //:chromapm.update -- cargo:monochromatic-nested-wayland-session` and `E2E_COMPOSITOR` as the ways out.
  The checks use key names (Menu,
  F10 and the other F keys,
  chords,
  `hold` with the client's key repeat),
  Unicode typing,
  exact odd sizes,
  focus return after a dialog,
  and the `windows` and `repeat-info` commands.
  One check stays recorded as not injectable:
  a held Shift with repeats cannot occur,
  because modifier keys never repeat on Wayland.

## Headless by default

Nothing a run starts shows anything on the desktop unless a person asked for it.
The compositor starts with `--headless --gpu <device>`,
and the unit that holds it gets none of the variables that name a display of the host (`WAYLAND_DISPLAY`,
`WAYLAND_SOCKET`,
`DISPLAY`,
`XAUTHORITY`):
they are left out of the unit's environment and listed in `UnsetEnvironment`,
so even a compositor started without `--headless` finds no parent display and refuses to start instead of opening a window.
A failed device probe is an error,
never a fall back to a visible window.
`src/session-launch.ts` builds the one argument vector every session runs (`sessionLaunchArguments`),
and its unit tests assert on that vector for the headless and the visible case.

The device is not fixed.
The run asks the compositor for `--list-gpus` (which opens every render node Mesa offers),
passes the node that `auto uses:` names to `--gpu`,
and falls back to the first node Mesa could open.
The software renderer is never chosen by itself,
because a start on it was slow to map a window in an earlier measurement;
a host with no usable render node fails with a message that quotes the compositor,
everything its listing printed and the ways out (`E2E_GPU` and `--visible`).
That call also loads the compositor's libraries before the first session waits for them.

## Start-up waits and where a start stops

A session start waits for the control socket and then for the app's first state line.
Both waits are bounded by `COLD_START_BOUND_MS` in `src/timing.ts`,
sized from the measured start times recorded beside it:
a start with the files in the page cache takes about a second,
and a start after they were evicted took up to 57 s on the development host,
because the time goes to reading Mesa,
LLVM and the binaries from a busy disk,
not to computing (the doc `doc/troubleshooting/music-player-e2e-search-answer-and-headless-start.md` has the numbers).
When a start does not finish in time,
the message names how far it got from the unit's log (`startStageOf` in `src/log-scan.ts`):
the compositor wrote nothing,
the compositor started but opened no socket,
the socket is open but the app was not started,
the app was started but wrote no line,
or the app logs but wrote no state line.

Every control command waits at most `CONTROL_REPLY_TIMEOUT_MS` for its one answer line in `src/control.ts`.
A compositor that accepts the connection and goes silent fails the calling check with `ControlReplyTimeoutError`
naming the command,
socket and deadline instead of wedging the run.

## Failure evidence

Each failing check writes `<E2E_OUT>/failures/<group>--<name>.failure.txt` with the check's id and title,
its failure text,
the name of the session it ran in,
the last ten `ui_state` changes (`seq`,
`reason`,
`zone`,
`focus`,
`route` and `unfolded`) without the position ticks of a playing track (their count is stated),
and the final state.
Beside it sit the files that say what the session itself was doing,
read while the session still runs because the scratch directory and the unit go away with it:
`<group>--<name>.unit.log` (the unit's standard output and error,
the compositor's lines and the app's),
`<group>--<name>.cpu.stat` and `<group>--<name>.io.pressure` (the accounting of the unit's control group,
whose `nr_throttled` and `throttled_usec` say whether the unit was throttled on its CPU quota,
and whose `io.pressure` says how long its tasks waited for the disk).
The failure file names each one with the path it came from,
and says why a file was not kept when the unit had already stopped.
The paths are printed on the `FAIL` line,
on the closing `FAILED` line and in `e2e-summary.json`.
The folder is emptied at the start of each run.
A session that stops between two checks (a page it expects never came back) is recorded as `session/<name>` with the same evidence,
and the run goes on with the next session instead of ending without a report.

## Imitated storage

```bash
# package/music-player/desktop-e2e
pants --no-pantsd export-codegen //package/music-player/desktop-e2e:run.imitated-storage   # every storage
node src/imitated-storage/cli.ts control hard-disk   # some storages
node src/imitated-storage/cli.ts nfs-wifi-read-only   # a network folder mounted read-only
```

`guest-scale.ts` counts the file system calls of a start with a million empty files in 100,000 folders.
The command does not run it;
it is run by hand in a guest the setup script has prepared.

The command makes a throwaway Ubuntu guest with `mvm --backend libvirt`,
copies the release app into it,
puts a made library (four one-minute tones and 2000 one-second tones in 40 folders) on each storage,
starts the app three times (cold,
cold after a restart,
warm),
and destroys the guest.
It needs Linux with KVM,
`mvm`,
`rclone`,
release builds of the desktop app and of the nested compositor
(`E2E_COMPOSITOR` names another one),
and network in the guest to install packages.
The window draws with a software renderer,
so no render node is needed.
Results go to `E2E_OUT`,
default `target/imitated-storage` in the app directory,
one JSON file for each storage.
The command refuses a release build of the app that is older than a source Cargo lists for it,
or that was made at another path,
as a copy in a new worktree is (`src/imitated-storage/current-build.ts`):
build the app in the same checkout first.
Each result also holds,
for both clicks,
the lines of the app's log and of its trace from the click to the sound (`clickTimelines`).
A storage that cannot be tried leaves `<name>.failure.txt` instead:
the command,
the end of what the guest's program printed with its exit status,
and the guest's kernel messages of that storage.

No figure is judged:
no owner's decision or earlier measurement gives a limit.
The host is not slowed,
and the times depend on it:
compare each storage with `control` of the same run.

Each storage reports what a person notices (time until rows stand in the window,
cold and warm;
time from a click
until sound is recorded,
while the library is measured and after a restart;
silences in the recording;
underruns the app logged;
how long a key that moves the focus stays unanswered;
how long the window and the process take to go when the person quits,
also while the drive is silent;
tracks measured again after a restart) and what carries over to any disk
(file system calls on the storage by thread,
the calls a wait overlapped,
every `fsync` by file,
opens of music files,
bytes two threads both read,
block requests,
bytes sent over the loopback).

The storages themselves,
what each imitates,
where its figures come from and what it cannot imitate are in
[`@monochromatic-dev/imitated-storage-core`](../../imitated-storage/core/README.md),
which this command uses.
It also reads the trace and runs the commands of the guest.

A network folder also stops answering for 12 s while a track plays.

One thing does not work yet.
On `sleeping-disk` the disk never stands idle long enough,
because the app is still measuring when the run waits,
so no spin up is seen.
The times of one run are one sample;
nothing repeats a storage to show their spread.

## Isolation

- Audio goes only into a private PipeWire null sink that the run creates and unloads.
  After playback starts,
   every output stream of the app is looked up by process id in the PipeWire graph;
  a link to any node other than the private sink ends the run at once with a safety stop.
  A `pw-dump` that exits non-zero,
   prints nothing,
   prints malformed JSON or lists no objects ends the run with a safety stop too,
   instead of passing the routing proof on an empty graph.
  A failed `pactl unload-module` is logged as an error and fails the run,
   not logged as a successful unload.
- The compositor and the app run inside a transient systemd user unit per session,
   named `music-player-e2e-<pid>-<label>`.
  The app process is found by its control group,
   so another `music-player` process,
   such as your own player,
   is never matched.
  The runner signals no process by id or by name;
   sessions end through the compositor's `quit` and the unit.
- The run refuses to start while any `music-player-e2e-*` unit is active.
- Every session gets scratch XDG directories,
   a stub `xdg-open` and a scratch trash,
   under the scratch root.

## Environment

- `E2E_ONLY`:
   a check id or group prefix to run alone,
   such as `seek` or `row/delete`.
   A filter that selects no session fails the run before it starts,
   naming the filter and the session prefixes;
   one that selects a session and matches no check fails it at the end.
- `E2E_OUT`:
   where screenshots and `e2e-summary.json` go;
   default `target/e2e` in the app directory.
- `E2E_TMP`:
   scratch root;
   default `temp/agent/music-player-e2e` under the home directory,
   created with mode 0700.
- `E2E_VISIBLE`:
  exactly `1` opens a nested window on the desktop (the same as `--visible`);
  unset,
  empty and every other value keep the run headless.
- `E2E_GPU`:
  the render device of a headless run,
  `software` or a render node path such as `/dev/dri/renderD128`,
  used instead of the `--list-gpus` probe.
- `E2E_COMPOSITOR`:
   path of the compositor executable;
   default the first `monochromatic-nested-wayland-session` on `PATH`,
  the toolchain's link when the run starts through Pants.
   Use it to run against a build that is not installed yet,
   such as `package/nested-wayland-session/cli/target/release/monochromatic-nested-wayland-session`.
- `E2E_LIBRARY_GENERATOR`:
   path of the library generator script that materializes the one-thousand-track library;
   default `temp/agent/agent-scale/make-scale-library.ts` under the home directory.
   That script is not part of this repository,
   and its name corpus is a private file;
   it is the one input of the suite that still lives outside the repository.
   When the file is absent,
   the run builds a fallback library of the same shape in `src/library.ts`:
   thirty loose files,
   one artist folder of thirty short tracks between the two tone folders,
   and the tone folders themselves.
   The full suite passes with the fallback (every check,
  and 1 not injectable),
   so the suite needs no out-of-repository input.
   A generator that runs past `LIBRARY_GENERATOR_TIMEOUT_MS` in `src/library.ts` is killed,
   and the run fails with its message.

## Layout

- `src/cli.ts` is the command:
  it reads `--app-dir`,
  `--program`,
  `--visible` and the environment,
  runs the suite,
  and fails the command when checks fail.
- `src/compositor-path.ts` finds the installed compositor on `PATH`,
   and `src/compositor-version.ts` refuses one without the controls the checks use.
- `src/gpu-choice.ts` decides where the compositor draws and,
  for a headless run,
  probes the render node.
- `src/run.ts` checks the preconditions,
   builds the scratch library,
   creates the sink,
   runs the sessions the filter selects,
   and writes the report.
- `src/session.ts`,
   `src/session-launch.ts` and `src/control.ts` start a session in its own unit and drive the compositor.
- `src/ui-state.ts`,
   `src/ui-state-log.ts` and `src/log-scan.ts` read the app's state from its log.
- `src/pipewire.ts` holds the null sink and the routing proof.
- `src/restore-on-exit.ts` puts back what a check changed for the whole session (a held modifier,
   the window size,
   the playback mode or an open menu) however the check ends,
   and `src/stop-session-unit.ts` stops a session unit,
   including one whose start failed after `systemd-run` succeeded.
- `src/recorder.ts`,
  `src/failure-evidence.ts`,
  `src/session-evidence.ts`,
  `src/report.ts` and `src/selection.ts` record outcomes,
  keep each failure's evidence,
  print the table and summary,
  and apply the filter.
- `src/library-folders.ts` reads the folder shape of the scratch library it built:
   one entry per top-level folder with the tracks it holds,
   the fullest folder,
   and the step bound of a walk through the folder list.
- `src/folder-choice.ts` opens a folder by its name through the folder list's own keys
   (`Alt+1`,
   the first letter,
   `Down` rows,
  `Enter`),
   waiting for the app to report the folder it shows.
  The waits ask for the focus or the ring move itself,
  so a badge line or a position tick that arrives between the key and its effect is not taken for the effect.
  Naming the folder keeps a check independent of a row position,
   of the window size and of the font size.
- `src/wide-interaction.ts` and `src/narrow-interaction.ts` hold the click-through checks:
   while Search covers the player,
  a click on its empty area changes nothing under it (wide and narrow window),
   and a click on the body of a toast does not reach the track row under it.
  Each proves its click points are live first
   (the same click selects a row,
   or toggles play on the selected one,
   or changes the mode,
   once the page or the toast is gone).
  The wide checks need a track row under every click point,
   so they open the library's fullest folder by name before they click,
   and the failure text names that folder and its track count.
- `src/wide-select.ts` holds the select-only checks (D124,
  D127,
  D128):
   a Search result for another track selects it paused and stops the playing track,
  the same result again plays it,
   and a row whose file cannot be opened (an unreadable file the check writes into the scratch library) stays the
   selected row until a click loads it once the file has been repaired.
- `src/wide-menu.ts` holds the menu placement checks:
   a right click opens the track menu at the pointer in the two-pane layout,
   and the menu is wider than the 280 px that cut its longest shortcut hint.
   The app reports the menu card's position and size in its `ui_state` lines
   (`menu_x`,
  `menu_y`,
  `menu_width`,
  `menu_height`).
- `src/merged-session.ts` and its `merged-*.ts` modules check the Permissions page,
  a message drawn whole in the window,
  a folder renamed away and back,
  and the last track and place after a quit and a start.
  The message is read off the screenshot with Tesseract (`tesseract`,
  with its English data).
- `src/settings-row.ts` moves to a Settings row by the name the app reports for it.
- [The File details session](src/ffprobe-session.ts) runs with `E2E_ONLY=ffprobe`.
  A stand-in `ffprobe` comes first on the app's `PATH`.
  The runner checks that the stand-in records a control invocation before launch.
  It reads the visible File details with Tesseract,
  checks that a damaged file shows `Unknown`,
  checks the format and sample rate for WAV,
  Matroska and HE-AAC,
  and verifies that the app never calls the stand-in through shutdown.
- `src/music-folder-cache-session.ts` and its step modules
   (`music-folder-cache-step-*.ts`,
   `music-folder-cache-probes*.ts`,
   `music-folder-cache-files.ts`,
   `music-folder-cache-bytes.ts`,
   `music-folder-cache-records.ts`,
   `music-folder-cache-library.ts`) are the music-folder-cache session:
   seven checks on the hidden `.monochromatic-music-player` folder inside the music folder.
  Reading the row titles waits for the ring to move to another row,
   so a badge line between a key and the ring change cannot stop the walk early.
  Step 1 opens a fresh five-track library,
   checks the rows,
   that measuring ends,
   that only that hidden folder with this device's facts file appeared,
   and that no music file changed;
   its levels check reads the facts file
   and fails with `levels-not-in-facts-file-yet` when a measured level is missing.
  Step 2 restarts unchanged with an `strace` open trace,
   checks rows and files stand,
   that no music file was opened before Space plays one,
   and that the trace sees the play,
   and that the stored levels stand
   (the same clear failure when a level is missing);
   its listening-state check says `not connected yet` while no listening-state file exists.
  Step 3 adds,
   replaces and removes files while closed
   and checks the next start shows the new list,
   measures exactly two distinct fingerprints
   and forgets the removed row;
   its levels check fails clearly when a level is missing.
  Step 4 opens the same folder as a second device with its own scratch HOME and XDG folders,
   checks its own facts file and untouched first-device files,
   and checks levels are taken over without measuring or opening music files
   (fails clearly when a level is missing).
  Step 5 uses a chmod-read-only library:
   the list,
   playing,
   the failed facts write log
   and Settings opening are checked,
   and the Settings line check says `not connected yet`
   until the app reports the folder-write situation in its state lines.
   Run as root,
   both checks are skipped with the reason that root can write into a read-only folder,
   so they need an ordinary user.
  Step 6 kills the app with SIGKILL while it measures a hard-linked library large enough
   that the measuring outlasts the first write of the levels:
   the library holds more tracks than the player's count threshold for a write while measuring,
   plus a margin still unmeasured when that write lands,
   so the first written level finds the sweep unfinished on any machine;
   it waits until the facts file holds a measured level,
   with a bound only against a hang,
   and kills then,
   checks the kept levels
   and that the restart measures only the rest.
  Step 7 deletes the hidden folder while the app runs
   and checks the list,
   playing and the window go on.
  A no-carry-over step opens a fresh library on a device whose config folder holds an earlier version's private-cache files:
   it checks every track is measured anew and the list comes from the music folder,
   and its levels check fails clearly when a re-measured level is missing there.
  The states reading check waits for the deck to be off while the folder is read:
   the window shows the reading pane or the streamed rows already found,
   never "No folder is open".
  Each session gets its own scratch HOME,
   XDG folders and its own device folders,
   and the nested compositor's private bus with its recording notification service;
   nothing touches the real home or session bus.
- `src/wide-*.ts`,
   `src/narrow-session.ts`,
   `src/dialog-session.ts`,
   `src/quit-session.ts` and `src/visual-session.ts` are the scenarios.
  Each check is declared where it runs,
   with its id (`group/name`) and title.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/music-player/desktop-e2e:<task>`.

The unit tests cover everything that needs no display:
the log parser,
the filter,
the scenario table (every check id belongs to a session the filter reaches,
and the suite keeps its published count of checks that run and its 1 not-injectable one),
the command lines sent to the compositor,
the routing proof with allowed and rejected graphs,
the unit and process guards,
the report and the summary file.
The folder selection,
the library folder count and the session loop
(a session that stops is recorded as `session/<name>` and the run goes on;
a safety stop ends the run at once) are unit tested too.
So are the rules the scenario checks decide with:
the in-order playback guard,
the refresh measurement waits,
the dialog coverage threshold,
the seek bar arrow step and pause guard
and the ring-only color count,
each against a stand-in that models the app or the screenshots.
The full scenarios and the session start-up run only in the real end-to-end run.
