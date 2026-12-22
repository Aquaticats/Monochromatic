# glycin 2.2.6 AppArmor profile denies GTK image temp files outside /tmp and aborts Firefox when TMPDIR is elsewhere

## Symptom

A GTK browser aborts before showing its page when the session inherits a `TMPDIR`
outside `/tmp`.
Firefox prints:

```text
Gtk:ERROR:../gtk/gtk/gtkiconhelper.c:495:ensure_surface_for_gicon: assertion failed (error == NULL):
Failed to load /usr/share/icons/breeze-dark/status/16/image-missing.svg:
Failed to create file “/run/user/1000/nws-probe/gdk-pixbuf-glycin-tmp.P9FO03”:
Permission denied (g-file-error-quark, 2)
```

`Bail out!` and `Redirecting call to abort()` follow,
the hosted client exits with code 139,
and the session log says `hosted client was killed by signal 11`.
The path in the message is writable by the user (`0700`),
so file permissions alone do not explain the denial.

## Root cause

The host's `glycin` package ships the AppArmor profile
`/etc/apparmor.d/glycin.bwrap` for the bubblewrap sandbox around its image loaders.
Its temporary-file rules name only two path patterns:

```text
# /etc/apparmor.d/glycin.bwrap:84-85
owner /tmp/gdk-pixbuf-glycin-tmp.@{rand6} rw,
owner /tmp/user/@{uid}/gdk-pixbuf-glycin-tmp.@{rand6} rw,
```

GTK's icon helper asks gdk-pixbuf to render the missing icon synchronously.
gdk-pixbuf writes the SVG loader result to `g_get_tmp_dir()/gdk-pixbuf-glycin-tmp.XXXXXX`,
where `g_get_tmp_dir()` uses the inherited `TMPDIR`.
When `TMPDIR` is the harness folder or `/run/user/1000/nws-probe`,
the path does not match either rule and the kernel denies the write.
The denial of the icon helper's temporary file is then turned into the fatal GTK assertion above.

The AppArmor path set is static:
`/etc/apparmor.d/tunables/home:21` defines `@{HOME}` as `/home/*/ /root/`,
not from the `HOME` environment variable,
so changing `HOME` does not widen the allowed path.

## Verification

Versions measured on 2026-12-22:
glycin 2.2.6-2.1,
Firefox 162.0.1-2,
nested-wayland-session debug build with `--screen-reader orca`.

Working catalog:
with `TMPDIR` unset (`env -u TMPDIR`),
the same Firefox profile and session opened
`Orca Browser Page` and Orca spoke the title and `Speak Target button`.

Failing catalog:
with `TMPDIR=/run/user/1000/nws-probe` (a `0700` directory owned by the test user)
or with `TMPDIR=/home/user/temp/agent/temporary-folder-links/299619a4382a`,
Firefox aborted with the `gdk-pixbuf-glycin-tmp` permission error above.
The extracted message names the `TMPDIR` value in the temporary path.

## Verified workarounds

Leave `TMPDIR` unset for the hosted browser (the test harness removes it with
`env_remove("TMPDIR")`),
or set it to `/tmp`.

Tradeoff:
the browser's temporary files land in `/tmp` instead of the caller's chosen temporary directory.
On a host where the owner widens the AppArmor profile,
a rule under
`/etc/apparmor.d/local/glycin.bwrap` could allow a chosen directory instead,
but that is a host policy edit and was not made by this repository test.

## What does not work

- Making `TMPDIR` a private `0700` directory owned by the user does not help;
  the denial is by path pattern,
  not by Unix mode.
- Setting `HOME` to a temporary directory does not change `@{HOME}` in AppArmor.
- Running Firefox inside an outer `bwrap` to translate paths failed earlier:
  the icon loader's own nested `bwrap --unshare-all` returned
  `Operation not permitted` from inside that sandbox.

## Upstream filing decision

Nothing to file upstream.
The restriction is a local AppArmor profile shipped with the host's glycin package,
and both workarounds are configuration at our boundary.
The six filing constraints fail at constraint 1 (not upstream glycin code);
no draft is kept.
