# GLib 2.90 reports a successful launch while AppArmor refuses the application's program to `gio-launch-desktop`

## Symptom

A desktop entry is launched through GIO
(`g_app_info_launch_uris`,
`gio launch`,
or the browser selector's `--open-with-registered-application` mode).
The launch reports success,
the launching program exits with status 0,
and the application never starts.
There is no message.

This happened on 2026-12-24 while the picker server's tests used a shell script in a test's home as the fixture browser.
On this machine,
the helper GIO starts applications with may execute programs in the system program folders,
in `~/.local/bin`
and in the paths its profile names,
and a script in a test's home is in none of them.
Earlier records of the same refusal:
[the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md),
"GIO test launcher at 2026-12-13T09:58:02-05:00",
and [the terminal launcher record](glib-terminal-true-ignores-kde-default.md).

A related refusal met in the same test:
`update-desktop-database` cannot write the cache of an applications folder in a test's home.

```text
# update-desktop-database --verbose <a test home>/.local/share/applications, 2026-12-24T23:29:57-05:00
Could not create cache file in "<that folder>": Error opening directory “<that folder>”: Permission denied
The databases in [<that folder>] could not be updated.
```

## Root cause

GIO does not run the program itself.
It starts the helper `gio-launch-desktop` with the program as its argument
([`gio/gdesktopappinfo.c` lines 3230 to 3240](https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gdesktopappinfo.c#L3230-L3240)):

```c
// gio/gdesktopappinfo.c, GLib 2.90.2
      if (!g_spawn_async_with_fds (info->path,
                                   wrapped_argv,
```

`g_spawn_async_with_fds` answers for starting the helper only.
The helper then ends with whatever `execvp` returns,
without printing anything
([`gio/gio-launch-desktop.c` lines 260 to 266](https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gio-launch-desktop.c#L260-L266)):

```c
// gio/gio-launch-desktop.c, GLib 2.90.2
  return execvp (argv[1], argv + 1);
```

A failed `execvp` returns -1,
so the helper ends with status 255 and the caller has already been told the launch worked.
GLib documents that such a failure is not reported
([`gio/gappinfo.c` lines 860 to 863](https://github.com/GNOME/glib/blob/ba72ed0b188741619bfc2ae0a022230981ab2cff/gio/gappinfo.c#L860-L863)):
an application "can fail to start if it runs into problems during startup.
There is no way to detect this."

The refusal itself comes from the installed profile `gio-launch-desktop`,
which includes `abstractions/app-launcher-user`
(`/etc/apparmor.d/gio-launch-desktop:22`).
That file lets the helper execute programs under `@{bin}`,
`@{lib}`,
`/opt`,
`/usr/local/bin`,
`/usr/share` and the user's program folders
(`/etc/apparmor.d/abstractions/app-launcher-user:11-17`),
and named application paths that follow there.
A script under a test's home is in none of those.
The audit log was not readable by the run that found this,
so the attribution rests on the profile and on the controls below.

For the cache,
`/etc/apparmor.d/update-desktop-database:36-40` allows writing only under the user's `~/.local/share`
(and lines before them under the system's folders).

## Verification

GLib 2.90.2,
`gio-launch-desktop` at `/usr/lib/gio-launch-desktop`,
2026-12-24.
`record.sh` is an executable shell script under the account's home.

```sh
# Refused: status 255, no output.
/usr/lib/gio-launch-desktop /home/<account>/temp/agent/<folder>/record.sh hello

# Controls: the helper runs an installed program, and the script runs without the helper.
/usr/lib/gio-launch-desktop /usr/bin/printf '%s\n' control
/home/<account>/temp/agent/<folder>/record.sh direct
```

The first printed nothing and ended with 255.
The controls printed `control` and `direct` and ended with 0.

Through the picker server's test,
with a script as the fixture browser,
the `--open-with-registered-application` program ended with status 0
and the script's record never appeared within 60 seconds.

## Verified workarounds

### Make a test's browser an installed program

The picker's tests register `/usr/bin/ln` as a browser,
which makes a symbolic link whose target is the address it was given:

```ini
# a desktop entry in a test's home
Exec=/usr/bin/ln --symbolic --force --no-dereference -- %u "/path/in/the/test/home/opened"
```

The link's target keeps quotes,
spaces,
`#` and non-Latin characters byte for byte.
Tradeoffs:
it records one address and no other argument,
and an address longer than a path may be cannot be a link's target.

A test that needs a browser which writes on its standard error registers `/usr/bin/cp`,
with the address and a file of the test as what to copy:
it complains about the address and then copies the file,
which marks its end.

### Register the test's browsers in `mimeapps.list`

A desktop entry's link types are found through `mimeinfo.cache` or through `mimeapps.list`.
A test writes `~/.config/mimeapps.list` in its own home,
under `[Added Associations]`,
and needs no cache.
Tradeoff:
the test does not exercise the cache that an installed desktop entry relies on.

### For a real application outside those folders

An override under `/etc/apparmor.d/local/gio-launch-desktop` allows one path;
that is a change to the machine,
made by whoever owns it.
Not tried here.

## What does not work

- Using a script under a test's home,
  under the build folder or under the checkout as the launched program:
  the profile refuses each,
  and the launch still reports success.
- Changing the test's `HOME`:
  the profile's home folders do not follow it.
- Waiting for the launch to report the failure:
  GLib says it cannot.

## Upstream filing decision

`.out-of-scope/` holds no GLib or AppArmor entry.
Nothing to file.

1. Upstream's fault:
   no.
   The refusal is this machine's AppArmor policy,
   and GLib documents that a failed start after a successful launch cannot be detected.
2. Upstream can fix it:
   not applicable.
3. Supported use case:
   the documented behavior covers it.
4. Contribution welcome:
   not checked,
   because the first constraint fails.
5. Likely to be fixed:
   not applicable.
6. Prototype:
   not applicable.
