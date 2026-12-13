# terminal-exec

Cross-platform terminal emulator launcher.
On Linux and FreeBSD,
it implements the proposed [Default Terminal Execution Specification][term-spec].
It also reads KDE's `kdeglobals` as a fallback.

[term-spec]: https://gitlab.freedesktop.org/terminal-wg/specifications/-/merge_requests/3
On Windows,
 detects Windows Terminal or falls back to `cmd.exe`.

## Motivation

On Plasma,
choosing a default terminal in **System Settings** sets `TerminalService` in `kdeglobals`.
The reference `xdg-terminal-exec` script checks desktop-specific and generic XDG lists,
then scans terminal desktop entries.
A distribution can supply its own list.
The script can select a different terminal from the one Plasma shows.

This launcher checks KDE when the XDG lists contain no explicit terminal IDs.
It reads user configuration under `$HOME/.config` when `XDG_CONFIG_HOME` is unset,
empty or relative.
Leave explicit IDs out if the launcher should follow future Plasma changes.

On Windows,
 no equivalent of `xdg-terminal-exec` exists at all.

## Resolution order

### Linux / FreeBSD (XDG)

1. Explicit entries from `xdg-terminals.list` config files (desktop-specific variants checked first)
2. KDE `TerminalService` from `$XDG_CONFIG_HOME/kdeglobals`,
    normally `$HOME/.config/kdeglobals`,
    when no explicit entries exist
3. All `TerminalEmulator`-category desktop entries as fallback

### Windows

1. Windows Terminal (`wt.exe`):
    default on Windows 11,
    widely installed on Windows 10
2. `cmd.exe`:
    always available

## Configured launch arguments

After desktop-entry tokenization,
the launcher preserves the configured `Exec` arguments in their original order.
It does not remove or rewrite `--gtk-single-instance=false`,
`--gtk-single-instance=true`,
or other terminal-specific switches.
The desktop entry owns that policy;
terminal-specific consequences of selecting an existing instance remain the terminal's responsibility.

## Usage

```sh
# Command syntax.
terminal-exec [options] [--] [command [args...]]
```

### GIO desktop launches on Linux

The package exposes a command named `terminal-exec`.
For a `Terminal=true` desktop entry,
GLib `2.90.2` looks for the exact name `xdg-terminal-exec` in the launching process's `PATH`.
The account installation makes the same bundle available under both names.
Check the tray's environment independently of an interactive shell.

**Do not use `--print-id` or `--print-cmd` as a preview with this launcher.**
These are reference implementation options.
This launcher ignores unknown options and can start the supplied command.
The [GIO troubleshooting guide][gio] includes a test that substitutes harmless executables
for the updater and terminals and checks whether a change in KDE changes the terminal.

[gio]: ../../../doc/troubleshooting/glib-terminal-true-ignores-kde-default.md

### Options

- `--app-id=VALUE`:
  set the terminal window app ID / class
- `--title=VALUE`:
  set the terminal window title
- `--dir=VALUE`:
  set the working directory
- `--hold`:
  keep the terminal open after the command finishes
- `--` or `-e`:
  delimiter between options and the command

### Examples

```sh
# Open default terminal
terminal-exec

# Open terminal running a command
terminal-exec bash -l

# Open terminal with title and working directory
terminal-exec --title="Build logs" --dir=/tmp -- tail -f build.log
```

## Configuration (Linux)

Create `~/.config/xdg-terminals.list` to explicitly set preferred terminals:

```text
io.unfinished_works.odytty.desktop
```

First valid entry wins.
 Entries listed here bypass `OnlyShowIn`/`NotShowIn` checks.

Config files are read in descending priority order:
`$XDG_CONFIG_HOME` first,
 then each `$XDG_CONFIG_DIRS` entry,
 then `$XDG_DATA_DIRS`.
The first file naming an entry ID decides that ID's execarg default and its exclusion marker,
so a file under `/etc/xdg` or `/usr/share` never overrides your own setting.

Use the desktop-entry filename installed on the target system.
To follow future changes in KDE System Settings,
leave the list without explicit terminal entries.

### Excluding entries from fallback

Prefix an entry ID with `-` to prevent it from appearing in the fallback scan:

```text
-vscodium-pod-shell.desktop
```

## Desktop entry X-TerminalArg fields

Terminal `.desktop` files declare how to pass arguments via `X-TerminalArg*` keys:

- `X-TerminalArgExec`:
   how to pass a command (`-e`,
   `--`,
   `execute`)
- `X-TerminalArgTitle`:
   how to set window title (`--title=` or `--title`)
- `X-TerminalArgAppId`:
   how to set app ID (`--class=` or `--class`)
- `X-TerminalArgDir`:
   how to set working directory (`--working-directory=`)
- `X-TerminalArgHold`:
   how to keep terminal open (`--wait-after-command`)

A trailing `=` means the value is concatenated as one argument (`--title=My Title`).
No trailing `=` means two separate arguments (`--title` `My Title`).
