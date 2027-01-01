# KWin 6.8.4 started for a test writes `Scale=1` into the desktop's `kwinrc`, and Steam opens at a third of its size

## Symptom

The Steam window,
its text and its pictures are tiny on screens scaled 2x and 3x.
Nothing in Steam's settings changed.
Steam runs through Xwayland,
so other Xwayland programs that read `Xft.dpi` at start are exposed to the same value.

What the desktop shows while it is broken:

- `xrdb -query` prints `Xft.dpi: 96` where a 3x desktop has `288`.
- `~/.config/kwinrc` has `Scale=1` under `[Xwayland]`.
- `~/.local/share/Steam/logs/webhelper_gpu.txt` lists the screens with `scale=1`.
  Every start from 2026-11-18 to 2026-12-31T10:18:28-05:00 lists `scale=3`.

## Root cause

A second KWin,
started by an agent for a test with the owner's own home folder,
saved its own scale into the desktop's settings file.

1.  Every KWin writes the scale it gives Xwayland into `kwinrc` the first time it knows its screens.
    The value it compares with is empty in a new process,
    so the first call always writes
    ([`src/main.cpp`, lines 319 to 349][kwin-write]):

    ```cpp
    // KWin 6.8.4, src/main.cpp:322 and :337
    if (scale != m_xwaylandScale) {
        m_xwaylandScale = scale;
        applyXwaylandScale();
    // ...
    xwaylandGroup.writeEntry("Scale", xwaylandScale(), KConfig::Notify);
    ```

2.  The scale is the largest one among that KWin's screens
    ([`src/workspace.cpp`, lines 668 to 681][kwin-largest]).
    A `--virtual` KWin has one made-up screen at scale 1.
3.  The desktop's own KWin keeps its 3 in memory and does not write again until its own largest scale changes,
    so the wrong value stays in the file.
4.  KWin runs `/usr/lib/plasma-setup-xwayland` whenever Xwayland starts
    ([`src/xwayland/xwayland.cpp`, lines 601 to 609][kwin-start]).
    That program reads the file and sets the value Steam uses
    ([`startkde/plasma-setup-xwayland/main.cpp`, lines 47 to 58][helper]):

    ```cpp
    // plasma-workspace 6.8.4, startkde/plasma-setup-xwayland/main.cpp:49 and :57
    qreal xwaylandScale = xwaylandGroup.readEntry("Scale", 1.0);
    const int dpi = xwaylandScale * 96;
    ```

[kwin-write]: https://github.com/KDE/kwin/blob/0fc378024a1bc85c6105a347cba626e2e9051bb6/src/main.cpp#L319-L349
[kwin-largest]: https://github.com/KDE/kwin/blob/0fc378024a1bc85c6105a347cba626e2e9051bb6/src/workspace.cpp#L668-L681
[kwin-start]: https://github.com/KDE/kwin/blob/0fc378024a1bc85c6105a347cba626e2e9051bb6/src/xwayland/xwayland.cpp#L601-L609
[helper]: https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/startkde/plasma-setup-xwayland/main.cpp#L47-L58

### Recorded sequence

Times are local,
from `journalctl`,
the hourly snapshots of `/home` and Steam's logs.

- 2026-12-31T12:57:41-05:00:
  an agent in the worktree `pi-player-desktop-window-fits-a-small-screen` ran
  `kwin_wayland --virtual --no-lockscreen --no-global-shortcuts --socket probe-kw --width 1280 --height 800`
  with the real home folder.
  `kwinrc` was changed in the same second.
  The snapshot before it has `Scale=3` and the one after it has `Scale=1`.
- 2026-12-31T13:34:55-05:00:
  the desktop's Xwayland ended and was started again,
  which runs the program that reads the file.
  Why Xwayland ended was not traced.
- 2026-12-31T13:56:56-05:00:
  the next start of Steam logged `scale=1`.
- 2026-12-31T20:13:01-05:00:
  a second bare start,
  with `--socket kwin-check-local --scale 1`,
  wrote to `kwinrc` again.
  It also left a `[Tiling]` group for its made-up screen.

## Verification

Tested with `kwin 6.8.4-3.1` and `plasma-workspace 6.8.4-1.1` on 2027-01-01,
in throwaway home folders that each started with `Scale=3`.

```bash
# run in an empty scratch folder
mkdir --parents home/.config run other
chmod 700 run
printf '[Xwayland]\nScale=3\n' > home/.config/kwinrc
env -i PATH=/usr/bin:/bin LANG=C.UTF-8 HOME="$PWD/home" XDG_RUNTIME_DIR="$PWD/run" \
  timeout 3 kwin_wayland --virtual --no-lockscreen --no-global-shortcuts --socket k \
  --width 1280 --height 800 --scale 1
cat home/.config/kwinrc
```

The value is lost:

- with `--scale 1`;
- with `--scale 3`,
  which also ends at `Scale=1`.
  Why the option does not reach this value was not traced.

The value stays 3:

- with `XDG_CONFIG_HOME="$PWD/other"` added;
  the `Scale=1` goes into `other/kwinrc`;
- with `Scale[$i]=3` in the home's own `kwinrc`;
- with `Scale[$i]=3` in a `kwinrc` in a folder that `XDG_CONFIG_DIRS` names.

## Verified workarounds

### Put the value back

```bash
# 3 is the largest scale among the connected screens
kwriteconfig6 --file kwinrc --group Xwayland --key Scale --notify 3
/usr/lib/plasma-setup-xwayland
```

Run on the owner's desktop on 2027-01-01:
`Xft.dpi` went from 96 to 288,
`Xcursor.size` from 36 to 108,
and `Gdk/WindowScalingFactor` in `xsettingsd.conf` from 1 to 3.
Steam reads the value when it starts,
so it must be quit and opened again.
The start at 2027-01-01T06:45:41-05:00 logged `scale=3`,
and the owner said "Steam is normal now again."
Tradeoff:
the next bare test KWin undoes it.

### Give a test KWin its own settings folder

Start it through [`package/hidden-kwin-session/starting-a-program-in-a-test-rust`][hidden-kwin],
which makes a home,
a settings folder and a bus for each session.
For a probe by hand,
point `HOME`,
`XDG_CONFIG_HOME` and `XDG_RUNTIME_DIR` at scratch folders.
On this computer before-enter refuses a KWin without such a folder since 2027-01-01,
also when a program runs it with `bash -c`
([how](../../package/before-enter/cli/README.md#commands-that-programs-run),
rule `test-kwin-needs-its-own-settings-folder`).
A KWin that a script file starts is not seen.
Tradeoff:
the test KWin does not see the desktop's settings,
so a test that needs one writes it into the scratch `kwinrc`.

Every brief of a Pi agent carries this rule since 2027-01-01
([`rules-every-pi-brief-carries.md`][brief-rules],
section "Nothing shows on the desktop").

[brief-rules]: ../../package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md
[hidden-kwin]: ../../package/hidden-kwin-session/starting-a-program-in-a-test-rust/README.md

### Lock the value

Writing the key as `Scale[$i]=3` makes KDE's settings library refuse later writes to it.
Tradeoff:
the desktop's own KWin cannot update it either,
so after changing the largest screen scale the number must be edited by hand,
or Xwayland programs open at the old size.
It protects this one key and nothing else a test KWin writes.
It is not applied on the owner's desktop.

## What does not work

- Starting the test KWin with the desktop's scale (`--scale 3`):
  it still writes 1.
- Changing the size inside Steam:
  the wrong value is the desktop's,
  and other Xwayland programs read it too.

## Upstream filing decision

Nothing to file:
our command pointed a second compositor at the settings folder of the running desktop,
and KWin treats `kwinrc` as the settings of the one session it runs.
