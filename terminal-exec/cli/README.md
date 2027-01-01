# terminal-exec

Cross-platform terminal emulator launcher.
On Linux and FreeBSD,
it implements the proposed [Default Terminal Execution Specification][term-spec].
It also reads KDE's `kdeglobals` as a fallback.

[term-spec]: https://gitlab.freedesktop.org/terminal-wg/specifications/-/merge_requests/3
On Windows,
detects Windows Terminal or falls back to `cmd.exe`.

## What it does

The recordings use invented desktop entries under `~/.local/share/applications`
and labelled stand-in terminals named Ember and Northstar under `~/stand-ins`,
which only print the arguments they receive.
Each recording makes its stand-in executable from its `.bashrc` sample before the first prompt.

Open the terminal emulator that KDE names in `kdeglobals`,
passing the title,
working directory,
hold flag and command from the command line:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/kde-default-terminal-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/kde-default-terminal-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/kde-default-terminal-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/kde-default-terminal-in-zsh-still-light.svg">
<img src="asset/readme/kde-default-terminal-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: terminal-exec reads kdeglobals, selects the Ember stand-in terminal named there, and prints the title, directory, hold flag and command it passed to it.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/kde-default-terminal-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/kde-default-terminal-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/kde-default-terminal-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/kde-default-terminal-in-bash-still-light.svg">
<img src="asset/readme/kde-default-terminal-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: terminal-exec reads kdeglobals, selects the Ember stand-in terminal named there, and prints the title, directory, hold flag and command it passed to it.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/kde-default-terminal-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/kde-default-terminal-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/kde-default-terminal-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/kde-default-terminal-in-fish-still-light.svg">
<img src="asset/readme/kde-default-terminal-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: terminal-exec reads kdeglobals, selects the Ember stand-in terminal named there, and prints the title, directory, hold flag and command it passed to it.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/kde-default-terminal-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/kde-default-terminal-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/kde-default-terminal-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/kde-default-terminal-in-pwsh-still-light.svg">
<img src="asset/readme/kde-default-terminal-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: terminal-exec reads kdeglobals, selects the Ember stand-in terminal named there, and prints the title, directory, hold flag and command it passed to it.">
</picture>
</a>

</details>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

An explicit entry in `xdg-terminals.list` takes priority over the KDE default.
The second recording types `xdg-terminal-exec`,
the other name the package installs for the same launcher:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/explicit-terminal-list-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explicit-terminal-list-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explicit-terminal-list-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explicit-terminal-list-in-zsh-still-light.svg">
<img src="asset/readme/explicit-terminal-list-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: terminal-exec shows xdg-terminals.list naming Northstar while kdeglobals names Ember, then xdg-terminal-exec runs bash -l in the Northstar stand-in terminal.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/explicit-terminal-list-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explicit-terminal-list-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explicit-terminal-list-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explicit-terminal-list-in-bash-still-light.svg">
<img src="asset/readme/explicit-terminal-list-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: terminal-exec shows xdg-terminals.list naming Northstar while kdeglobals names Ember, then xdg-terminal-exec runs bash -l in the Northstar stand-in terminal.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/explicit-terminal-list-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explicit-terminal-list-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explicit-terminal-list-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explicit-terminal-list-in-fish-still-light.svg">
<img src="asset/readme/explicit-terminal-list-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: terminal-exec shows xdg-terminals.list naming Northstar while kdeglobals names Ember, then xdg-terminal-exec runs bash -l in the Northstar stand-in terminal.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/explicit-terminal-list-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/explicit-terminal-list-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/explicit-terminal-list-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/explicit-terminal-list-in-pwsh-still-light.svg">
<img src="asset/readme/explicit-terminal-list-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: terminal-exec shows xdg-terminals.list naming Northstar while kdeglobals names Ember, then xdg-terminal-exec runs bash -l in the Northstar stand-in terminal.">
</picture>
</a>

</details>

With neither configuration file naming a terminal,
the launcher scans installed desktop entries for `TerminalEmulator`:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/fallback-terminal-scan-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/fallback-terminal-scan-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/fallback-terminal-scan-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/fallback-terminal-scan-in-zsh-still-light.svg">
<img src="asset/readme/fallback-terminal-scan-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: with no terminal configuration, terminal-exec scans the installed desktop entries, skips the office application, and runs echo in the Ember stand-in terminal with its default -e flag.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/fallback-terminal-scan-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/fallback-terminal-scan-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/fallback-terminal-scan-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/fallback-terminal-scan-in-bash-still-light.svg">
<img src="asset/readme/fallback-terminal-scan-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: with no terminal configuration, terminal-exec scans the installed desktop entries, skips the office application, and runs echo in the Ember stand-in terminal with its default -e flag.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/fallback-terminal-scan-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/fallback-terminal-scan-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/fallback-terminal-scan-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/fallback-terminal-scan-in-fish-still-light.svg">
<img src="asset/readme/fallback-terminal-scan-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: with no terminal configuration, terminal-exec scans the installed desktop entries, skips the office application, and runs echo in the Ember stand-in terminal with its default -e flag.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/terminal-exec/cli/asset/readme/fallback-terminal-scan-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/fallback-terminal-scan-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/fallback-terminal-scan-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/fallback-terminal-scan-in-pwsh-still-light.svg">
<img src="asset/readme/fallback-terminal-scan-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: with no terminal configuration, terminal-exec scans the installed desktop entries, skips the office application, and runs echo in the Ember stand-in terminal with its default -e flag.">
</picture>
</a>

</details>

Known issue:
when no terminal emulator is installed or configured,
the launcher prints a Node.js stack trace instead of a short diagnostic
([issue 7220](https://github.com/Aquaticats/Monochromatic/issues/7220)).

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

Both `terminal-exec` and `xdg-terminal-exec` start the same standalone Node launcher.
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
Run `pants --no-pantsd export-codegen //package/terminal-exec/cli:buildAndTest` from the repository root.

[gio]: ../../../doc/troubleshooting/glib-terminal-true-ignores-kde-default.md

### Fresh account installation for GIO

Use this procedure to install both launcher names and the bundle directory on a fresh account,
or to bring an existing account installation up to date.
Use a prepared checkout with the repository toolchain installed.
The graphical session's `PATH` must include `~/.local/bin` and a directory containing Node.
From the repository root,
run the task as the user who launches the desktop applications:

```sh
pants --no-pantsd export-codegen //package/terminal-exec/cli:install
```

The task builds the package and copies its modules into `~/.local/bin/.terminal-launches`,
so they can run without the checkout.
It creates `~/.local/bin/terminal-exec` and `~/.local/bin/xdg-terminal-exec`
as links to `.terminal-launches/index.mjs`.
A link is created only when nothing is there or when it already points at this copy;
any other file or link at either name stops the task without changing anything.
The task installs only the terminal dispatcher.
It leaves the packaged Konsole executable and the desktop preferences alone.

The task writes new modules beside the old ones and changes the entry point with one rename,
after every module it imports is in place.
A program that starts a terminal during the update therefore finds the old copy whole or the new copy whole.
The bundle may hold files that are not of this package,
such as the separate Konsole diagnostics.
Those files stay untouched and keep working.
The task records the SHA-256 digest of each module it wrote in `.terminal-launches/.terminal-exec-build.json`.
It updates a module only when the installed file matches the record,
the current build,
or the recorded build from `2026-12-13`,
which predates that manifest.
A file no build of this package wrote is never replaced:
the task names it,
says so,
and stops without changing anything.
It prints each file or link it changed,
or says that nothing changed when the installed copy is already current.
The [account installation tests](src/install.unit.test.ts) exercise these cases in disposable homes
with stand-in built modules;
the task has not been run against the real account home.

Verify the application's search path and the result of changing the test terminal using the [GIO guide][gio].
A successful launch should follow the disposable KDE choice when there are no explicit XDG terminal IDs.
Check for other consumers before removing any modules.
Only remove links that still point to this bundle.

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
# Open the default terminal, with the shell you use
terminal-exec

# Open a terminal that runs a command
terminal-exec htop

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
