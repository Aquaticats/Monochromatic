# Cachy-Update 4.5.1 opens Konsole with OdyTTY selected in Plasma

Codex traced the launch,
installed the diagnostics and ran the checks on CachyOS with Plasma `6.8.4-1.1`.
Owner review of the behavior and any new launch records remains open.

## Read a warning

`application-start` means the named program has a code path that can select Konsole.
The warning appears on each startup through the shadow,
including a start that never uses that feature.
`konsole-blocked` means a process actually requested Konsole.
Both `~/.local/bin/konsole` and `/usr/bin/konsole` report the request and exit with status `1`.
Neither executes the command supplied to Konsole.
Look for `desktopFile` first,
then the sanitized `args`,
`callers`,
`cwd` and `cgroup`.

```sh
# ~/.local/state/konsole-launches/launches.jsonl on this account
tail --follow=name --retry "${XDG_STATE_HOME:-$HOME/.local/state}/konsole-launches/launches.jsonl"
```

The directory is private (`0700`) and the append-only diagnostic writes use a regular file (`0600`).
A missing or non-absolute `XDG_STATE_HOME` selects `~/.local/state`.
Privileged calls use the system account's home and ignore inherited state and home directories.
A missing parent may already have exited.
The log records executable paths and process names.
It omits parent arguments and environment dumps.
The desktop file is a clue from the launch environment and can be inherited.
Confirm the command and caller before attributing a launch.

### Argument handling

The owner requires redaction before any logging,
including private writes.
[The shared sanitizer](konsole-launches-with-odytty-as-default/sanitize-arguments.ts) checks each argument separately.
Codex chose `3.5` bits per Unicode character.
The logarithm to base two of the number of distinct characters bounds the Shannon entropy of every substring.
`arch-update` has ten distinct characters and stays legible.
At twelve distinct characters,
the entire argument becomes `[redacted]`.
This also covers a random segment buried in repetitive padding.

The rule can hide ordinary paths.
It also masks undecodable input and common secret options,
including the values of `--password`,
`--pim` and `--token`.
An unlabelled low-entropy value can remain readable.
Keep the log private.
The warning on standard error and the desktop notification carry no argument values.
The normal terminal dispatcher omits command arguments from its own logs.
Only the actual application receives its original arguments.
Shell history,
independent operating system audit records and third-party logging are outside this diagnostic.

## Symptom

At `2026-12-13T08:37:13-05:00`,
the desktop focused a Konsole window.
The user journal recorded its scope.
The matching audit records give the argument vector `/usr/bin/konsole -e arch-update`
and an `arch-update` child of that process.
They identify the command but do not record which button the user pressed.

The KDE selection was already correct.
`kreadconfig6` returned these values from `~/.config/kdeglobals:110-111`.

```ini
# ~/.config/kdeglobals
[General]
TerminalApplication=odytty
TerminalService=io.unfinished_works.odytty.desktop
```

## Root cause

### How the updater selects a terminal

Cachy-Update `4.5.1-1` calls a helper on [tray activation][activation].
The [helper][tray] opens a desktop file through GIO.

```rust
// src/tray/src/tray.rs:87
tray_helpers::launch_arch_update(&self.desktop_file);

// src/tray/src/tray_helpers.rs:25,30 (excerpts)
let Some(app) = DesktopAppInfo::from_filename(desktop_file) else {
if let Err(error) = app.launch(&[], None::<&gio::AppLaunchContext>) {
```

The installed entry asks for a terminal.
It does not name one.

```ini
# /usr/share/applications/arch-update.desktop:20-21
Terminal=true
Exec=arch-update
```

GLib `2.90.2-1.1` searched the tray's entire `PATH` for `xdg-terminal-exec`.
The Bazzite base image had provided that command.
After the CachyOS migration the first available name in GIO's list was `konsole`.
OdyTTY was installed but absent from the list.

### Does GLib need configuration?

The GLib package and the KDE selection checked out.
The account now supplies `~/.local/bin/xdg-terminal-exec`,
which reads the selected terminal.
The tray can use that dispatcher,
so it needs no startup warning.
See [the GLib investigation](glib-terminal-true-ignores-kde-default.md) for the source,
snapshot evidence,
ignored GNOME keys,
distribution defaults and safe reproduction.

### Why installing the old repository launcher alone would fail

A disposable home with no `XDG_CONFIG_HOME` exposed a separate bug in the repository dispatcher.
The old build searched `$HOME/config/kdeglobals` and selected the fallback Konsole entry.
With an explicit `XDG_CONFIG_HOME=$HOME/.config` the same build selected OdyTTY.

```ts
// package/terminal-exec/cli/src/kde.ts:98-100 before the fix
const configHome = process.env
  .XDG_CONFIG_HOME
  ?? `${home}/config`;
```

[The launcher](../../package/terminal-exec/cli/README.md) now uses the same user directory for both lookups.
An explicit `xdg-terminals.list` still takes priority.
This account has no such override.
The KDE setting can change without editing each application.

```ts
// package/terminal-exec/cli/src/xdg-paths.ts:85-92
const configured = process.env
  .XDG_CONFIG_HOME;
if ((configured !== undefined) && isAbsolute(configured,))
  return configured;
return join(
  homedir(),
  '.config',
);
```

## Work on this account

- [x] Identify the command behind the observed window.
- [x] Make the repository launcher read the KDE default.
- [x] Route desktop and application actions through the default terminal.
- [x] Record direct Konsole requests without executing their commands.
- [x] Warn at startup of programs with fixed terminal choices.
- [x] Check both installed paths and the single-file Pacman rule.
- [x] Document application coverage and recovery.

## Verified workarounds

### Follow the selected terminal

`~/.local/bin/terminal-exec` and `~/.local/bin/xdg-terminal-exec` point to the same built command.
The session and the tray already search this directory before `/usr/bin`.
The installed bundle and its resolver live in `~/.local/bin/.terminal-launches/`.
They can run without a checkout.
OdyTTY `0.17.5-1` declares `X-TerminalArgExec=-e` and `X-TerminalArgHold=--hold`
in `/usr/share/applications/io.unfinished_works.odytty.desktop:15,19`.

- Double Commander `1.2.11-1` now uses `xdg-terminal-exec` for `RunInTerminalStayOpenCmd`,
  `RunInTerminalCloseCmd` and `JustRunTerminal` in `~/.config/doublecmd/doublecmd.xml:177-181`.
  Its existing shell commands and pause behavior are unchanged.
- Kate `26.12.0-1.1` uses `executable=xdg-terminal-exec`.
  The setting is in `~/.config/kate/externaltools/Run%20Shell%20Script.ini:6`.
  This leaves the tool's existing shell quoting and script execution behavior in place.
- Shelly `3.4.3-1` has `TerminalForUpdate` set to `xdg-terminal-exec` in `~/.config/shelly/settings.json:55`.
  `UseUiForUpdate` stays enabled.
  The [terminal branch][shelly] passes `-e` to this executable.
- The saved PCManFM-Qt setting in `~/.config/pcmanfm-qt/default/settings.conf:91` now names the dispatcher.
  The `[xdg-terminal-exec]` section in `~/.local/share/libfm-qt/terminals.list:5-8` declares `open_arg=--`,
  `noclose_arg=--hold --` and empty `custom_args`.
  Only the files could be checked here because the file manager is currently absent.
- Lutris `0.5.23-2` reads `system.terminal_app` from `~/.local/share/lutris/system.yml`.
  It now names `xdg-terminal-exec` and leaves the option to run games in a terminal off.
  The installer has a separate lookup.
- The [Dolphin action](konsole-launches-with-odytty-as-default/konsolerun.desktop) in
  `~/.local/share/kio/servicemenus/` preserves the existing `runInKonsole` key.
  [KIO][kio] finds unique desktop filenames across its search directories.
  The executable user copy takes precedence and uses `xdg-terminal-exec --hold -- %f`.
- The [legacy application entry](konsole-launches-with-odytty-as-default/org.kde.konsole.desktop) in
  `~/.local/share/applications/` also serves `~/.local/share/kglobalaccel/org.kde.konsole.desktop` via a symlink.
  It is hidden from the menu and lacks the `TerminalEmulator` category to avoid selecting itself.
  Existing references and both desktop actions open the default terminal.
  The former `NewTab` action cannot guarantee a tab in an existing window.
  The disabled Konsole shortcut stays disabled.

KDE's `kstart` needed a [local AppArmor rule](cachyos-apparmor-enforcement-workload-tuning.md)
for the two installed entry points.
The `kstart` profile remains in enforce mode.

```zig
// Shelly.Notifications.Zig/src/services/app_runner.zig:149,178 (excerpts)
config.TerminalForUpdate,
&.{ "setsid", terminal, "-e", "bash", "-c", bash_cmd };
```

```cpp
// src/widgets/kfileitemactions.cpp:946-947 (excerpts)
QStandardPaths::locateAll(QStandardPaths::GenericDataLocation, QStringLiteral("kio/servicemenus"),
QStringList fromDisk = KFileUtils::findAllUniqueFiles(paths, QStringList(QStringLiteral("*.desktop")));
```

### Warn when the program starts

The [warning entry point](konsole-launches-with-odytty-as-default/terminal-warning.ts) serves these command names
in `~/.local/bin`.
Each invocation warns on stderr and sends a desktop notification via `notify-send`.
The wrapper then uses `process.execve` to start the corresponding file in `/usr/bin`.
A broken log or unavailable notification service does not prevent an application start.
No wrapper edits vendor code or attempts to run a shell command copied from a warning.

Winetricks `20260125-2` checks a [fixed order][wine] for the graphical shell and Wine Command Prompt.

```sh
# src/winetricks:19563
for term in gnome-terminal konsole Terminal xterm; do
```

Dolphin `26.12.0-1.1` uses the [service menu installer][dolphin] on specific script paths.
The helper gets the warning,
so opening Dolphin alone does not trigger one.

```ini
# /usr/share/knsrcfiles/servicemenu.knsrc:7-8
InstallationCommand=servicemenuinstaller install %f
UninstallCommand=servicemenuinstaller uninstall %f
```

```cpp
// src/settings/contextmenu/servicemenuinstaller/servicemenuinstaller.cpp:222-223,231 (excerpts)
const static bool konsoleAvailable = !QStandardPaths::findExecutable("konsole").isEmpty();
if (konsoleAvailable && execution == ScriptExecution::Konsole) {
    process.start("konsole",
```

VeraCrypt `1.26.31-1.1` includes Konsole in its [filesystem check][vera].
Its [executable search][veraPath] can bypass a user shadow.
The owner chose coverage of `/usr/bin/konsole` for this case and explicit absolute calls.
The account copy of `veracrypt.desktop` also changes `Exec=/usr/bin/veracrypt %f` to `Exec=veracrypt %f`
so a menu launch reaches the startup warning.

```cpp
// src/Core/Unix/CoreUnix.cpp:189-191
{"xterm", xterm_args, NULL},
{"gnome-terminal", gnome_args, gnome_deps},
{"konsole", konsole_args, NULL},

// src/Platform/Unix/Process.cpp:363
const char* defaultDirs[] = {"/usr/local/sbin", "/usr/local/bin", "/usr/sbin", "/usr/bin", "/sbin", "/bin"};
```

Lutris [installer commands][lutris] request the [first installed terminal][lutrisFunction]
from a [separate list][lutrisList] that includes Konsole.

```python
# lutris/installer/commands.py:184-185
if terminal:
    terminal = linux.get_default_terminal()

# lutris/util/linux.py:46-49
"TERMINALS": [
    "xterm",
    "gnome-terminal",
    "konsole",

# lutris/util/linux.py:629-631
terms = get_terminal_apps()
if terms:
    return terms[0]
```

HP Device Manager ships with HPLIP `2:3.26.10-2.1`.
The executable `hp-toolbox` points at the installed Python source.
Its diagnostics and upgrade actions use a common terminal list.

```python
# /usr/share/hplip/toolbox.py:270
ui = import_module(ui_package + ".devmgr5")

# /usr/share/hplip/ui5/devmgr5.py:1849,2204
terminal_cmd = utils.get_terminal()

# /usr/share/hplip/base/utils.py:2008-2013
def get_terminal():
    terminal_list=['gnome-terminal', 'konsole','x-terminal-emulator', 'xterm', 'gtkterm']
    terminal_cmd = None
    for cmd in terminal_list:
        if which(cmd):
            terminal_cmd = cmd +" -e "
```

### A separate terminal choice inside CachyOS Hello

CachyOS Hello `0.28.2-1` has its own [command runner][hello-command] and [terminal helper][hello-helper].
This path is separate from the Cachy-Update tray.
It can request Konsole even with a working `xdg-terminal-exec`.

```rust
// src/gui.rs:48-49
let exit_status = subprocess::Exec::cmd("/usr/share/cachyos-hello/scripts/terminal-helper")
    .args(args.as_slice())
```

```bash
# /usr/share/cachyos-hello/scripts/terminal-helper:48,57,66-72,85-87,91-92 (excerpts)
terminal=""
    ["konsole"]="konsole -e $cmd"
declare -a term_order=(
    "alacritty"
    "rio"
    "ghostty"
    "kitty"
    "wezterm"
    "konsole"
# ...
if [ -z "$terminal" ] || ! command -v "$terminal" &>/dev/null; then
    for entry in "${term_order[@]}"; do
        if command -v "$entry" >/dev/null 2>&1; then
            terminal="$entry"
            break
```

The installed helper matched the upstream source byte for byte.
Its comment gives `TERMINAL` first priority.
The code starts with an empty `terminal` and consults its own ordered list.
At `2026-12-13T10:15:41-05:00` Codex exercised the helper in disposable homes with `TERMINAL=odytty`.
OdyTTY,
`xdg-terminal-exec` and Konsole were all available as harmless stand-ins.
The helper executed Konsole.
Adding an Alacritty stand-in changed the result to Alacritty.
No privileged command ran.

`/var/log/pacman.log:1024,3364` records the installation and subsequent removal of Alacritty.
Of the helper's listed names,
the tray's search path resolved only `konsole` at this check.
The Konsole stub covers that request.
The executable in `/usr/share/applications/cachyos-hello.desktop:7` is the absolute `/usr/bin/cachyos-hello`.
The account copy changes only that line to `Exec=cachyos-hello`,
so menu and shell starts both reach the warning.
The account's autostart entry still has `Hidden=true`.

At `2026-12-13T10:31:55-05:00` Codex checked the installed warning on a private session bus.
Two shell starts and a copy of the menu entry with `--version` reached the real application.
All emitted stderr warnings,
desktop notifications and sanitized `application-start` records.
The private log replaced a high-entropy argument with `[redacted]`.
Running the installed helper with `/usr/bin/true` produced a separate `konsole-blocked` record and notification.
Its command line in the record was `["-e","bash","[redacted]"]`.
The helper redirects stderr at line 102 and returned status `2`.
No graphical maintenance operation was run.

[hello-command]: https://github.com/CachyOS/CachyOS-Welcome/blob/c8f5ba4d09c5f0e3dff5b4bdca5ba197c554c7c0/src/gui.rs?plain=1#L40-L53
[hello-helper]: https://github.com/CachyOS/CachyOS-Welcome/blob/c8f5ba4d09c5f0e3dff5b4bdca5ba197c554c7c0/src/scripts/terminal-helper?plain=1#L48-L104

### References that do not justify a startup warning

- Steam `1.0.0.87-3` ships a terminal list in `/usr/lib/steam/bin_steamdeps.py:429-435`.
  The installed `/usr/lib/steam/steam:303-306` checks an adjacent executable named `steamdeps`,
  which is absent.
  The separate `/usr/bin/steamdeps` resolves to `/usr/bin/true`.
- Unsloth `0.1.920.beta-1` has a fixed list in `/usr/lib/Unsloth/install.sh:1961-1965`.
  It belongs to a generated `launch-studio.sh` used without a terminal.
  The installer skips shortcut creation in Tauri mode at `install.sh:8660-8662`.
  The generated launchers were absent from both the default and Studio data directories.
  The installed desktop entry and the account's `unsloth-studio-handler.desktop` use `unsloth-studio` directly.
- KDE's `ktelnetservice6` reads `TerminalApplication` in `src/schemehandlers/telnet/ktelnetservice.cpp:33`.
  The account sets that value to `odytty`.
  The Kate build plugin loads the embedded terminal in `addons/katebuild-plugin/AppOutput.cpp:77-78`.

### Keep the system stub across upgrades

The installed [system entry point](konsole-launches-with-odytty-as-default/system-konsole.ts)
is a root-owned regular file at `/usr/bin/konsole`.
It requires `/usr/bin/node` (tested with `nodejs 26.15.0-1`) and loads the root-owned copies in
`/usr/local/lib/konsole-launches/`.
The original executable,
Pacman configuration snapshot,
checksums and recovery notes are in `/var/lib/konsole-launches/`.
The rule applies to all users on this machine.

```ini
# /etc/pacman.conf:9-11
[options]
# Keep the diagnostic stub. See /var/lib/konsole-launches/restore.txt before replacing it.
NoUpgrade = usr/bin/konsole
```

Pacman can still upgrade the package,
shared libraries and embedded terminal.
On upgrade,
leave `/usr/bin/konsole.pacnew` in place while tracing.
Keep the rule when merging a replacement `pacman.conf`.
The [temporary AppArmor preview permission](cachyos-apparmor-enforcement-workload-tuning.md)
was removed after comparing the parsed settings.

## Verification

Codex checked the installed files at `2026-12-13T09:10:35-05:00` and exercised them in disposable homes.
The original executable matched both the cached package and the installed package's `mtree` digest.
The user and system copies use the same sanitizer.
The package tests run the built command with stand-ins.

```sh
# From the repository root, as an ordinary user
node doc/troubleshooting/konsole-launches-with-odytty-as-default/check-argument-redaction.ts
node doc/troubleshooting/konsole-launches-with-odytty-as-default/check-launch-record.ts
mise run //package/terminal-exec/cli:buildAndTest
mise run //package/terminal-exec/cli:lint:types
mise run //package/terminal-exec/cli:lint
```

### Working cases

- With the installed dispatcher,
  `gio launch /usr/share/applications/arch-update.desktop` selected `odytty -e arch-update`.
  Changing the disposable KDE default to a different terminal redirected the same desktop entry.
  Use a test terminal for this check.
  The unmodified command on a live desktop starts the updater.
- Invoking `org.kde.StatusNotifierItem.Activate` on the real tray in a private session reached the same command.
  Under nested KWin the packaged OdyTTY ran a harmless updater substitute from a copied desktop entry.
  That substitute identified `/usr/bin/odytty` as its parent.
  No system update ran.
- A private notification collector received all 18 expected calls.
  Each Konsole path and each application shadow was invoked twice.
  The other cases used an unusable state path,
  a non-private log,
  a symlink or closed stderr.
  A stand-in behind each application wrapper received the original arguments,
  including spaces,
  quotes and empty values.
  The blocked command never created its marker.
  Version or help invocations through copies of the desktop entries also reached all four graphical applications.
- The argument and record checks passed.
  Bypassing sanitization in a test copy caused the serialized-record test to fail.
  Removing `O_NOFOLLOW` caused the symlink check to fail.
  An isolated process with user ID zero ignored the untrusted home and state overrides.
- In a private KDE session,
  `kstart --application org.kde.konsole` reached the OdyTTY probe without a blocked request.
  A Winetricks version check through `kstart` reached the real program and produced both warnings and a log entry.
  An absolute `/usr/bin/konsole` launch through `kstart` was blocked and the high-entropy argument was redacted.
- Double Commander,
  Kate and Shelly command templates were exercised with a terminal probe.
  Qt found the account service menu first.
  A filename containing spaces and shell punctuation reached the probe as one argument after `--hold -e`.
  The installed Lutris configuration reader returned `xdg-terminal-exec`.
  These checks do not exercise each application's interactive workflow.
- Pacman `7.1.0.r9.g54d9411-6` upgraded a disposable root from `konsole 26.08.3-1.1` to `26.12.0-1.1`.
  Without the rule Pacman replaced the stub.
  With it the shipped binary became `konsole.pacnew` and `konsoleprofile` still updated.
  Both recovery paths returned `392 total files, 0 altered files` in the test roots.
- During the initial installation all ten package suites reported passing cases,
  including the KDE selection and caught-error logging tests.
  The type check passed and the linter reported `Found 0 warnings and 0 errors.`
  The separate `preference` check still reported `project-not-found` for the existing `task.ts`.
  After test cleanup changed to `mkdtempDisposable` in `52e03e015b`,
  a fresh package run left an empty test directory and reproduced the installed launcher byte for byte.

### Standalone launcher checks at `2026-12-13T10:36:46-05:00`

The [isolated installation test][standalone] in `244a6e1baf` exposed the missing GIO command.
The package supplies both names from `f47b5ce95e`.
Preview requests started a terminal in the control in `50f43924a7`.
The fix in `d8ad664a0c` stops them before terminal selection.
On `2d9561a790` the package build,
all 11 suites and the type check passed.
Oxlint reported no findings.
The separate `project-not-found` warning for `task.ts` persisted.
The installed bundle matched the build and all 24 account manifest checks passed.

Codex traced each installed name separately with only Node and a terminal stand-in on its search path.
A launch with no arguments opened the selected terminal without a child command.
With a command,
an empty argument,
spaces,
shell punctuation and child options survived with and without `--` or `-e`.
Help returned success.
Preview requests returned status `1`.
Neither started a terminal.
Removing the terminal produced `terminal-exec: no terminal emulator found.`

Codex repeated the tray activation with the refreshed account launcher on a private bus under virtual KWin.
For this test,
give the disposable account a copy of `~/.local/state/arch-update/tray_icon` and empty files named
`last_updates_check`,
`last_updates_check_time`,
`last_updates_check_packages`,
`last_updates_check_aur` and `last_updates_check_flatpak` in the same directory.
Without the icon the tray exited with `Failed to access the icon statefile`.
With the empty time file the tray warned `Failed to determine the last Arch-Update check time`.
The separate timer lookup warned `Failed to determine next Arch-Update check time` in the private session.
Both warnings concern menu labels and still permitted activation.
The account copy of `arch-update.desktop` named a harmless marker program by absolute path.
At `2026-12-13T10:36:07-05:00` the marker ran once with no arguments and recorded `/usr/bin/odytty` as its parent.
The terminal exited with the child.
No update ran.

[standalone]: ../../package/terminal-exec/cli/src/standalone-commands.unit.test.ts

### Failure cases and limits

- Without the dispatcher on the test `PATH`,
  GIO chose the system stub.
  The private record included `/usr/share/applications/arch-update.desktop` and `["-e","arch-update"]`.
  `gio launch` itself returned success while the stub blocked the child.
  Inspect the record and child,
  since the launcher's exit status alone cannot establish success.
- Bubblewrap's no-new-privileges setting prevented the GIO launcher from making its usual profile transition.
  Audit event `325178` reported `info="no new privs"`.
  Ordinary launches of copies with help or version options exercised the installed wrappers successfully.
  No GIO profile change was needed.
- `pacman --query --check --check konsole` now reports `392 total files, 1 altered file`.
  For `/usr/bin/konsole`,
  the expected diagnostics are `Modification time mismatch`,
  `Size mismatch` and `SHA256 checksum mismatch`.
  Check any other differences separately.
- A shell or service that calls an application by absolute path can bypass that application's startup warning.
  An absolute request for `/usr/bin/konsole` still reaches the system stub.
  Programs that find Konsole and expect it to work may stop that particular operation.
  Embedded terminal components,
  including Dolphin's terminal panel,
  are outside executable interception.
  A separate container or sandbox can supply its own binaries.
- An already running program can cache old settings.
  Reopen the affected program if it still uses a previous value.
  A session without a functioning desktop notification service can only receive stderr and the private record.
  If the state directory or file is unsafe,
  stderr and the notification report the failed write.

### Changes and removal condition

The KDE regression was captured in `c1d8d75df5` and fixed in `2400df1ff8`.
The command disclosure check in `71d56d47e3` failed on the original logs and passed after `785860d6d7`.
The shared redaction boundary and startup warnings landed in `20d596729e` and `ec60fb0414`.
The system stub and privileged-home handling landed in `1375369b7b` and `3af9de4728`.
Use `git log -- doc/troubleshooting/konsole-launches-with-odytty-as-default` for subsequent revisions.

Retire an application warning when its affected action can use the configured terminal and a probe verifies it.
Remove the blocking stub when the owner has reviewed the remaining launches.
There is no automatic expiry.
The account overrides can mask future vendor changes,
so compare them with package entries on upgrades.

### Upstream filing decision

No upstream issue was filed.
The observed tray path uses a supported dispatcher and can be corrected locally.
The default-directory bug and the command disclosure belonged to this repository.
For other programs,
the source establishes specific fixed choices.
It does not establish that their maintainers promise KDE default integration,
that a generic replacement would preserve each operation,
or that maintainers want a patch.
An upstream fix and acceptance remain unverified.
The evidence does not warrant a vendor prototype.

## Recovery

For system recovery follow the
[installed instructions](konsole-launches-with-odytty-as-default/restore-system-konsole.txt)
at `/var/lib/konsole-launches/restore.txt`.
Use the binary matching the installed package's `mtree` digest.
The saved original can become incompatible after a library upgrade.
Remove just the diagnostic comment and rule,
preserving unrelated Pacman changes.

For the account,
work from the home directory.
Inspect `~/.local/state/konsole-launches/installed.sha256` and check for edits before removing or restoring files.
The private `before/` tree under the same directory mirrors the paths of the original settings.
Merge any newer edits instead of replacing them with older copies.
This account and system recovery can be done independently.

```sh
# ~/.local/state/konsole-launches/installed.sha256
cd -- "$HOME"
sha256sum --check .local/state/konsole-launches/installed.sha256
```

- To stop the warnings,
  remove only the corresponding links to `.terminal-launches/terminal-warning.ts` in `~/.local/bin`.
  For VeraCrypt or CachyOS Hello also remove the corresponding account override in `~/.local/share/applications`.
  Its filename is `veracrypt.desktop` or `cachyos-hello.desktop`.
  The separate `konsole` link still blocks requests even if the system executable has been restored.
- To undo the application routing,
  restore the settings in `before/`.
  Remove the added Lutris setting and the user desktop copies in `applications`,
  `kglobalaccel` and `kio/servicemenus` listed in the manifest if unchanged.
  Run `update-desktop-database "$HOME/.local/share/applications"` and `kbuildsycoca6 --noincremental`.
- Remove the `terminal-exec` and `xdg-terminal-exec` links only after changing their consumers.
  The hidden bundle can be removed once no links reference it.
  Removing the dispatcher can bring back the original GIO fallback.
  Keep it to retain default-terminal routing after the diagnostic ends.
- For every removed launcher,
  remove its resolved filename from `/etc/apparmor.d/local/kstart`.
  Follow the [AppArmor recovery steps](cachyos-apparmor-enforcement-workload-tuning.md) to reload the profile.

[shelly]: https://github.com/Seafoam-Labs/Shelly-ALPM/blob/58e2ded572bd0db1774578d287e6232313527679/Shelly.Notifications.Zig/src/services/app_runner.zig?plain=1#L141-L178
[kio]: https://github.com/KDE/kio/blob/4a93c0a703bd132da1628b73c22f4a5a08ae988f/src/widgets/kfileitemactions.cpp?plain=1#L939-L965
[wine]: https://github.com/Winetricks/winetricks/blob/b76e1ee79ac57d7aceb384f74518fc423265810c/src/winetricks?plain=1#L19546-L19582
[dolphin]: https://github.com/KDE/dolphin/blob/809b7b544e35e2dc7d28598eb46cd37616de1ec5/src/settings/contextmenu/servicemenuinstaller/servicemenuinstaller.cpp?plain=1#L222-L240
[vera]: https://github.com/veracrypt/VeraCrypt/blob/7afc449f2bc69366e8b67b82ad66201325d318c3/src/Core/Unix/CoreUnix.cpp?plain=1#L173-L200
[veraPath]: https://github.com/veracrypt/VeraCrypt/blob/7afc449f2bc69366e8b67b82ad66201325d318c3/src/Platform/Unix/Process.cpp?plain=1#L342-L395
[lutris]: https://github.com/lutris/lutris/blob/b9320331c15b1ca43c13aea8932a99483c8b34a9/lutris/installer/commands.py?plain=1#L180-L191
[lutrisList]: https://github.com/lutris/lutris/blob/b9320331c15b1ca43c13aea8932a99483c8b34a9/lutris/util/linux.py?plain=1#L46-L76
[lutrisFunction]: https://github.com/lutris/lutris/blob/b9320331c15b1ca43c13aea8932a99483c8b34a9/lutris/util/linux.py?plain=1#L627-L637

[activation]: https://github.com/CachyOS/cachy-update/blob/f1d1a6546fc41134a8a3e50daed2da2ba9f47054/src/tray/src/tray.rs?plain=1#L82-L88
[tray]: https://github.com/CachyOS/cachy-update/blob/f1d1a6546fc41134a8a3e50daed2da2ba9f47054/src/tray/src/tray_helpers.rs?plain=1#L23-L35
