# Music player parts that can stand on their own

Status:
unapproved and non-final.
Written by a Pi run on 2026-12-23T22:57:51-05:00 at commit `391a7abf283`,
on branch `docs/music-player-parts-that-can-stand-on-their-own`.
It answers the request behind D154 in `package/music-player/design/decisions.md`:
"untangle out libraries that can stand on their own as you go."
Checked:
the source files named here were read,
their line counts were measured with `wc -l` at that commit,
and the document passed `monochromatic-lint` and `pants --no-pantsd export-codegen //:check.files`.
Not done:
no product code was written,
no split crate was built,
no compile time or click-to-sound time was measured,
and no step was carried out.
Open:
the owner's choice of which steps to take,
the compile times of the split crates at their steps,
and the trials the drive,
notification and Flatpak plans already owe.

## What is covered

The parts read live under `package/music-player`:
`truepeak-core`,
`desktop-app`,
the Rust and Kotlin code of `android-app`,
and the imitated storage bench of `desktop-e2e`.
`paired-text` and `search-core` already are libraries of their own under that package,
and were read as places a part could join.
Copies of the same job were looked for across `package/`,
by what files do and with `rg` from the repository root,
reading no link that could loop.

Counts are lines of the file as committed,
comments and inline tests included,
with a test sidecar counted beside its source file.
A line count is reported only because the brief asks how many lines each part has.

No Android-only part is proposed for a crate of its own:
`package/music-player/android-app/rust` is JNI and platform glue over `truepeak-core`,
`search-core` and `paired-text`,
and its Kotlin is the player's own screens and state.
The parts that touch its build are the `read-ahead` cut,
which removes unused code from `truepeak-core`,
and the even line break in `paired-text`,
which adds a module to a crate it already compiles.

## The order

1.  **Desktop notification core** into `package/desktop-notifications/core-rust`:
    the next planned work adds macOS and Windows backends there.
2.  **Notification bus calls of the other notifiers** onto that package:
    the same planned work needs one notification interface for all notices.
3.  **Mount-list reader** into `package/mounted-volumes/core-rust`:
    recognizing and ejecting a drive and the Flatpak work read the mount table next.
4.  **Drive answer** into `package/drive-answer/core-rust`:
    a folder the system denies and a drive that is gone or silent are the next behaviour change.
5.  **Debounced folder watcher** into `package/debounced-folder-watch/core-rust`:
    drive reinsertion and Flatpak watching touch it,
    and it frees the most desktop-app lines of the parts still in the player.
6.  **File read-ahead** into `package/file-read-ahead/core-rust`:
    it needs nothing of the player,
    serves the desktop app today and Android next,
    and removes code from the Android build.
7.  **Even headline break** into the existing `package/music-player/paired-text`:
    a small cut with no new package.
8.  **Imitated storage trace and shell helpers** into `package/imitated-storage/core`:
    the first half of the bench core.
9.  **Imitated storage block server and mounts** into that package:
    the second half,
    moving the player's bench onto it.

Every step names the check that shows the player is unchanged,
and where a part lies on the way from a click to sound,
the imitated storage run that measures that time.

## Parts to take out

### Step 1: Desktop notification core

Files and lines in `package/music-player/desktop-app/src`:

- `notification_server_line.rs`:
  342 lines.
  The bounded notifier thread and lazy session-bus line shared by the notifiers.
- `dbus_step_bound.rs`:
  126 lines,
  and `dbus_step_bound_tests.rs`:
  120 lines.
  The bounded D-Bus connect and call.
- `analysis_notification_wire.rs`:
  435 lines,
  `analysis_notification_wire_calls.rs`:
  310 lines,
  `analysis_notification_wire_listener.rs`:
  318 lines,
  and `analysis_notification_wire_tests.rs`:
  236 lines.
  The freedesktop notification and Plasma job message shapes,
  the calls on them and the signal listener.
- `analysis_notification.rs` lines 70 to 165:
  `METHOD_TIMEOUT`,
  `Identity`,
  `NotifierConfig::session` and `connect_session`.

What the part uses of the player:
`Identity` is three plain strings,
and `analysis_notification_wire.rs` names `TITLE`,
`ACTION_PAUSE`,
`ACTION_RESUME` and `terminate_arguments(outcome: &Outcome)` from the analysis logic.
The cut makes the title and action keys caller-supplied values,
moves `terminate_arguments` into desktop-app,
and keeps the player's analysis state machine,
its worker,
its wording and its `AnalysisNotifier` handle in `analysis_notification_logic`,
`analysis_notification_worker` and `analysis_notification`.
No other file in the moved set names a player type.

The interface in a few lines:

```rust monochromatic-lint-skip-rustdoc
// proposed: package/desktop-notifications/core-rust/src/lib.rs
pub struct AppIdentity { pub desktop_entry: String, pub app_name: String, pub app_icon: String }
pub struct Notice { pub title: String, pub body: String, pub urgency: Urgency, pub expire: Expire, pub actions: Vec<Action> }
pub struct Notifier; // cloneable handle; one bounded thread and one lazy connection
impl Notifier {
    pub fn spawn(identity: AppIdentity, connect: impl Fn() -> zbus::Result<Connection> + Send + 'static) -> Self;
    pub fn post(&self, notice: Notice) -> Result<u32, Failed>;
    pub fn replace(&self, id: u32, notice: Notice);
    pub fn withdraw(&self, id: u32);
    pub fn on_action(&self, key: &str, call: impl Fn() + Send + 'static);
}
```

The same job elsewhere in the repository:

- `package/before-enter/cli/src/answering_the_shell_and_the_person/desktop_notification.rs:52` and `:63`
  names `notify-send` and starts it through `std::process::Command`.
- `package/wg/cli-quicker-exempt/src/desktop_notification.rs:44` and `:54`
  sends `org.freedesktop.Notifications.Notify` through `busctl` from a worker thread with replacement ids.
- TypeScript callers start `notify-send` themselves:
  `package/claude-cpu-cap/daemon/src/desktop-notification.ts:151` and `:377`,
  `package/garage-file-sync/linux-client/src/alert-notify.ts:94`,
  `package/hardware-error/watch/src/notify.ts:92`,
  and `package/pi-plugin/agent-settled-notification/src/notification-payload.ts:28`.

Where it belongs:
`package/desktop-notifications/core-rust`,
crate `monochromatic-desktop-notifications`,
library `monochromatic_desktop_notifications`,
per AP1 `package/<category>/<name>`,
SGD's singular names,
and MKY and VGW's descriptive folder name.
XNC asks the README's first paragraph to say what it does at its edges:
a notice posted once or replaced,
a lasting state withdrawn,
actions routed back,
a failed or missing bus silent to the caller.

A kept library outside:
`doc/planning/music-player-desktop-notifications-on-macos-and-windows.md`
compares direct platform APIs with `mac-usernotifications`,
`notify-rust`,
`win-toast-notify` and `tauri-winrt-notification`,
and chooses direct APIs already in the lock file for macOS and Windows.
None of those crates covers the player's replacement,
actions,
withdrawal and progress rules across Linux,
macOS and Windows,
so this is our package and not an adopted crate.

Check:
`pants --no-pantsd run //package/music-player/desktop-app:test`
and the new package's `:test`.
The notification tests start their own `dbus-daemon`,
so they stay off the session bus.
This part does not lie on the way from a click to sound,
so no bench run is needed.

Build:
a new standalone Rust workspace with its own `Cargo.lock`,
depending on `zbus`,
`zruntime`,
`futures-util` and `tracing`,
all in `rust-catalog.toml` already.
Its cold build compiles the `zbus` stack in its own target folder,
not shared with `desktop-app`'s target.
The Android build does not use it.

### Step 2: Notification bus calls of the other notifiers

Files and lines in `package/music-player/desktop-app/src`:

- `folder_write_notification_wire.rs`:
  496 lines,
  holding `capabilities`,
  `owner_of_notification_service`,
  `subscribe_signals`,
  `notification_hints`,
  `post` and `spawn_action_listener`.
- `unplayable_notification_wire.rs`:
  111 lines,
  holding its hint map and `post`.
- `state_and_event_notification_worker.rs`:
  535 lines,
  whose `post`,
  `close`,
  `close_on`,
  `notification_proxy`,
  `lists` and signal handling repeat the same `Notify`,
  `CloseNotification`,
  `GetCapabilities` and signal work.

What the part uses of the player:
the notice words,
the folder-write situation,
the persisted ledgers and histories,
and the state map stay in desktop-app.
The cut replaces the three direct `proxy.call` sites at `folder_write_notification_wire.rs:319`,
`unplayable_notification_wire.rs:91`
and `state_and_event_notification_worker.rs:400`,
plus the repeated close and capability calls,
with the Step 1 package's interface.
`unplayable_notification_wire.rs` and `folder_write_notification_wire.rs` shrink to content and callback glue,
and the state worker keeps only its state transitions.

The interface is the one already sketched in Step 1:
a `Notice` carries title,
body,
urgency,
expiry,
actions and an optional progress value,
and the `Notifier` reports `post`,
`replace`,
`withdraw` and action callbacks.
No interface is added for player words.

The same job elsewhere is the same list as Step 1.
Where it belongs:
the same `package/desktop-notifications/core-rust`.
Kept library outside:
the same comparison in the notifications plan applies.

Check:
`pants --no-pantsd run //package/music-player/desktop-app:test`,
including the existing private-bus tests of all three notifiers,
and the new package's `:test`.
This part does not lie on the way from a click to sound.

Build:
no new crate and no new dependency.
`desktop-app` keeps its `zbus` dependency for the tests and for `dialog_backend`,
while the notifier code calls the package.

### Step 3: Mount-list reader

Files and lines in `package/music-player/desktop-app/src/folder_write_failure_facts.rs`,
an 802-line file:
`MountEntry` around line 70,
`parse_mountinfo` at line 107,
`unescape_mountinfo_path` at line 232,
`read_only_from_options` around line 300,
and `mount_for_folder` at line 472 with its `/proc/self/mountinfo` read at line 488.
The sysfs flags,
the btrfs ioctl probe in `folder_write_failure_facts/btrfs.rs` (202 lines),
the owner check and `gather_folder_write_failure_facts` stay in desktop-app.

What the part uses of the player:
nothing.
It returns filesystem name,
read-only flags and device numbers for a folder,
and its only caller is the write-failure decision.
The cut moves the parser and reader into the new package,
returns `PathBuf` with byte-exact decoded paths instead of `String`,
and leaves `gather_folder_write_failure_facts` to call it.

The interface in a few lines:

```rust monochromatic-lint-skip-rustdoc
// proposed: package/mounted-volumes/core-rust/src/lib.rs
pub struct MountEntry {
    pub mount_point: PathBuf, pub file_system: String,
    pub mount_read_only: Option<bool>, pub superblock_read_only: Option<bool>,
    pub device_major: u32, pub device_minor: u32,
}
pub fn parse_mountinfo(text: &str) -> Vec<MountEntry>;
pub fn mounts_of_this_process() -> std::io::Result<Vec<MountEntry>>;
pub fn mount_for(folder: &Path) -> Option<MountEntry>;
```

The same job elsewhere in the repository:

- `package/search-shadow/cli/src/du_total/mount_list.rs:42` builds `MountEntry`,
  `:69` decodes octal escapes into `PathBuf` bytes,
  and `:128` reads `/proc/self/mountinfo`.
- `package/chromapm/cli/src/toolchain/worktrees/the_mounts_this_process_sees.rs:51` names the file,
  and `:125` parses its mount points through lossy text.
- `package/cargo-shadow/cli/src/lean_mounts/where_a_bind_mount_leads.rs:95` and `:133`
  parses mount lines with root inside the filesystem and bind sources,
  and `package/cargo-shadow/cli/src/lean_mounts/is_a_file_system_mounted_there_now.rs:109` asks `statx` live.
- `package/repository-link/check/src/mountinfo.ts:85`,
  `:98` and `:178` parses the same text in TypeScript.
- `package/music-player/desktop-app/src/folder_write_failure_facts.rs:107` is the player's own copy.

Where it belongs:
`package/mounted-volumes/core-rust`,
crate `monochromatic-mounted-volumes`,
as `doc/planning/music-player-desktop-how-a-drive-is-recognized-and-let-go.md` already proposes.
Follow-up runs move the Rust copies onto it,
one package per run:
`search-shadow` and `chromapm` first,
`cargo-shadow`'s lean mount model later because its own bind and `statx` tests are larger,
and `fs-id` when the drive recognition lands.
`repository-link/check` is TypeScript and cannot depend on a Rust crate without a binding,
so it stays as a recorded duplicate and an open question.

A kept library outside:
`rust-catalog.toml` holds no `procfs` or mount parser,
and `sysinfo`'s disk listing does not carry the mount root,
mount options and `major:minor` fields this job needs.
The drive plan compared the repository's own readers,
and chose the byte-exact parser of `search-shadow` with the line model of `cargo-shadow` as the base.

Check:
`pants --no-pantsd export-codegen //package/mounted-volumes/core-rust:test`,
`pants --no-pantsd run //package/music-player/desktop-app:test` (the write-failure tests),
and `pants --no-pantsd export-codegen //package/fs-id/core-rust:test` after `fs-id` adopts it.
This part does not lie on the way from a click to sound.

Build:
a new standalone Rust workspace whose parser uses only the standard library;
no new third-party crate.
It becomes a path dependency of `desktop-app`,
and later of `fs-id`,
`search-shadow`,
`chromapm` and `cargo-shadow`.
Each adopter compiles this small crate in its own target directory,
and the Android build is untouched.

### Step 4: Drive answer

Files and lines in `package/music-player/desktop-app/src`:

- `drive_answer.rs`:
  275 lines,
  and `drive_answer_tests.rs`:
  193 lines.
- The same decision is repeated at:
  `waiting_for_a_folder.rs:283` to `:292`
  (a `PermissionDenied` read counts as present while other errors count as away),
  `folder_listing.rs:230` to `:242` and `:301`,
  `restore_folder_walk.rs:75`,
  `disk_view.rs:525` to `:553`,
  and `default_library.rs:63`.

What the part uses of the player:
one call only,
`crate::walk_order::sort_in_walk_order(root, found)` at `drive_answer.rs:264`,
and the words "tracks" and "library" in its comments.
The cut takes the sort as a callback or sorts at the caller,
leaves `walk_order.rs` in desktop-app,
and replaces those words with entries and paths.

The interface in a few lines:

```rust monochromatic-lint-skip-rustdoc
// proposed: package/drive-answer/core-rust/src/lib.rs
pub fn is_folder(path: &Path) -> std::io::Result<bool>;
pub fn failure_means_nothing_there(error: &std::io::Error, path: &Path, opened: &Path) -> bool;
pub struct SilentPlaces<'a>;
impl SilentPlaces<'_> { pub fn among(unanswered: &[PathBuf]) -> SilentPlaces<'_>; pub fn cover(&self, path: &Path) -> bool; }
pub fn keep_what_gave_no_answer(root: &Path, listed: &[PathBuf], found: &mut Vec<PathBuf>, unanswered: &[PathBuf], sort: impl FnOnce(&Path, &mut Vec<PathBuf>));
```

The same job elsewhere in the repository:

- In the player,
  `waiting_for_a_folder.rs:287`,
  `disk_view.rs:553` and `folder_listing.rs:235` each decide alone what a failed read means,
  which D152 records as a gap.
- Outside the player,
  `package/fy/cli-rust/src/repository_crate_search.rs:343` treats `NotFound` and `NotADirectory` alike,
  `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_tree_clone_walk.rs:65`
  special-cases `PermissionDenied`,
  and `package/wg/cli-quicker-exempt/src/application_targets.rs:265` treats a vanished path and a refused one alike.
  Those are one-line errno tests inside other jobs,
  not a second owner of "an answer or silence".

Where it belongs:
`package/drive-answer/core-rust`,
crate `monochromatic-drive-answer`.
The name says the role and its edge:
a failed call can answer that nothing is there,
can answer that a path is refused,
or can give no answer at all.
Follow-up runs fold the player's other error sites onto it as D152 and the drive plan touch them.

A kept library outside:
`std::path::Path::is_dir` deliberately turns every error into `false`,
and the repository holds no crate for this classification.
No kept crate was found that separates a refusal and a silence from an absence.

Check:
`pants --no-pantsd run //package/music-player/desktop-app:test`
and the new package's `:test`.
Where the drive lies on the way from a click to sound,
compare the imitated storage run on `control`,
`cloud-off` and `sleeping-disk`,
because a silent drive is where this part can hold the click.

Build:
a new standalone Rust workspace with no third-party dependency.
Its code is small,
and its Android effect is none.
`desktop-app` compiles it in place of the 275-line module.

### Step 5: Debounced folder watcher

Files and lines in `package/music-player/desktop-app/src`:

- `watch.rs`:
  607 lines,
  and `watch_tests.rs`:
  537 lines.
  The recursive watcher,
  its registration thread and the debounce loop.
- `change_set.rs`:
  759 lines,
  and `change_set_tests.rs`:
  239 lines.
  `DirtyPaths` with its structural flag,
  `Change` as `Paths` or `Everything`,
  and the event classification.

What the part uses of the player:
`change_set.rs:488` and `:489` compare a path component with `crate::music_folder_cache::CACHE_FOLDER_NAME`,
and the comments speak of the library and its rescan.
The cut takes the ignored folder name as a parameter,
renames the prose to a watched folder,
and moves the files with their tests.
`desktop-app` keeps its refresh planner,
which matches a `Change` against the queue,
and imports `Change` and `DirtyPaths` from the package.

The interface in a few lines:

```rust monochromatic-lint-skip-rustdoc
// proposed: package/debounced-folder-watch/core-rust/src/lib.rs
pub enum Change { Paths(DirtyPaths), Everything }
pub struct DirtyPaths;
pub struct SourceWatcher;
impl SourceWatcher {
    pub fn start(root: &Path, ignored_folder: Option<&OsStr>, on_change: impl Fn(Change) + Send + 'static) -> std::io::Result<SourceWatcher>;
    pub fn stop(self);
}
```

The same job elsewhere in the repository:

- `package/file-enforcer/core-rust/src/watch.rs:181` starts `notify::recommended_watcher` over the paths a run read,
  with its own round and open-write handling.
- `package/windows-firewall/service-app/src/win/watch.rs:125` wraps `RecommendedWatcher` over watch roots,
  and sends a hint.
- `package/ide/app/src/native/navigation/watch.rs` and `package/ide/app/src/change_watch`
  watch a source tree for language servers.
- `package/mutation-test/cli-cargo-mutants/src/directory-watch.ts:50`,
  `package/upstream-fork/conf/src/watcher.ts`,
  and `package/watch-restart/cli/src/watcher.ts` watch in Node.

Where it belongs:
`package/debounced-folder-watch/core-rust`,
crate `monochromatic-debounced-folder-watch`.
The name says the job and the behaviour:
the watcher debounces a burst into a path union,
reports `Everything` when events were lost,
bounds its dirty set,
and ignores one named folder.
`windows-firewall`'s service watcher could move onto it in a later run,
since it wants the same hint.
`file-enforcer` and `ide` need event detail and their own watch sets,
so they stay for now.

A kept library outside:
`notify` and `notify-debouncer-mini` are kept libraries and remain the package's engine.
Neither gives the path union with a structural flag,
the `Everything` fallback,
the bound on the set,
or the ignored folder,
which is what this module adds.
`notify-debouncer-full` is not in the catalog and does not give the path-set contract either.

Check:
`pants --no-pantsd run //package/music-player/desktop-app:test`,
the new package's `:test`,
and `//package/music-player/desktop-app:test.e2e`
for the refresh states,
which exercise the watcher through the app.
The watcher is not on the way from a click to sound.

Build:
a new standalone Rust workspace depending on `notify` and `notify-debouncer-mini`,
both already in `rust-catalog.toml`.
A cold build compiles those crates in the new target folder.
`desktop-app` loses the module and its tests,
though its own dependency on `notify-debouncer-mini` stays until the package is wired.
The Android build is untouched.

### Step 6: File read-ahead

Files and lines in `package/music-player/truepeak-core/src`:

- `read_ahead.rs`:
  440 lines,
  the handle and the reader.
- `read_ahead_state.rs`:
  422 lines,
  what is held and what to read next.
- `read_ahead_fill.rs`:
  211 lines,
  the reading thread.
- `read_ahead_drive.rs`:
  155 lines,
  the `Drive` trait and the file stamp.
- `read_ahead_tests.rs`:
  351 lines.

What the part uses of the player:
nothing.
The module's own first paragraph says "Nothing here knows about a player or a desktop",
and it imports only `std` and `tracing`.
The cut moves the files to the new crate,
removes the module and its re-export from `truepeak-core`,
and changes `desktop-app/src/read_ahead.rs`,
`desktop-app/src/truepeak.rs` and `desktop-app/src/decode.rs` to import `file_read_ahead`.
`truepeak-core`'s measuring-code list does not name any of these files,
so its measured identity and every saved level stay the same.

The interface in a few lines:

```rust monochromatic-lint-skip-rustdoc
// proposed: package/file-read-ahead/core-rust/src/lib.rs
pub struct HeldFile;
pub struct HeldReader;
pub trait Drive: Send;
pub enum Readiness { Ready, Waiting, Failing }
impl HeldFile {
    pub fn start(opener: Opener, room: usize) -> Self;
    pub fn reader(&self) -> HeldReader;
    pub fn heard_reader(&self) -> HeldReader;
    pub fn readiness(&self) -> Readiness;
    pub fn wake_on_news(&self, thread: Thread);
    pub fn allow(&self, room: usize, read_ahead: bool);
}
```

The same job elsewhere in the repository:
none.
`package/music-player/android-app/rust/src/service_actor_read_ahead.rs` is a different thing:
it schedules page-cache records around the visible screen,
and does not hold a decoded file in memory.
No other package reads a file ahead in a background thread.

Where it belongs:
`package/file-read-ahead/core-rust`,
crate `monochromatic-file-read-ahead`.
The folder says what it holds,
the README states the boundary:
a held file,
its readers,
a readiness answer and the room it may take.
Android needs only a path dependency when its decoder adopts it;
today it does not import `truepeak-core::read_ahead`,
so moving the module takes 1,228 source lines and 351 test lines out of the Android build's `truepeak-core`.

A kept library outside:
`rust-catalog.toml` holds no memory-map or prefetch crate.
A memory map changes the failure and invalidation behaviour the module handles with a stamp,
retries and piece eviction,
so no kept crate does this job.

Check:
`pants --no-pantsd export-codegen //package/music-player/truepeak-core:test`,
`pants --no-pantsd run //package/music-player/desktop-app:test`,
the new package's `:test`,
`//package/music-player/android-app:test.native`,
and `//package/music-player/android-app:build.native` to show the Android native build still links.
This part lies on the way from a click to sound:
run `//package/music-player/desktop-e2e:run.imitated-storage`
and compare `clickToSoundWhileMeasuringMs` and `clickToSoundAfterRestartMs` for `control` and `hard-disk`
with the bench's result before the cut.
That run makes an `mvm` guest and needs KVM,
`mvm`,
`rclone` and release builds of the app and compositor;
where the host cannot do it,
the report of that step says so and the suite checks stand alone.

Build:
a new standalone Rust workspace with only `tracing`.
`desktop-app` adds a path dependency and compiles the same source in the new crate.
`truepeak-core` loses the 1,228 source lines,
which shrinks the crate the Android `build.native` compiles for `arm64-v8a` and `x86_64`,
with the fat LTO release profile.
`truepeak-core.bench` does not import `read_ahead`,
so its lock is unchanged.

### Step 7: Even headline break into paired-text

Files and lines in `package/music-player/desktop-app/src`:

- `even_line_break.rs`:
  179 lines.
- `even_line_break_tests.rs`:
  52 lines.
- Its one caller is `ui_first_run_headline.rs:16` to `:18` and `:108`,
  which already supplies the widths through Slint's font context.

What the part uses of the player:
nothing.
The only interface is the caller's `TextWidth` trait,
and the function returns a string.
The cut moves the module and tests into `package/music-player/paired-text`,
beside `layout.rs`,
`breaks.rs` and `fitting.rs`,
and changes `desktop-app` to call `paired_text::even_break` and `paired_text::TextWidth`.

The interface in a few lines:

```rust monochromatic-lint-skip-rustdoc
// proposed: package/music-player/paired-text/src/even_break.rs
pub trait TextWidth { fn width(&mut self, text: &str) -> f32; }
pub fn even_break(paragraph: &str, room: f32, measure: &mut impl TextWidth) -> String;
```

The same job elsewhere in the repository:
none.
`paired-text` is the existing owner of fitting two names around a separator with caller metrics;
it does not break a paragraph into evenly sized lines yet.
No other package has a line-balancing rule.

Where it belongs:
the existing `package/music-player/paired-text`,
not a new package.
It already has no window or playback dependency,
both players depend on it by path,
and a headline break that takes widths from the caller belongs beside its other width fitting.

A kept library outside:
none needed.
The module depends on no crate,
and `paired-text` already carries what it needs.

Check:
`pants --no-pantsd export-codegen //package/music-player/paired-text:test`,
`pants --no-pantsd run //package/music-player/desktop-app:test`,
the first-run window tests under that suite,
and `//package/music-player/android-app:test.native`.
This part is not on the way from a click to sound.

Build:
no new crate and no new dependency.
`paired-text` compiles one more module for `desktop-app` and for Android's native build,
where the module is unused and the linker drops it,
but the compiler still reads its 179 source lines.
`desktop-app` loses the same module and its 52 test lines.

### Step 8: Imitated storage trace and shell helpers

Files and lines in `package/music-player/desktop-e2e/src/imitated-storage`:

- `strace-line.ts`:
  340 lines,
  and `strace-line.unit.test.ts`:
  102 lines.
- `trace.ts`:
  337 lines,
  and `trace.unit.test.ts`:
  54 lines.
- `trace-summary.ts`:
  146 lines,
  and `trace-summary.unit.test.ts`:
  49 lines.
- `path-without-device-id.ts`:
  102 lines,
  and `path-without-device-id.unit.test.ts`:
  40 lines.
- `ldd-output.ts`:
  55 lines,
  and `ldd-output.unit.test.ts`:
  37 lines.
- `shell.ts`:
  110 lines,
  and `shell.unit.test.ts`:
  47 lines.
- `host-command.ts`:
  120 lines.
- `whether-path-exists.ts`:
  30 lines.

What the part uses of the player:
`trace-summary.ts` names `musicOpens` at line 139,
which counts opens on a path;
the cut names it as a count of opens on the library path,
and otherwise the files import only Node's own modules.
`host-command.ts` runs commands in the guest through `mvm`,
which is a repository tool,
not a player part.

The interface in a few lines:

```ts
// proposed: package/imitated-storage/core/src/index.ts
export function parseStraceLine(line: string): TraceLine | typeof NOT_THAT_FORM;
export function summarizeTrace(text: string): TraceSummary;
export function libraryPaths(printed: string): string[];
export function runInGuest(command: string, args: readonly string[]): Promise<GuestOutput>;
```

The same job elsewhere in the repository:
no other package parses `strace` lines or `ldd` output,
and no other package runs commands inside an `mvm` guest through this helper.
`package/vmsync/cli/src/nbd.ts` uses `qemu-nbd` to attach a disk image and is a different job.
`package/mvm/cli` creates and drives guests,
which is what this package calls.

Where it belongs:
`package/imitated-storage/core`,
npm package `@monochromatic-dev/imitated-storage-core`,
per AP1's `package/<category>/<name>`,
SGD's singular folder name,
and MKY's descriptive name.
Its README says it reads `strace` and `ldd` output and runs commands in a guest,
with the guest-only files importing nothing else so the guest can receive that folder alone,
as their headers already say.

A kept library outside:
none does this job.
Node's `child_process` and `fs` are used inside the package.

Check:
`pants --no-pantsd export-codegen //package/music-player/desktop-e2e:test.unit`,
the new package's `:test.unit`,
`//package/music-player/desktop-e2e:lint`,
and `//:check.files`.
The unit tests are the bench's own tests,
so the same inputs must produce the same summaries.
This part lies on the bench rather than on the player:
the click-to-sound figures are compared in Step 9,
after the whole core moves.

Build:
a new TypeScript workspace package with a `package.json`.
The branch that adds it must run `pnpm install --lockfile-only` from the repository root and commit `pnpm-lock.yaml`,
because the package and `desktop-e2e`'s workspace dependency add lock entries.
There is no Rust compile time.
The package adds a Pants `BUILD` file and lint tasks,
and Node runs the TypeScript source directly.

### Step 9: Imitated storage block server and mounts

Files and lines in `package/music-player/desktop-e2e/src/imitated-storage`:

- `block-server.ts`:
  342 lines.
- `nbd-protocol.ts`:
  380 lines.
- `disk-model.ts`:
  258 lines,
  and `disk-model.unit.test.ts`:
  98 lines.
- `mount-block.ts`:
  214 lines.
- `mount-network.ts`:
  275 lines.
- `mounted.ts`:
  79 lines.
- `storage-list.ts`:
  143 lines.
- `storages.ts`:
  53 lines.

What the part uses of the player:
`mounted.ts` names a `music` path and a `home` path,
and `mount-block.ts` and `mount-network.ts` use that `music` name for the folder they fill.
The cut renames the field to a library path and keeps `home`,
so the storage package knows no player.
The player's bench keeps `cli.ts`,
`guest-main.ts`,
`guest-scale.ts`,
`guest-setup.ts`,
`guest-steps.ts`,
`app-session.ts`,
`recording.ts`,
`library.ts`,
`probe-while-measuring.ts`,
`newest-sweep-has-ended.ts`,
`app-log-lines.ts`,
`report.ts` and `stage-guest-files.ts`,
which know the player binary,
its log lines and its made music library.

The interface in a few lines:

```ts
// proposed: package/imitated-storage/core/src/index.ts
export type Storage = BlockStorage | NetworkStorage;
export type Mounted = { readonly library: string; readonly home: string; readonly dropCaches: () => void; readonly hang: (ms: number) => void; readonly unmount: () => Promise<void> };
export function mountStorage(input: { storage: Storage; library: string; serverScript: string }): Promise<Mounted>;
export function startBlockServer(input: { socket: string; file: string; bytes: number; model: string; stats: string }): Promise<void>;
```

The same job elsewhere in the repository:
none.
`package/vmsync/cli/src/nbd.ts:1` manages `qemu-nbd` devices and copies changed blocks;
it does not serve a file with modelled latencies.
No other package imitates slow or network storage for a test.

Where it belongs:
the same `package/imitated-storage/core` created in Step 8.
The folder name follows AP1,
SGD and MKY;
the README explains NBD,
the disk model's names and the figures in `desktop-e2e/README.md`,
which move with `storage-list.ts`.
`desktop-e2e/package.json` gains the workspace dependency and loses nothing else.

A kept library outside:
none serves a file over NBD with a request model and mounts it under `netem` or `dm-delay`.
The kernel supplies NBD,
and the package speaks its protocol over Node's `net`.

Check:
`pants --no-pantsd export-codegen //package/music-player/desktop-e2e:test.unit`,
the new package's `:test.unit`,
`//package/music-player/desktop-e2e:lint`,
`pants --no-pantsd run //package/music-player/desktop-app:test`,
and `pants --no-pantsd export-codegen //package/music-player/desktop-app:test.e2e`.
Because this part is the bench,
run `//package/music-player/desktop-e2e:run.imitated-storage`
before and after on `control` and `hard-disk`,
and compare the reported `clickToSoundWhileMeasuringMs` and `clickToSoundAfterRestartMs`.
That task has a 3600-second timeout and makes and destroys one `mvm` guest;
where KVM,
`mvm`,
`rclone`,
or network in the guest is missing,
say so in the step's report and keep the unit and e2e suites as the check.

Build:
no Rust compile time.
The package and its lock entries come from Step 8,
so this step only moves TypeScript files and adds exported functions and types.

## Parts better left where they are

### The meter, the gain rules and the other measuring code

Files and lines in `package/music-player/truepeak-core/src`:

- `meter.rs`:
  606 lines,
  and `meter_tests.rs`:
  126 lines.
- `gain.rs`:
  175 lines,
  and `gain_tests.rs`:
  70 lines.
- `window.rs`:
  285 lines and `window_tests.rs`:
  89 lines,
  `source.rs`:
  231 lines and `source_tests.rs`:
  140 lines,
  `error.rs`:
  185 lines and `error_tests.rs`:
  41 lines,
  `decision.rs`:
  209 lines and `decision_tests.rs`:
  39 lines,
  `bucketpolicy.rs`:
  100 lines,
  `probe.rs`:
  189 lines and `probe_tests.rs`:
  276 lines,
  `probe_selection.rs`:
  294 lines and `probe_selection_tests.rs`:
  309 lines,
  `bones.rs`:
  140 lines and `bones_tests.rs`:
  145 lines,
  `inputs.rs`:
  135 lines and `inputs_tests.rs`:
  91 lines,
  `resolve.rs`:
  611 lines and `resolve_tests.rs`:
  283 lines,
  `policy.rs`:
  730 lines and `policy_tests.rs`:
  136 lines,
  `pcm_conversion.rs`:
  59 lines and `pcm_conversion_tests.rs`:
  17 lines,
  `seek_to_the_place.rs`:
  389 lines and `seek_to_the_place_tests.rs`:
  117 lines.

What it uses of the player:
the code itself names no desktop or Android type,
and `meter.rs` and `gain.rs` import nothing outside the standard library.
The player's tie is the measuring identity:
`measuring_code.rs:52` lists 15 files under `MEASURING_SOURCES`,
including `src/meter.rs` and `src/gain.rs`.
The identity folds each relative path and its canonical source at `measuring_code.rs:315` and `:316`.
Moving any of those files to another crate changes the relative paths,
hence `meter_id`,
which invalidates every saved level in both apps' caches and makes each app measure every track again.

An interface if taken would be:

```rust monochromatic-lint-skip-rustdoc
// proposed only: package/true-peak-meter/core-rust/src/lib.rs
pub struct TruePeakMeter;
impl TruePeakMeter { pub fn new(channels: usize) -> Self; pub fn push(&mut self, interleaved: &[f32]); pub fn peak(&self) -> f32; }
pub fn normalization_gain(peak: f32) -> f32;
```

The same job elsewhere in the repository:
no other package measures true peak or computes a normalization gain.
`truepeak-core.bench` uses the meter through `truepeak-core`,
and `android-app` and `desktop-app` both use the crate by path.
A kept library outside could do a meter,
but the gain policy,
window placement and cache identity are the player's own.

Decision:
leave where it is.
The code serves only this player,
its move would remeasure every saved track on both apps,
and the crate it lives in is already a path dependency shared by desktop and Android.

### The file of appended records

Files and lines in `package/music-player/truepeak-core/src`:

- `appended_records.rs`:
  167 lines,
  `appended_records/encoding.rs`:
  830 lines,
  `appended_records/decoding.rs`:
  490 lines,
  `appended_records/reader.rs`:
  753 lines,
  `appended_records/writer.rs`:
  415 lines,
  `appended_records/types.rs`:
  225 lines,
  `appended_records/file_name.rs`:
  217 lines,
  `appended_records/record_file.rs`:
  159 lines,
  `appended_records/rewrite.rs`:
  140 lines,
  `appended_records/file_io.rs`:
  109 lines,
  and `appended_records_tests.rs`:
  599 lines.

What it uses of the player:
`appended_records/types.rs:17` imports `DecisionKind`,
`types.rs:32` imports `CacheIdentity`,
`encoding.rs:29` encodes `DecisionKind`,
and the two file kinds are the player's `facts` and `listening` names at `file_name.rs:61` and `:62`.
The framing,
escaping,
checksum,
resync and rewrite threshold use no player type,
but the record codec and the public `Record` enum are bound to the player's fact fields.

An interface if taken would need a generic payload:

```rust monochromatic-lint-skip-rustdoc
// would need a trait: not a small cut
pub trait Payload: Sized { fn encode(&self, out: &mut Vec<u8>) -> std::io::Result<()>; fn decode(bytes: &[u8]) -> Option<Self>; }
pub fn read_records<F>(file: &impl RecordFile, on_record: F) -> std::io::Result<ReadOutcome>;
```

The same job elsewhere in the repository:

- `package/nested-wayland-session/cli/src/speech_record_log.rs:1`
  and `speaking_a_message_and_logging_events.rs:109` and `:124` keep an append-only event log of lines.
- `package/hardware-error/watch/src/state-files.ts:1` and `:146` keep an append-only JSON-lines finding log.
- `package/mutation-test/cli-cargo-mutants/src/campaign_record_scored_names.rs:31` names four append-only files.
- `package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/worktree_copy_install_log.rs:2`
  and `:254` append an install log,
  and `log_lines_appended_without_a_lock.rs:227` appends log lines.
- `package/ide/app/src/bin/ide-scripted-lsp/audit.rs:76` and `framing.rs:106` append records.
- `package/pi-plugin/cost-dismissal/src/shadow-writer.ts:96`
  and `package/claude-cpu-cap/daemon/src/samples.ts:132` append in Node.

Those are line-oriented logs that read whole lines and skip unparsable ones;
none checks a frame checksum,
resynchronizes after a cut record,
or applies the rewrite threshold.
No other package needs this framed record format.
A kept library outside does not own it either.

Decision:
leave where it is.
The payload and its two file kinds are the player's,
no other package has the same resynchronizing record job,
and splitting framing from the payload would replace 1,320 lines of encoding and decoding
with a generic trait rather than free them.

### The facts merged from several devices

Files and lines in `package/music-player/truepeak-core/src/facts_of_a_library`:

- `facts_of_a_library.rs`:
  79 lines.
- `library.rs`:
  815 lines,
  `look.rs`:
  522 lines,
  `recognition.rs`:
  978 lines,
  `takeover.rs`:
  489 lines,
  `types.rs`:
  174 lines.
- `facts_of_a_library_tests.rs`:
  725 lines.

What it uses of the player:
`recognition.rs:18` uses `cache_derive`'s `stat_input` and `name_input`,
`:33` uses `DecisionKind`,
`:44` uses `CacheIdentity`,
`:55` uses `TrackFact`,
as do `library.rs:16`,
`:30`,
`:41`,
`takeover.rs:86` and `look.rs:65`.
It is the owner of music library facts,
levels,
lengths,
content IDs and gone files;
the words and types are the player's.

An interface if taken would look like:

```rust monochromatic-lint-skip-rustdoc
// proposed only; it would drag the player's fact types
pub struct LibraryFacts;
impl LibraryFacts {
    pub fn new(identity: CacheIdentity) -> Self;
    pub fn apply_own_record(&mut self, record: TrackFact);
    pub fn apply_look(&mut self, look: FolderLook, day: u32) -> LookReport;
    pub fn take_over(&mut self, other: &[TrackFact], present: &[ObservedFile]) -> TakeOverReport;
}
```

The same job elsewhere in the repository:
none.
`cache_store/merge.rs` merges segments of the private cache inside the same player,
not another package's merged facts.
No other package has tracks,
levels or devices.

Decision:
leave where it is.
It serves only the player,
and moving it would move the fact record,
the decision kind and the measuring identity with it.

### The private cache opened by file-made locks

Files and lines in `package/music-player/truepeak-core/src`:

- `cache_locks.rs`:
  422 lines.
- `cache_derive.rs`:
  351 lines,
  which `cache_locks.rs:11` imports for `DOMAIN_LOCK`,
  `Key`,
  `SHIFT_STEP_NS`,
  `h` and `is_whole_second`.
- `cache_library/unlock.rs`:
  194 lines and `cache_library.rs`:
  272 lines,
  which try the locks,
  with `cache_library/lookup.rs`:
  517 lines.

What it uses of the player:
`cache_derive.rs:24` imports `policy::CacheIdentity`,
and the Opus digests come from `cache_content`'s audio header and tail content IDs.
The lock records themselves use only twox-hash and file sizes,
times and names.
The cut would need the key type,
hash helpers and identity types too.

An interface if taken would look like:

```rust monochromatic-lint-skip-rustdoc
// proposed only; it would depend on the cache key and audio content IDs
pub struct Member { pub size: u64, pub digest: u128 }
pub fn member_digest(size: u64, mtime_ns: i128, btime_ns: Option<i128>) -> u128;
pub fn build(/* members, secret, salt */) -> Vec<[u8; 48]>;
pub fn open(/* members, records */) -> Option<Key>;
```

The same job elsewhere in the repository:
none.
No other package recovers a secret from file digests.

Decision:
leave where it is.
It serves only the player's encrypted peak cache,
moving it would drag `cache_derive` and the policy identity with it,
and no copy elsewhere needs it.

### Walking a folder

Files and lines in `package/music-player/desktop-app/src`:

- `folder_listing.rs`:
  410 lines,
  `scan_stream.rs`:
  394 lines and `scan_stream_tests.rs`:
  258 lines,
  `restore_folder_walk.rs`:
  440 lines and `restore_walk.rs`:
  312 lines,
  `walk_order.rs`:
  727 lines and `walk_order_tests.rs`:
  165 lines,
  `natural_order.rs`:
  137 lines and `natural_order_tests.rs`:
  94 lines.

What it uses of the player:
`folder_listing.rs:64` imports `playback::is_audio_file`,
`:77` imports `drive_answer`,
and `scan_stream.rs:111` to `:166` defines a listener whose hooks serve the private page cache,
the time locks and the keystore notice:
`on_first_album_listed`,
`on_folder_complete`,
`on_folder_subtree_complete` and `on_unanswered`.
`restore_walk.rs` and `restore_folder_walk.rs` use the peak cache handle and restore events,
and `scan_stream.rs` reads `MUSIC_PLAYER_SCAN_PAUSE_MS` for the e2e fixture.

An interface if taken would need a predicate,
a metadata entry type and cache hooks:

```rust monochromatic-lint-skip-rustdoc
// proposed only; the player's callbacks are most of the walker's callers
pub trait BatchListener { fn on_batch(&mut self, batch: &[PathBuf]); fn on_folder_complete(&mut self, folder: &Path, entries: &[Entry]); }
pub fn walk(root: &Path, is_entry: impl Fn(&Path) -> bool, listener: &mut dyn BatchListener) -> Vec<PathBuf>;
```

The same job elsewhere in the repository:
`package/search-shadow/cli/src/du_total/filesystem_walk/directory_walk.rs:91` and `:117`,
`package/file-enforcer/core-rust/src/expected_dir.rs:80`,
`package/file-manager/app/src/fs.rs:54`,
`package/ide/app/src/workspace.rs:122`,
and `package/mutation-test/cli-cargo-mutants/src/claim_identity_record.rs:327` walk folders for their own jobs.
They count,
enforce,
show or search files;
none reports audio files in player order with page metadata.

Decision:
leave where it is.
The walk order,
the audio filter and the cache hooks are the player's,
and a generic walker would cost more interface lines than it frees.
The watcher half is Step 5 because it has no such hooks.

### Trash folder names

Files and lines in `package/music-player/desktop-app/src`:

- `ui_files.rs`:
  183 to `:187` calls `trash::delete`,
  `:326` calls `trash::os_limited::list`,
  `:351` calls `trash::os_limited::restore_all`,
  and `:239` has `same_original_path`.
- `desktop-e2e/src/wide-row-menu.ts:270` to `:281`
  expects the file under an XDG data trash's `Trash` and `files` folders,
  and `desktop-e2e/src/run.ts:361` explains that the library and the scratch XDG data must share a filesystem for that.
- `package/git-policy/cli/src/linux_file_and_disk_calls/the_names_a_trash_shares_and_the_manifest_it_records/the_names_and_the_manifest_of_the_trash.rs:31`

  names a worktree trash `.claude/cli-git-trash`,
  and `package/cargo-shadow/cli/src/lean_removal/claim_into_trash.rs:115` judges trash names for its own removal.

What it uses of the player:
the player names no trash folder.
The `trash` crate chooses the freedesktop trash path,
and `same_original_path` only compares a trashed item's original path with the track path.
The Flatpak plan records that the crate has a portal backend the player does not enable,
which matters to the Flatpak work,
not to a shared library.

An interface would be none:
there is no player code here to move.

The same job elsewhere:
`desktop-e2e`'s hardcoded `Trash/files` path is a test expectation,
not an implementation.
The two repository trash folders for worktrees are a different job with their own names and manifest.

Decision:
leave as it is;
no part to extract.

### The folder chooser

Files and lines in `package/music-player/desktop-app/src`:

- `folder_chooser.rs`:
  536 lines and `folder_chooser_tests.rs`:
  290 lines.
- `dialog_backend.rs`:
  259 lines and `dialog_backend_tests.rs`:
  165 lines.
- `ui_wire/folder_dialog.rs`:
  214 lines,
  which runs the chooser on a thread and sends `Command::OpenRoot` to the engine.

What it uses of the player:
`dialog_backend.rs:43` and `:56` say `music-player /path/to/music` in the remedy,
and `ui_wire/folder_dialog.rs:27` uses `MAIN_WINDOW` and `:186` builds the player's `Command::OpenRoot`.
`dialog_backend.rs` also calls `crate::dbus_step_bound` at `:175`,
`:182` and `:210`,
and `crate::analysis_notification_wire::has_owner` at `:220`.
After Steps 1 and 2 those calls go to `desktop-notifications`,
which is a small import change inside desktop-app.

An interface if cut would be:

```rust monochromatic-lint-skip-rustdoc
// proposed only; only this player opens a folder chooser today
pub enum ChooserOutcome { Chosen(PathBuf), Cancelled, NoChooser, Failed(ChooserFailure) }
pub fn choose_folder() -> ChooserOutcome;
pub fn no_chooser_can_open(zenity: bool, portal: bool) -> bool;
```

The same job elsewhere in the repository:
no other package chooses a folder.
`package/browser-selector/desktop-app/src/appearance.rs:9` uses the desktop portal for a colour scheme,
and `package/nested-wayland-session/cli/tests/orca_at_driver.rs:121` runs `zenity` as a test client,
neither is a folder chooser.
`rfd` is used only here.

Decision:
leave where it is.
Only the player uses a folder chooser,
its message and thread wiring are the player's,
and the Flatpak plan finds the portal path already works without a manifest permission,
so no planned change forces a package.
The cut would add an `rfd` and `zbus` package for one caller.

### Decoding through another program

Files and lines in `package/music-player/desktop-app/src`:

- `decode_he_aac.rs`:
  297 lines and `decode_he_aac_tests.rs`:
  75 lines.
- It is a submodule of `decode.rs`,
  which is 1,565 lines.

What it uses of the player:
the module imports `AudioSpec`,
`FormatOptions`,
`Hint`,
`MediaSourceStream`,
`MetadataOptions`,
`PlayerError`,
`Source`,
`SymphoniaSource`,
`Track`,
`TrackType` and `audio_params_of` from its parent `decode.rs`,
uses `symphonia` to find an HE-AAC track and read the WAV stream,
and runs `ffmpeg` at `decode_he_aac.rs:158` with standard error discarded at `:175`.
The FFmpeg lookup at `:107` searches `PATH` and the output pipe carries PCM the parent decoder consumes.

An interface if cut would drag the decoder types:

```rust monochromatic-lint-skip-rustdoc
// proposed only; it would need decode.rs's Source and PlayerError
pub fn installed_ffmpeg() -> Option<PathBuf>;
pub fn open_he_aac(path: &Path) -> Result<Source, PlayerError>;
```

The same job elsewhere in the repository:
`package/music-player/truepeak-core.bench/src/bin/collect.rs:135` starts `ffmpeg` for its corpus collection,
which is a bench-only call and not a shared decoder.
`package/starting-and-watching-programs/core-rust` starts and watches programs with bounded output,
but it does not parse a WAV header or feed a PCM pipe into Symphonia.
No other package decodes audio.

Decision:
leave where it is.
It is tied to the player's decoder types and its one Symphonia fallback,
and the Flatpak and AppArmor plans already plan changes here,
including keeping FFmpeg's error line,
so the work will touch it in place.

## What each step costs the build

Every new Rust package under `package/.../core-rust` is its own Cargo workspace with an empty `[workspace]` table,
its own `Cargo.lock`,
its own `target` folder and its own `BUILD` tasks.
No root Cargo workspace shares compiled dependencies across these packages,
so a split crate cold-compiles its dependencies in its own target directory,
and each package that depends on it compiles it again in that package's target.
The Android crate is the same kind of island:
`package/music-player/android-app/rust/Cargo.toml` declares `[workspace]`,
and `//package/music-player/android-app:build.native` runs `cargo ndk` for `arm64-v8a` and `x86_64`,
with the release profile's `strip = "symbols"`,
`lto = "fat"` and `codegen-units = 1`.

Compile times were not measured here:
no split crate exists at this commit,
the run wrote no product code,
and a measurement of a crate that does not exist would be a forecast.
Each step therefore states the compile units and dependencies it adds or removes,
and the step's own run measures its build task with the time it takes.

- Steps 1 and 2:
  the new `desktop-notifications` crate depends on `zbus`,
  `zruntime`,
  `futures-util` and `tracing`,
  all already in `rust-catalog.toml`.
  Its cold build repeats the `zbus` stack in its own target.
  The player-specific notification files left in `desktop-app` keep the crate's own `zbus` and `tracing` dependencies.
  The Android build does not compile this crate.
- Step 3:
  the new `mounted-volumes` crate uses the standard library alone.
  Its cold build is small.
  `desktop-app` and `fs-id` become path dependents,
  and later `search-shadow`,
  `chromapm` and `cargo-shadow` each compile it in their own target.
  The Android build does not compile it.
- Step 4:
  the new `drive-answer` crate uses the standard library alone.
  Its code is small,
  `desktop-app` is its only dependent,
  and the Android build does not compile it.
- Step 5:
  the new `debounced-folder-watch` crate depends on `notify` and `notify-debouncer-mini`,
  both in `rust-catalog.toml`.
  Its cold build compiles those crates in its own target.
  `desktop-app` loses the source but keeps its dependency until its own watcher import is replaced.
  Any later adopter among the Rust packages compiles the crate and its `notify` stack in its own target,
  so moving `windows-firewall` or `file-enforcer` onto it has that cost.
  The Android build does not compile it.
- Step 6:
  the new `file-read-ahead` crate depends on `tracing` alone.
  `desktop-app` adds a path dependency and compiles 1,228 lines in the new crate instead of inside `truepeak-core`.
  `truepeak-core` loses those lines,
  which makes the crate that `android-app:build.native` compiles for both ABIs smaller.
  `android-app/rust/Cargo.toml` does not gain the dependency because Android does not use `read_ahead` yet.
  `truepeak-core.bench` does not use it either.
  The affected lock files are the new crate's,
  `desktop-app`'s and any adopter's;
  `android-app/rust/Cargo.lock` and `truepeak-core.bench/Cargo.lock` do not change unless they adopt it.
- Step 7:
  no new crate and no new dependency.
  `paired-text` gains one module and recompiles for `desktop-app` and for Android's native build,
  where the code is unused and dropped by the linker but still compiled.
  `desktop-app` loses the module and its test sidecar.
- Steps 8 and 9:
  no Rust compile time.
  `package/imitated-storage/core` is a new npm workspace package,
  so the branch that adds it regenerates `pnpm-lock.yaml` with `pnpm install --lockfile-only` and commits it,
  and `desktop-e2e/package.json` gains the `workspace:*` dependency.
  The package adds its own `BUILD` file and lint tasks;
  Node runs the TypeScript source directly,
  so the cost is lint and lock maintenance rather than compilation.
  The Android build is untouched.

## Open questions

- Which steps does the owner approve,
  and in this order?
  None is done in this run.
- Should the `repository-link/check` TypeScript mount parser stay its own copy,
  or wait for a Rust command or binding of `mounted-volumes`?
- Should `notify-send` callers in TypeScript (`claude-cpu-cap`,
  `garage-file-sync`,
  `hardware-error`,
  `pi-plugin`) stay as they are,
  since they cannot depend on a Rust crate directly?
- What does each split crate's cold build cost on the workstation and in CI?
  Measure at its step,
  inside the run's scope,
  and record the number in that step's report.
