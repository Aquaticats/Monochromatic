# Should the Plasma account install Arch's `xdg-terminal-exec`?

**Keep the existing account launcher and leave the package uninstalled for now.**
The goal is to open the terminal selected in Plasma,
including after a future change.
The account already provides the command GIO needs.
A second implementation would give different callers different rules for choosing a terminal.

Codex tested the reference script in disposable homes through `2026-12-13T10:17:58-05:00`.
At `2026-12-13T10:31:31-05:00` Codex rechecked GIO after installing the refreshed account launcher.
This is an unapproved recommendation.
The Arch package remains uninstalled and the KDE preference is unchanged.

## What a package installation would change

The [Arch package][arch] in `extra` is version `0.14.4-1`.
`pacman --sync --info xdg-terminal-exec` lists Bash as its dependency.
The archive contains the reference script,
a manual page and `/usr/share/xdg-terminal-exec/xdg-terminals.list`.
That list excludes some fallback entries and supplies argument defaults.
It names no preferred terminal.

The tray searches `~/.local/bin` before `/usr/bin`.
Consequently a package installation alone would leave the tray using the [account launcher][account].
The launcher needs Node.
A missing interpreter after selection would still fail the launch.
GIO does not retry a different dispatcher after starting the first.

At `2026-12-13T10:13:24-05:00` the initial search paths of the running tray,
Plasma shell,
Dolphin,
`kded6`,
`kactivitymanagerd` and the desktop portal with its GTK and KDE backends resolved the user command and `/usr/bin/node`.
The user service manager also resolved both.
A scan of `*.desktop` files in the system and account application and autostart directories
found no literal `/usr/bin/xdg-terminal-exec` among 365 readable entries,
including symlinks.
An account override used the bare name.
This check says nothing about other users,
binary programs or sandboxes.

[CachyOS Hello][hello] is a separate case.
Its helper tried its own terminal names even with both OdyTTY and the dispatcher on the search path.
Installing the package would leave that choice in place.

## Which launcher follows Plasma?

Codex matched the unpacked package archive to Pacman's SHA-256 and traced child processes with `strace`.
Each test used an empty home with the packaged OdyTTY and Konsole desktop entries.
Harmless executables stood in for the terminals and updater.
The comparison varied the search path,
the package's data directory,
the KDE setting and the explicit XDG list independently.

- The installed account command followed both choices,
  first `odytty -e arch-update` and then `konsole -e arch-update`.
- The same command still followed both choices with the package command later in `PATH` and its data visible.
- With only the package command available,
  both choices produced `odytty -e arch-update` in this fixture.
  That fallback depends on the available desktop entries.
- With an explicit `xdg-terminals.list`,
  both implementations followed the listed terminal even when Plasma named the other one.
  With the account's legacy desktop shortcut included and Plasma set to OdyTTY,
  both reached OdyTTY.

The [Cachy-Update instructions][readme] recommend the package and a user list to force one terminal.
Writing `io.unfinished_works.odytty.desktop` there would do that even for our launcher.
It would override future Plasma changes.
The [safe GIO check][probe] verifies selection without running an update.
The account launcher now rejects the reference script's preview options before running anything.
Older builds could start the supplied command.
The [package][account] now supplies both names,
so a fresh installation also works without the reference script.

## Ranking for this desktop

1.  **Keep the account command alone.**
    The observed callers follow one preference.
    The bundle needs manual refreshes and callers without the account directory miss it.
2.  **Keep the account command and add the package.**
    This adds a package-managed fallback for other accounts or restricted search paths.
    It ranks lower because the checked callers already see the account launcher.
    Other callers would use a different selection rule.
3.  **Replace the account command with the package.**
    Pacman would manage the executable and the reference preview flags would work.
    This ranks below keeping both because even the current tray would lose automatic Plasma tracking.

Revisit the second option if a real caller can reach `/usr/bin` but misses the account launcher.
A requirement to force a single desktop ID independently of Plasma would change the ranking.
The [CachyOS package history][kde] explains why the command was missing after migration.

[arch]: https://archlinux.org/packages/extra/any/xdg-terminal-exec/#:~:text=Proposal%20for%20XDG%20Default%20Terminal%20Execution%20Specification
[account]: ../../package/terminal-exec/cli/README.md#gio-desktop-launches-on-linux
[hello]: ../troubleshooting/konsole-launches-with-odytty-as-default.md#a-separate-terminal-choice-inside-cachyos-hello
[readme]: https://github.com/CachyOS/cachy-update/blob/e9a6386e4971f0a85a17dac3ec021190439f23d8/README.md?plain=1#L223-L229
[probe]: ../troubleshooting/glib-terminal-true-ignores-kde-default.md#verify-both-the-lookup-and-the-selected-terminal
[kde]: ../troubleshooting/glib-terminal-true-ignores-kde-default.md#why-this-plasma-installation-omitted-the-package
