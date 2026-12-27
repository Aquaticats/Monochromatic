# file-manager-qt

> **Deprecated** since 2026-12-26.
> GTK4 was chosen over Qt for the file manager on 2026-07-08,
> so nobody expects to come back to this variant.
> [What deprecated means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#deprecated).

Qt/cxx-qt desktop file-manager.
Successor to the Slint prototype,
chosen because a real Qt/QtQuick UI provides native OS drag-and-drop on every target platform,
including native Wayland,
which the winit-based toolkits (Slint,
Bevy,
Iced,
egui) lack.
Rationale and the full cross-platform survey live in
[winit-toolkits-no-wayland-drag-and-drop.md](../../../doc/troubleshooting/winit-toolkits-no-wayland-drag-and-drop.md).

## Status

Spike in progress.
Verified working:
a native Wayland QML window on KWin 6.7.1,
driven by a Rust `#[cxx_qt::bridge]` QObject (a `wl_compositor` / `xdg_toplevel` surface,
no XWayland).
Next milestones:
a Rust `QAbstractListModel` feeding a QML `ListView`,
then inbound (Dolphin drop) and outbound native file drag-and-drop.

## Toolchain

Builds against the system Qt6.
On this Bazzite/Fedora atomic host the Qt6 `-devel` packages were layered live,
no reboot:

```sh
sudo rpm-ostree install --apply-live --idempotent \
  qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtshadertools-devel
```

cxx-qt-build locates Qt by running `qmake`:
qt-build-utils runs `QMAKE` when it is set and otherwise searches `qmake6`,
`qmake-qt5` and `qmake` on PATH.
Fedora ships only `qmake6` (there is no bare `qmake` for Qt6),
and that PATH search finds it without a machine-specific path in `BUILD`.
Set `QMAKE` in the environment to pin a nonstandard Qt installation,
such as Homebrew Qt on macOS.
The already-layered clang and cmake supply the C++ toolchain cxx-qt needs.

If a build prints this warning:

```text
warning: file-manager-qt@0.1.0: Neither mold, lld, nor gold linkers were found. Linking with GNU ld.bfd will likely fail.
```

it comes from the `qt-build-utils` build dependency when the default `ld` is GNU bfd
and none of `lld`,
`ld.gold` or `mold` answers on `PATH`.
On this package the clang-driven C++ shim links and the test binary runs under GNU bfd too,
so the warning is benign on that configuration;
installing `lld` (or `mold`,
or `ld.gold`) on `PATH` silences it and usually links faster.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/file-manager/variant-qt:<task>`.
The root `pants --no-pantsd export-codegen //:lint` checks `rust/require-rustdoc` plus `rust/max-lines` here
(this package is a cxx-qt file,
so `rust/require-rustdoc` exempts its `use` imports and trait-impl methods).

## Speed

`test.wayland` times the first window against the smallest Qt Quick window,
run by Qt's `qml` tool,
and fails over 1.45 times the control's.
On 2026-12-25 on GitHub's runner it took 1.10 times (127.6 ms against 116.4 ms).

## Layout

- `src/main.rs`:
   boots `QGuiApplication` + `QQmlApplicationEngine`,
   loads the QML.
- `src/cxxqt_object.rs`:
   the `#[cxx_qt::bridge]` root QObject exposed to QML.
- `src/cxxqt_object_tests.rs`:
   tests for the Rust-owned state the bridge exposes.
- `src/main_tests.rs` and `src/qt_log_tests.rs`:
   startup,
   log-filter,
   dropped-line and fatal-message tests.
- `src/qt_log.rs` and `src/qt_log.cpp`:
   the Qt-to-tracing logging bridge,
   installing a `qInstallMessageHandler` shim that forwards Qt messages to the off-thread tracing sink;
   fatal Qt messages are written synchronously and marked `qt fatal`.
- `src/qt_boot.cpp`:
   a C++ shim reporting whether `QQmlApplicationEngine::rootObjects()` is non-empty after load,
   so a failed QML load exits non-zero.
- `src/bench_scroll_tests.rs`:
   tests that the `bench/min1.qml` and `bench/min2.qml` repro scenes actually scroll offscreen.
- `qml/main.qml`:
   the QtQuick UI;
   its module URI and version match `build.rs`.
- `build.rs`:
   registers the QML module and compiles the bridge (pure Cargo,
   no CMake).
- `tests/`:
   the window test,
   which starts the built program in the repository's nested Wayland compositor
   (`package/nested-wayland-session/cli`),
   with no window on anybody's screen,
   and closes its window.
   Run it with `pants --no-pantsd export-codegen //package/file-manager/variant-qt:test.wayland`.
   It compiles `src/cxxqt_object.rs` into itself,
   because the package's build script links its Qt object files into every program of the package.
- `bench/`:
   QML repro files for the scroll-recycling and teardown investigations,
   with its own `.gitignore` for the generated thumbnail pool.
