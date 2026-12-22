# Firefox 162 AppArmor profile denies profiles outside ~/.mozilla and ~/.config/mozilla

## Symptom

Starting Firefox with a fresh throwaway profile in the build directory or the agent scratch directory
shows a window titled `Close Firefox` with:

```text
Firefox is already running, but is not responding.
To use Firefox, you must first close the existing Firefox process,
restart your device, or use a different profile.
```

When the profile directory does not exist at all,
the title is `Profile Missing` after showing the same failure path.
The window can be mapped and Orca speaks its title,
but the page never loads.
No Firefox process for that profile is running.

## Root cause

The host's active AppArmor profile is `/etc/apparmor.d/firefox.apparmor.d`.
It sets the writable configuration roots to two fixed directories:

```text
# /etc/apparmor.d/firefox.apparmor.d:12-13
@{config_dirs} = @{HOME}/.mozilla/
@{config_dirs} += @{user_config_dirs}/mozilla/
```

The included Firefox abstraction allows recursive writes only below those roots:

```text
# /etc/apparmor.d/abstractions/app/firefox:113-114
owner @{config_dirs}/ rw,
owner @{config_dirs}/** rwk,
```

`@{HOME}` is `/home/*/ /root/` (`/etc/apparmor.d/tunables/home:21`)
and `@{user_config_dirs}` is `@{HOME}/@{XDG_CONFIG_DIR}`
(`/etc/apparmor.d/tunables/home.d/apparmor.d:52`),
so neither variable follows the process `HOME` or `XDG_CONFIG_HOME` environment.
Firefox creates `lock` and other profile files under `--profile`.
When that path is under the build tree or scratch,
the AppArmor denial makes Firefox report a profile lock failure as
`Firefox is already running`.

The legacy `~/.mozilla/firefox` root exists only when the profile or a test created it,
and its mere existence makes Firefox 147 and later choose the legacy root
(see [the legacy profile root record](firefox-xdg-profiles-legacy-test-directory.md)).
Tests must not create it in the real home.

## Verification

Versions measured on 2026-12-22:
Firefox 162.0.1-2,
Orca 51.2.

Failing catalog:
a fresh profile at `/home/user/temp/agent/orca-browsers-electron-scratch-2026-12-22/firefox-profile`
with `--new-instance` produced the `Close Firefox` dialog and no page,
while `/usr/bin/firefox` ran the next arm with the same binary and session.

Working catalog:
a unique throwaway profile at
`/home/user/.config/mozilla/nws-orca-firefox-<pid>`,
with temporary `HOME` in the build directory and `XDG_CONFIG_HOME` and
`XDG_CACHE_HOME` inside the profile's allowed directory,
opened the local `data:` page and Orca spoke `Orca Browser Page` and `Speak Target button`.
The throwaway directory is removed after the test,
and `~/.mozilla/firefox` stays absent.

## Verified workarounds

Tests create the throwaway profile below `~/.config/mozilla`
(or `~/.mozilla`,
though that touches the legacy home path),
with the actual profile files inside it,
and delete only that unique directory afterwards.
`XDG_CONFIG_HOME` and `XDG_CACHE_HOME` point inside the same unique directory so no real profile is read or written.

Tradeoff:
the profile is outside the build and agent scratch directories because the active
AppArmor policy only permits those two Mozilla roots.
The profile is fresh,
unique,
and removed after the test;
it is not the user's real profile and it does not create `~/.mozilla/firefox`.
Another allowed location is `/tmp/firefox` (`/etc/apparmor.d/abstractions/app/firefox:121-125`),
but repository scratch rules forbid fixtures in `/tmp`.

The long-term host fix is a rule under `/etc/apparmor.d/local/firefox`
allowing the chosen test root;
that is a host policy change and was not made by this task.

## What does not work

- A `0700` profile directory under `~/temp/agent` or the build output directory is still denied,
  because the profile allow-list is by path,
  not Unix mode.
- Setting `HOME` to a temporary directory does not change AppArmor's `@{HOME}`.
- Wrapping Firefox in an outer `bwrap` to present the profile at an allowed path failed because
  the icon loader's nested `bwrap --unshare-all` returned `Operation not permitted`.
- Creating `~/.mozilla/firefox` in the real home is forbidden because it changes the real profile root,
  as recorded in [the legacy profile root record](firefox-xdg-profiles-legacy-test-directory.md).

## Upstream filing decision

Nothing to file with Mozilla.
The denial comes from the host's AppArmor profile,
not from Firefox source,
and the profile already allows the documented Mozilla roots.
The six filing constraints fail at constraint 1 (not upstream's fault);
no draft is kept.
