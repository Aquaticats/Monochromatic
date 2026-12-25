# electron-infra

Reusable infrastructure for no-Vite Electron desktop packages in this monorepo.

It centralizes the machinery that should not live in each demo app:

- staging TypeScript output plus static assets into an Electron app directory;
- building the Packager matrix:
   Linux and Windows on x64 and arm64,
   macOS on arm64;
- writing dry-run distribution manifests;
- running Electron inside this repo's nested Wayland compositor with `DISPLAY` unset;
- polling machine-readable state files from boundary tests.

Apps keep their own runtime logic and tiny wrapper scripts,
while this package owns the reusable process,
filesystem,
and control-socket code.

## Boundary tests

`runWaylandElectronBoundaryTest` starts the nested compositor itself,
headless,
on Mesa's software rasterizer,
so a test needs no desktop session and no graphics card,
and no window appears on anybody's screen.
The compositor and the app get none of the desktop's variables,
a home of their own,
and a proxy that answers nothing,
so the app cannot reach the network.
It runs on Linux only.

A test waits until the compositor lists a window of the app,
runs its steps,
and then prints a line that starts with `Window boundary test passed`.
An app that opens no window fails,
even when the state it reports is right.
A failed test leaves a picture of the compositor's screen under
`target/window-test-evidence/from-the-tests/` of the repository,
which the push checks upload from a red run.

The compositor is `package/nested-wayland-session/cli`,
built by its `build` task.
The host needs Mesa's EGL and software drivers,
`dbus-daemon` and a font.

`expectFirstWindowWithinTimesOfSmallest` times an app until its first window,
in turns with the smallest Electron window in the same compositor,
and fails when the app's fastest turn takes more than a stated multiple of the smallest window's.
