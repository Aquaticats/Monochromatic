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

**Both `terminal-exec` and `xdg-terminal-exec` start the same standalone Node launcher.**
It resolves the terminal itself without calling a system dispatcher.
The upstream executable and its system list are optional.
A terminal with a usable desktop entry must still be available.
If neither the entry nor any optional configuration provides a command flag,
the built-in default is `-e`.
For a `Terminal=true` desktop entry,
GLib `2.90.2` looks for the exact name `xdg-terminal-exec` in the launching process's `PATH`.
A project installation exposes both names in the project's bin directory.
The desktop session may never search that directory.
The account installation puts both names in `~/.local/bin`.
Check the tray's environment independently of an interactive shell.

Use `terminal-exec --help` for supported options.
As launcher options,
`--print-*` and `--test` return status `1` without executing the command.
The upstream script implements those preview modes.
Older builds of this launcher ignored the flags and could execute the supplied command.
After the command name or a delimiter,
those flags belong to the child.
For example,
`terminal-exec -- program --test` passes `--test` to `program`.
The [GIO troubleshooting guide][gio] includes a test that substitutes harmless executables
for the updater and terminals and checks whether a change in KDE changes the terminal.

The [standalone command tests](src/standalone-commands.unit.test.ts) copy the built modules into a disposable home.
Each test makes only Node and the name under test available on `PATH`.
The terminal stand-in reports its arguments so the test can detect an unwanted launch.
Run `mise run //package/terminal-exec/cli:buildAndTest` from the repository root.

[gio]: ../../../doc/troubleshooting/glib-terminal-true-ignores-kde-default.md

### Fresh account installation for GIO

Use this procedure when both launcher names and the bundle directory are absent.
Use a prepared checkout with the repository toolchain installed.
The graphical session's `PATH` must include `~/.local/bin` and a directory containing Node.
From the repository root,
build the command and its resolver.

```sh
# package/terminal-exec/cli
mise run //package/terminal-exec/cli:build
```

After a successful build,
stay in the repository root and run the following as the user who launches the desktop applications.
This copies the modules together so they can run without the checkout.
Rebuilding the repository later leaves the installed copy unchanged.
The commands refuse existing entry points and an existing bundle directory.
They install only the terminal dispatcher.
They leave the packaged Konsole executable and the desktop preferences alone.

```bash
# From the repository root after building the Node entry point
(
  set -eu
  output=package/terminal-exec/cli/dist/final/node
  bin="$HOME/.local/bin"
  bundle="$bin/.terminal-launches"
  test -x "$output/index.mjs"
  for name in terminal-exec xdg-terminal-exec; do
    if test -e "$bin/$name" || test -L "$bin/$name"; then
      printf 'Keeping existing path %s\n' "$bin/$name" >&2
      exit 1
    fi
  done
  mkdir --parents "$bin"
  mkdir --mode=700 "$bundle"
  install --mode=600 "$output"/*.mjs "$bundle/"
  chmod 700 "$bundle/index.mjs"
  ln --symbolic --no-target-directory .terminal-launches/index.mjs "$bin/terminal-exec"
  ln --symbolic --no-target-directory .terminal-launches/index.mjs "$bin/xdg-terminal-exec"
)
```

Verify the application's search path and the result of changing the test terminal using the [GIO guide][gio].
A successful launch should follow the disposable KDE choice when there are no explicit XDG terminal IDs.
An interrupted copy can leave a partial installation.
Inspect existing files before retrying.
Only remove links you created that still point to this bundle.
The directory may also contain the separate Konsole diagnostics.
Preserve those files and check for other consumers before removing any modules.

### Options

- `--help` or `-h` prints usage and exits without opening a terminal.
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
The first file naming an entry ID decides that ID's execarg default and its exclusion or inclusion marker,
so a file under `/etc/xdg` or `/usr/share` never overrides your own setting.

Use the desktop-entry filename installed on the target system.
To follow future changes in KDE System Settings,
leave the list without explicit terminal entries.

### Excluding entries from fallback

Prefix an entry ID with `-` to prevent it from appearing in the fallback scan:

```text
-vscodium-pod-shell.desktop
```

### Including entries from fallback

Prefix an entry ID with `+` to keep it in the fallback scan:

```text
+vscodium-pod-shell.desktop
```

The first `+` or `-` marker naming an ID decides its fallback status;
later markers for the same ID are ignored.

### Default execarg

A line of the form `/execarg_default:<entry ID>:<argument>` supplies a default
`X-TerminalArgExec` value for an entry that declares none:

```text
/execarg_default:org.xterm:-e
```

The first file naming an entry ID with a directive decides its default.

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
