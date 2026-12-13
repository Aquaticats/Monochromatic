# GLib 2.90.2 opens Konsole for `Terminal=true` despite Plasma's OdyTTY default

**GIO found Konsole before any code ran that could read the KDE preference.**
It looked for an executable named `xdg-terminal-exec` across the caller's entire `PATH`.
Bazzite supplied that command under `/usr/bin`.
The CachyOS installation lacked it.
GIO then tried specific terminal names,
found `konsole` and launched it.
The dispatcher never ran.

Plasma already named OdyTTY correctly.
The [account installation](#make-the-kde-aware-dispatcher-visible-to-gio) supplies the exact name GIO expects.
The installed launcher follows KDE when the XDG lists contain no explicit IDs.

- [Why GIO searched past the home directory](#did-it-search-every-directory)
- [What changed during the migration](#why-was-the-dispatcher-missing)
- [Why the KDE install omitted the dispatcher](#why-this-plasma-installation-omitted-the-package)
- [Safe reproduction without running the updater](#reproduce-the-lookup-without-an-updater)
- [How to check that changing KDE changes the terminal](#verify-both-the-lookup-and-the-selected-terminal)

Codex checked the installed software,
snapshots and isolated reproductions through `2026-12-13T10:31:31-05:00`.
Owner review remains open.
See [the Konsole incident](konsole-launches-with-odytty-as-default.md) for the warning log,
application overrides,
system stub and recovery.

## Symptom

At `2026-12-13T08:37:13-05:00` the user journal recorded focus on a Konsole window.
The audit trail for PID `866164` contains `/usr/bin/konsole -e arch-update`.
Its child `866176` ran `arch-update`.
The observed command and the reproduced tray launch agree.
Neither the journal nor the argument vector establishes which button the user pressed.

Plasma `6.8.4-1.1` already had these settings.
The installed desktop entry for OdyTTY `0.17.5-1` exists and declares `X-TerminalArgExec=-e`.

```ini
# ~/.config/kdeglobals:110-111 under [General]
TerminalApplication=odytty
TerminalService=io.unfinished_works.odytty.desktop
```

There was no terminal-selection error while Konsole was available.
With only OdyTTY available,
GIO returned `g-io-error-quark: Unable to find terminal required for application (0)`.
Both outcomes follow from the same lookup.

## Root cause

### Who chose Konsole?

Cachy-Update `4.5.1-1` hands a desktop entry to GIO.
The [tray launch helper](konsole-launches-with-odytty-as-default.md#how-the-updater-selects-a-terminal)
calls `DesktopAppInfo::launch`.
The installed entry names the command and requests a terminal.
It contains neither a terminal name nor a working-directory override.

```ini
# /usr/share/applications/arch-update.desktop:19-21
Type=Application
Terminal=true
Exec=arch-update
```

The running tray had loaded `/usr/lib/libgio-2.0.so.0.9000.2` from `glib2 2.90.2-1.1`.
GLib [reads the flag][flag].
It [passes the search path][launch] to `prepend_terminal_to_vector`.

```c
// gio/gdesktopappinfo.c:2019 (excerpt)
info->terminal = g_key_file_get_boolean (key_file, G_KEY_FILE_DESKTOP_GROUP,
                                         G_KEY_FILE_DESKTOP_KEY_TERMINAL, NULL) != FALSE;

// gio/gdesktopappinfo.c:3123-3125
if (info->terminal && !prepend_terminal_to_vector (&argc, &argv,
                                                   g_environ_getenv (envp, "PATH"),
                                                   info->path))
```

### Did it search every directory?

Yes.
GIO searches **one executable name across all directories** before moving to the next name.
The [ordered candidates][names] include the external dispatcher and a fixed set of terminals.
Neither `odytty` nor the repository command `terminal-exec` appears in the list.

```c
// gio/gdesktopappinfo.c:2861-2874
} known_terminals[] = {
  { "xdg-terminal-exec", NULL },
  { "kgx", "-e" },
  { "gnome-terminal", "--" },
  { "mate-terminal", "-x" },
  { "xfce4-terminal", "-x" },
  { "tilix", "-e" },
  { "konsole", "-e" },
  { "nxterm", "-e" },
  { "color-xterm", "-e" },
  { "rxvt", "-e" },
  { "dtterm", "-e" },
  { "xterm", "-e" }
};
```

For each candidate the [outer loop][choose] calls the [path search][path].
It accepts an executable that is not a directory.
A matching program ends selection.
The [argument builder][argv] inserts an option only when the table specifies one.

```c
// gio/gdesktopappinfo.c:2893-2902 (excerpt)
found_terminal = GLIB_PRIVATE_CALL (g_find_program_for_path) (known_terminals[i].exec,
                                                              path, working_dir);
if (found_terminal != NULL)
  {
    term_arg = known_terminals[i].exec_arg;
    break;
  }

// glib/gutils.c:462-510 (excerpts)
p = path;
do
  {
    /* ... */
    if (g_file_test (startp, G_FILE_TEST_IS_EXECUTABLE) &&
        !g_file_test (startp, G_FILE_TEST_IS_DIR))
      {
        /* ... */
        return ret;
      }
    /* ... */
  }
while (*p++ != '\0');

// gio/gdesktopappinfo.c:2917-2924 (excerpts)
real_argv[i++] = found_terminal;
if (term_arg)
  real_argv[i++] = g_strdup (term_arg);
for (int j = 0; j < *argc; j++)
  real_argv[i++] = the_argv[j];
```

A dispatcher in the last directory therefore beats a Konsole executable in the first.
GIO passes `arch-update` directly to `xdg-terminal-exec`.
When it picks Konsole itself,
it supplies `-e`.
The search ends before the selected program runs.
An executable dispatcher that later exits unsuccessfully does not cause GIO to try Konsole.

### Is GLib misconfigured?

No local GLib configuration defect surfaced.
`pacman --query --check --check glib2 gsettings-desktop-schemas` reported zero altered files
among 741 and 238 files respectively.
A case-insensitive search for `terminal` in the release's `meson.options` found no build option for this choice.
The installed schema package was `gsettings-desktop-schemas 51.0-1`.
The account and a fresh in-memory backend both reported `exec='xdg-terminal-exec'` and `exec-arg='--'`
for `org.gnome.desktop.default-applications.terminal`.
A setting containing that string supplies no executable.
The [schema descriptions][schema] explicitly mark both keys as ignored.

```xml
<!-- schemas/org.gnome.desktop.default-applications.gschema.xml.in:57-58,68-69 (excerpts) -->
DEPRECATED: This key is deprecated and ignored.
The default terminal is handled in GIO.

DEPRECATED: This key is deprecated and ignored.
The default terminal and how to invoke it is handled in GIO.
```

The fallback in this GLib version never reads `kdeglobals`,
`xdg-terminals.list` or `TERMINAL`.
An external command can read terminal preferences once GIO has found and started it.

### Why was the dispatcher missing?

The old system supplied it outside the home directory.
There is no evidence that a working `~/.local/bin/xdg-terminal-exec` was removed.

#### The Bazzite installation

The [OdyTTY switch record](../handover/odytty-interim-switch.md) at `2026-11-02T22:05:13-05:00`
recorded a graphical test and `--print-id --print-cmd` selecting `odytty.desktop`.
The [saved NVMe files][archive] explain how that worked.
The archive is now under `/mnt/encrypted/old-nvme-live-files-2026-11-28`.

- Both saved deployments under `root/ostree/deploy/*/deploy/*` identify themselves in `usr/lib/os-release`
  as Bazzite testing builds `45.20261112.2` and `45.20261115.2`.
  Both contain executable `/usr/bin/xdg-terminal-exec`.
- In each deployment the installed database `usr/share/rpm/rpmdb.sqlite` and the base image database
  `usr/lib/sysimage/rpm-ostree-base-db/rpmdb.sqlite` identify `xdg-terminal-exec-0.14.3-1.fc45.noarch`
  as the owner.
  Codex read the databases in immutable,
  read-only mode,
  checked the empty write-ahead logs,
  joined `Basenames`,
  `Name` and `Packages`,
  and matched the RPM file index,
  full path and SHA-256 in all four headers.
  Both executable files had digest `4b488b4ea9c3cefe1c1f7fde5915d87c934678b044d90c828eeddddb3afbf350`.
- The archived home contained `~/.local/bin/git`.
  Both terminal launcher names were absent under `~/.local/bin`.
  It contained `~/.config/xdg-terminals.list` with `odytty.desktop` and a matching entry under
  `~/.local/share/applications/` pointing to `~/AppImages/odytty.appimage`.
  The KDE service name matched that ID.
- Both saved systems also contained `/usr/share/xdg-terminal-exec/kde-xdg-terminals.list`.
  Its sole active line was `org.kde.konsole.desktop`.
  The user preference and the working AppImage entry took precedence over that system choice.

#### The CachyOS installation

The retained `/var/log/pacman.log` starts at `2026-11-16T20:30:16-05:00`.
Line 106 records GLib.
Lines 618 and 1150 record `xdg-utils` and Cachy-Update.
Lines 1336 and 1355 record Konsole and Plasma.
Line 1862 records a request to install OdyTTY.
The local package database dates its installation to `2026-11-16T21:21:15-05:00`.
It supplies `/usr/bin/odytty` and `/usr/share/applications/io.unfinished_works.odytty.desktop`.
The old `odytty.desktop` is absent.

`pacman --query --list xdg-utils` shows that `xdg-utils 1.2.1-2` supplies `xdg-open`
and no `xdg-terminal-exec`.
The `glib2` file list includes `gio` and `gsettings` but no dispatcher.
Neither `glib2` nor `odytty` declares the dispatcher as a dependency.
`pacman --sync --info xdg-terminal-exec` identified a separate package in `extra`,
version `0.14.4-1`.
The local database had no such package and the retained log had no matching transaction.
Logs alone cannot establish that no copy ever existed.
The OdyTTY request itself lacks a corresponding installation line in this log.

The repository also had a launcher.
At migration its [package manifest](../../package/terminal-exec/cli/package.json) exposed only `terminal-exec`.

```jsonc
// package/terminal-exec/cli/package.json:9-11 before the GIO alias
"bin": {
  "terminal-exec": "dist/final/node/index.mjs"
}
```

Both homes had the workspace command `node_modules/.bin/terminal-exec`.
Neither exposed `xdg-terminal-exec` there.
The workspace bin directory was outside the tray's search path.
Adding it at that point would still have left a name mismatch.
The [migration runbook][migration] called for selective configuration restoration,
but the procedure at the time had no check for this system command.
The migration left the graphical session without the external dispatcher.
It cannot establish which restore steps ran,
or that anyone deleted a file.

#### Why this Plasma installation omitted the package

**CachyOS has no blanket exclusion of `xdg-terminal-exec`.**
The KDE package group supplies a terminal that GIO recognizes.
The stock combination can launch the updater without a separate dispatcher.
That explains why the omission can go unnoticed.
It does not establish the distribution maintainers' intent.

At `2026-11-16T20:32:22-05:00`,
the installer command in `/var/log/pacman.log:558` explicitly requested `cachy-update`,
`cachyos-kde-settings`,
`konsole` and `plasma-desktop`.
The 43 names from `ark` through `xsettingsd` match the [historical KDE group][old-kde] in order.
Several revisions match.
The [current group][current-kde] differs in other packages but retains all these choices.
Neither list requests a dispatcher.
The [original updater package][old-pkg] and installed `cachy-update 4.5.1-1` depend on GLib and XDG utilities.
Neither lists `xdg-terminal-exec` as a required or optional dependency.

```yaml
# src/modules/netinstall/netinstall.yaml:200,221,228 in the matching revision (excerpts)
- cachy-update
- konsole
- plasma-desktop
```

```sh
# cachy-update/PKGBUILD:10-11 for 4.4.7-1
depends=('bash' 'systemd' 'pacman' 'pacman-contrib' 'archlinux-contrib' 'curl' 'fakeroot' 'util-linux'
         'htmlq' 'diffutils' 'hicolor-icon-theme' 'glibc' 'libgcc' 'glib2' 'xdg-utils')
```

CachyOS [added Cachy-Update to KDE and GNOME][added-updater] on `2026-02-28`.
The [Arch archive][arch-archive] starts with `0.14.3-2` on `2026-09-18`.
The package was available before this installation.
CachyOS [added a separate compositor settings package][added-settings] on `2026-11-22`.
Its [dependencies][compositor-deps] include the dispatcher.
Its [new-account preferences][compositor-list] name Alacritty and Kitty.

```sh
# cachyos-compositor-settings/PKGBUILD:24-27
    xdg-desktop-portal
    xdg-desktop-portal-gtk
    xdg-terminal-exec
)
```

```text
# etc/skel/.config/xdg-terminals.list:1-2 in cachyos-compositor-settings 1.0.0
Alacritty.desktop
kitty.desktop
```

At `2026-12-13T10:12:36-05:00`,
`pacman --sync --info --info xdg-terminal-exec` listed `cachyos-compositor-settings` under `Required By`.
That package itself had `Required By` set to `None`.
Neither name appears in the checked Calamares package list.
Package availability alone does not show automatic installation on another desktop.

On `2026-12-11` a Plasma user [requested this exact addition][request] in CachyOS issue `#1090`.
The [updater maintainer][reply] explained that maintaining an application-specific terminal list would duplicate
a responsibility shared by every `Terminal=true` application.
He preferred an upstream solution and [welcomed the distribution workaround][support].
The [closed updater pull request][updater-pr] proposed a new launcher inside the updater.
Its closure addressed that implementation.
The KDE packaging request remained open when checked.
Codex found no published KDE rejection in the installer history,
CachyOS issue and pull request discussions or the public forum.

For this account see the [package comparison](../planning/xdg-terminal-exec-on-cachyos.md).
Installing the reference script would leave the user command first.
Writing a fixed terminal ID into `xdg-terminals.list` would override Plasma for both commands.

[old-kde]: https://github.com/CachyOS/cachyos-calamares/blob/8da1369f82aab092a9f9df64eb749717d99b336d/src/modules/netinstall/netinstall.yaml?plain=1#L197-L239
[current-kde]: https://github.com/CachyOS/cachyos-calamares/blob/2462d7a6124a1989d0d9747f67a0e97376e18f3d/src/modules/netinstall/netinstall.yaml?plain=1#L214-L255
[old-pkg]: https://github.com/CachyOS/CachyOS-PKGBUILDS/blob/b88052028a039c5df1510bb40f374ef87fae15fe/cachy-update/PKGBUILD?plain=1#L3-L25
[added-updater]: https://github.com/CachyOS/cachyos-calamares/commit/888f6149cb2310731a3205d06596fd8a7bae6ab5
[arch-archive]: https://archive.archlinux.org/packages/x/xdg-terminal-exec/#:~:text=xdg-terminal-exec-0.14.3-2-any.pkg.tar.zst
[added-settings]: https://github.com/CachyOS/CachyOS-PKGBUILDS/commit/4e0a67ca24d6694be608432fbb891936840d87f7
[compositor-deps]: https://github.com/CachyOS/CachyOS-PKGBUILDS/blob/ccf941f0195c90bea45da1ff925f334af0a354e6/cachyos-compositor-settings/PKGBUILD?plain=1#L13-L27
[compositor-list]: https://github.com/CachyOS/cachyos-compositor-settings/blob/1b7ba96502adf7c1d346a817f828fd4fd4ba997e/etc/skel/.config/xdg-terminals.list?plain=1#L1-L2
[request]: https://github.com/CachyOS/CachyOS-PKGBUILDS/issues/1090#issuecomment-7615340955
[reply]: https://github.com/CachyOS/CachyOS-PKGBUILDS/issues/1090#issuecomment-7615943132
[support]: https://github.com/CachyOS/CachyOS-PKGBUILDS/issues/1090#issuecomment-7618953689
[updater-pr]: https://github.com/CachyOS/cachy-update/pull/43#issuecomment-7424365388

#### What was visible to the tray?

The still-running `/usr/lib/arch-update/arch-update-tray` process,
PID `6389`,
started at `2026-12-09T12:04:50-05:00`.
The initial `PATH` from `/proc/6389/environ` contained 15 entries,
13 distinct.
The order,
with the home directory abbreviated,
was as follows.

```text
# /proc/6389/environ, PATH only, one directory per line
~/.cargo/bin
~/.local/bin
~/.cargo/bin
~/.local/bin
~/.local/share/pnpm/bin
/opt/rocm/bin
/usr/local/sbin
/usr/local/bin
/usr/bin
~/.jbcontext/bin
~/.local/share/monochromatic-dev/toolchain-global/exposure
/usr/bin/site_perl
/usr/bin/vendor_perl
/usr/bin/core_perl
/usr/lib/rustup/bin
```

Codex compared the directories with ZFS snapshots on both sides of the observed launch.
Snapshot names use UTC.
The times here include the local offset.

- Home at `2026-12-13T08:00:03-05:00` and `2026-12-13T09:00:00-05:00` had the KDE settings shown in **Symptom**.
  All five distinct home paths lacked the dispatcher and the candidates ahead of Konsole.
  The `~/.local/bin/git` link was present as a control.
  There was no desktop-specific or generic terminal list under the account's XDG search directories.
- Root at `2026-12-12T19:00:03-05:00` and `2026-12-13T09:00:00-05:00`
  was checked read-only in a private mount namespace.
  In the eight system directories,
  the first match was `/usr/bin/konsole`.
  `/usr/bin/odytty` was also present.
  The original Konsole matched the saved pre-stub executable.
  The tray,
  GIO library,
  updater desktop file and OdyTTY entry matched their installed counterparts.
- The account links for `terminal-exec` and `xdg-terminal-exec` were created at `2026-12-13T09:00:43-05:00`,
  43 seconds after the later pair of snapshots.
  Both point to `.terminal-launches/index.mjs` under `~/.local/bin`.
  The running tray already searched that directory.

The snapshots and audit records support this reconstruction.
The original lookup was not under a system call trace.
A transient file between snapshots or a process changing its own environment would require separate evidence.

## Verification

The checks use GLib tag `2.90.2` and Cachy-Update `4.5.1-1`.
They isolate the terminal choice from the behavior of any real terminal.
**Do not run the real updater entry in a normal session as a probe.**
It can start a system update.
The examples use an empty environment,
a private home and harmless substitutes.
Inspect each printed directory and remove only that disposable directory after the check.

At `2026-12-13T09:53:49-05:00` Codex ran the Bash examples extracted from the rendered Markdown.
The tray check found the installed launcher and interpreter.
The isolated tests reproduced the missing-terminal error and both successful launch paths.
The KDE test reached both expected stand-ins without running the updater.

### Check the actual tray's search path

A shell can have different startup files and a different `PATH`.
On this host the tray's Linux process name is truncated to `arch-update-tra`.
In Bash,
check the executable path before reading the process's initial environment.
The filter emits only the value of `PATH` to the shell.

```bash
# Read the tray's initial PATH without printing the rest of its environment.
tray=$(pgrep --euid "$UID" --exact arch-update-tra)
if test "$(readlink "/proc/$tray/exe")" = /usr/lib/arch-update/arch-update-tray; then
  tray_path=$(sed --null-data --quiet 's/^PATH=//p' "/proc/$tray/environ" | tr --delete '\000')
  PATH="$tray_path" type -P xdg-terminal-exec node odytty
fi
```

At `2026-12-13T09:49:55-05:00` this returned `~/.local/bin/xdg-terminal-exec`,
`/usr/bin/node` and `/usr/bin/odytty` as absolute paths.
Check each line.
With zero or multiple matching processes,
identify the intended tray PID before interpreting an empty result.
This check complements the controlled launch and cannot detect a later in-process environment change.

### Reproduce the lookup without an updater

Run this in a disposable Bash session.
Each terminal name is a link to `/usr/bin/true`.
The desktop file also runs `/usr/bin/true`.

```bash
# Run in Bash with GLib, strace and GNU coreutils installed.
mkdir --parents "$HOME/temp/agent"
chmod 700 "$HOME/temp/agent"
probe=$(mktemp --directory "$HOME/temp/agent/gio-terminal-XXXXXXXX") || exit
mkdir "$probe"/{early,late,extra,run}
chmod 700 "$probe/run"
printf '%s\n' '[Desktop Entry]' Type=Application Name=Probe Terminal=true Exec=/usr/bin/true > "$probe/test.desktop"
ln --symbolic /usr/bin/true "$probe/early/odytty"
ln --symbolic /usr/bin/true "$probe/early/terminal-exec"
ln --symbolic /usr/bin/true "$probe/extra/konsole"
ln --symbolic /usr/bin/true "$probe/late/xdg-terminal-exec"
for search in early early:extra early:extra:late; do
  printf '\n%s\n' "$search"
  env --ignore-environment HOME="$probe" XDG_RUNTIME_DIR="$probe/run" TMPDIR="$probe" \
    LC_ALL=C GSETTINGS_BACKEND=memory TERMINAL=odytty PATH="$probe/${search//:/:$probe/}" \
    /usr/bin/strace --follow-forks --trace=access,execve --string-limit=256 \
    /usr/bin/gio launch "$probe/test.desktop" 2>&1 |
    grep --extended-regexp 'xdg-terminal-exec|/konsole|Unable to find terminal'
done
printf 'Probe directory %s\n' "$probe"
```

- `early` contains OdyTTY and the shorter launcher name.
  Expect `gio` to report `Unable to find terminal required for application`.
- `early:extra` adds Konsole.
  Expect the final `execve` to invoke `extra/konsole -e /usr/bin/true`.
- `early:extra:late` adds the dispatcher last.
  Expect `late/xdg-terminal-exec /usr/bin/true` with no `-e`.
  The lookup never reaches Konsole.

### Replay the updater's search

Codex repeated the real `arch-update.desktop` launch in a disposable home
with a harmless updater and a copy of the tray's directory order,
including both duplicate entries.
`strace` recorded the executable checks and child processes.

- With no dispatcher,
  GIO made 15 unsuccessful `access(..., X_OK)` checks for `xdg-terminal-exec`.
  It then made 15 each for `kgx`,
  `gnome-terminal`,
  `mate-terminal`,
  `xfce4-terminal` and `tilix`.
  It selected `konsole -e arch-update` even with OdyTTY and `terminal-exec` in the first directory.
- A dispatcher in the final directory won even with a dangling symlink,
  a non-executable file
  or a directory of the same name in the first directory.
  Each case ran `xdg-terminal-exec arch-update`.
- With a dispatcher linked to `/usr/bin/false`,
  `gio launch` returned success for starting the child.
  The trace showed that child exiting unsuccessfully and no Konsole retry.
  Check the child command as well as the exit status of `gio`.
- With only the unrecognized terminal names,
  GIO exhausted its list and failed.
  No terminal executed.

A separate `GioUnix.DesktopAppInfo.launch` test used an in-memory GSettings backend.
Codex set `exec='odytty'` and `exec-arg='--sentinel'`,
read them back in the same process
and then repeated the launch with `TERMINAL=odytty`.
Without the dispatcher all three cases,
including the original defaults,
gave `konsole -e arch-update`.
Adding the dispatcher gave `xdg-terminal-exec arch-update`.

### Determine what the old command would have done

This is a separate question from whether GIO ever found that command.
Codex ran the saved Fedora executable and the Arch package payload without installing either.
The Arch archive matched the SHA-256 in Pacman's sync database.
The Fedora command differed from upstream `v0.14.3` only in the shell path on its first line.
The [configuration search][xtePaths] includes desktop-specific and generic lists.
[Entry selection][xteIds] tries explicit IDs before a fallback scan.

```sh
# xdg-terminal-exec:148-156,1060 (excerpts)
for xte__dir in ${XDG_CONFIG_HOME:-"${HOME}/.config"}${IFS}${XDG_CONFIG_DIRS:-/etc/xdg}; do
  # ...
  XTE__CONFIGS=${XTE__CONFIGS:+${XTE__CONFIGS}:}${xte__dir%/}/xdg-terminals.list
done
# append xdg-terminal-exec dirs in XDG_DATA_DIRS to config hierarchy for distro/upstream level defaults
for xte__entry_id in ${XTE__ENTRY_IDS}${XTE__LF}//fallback_start//${XTE__LF}$XTE__FALLBACK_ENTRY_IDS; do
```

The tests used private Bubblewrap namespaces,
no network,
a fresh home,
`XDG_CURRENT_DESKTOP=KDE`,
`XTE_CACHE_ENABLED=false` and the installed system desktop entries.
Each executable saw its distribution's terminal lists.
The AppImage control added the archived entry and a harmless executable at the old `TryExec` path.
Only the reference programs received `--print-id --print-cmd -- arch-update`.
They printed their choices without starting a terminal.

- The old user list with its matching AppImage entry chose `odytty.desktop` in both tests.
- On the current desktop entries,
  the Bazzite system list selected Konsole when the user list was absent
  or still named the missing `odytty.desktop`.
  Using only the archived executable without Bazzite's system lists selected OdyTTY here.
  Testing the script alone would miss that difference.
- Arch's `0.14.4-1` selected `io.unfinished_works.odytty.desktop` with no list and with the stale user list.
  It still selected OdyTTY after changing only KDE to Konsole.
  This fallback result depends on the available desktop entries.
- Explicitly listing `io.unfinished_works.odytty.desktop` selected OdyTTY in both distributions.
  Explicitly listing `org.kde.konsole.desktop` selected Konsole in both.

The historical list worked with the historical entry.
Its absence on CachyOS cannot explain this GIO fallback because no reference command ran.

## Verified workarounds

### Make the KDE-aware dispatcher visible to GIO

On this account the [installed launcher](konsole-launches-with-odytty-as-default.md#follow-the-selected-terminal)
is available under both names.
The [package manifest](../../package/terminal-exec/cli/package.json) now supplies both from one build.

```jsonc
// package/terminal-exec/cli/package.json:9-12
"bin": {
  "terminal-exec": "dist/final/node/index.mjs",
  "xdg-terminal-exec": "dist/final/node/index.mjs"
}
```

The [repository resolver](../../package/terminal-exec/cli/src/resolve.ts) checks explicit XDG entries first
and uses KDE when that list is empty.

```ts
// package/terminal-exec/cli/src/resolve.ts:210-218 (excerpts)
if (configEntryIds.length
  > 0)
  return configEntryIds;

const kdeId = await kdeTerminalService();
```

If both names are missing,
use the [fresh account installation](../../package/terminal-exec/cli/README.md#fresh-account-installation-for-gio).
It restores the dispatcher without changing Konsole or KDE.
The build at `2026-12-13T09:58:34-05:00` reproduced the installed entry point and resolver byte for byte.
A disposable install refused to overwrite a regular file,
a dangling link or an existing bundle.
Repeating the installation kept the original files.

With an existing working `~/.local/bin/terminal-exec` installation,
this exposes the name GIO expects without overwriting an existing file.

```sh
# ~/.local/bin/xdg-terminal-exec, only when the link is missing
test -x "$HOME/.local/bin/terminal-exec" &&
  ln --symbolic --no-target-directory terminal-exec "$HOME/.local/bin/xdg-terminal-exec"
```

The installed links on this account point directly to the same bundle.
A caller must see both the link and its Node interpreter.
A process started with a different `PATH` can still miss either one.
The [previous resolver defect][resolver] only affected the repository command after discovery.
The corrected command reads `$HOME/.config/kdeglobals` when `XDG_CONFIG_HOME` is unset.

A selected executable can still fail to start.
AppArmor denied a copy under a disposable home with `EACCES`.
The ordinary installation passed with the original GIO policy.
The [AppArmor check][aa-check] records the temporary one-file rule and the denial after its removal.
This was a separate test failure after selection.

At `2026-12-13T10:29:52-05:00` Codex checked an offline project installation.
It supplied both command names without the Arch package.
GIO needed a [temporary AppArmor rule][isolated-pnpm] for the generated file in the disposable project.
At `2026-12-13T10:31:31-05:00` the refreshed account copy passed under the original profile.
Both the direct command and the updater desktop file followed the disposable KDE choice in both directions.
Without the dispatcher,
GIO picked the Konsole stand-in for both choices.
Neither `/usr/bin/xdg-terminal-exec` nor `/usr/share/xdg-terminal-exec` existed.

[isolated-pnpm]: cachyos-apparmor-enforcement-workload-tuning.md#gio-with-the-package-command-at-2026-12-13t103002-0500

### Verify both the lookup and the selected terminal

The test requires the current repository dispatcher under the account's `xdg-terminal-exec` name,
`/usr/bin/node` and the CachyOS desktop entries.
It exercises the real desktop file with an isolated `PATH`.
The updater,
OdyTTY and Konsole names all point to `/usr/bin/true`.
The test changes only the disposable KDE preference.

```bash
# Run in Bash inside the graphical account. Test stand-ins accept any arguments.
mkdir --parents "$HOME/temp/agent"
chmod 700 "$HOME/temp/agent"
probe=$(mktemp --directory "$HOME/temp/agent/gio-default-XXXXXXXX") || exit
mkdir "$probe"/{bin,run,.config,share,share/applications}
chmod 700 "$probe/run"
ln --symbolic /usr/bin/true "$probe/bin/odytty"
ln --symbolic /usr/bin/true "$probe/bin/konsole"
ln --symbolic /usr/bin/true "$probe/bin/arch-update"
ln --symbolic /usr/bin/node "$probe/bin/node"
ln --symbolic "$HOME/.local/bin/xdg-terminal-exec" "$probe/bin/xdg-terminal-exec"
cp /usr/share/applications/{io.unfinished_works.odytty,org.kde.konsole}.desktop "$probe/share/applications/"
for terminal in io.unfinished_works.odytty org.kde.konsole; do
  printf '%s\n' '[General]' "TerminalService=$terminal.desktop" > "$probe/.config/kdeglobals"
  env --ignore-environment HOME="$probe" PATH="$probe/bin" XDG_RUNTIME_DIR="$probe/run" \
    LC_ALL=C XDG_DATA_DIRS="$probe/share" XDG_CONFIG_DIRS="$probe/.config" XDG_CURRENT_DESKTOP=KDE \
    TMPDIR="$probe" GSETTINGS_BACKEND=memory /usr/bin/strace --follow-forks --trace=execve --string-limit=256 \
    /usr/bin/gio launch /usr/share/applications/arch-update.desktop 2>&1 |
    grep --extended-regexp 'execve\("[^"]*/(xdg-terminal-exec|odytty|konsole)"|Unable to'
done
printf 'Probe directory %s\n' "$probe"
```

Both runs must reach `xdg-terminal-exec arch-update`.
The child must change from `odytty -e arch-update` to `konsole -e arch-update`.
Codex observed both.
The [private tray activation test](konsole-launches-with-odytty-as-default.md#working-cases)
also reached the OdyTTY probe.
This check isolates the dispatcher.
It cannot prove a different desktop process inherited the correct search path.

### Why the test uses the packaged Konsole entry

The account has a [legacy desktop shortcut][shortcut] that redirects requests for the old desktop ID.
Using that shortcut as the alternate terminal would invalidate the test.
The [desktop entry scan](../../package/terminal-exec/cli/src/scan.ts) lets a user entry replace a system ID.
The [validator](../../package/terminal-exec/cli/src/validate.ts) requires the `TerminalEmulator` category
even for an explicitly selected entry.
The shortcut omits that category to prevent the launcher from selecting itself.

At `2026-12-13T10:01:31-05:00` Codex traced each child separately with `strace --follow-forks --output-separately`.
With the packaged entries and Konsole selected,
the Konsole stand-in ran.
With the account shortcut and the account's two KDE terminal settings copied into a disposable home,
the OdyTTY stand-in ran.
Changing those settings to name Konsole while keeping the shortcut also reached OdyTTY.
It was the only eligible terminal left in that fixture.
Each test started the dispatcher exactly once.

[shortcut]: konsole-launches-with-odytty-as-default/org.kde.konsole.desktop

## What does not work

- Changing Plasma's default again cannot add a missing executable to GIO's search.
- Editing the deprecated GNOME keys or exporting `TERMINAL` left the trace unchanged.
- Exposing only `terminal-exec`,
  installing only OdyTTY or removing Konsole cannot teach GIO a new name.
  Another recognized terminal can win,
  or the launch can fail entirely.
- Copying the AppImage-era list cannot restore its missing desktop entry.
  A stale explicit list can also take precedence over the repository launcher's KDE lookup.
- **Older builds can run a command requested as a preview.**
  Before the fix,
  `--print-id --print-cmd -- arch-update` reached the terminal stand-in with `-e arch-update` for both KDE choices.
  The [current parser](../../package/terminal-exec/cli/src/cli.ts) recognizes preview requests.
  The installed commands return status `1` without starting the terminal or printing child arguments.
  Use the [stand-in check](#verify-both-the-lookup-and-the-selected-terminal) to inspect the selected command.

  ```ts
  // package/terminal-exec/cli/src/cli.ts:88-89
  if ((arg === '--test') || arg.startsWith('--print-',))
    return 'unsupported-preview';
  ```

- The theory that this GLib predates support for `xdg-terminal-exec` is contradicted by the installed trace,
  the [candidate list][names] and the [upstream test][test].

## Version boundary

The installed release and upstream development differ.
After the `2.90.2` tag,
GLib merged XDG Intents support in `!4797`.
The development code checked on `2026-12-13T09:44:27-05:00` names a [terminal interface][interface],
[looks up its default handler][intent] and [checks the session bus and handler before spawning][newer].

```c
// gio/gdesktopappinfo.c:89,3851-3855,4116-4118,4153-4155 (development branch excerpts)
#define INTENT_FDO_TERMINAL1        "org.freedesktop.Terminal1"
terminal_info =
  (GDesktopAppInfo *) g_desktop_app_info_get_default_for_intent (INTENT_FDO_TERMINAL1,
                                                                 NULL);
if (terminal_info == NULL || terminal_info->app_id == NULL)
  /* ... */
terminal_info = g_desktop_app_info_get_default_terminal_launcher (info);
if (session_bus && terminal_info)
  /* ... */
else
  {
    success = g_desktop_app_info_launch_uris_with_spawn (info,
```

This path is absent from the version that launched Konsole.
Recheck the loaded library and session-bus handler after a GLib upgrade.
Whether a future installed stack will route this request to OdyTTY is untested.

## Upstream filing decision

**Nothing to add.**
Codex checked GNOME's issue and merge request records via the public GitLab APIs.
The issue pages returned HTTP `406` in the verification browser.
The tracker IDs identify those records.
The source links use the matching GNOME GitHub mirror.
No issue,
comment or patch was submitted.

1.  **Responsibility.**
    The silent built-in fallback belongs to GLib.
    The missing external program is an installation gap.
    The installed GIO selected the dispatcher as soon as it was available.
2.  **Feasibility.**
    GLib already changed this selection mechanism.
    Merge request `!2839` landed at `2022-10-26T17:03:25Z`.
    Its support for an external dispatcher is in the installed source and the running library.
3.  **Supported use.**
    The [terminal launch test][test] covers the dispatcher and its argument convention.

    ```c
    // gio/tests/desktop-app-info.c:1746-1747,1754-1755
    if (g_str_equal (terminal_name, "xdg-terminal-exec"))
      return NULL;
    if (g_str_equal (terminal_name, "konsole"))
      return "-e";
    ```

4.  **Contribution policy.**
    The [reporting instructions][reports] direct bugs to GNOME.
    The [contributing guide][contribute] welcomes reports and tests.
    The checked tree had no issue or merge request templates.
    Searches for AI-assisted submissions found proposed policy `!5545`,
    still open at the check.
    It discourages pasted model output.
    It was not an adopted rule in the checked contributing guide.
5.  **Disposition.**
    The GitHub mirror has issues disabled.
    GNOME closed preferred-terminal issue `#338` at `2022-10-27T18:54:50Z`.
    Note `1583827` cites the dispatcher support due in stable GLib `2.76.0`.
    Related reports include `#1984`,
    `#2158`,
    `#2293` and `#2484`.
    In `!4503` note `2355346` and `#3749` note `2509987`,
    maintainers declined more hardcoded terminal names.
    Note `1076172` on `#338` explains the reason.
    A separate dispatcher can change independently while the specification evolves.
6.  **Applicability.**
    The deployed implementation already contains the change for `#338`.
    The installation and controlled launches exercise that implementation,
    including negative cases.
    Another GLib patch would not restore an absent program.
    No upstream prototype was made.

[aa-check]: cachyos-apparmor-enforcement-workload-tuning.md#gio-test-launcher-at-2026-12-13t095802-0500
[archive]: ../decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md
[migration]: ../runbook/migrate-bazzite-to-cachyos-zfsbootmenu.md#restore-applications-and-personal-state
[resolver]: konsole-launches-with-odytty-as-default.md#why-installing-the-old-repository-launcher-alone-would-fail
[flag]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c?plain=1#L2015-L2021
[launch]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c?plain=1#L3123-L3136
[names]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c?plain=1#L2861-L2874
[choose]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c?plain=1#L2893-L2902
[path]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/glib/gutils.c?plain=1#L462-L513
[argv]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c?plain=1#L2910-L2928
[schema]: https://github.com/GNOME/gsettings-desktop-schemas/blob/1db238b6a349ea7fae6f1c0713afe04d1bb7ea5c/schemas/org.gnome.desktop.default-applications.gschema.xml.in?plain=1#L51-L71
[test]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/tests/desktop-app-info.c?plain=1#L1743-L1755
[xtePaths]: https://github.com/Vladimir-csp/xdg-terminal-exec/blob/065925df9f419008159258ae169018bfd23df71b/xdg-terminal-exec?plain=1#L148-L176
[xteIds]: https://github.com/Vladimir-csp/xdg-terminal-exec/blob/065925df9f419008159258ae169018bfd23df71b/xdg-terminal-exec?plain=1#L1055-L1069
[interface]: https://github.com/GNOME/glib/blob/0850e3eec5a0cddc984f6753c7b033f10637837e/gio/gdesktopappinfo.c?plain=1#L86-L91
[intent]: https://github.com/GNOME/glib/blob/0850e3eec5a0cddc984f6753c7b033f10637837e/gio/gdesktopappinfo.c?plain=1#L3843-L3862
[newer]: https://github.com/GNOME/glib/blob/0850e3eec5a0cddc984f6753c7b033f10637837e/gio/gdesktopappinfo.c?plain=1#L4114-L4157
[contribute]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/CONTRIBUTING.md?plain=1#L11-L18
[reports]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/README.md?plain=1#L43-L48
