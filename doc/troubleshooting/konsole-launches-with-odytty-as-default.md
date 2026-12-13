# Cachy-Update 4.5.1 opens Konsole with OdyTTY selected in Plasma

Codex traced the launch, installed the diagnostics and ran the checks on CachyOS with Plasma `6.8.4-1.1`.
Owner review of the behavior and any new launch records remains open.

## Read a warning

`application-start` means the named program has a code path that can select Konsole.
The warning appears on each startup through the shadow, including a start that never uses that feature.
`konsole-blocked` means a process actually requested Konsole.
Both `~/.local/bin/konsole` and `/usr/bin/konsole` report the request and exit with status `1`.
Neither executes the command supplied to Konsole.
Look for `desktopFile` first, then the sanitized `args`, `callers`, `cwd` and `cgroup`.

```sh
# ~/.local/state/konsole-launches/launches.jsonl on this account
tail --follow=name --retry "${XDG_STATE_HOME:-$HOME/.local/state}/konsole-launches/launches.jsonl"
```

The directory is private (`0700`) and the append-only diagnostic writes use a regular file (`0600`).
A missing or non-absolute `XDG_STATE_HOME` selects `~/.local/state`.
Privileged calls use the system account's home and ignore inherited state and home directories.
A missing parent may already have exited.
The log records executable paths and process names, not parent argument vectors or environment dumps.
The desktop file is a clue from the launch environment and can be inherited.
Confirm the command and caller before attributing a launch.

### Argument handling

The owner requires redaction before any logging, including private writes.
[The shared sanitizer](konsole-launches-with-odytty-as-default/sanitize-arguments.ts) checks each argument separately.
Codex chose `3.5` bits per Unicode character.
The logarithm to base two of the number of distinct characters bounds the Shannon entropy of every substring.
`arch-update` has ten distinct characters and stays legible.
At twelve distinct characters, the entire argument becomes `[redacted]`.
This also covers a random segment buried in repetitive padding.

The rule can hide ordinary paths.
It also masks undecodable input and common secret options, including the values of `--password`, `--pim` and `--token`.
An unlabelled low-entropy value can remain readable.
Keep the log private.
The warning on standard error and the desktop notification carry no argument values.
The normal terminal dispatcher omits command arguments from its own logs.
Only the actual application receives its original arguments.
Shell history, independent operating system audit records and third-party logging are outside this diagnostic.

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

GLib `2.90.2-1.1` [prepends a terminal][gioLaunch] when it sees this flag.
It searches the [built-in list][gio] and [stops at the first executable][findFirst] on the caller's `PATH`.

```c
// gio/gdesktopappinfo.c:3123-3125
if (info->terminal && !prepend_terminal_to_vector (&argc, &argv,
                                                   g_environ_getenv (envp, "PATH"),
                                                   info->path))

// gio/gdesktopappinfo.c:2861-2868
} known_terminals[] = {
  { "xdg-terminal-exec", NULL },
  { "kgx", "-e" },
  { "gnome-terminal", "--" },
  { "mate-terminal", "-x" },
  { "xfce4-terminal", "-x" },
  { "tilix", "-e" },
  { "konsole", "-e" },

// gio/gdesktopappinfo.c:2897-2901
if (found_terminal != NULL)
  {
    term_arg = known_terminals[i].exec_arg;
    break;
  }
```

OdyTTY is absent from that list.
Before this change the session had no `xdg-terminal-exec`.
The first available candidate was `konsole`.
Changing the KDE default again would leave this lookup unchanged.
The tray itself supports a fix through the dispatcher, so it gets no warning on startup.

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
- [ ] Document application coverage and recovery.

[activation]: https://github.com/CachyOS/cachy-update/blob/f1d1a6546fc41134a8a3e50daed2da2ba9f47054/src/tray/src/tray.rs?plain=1#L82-L88
[tray]: https://github.com/CachyOS/cachy-update/blob/f1d1a6546fc41134a8a3e50daed2da2ba9f47054/src/tray/src/tray_helpers.rs?plain=1#L23-L35
[gioLaunch]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c?plain=1#L3123-L3136
[gio]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c?plain=1#L2861-L2874
[findFirst]: https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c?plain=1#L2893-L2902
