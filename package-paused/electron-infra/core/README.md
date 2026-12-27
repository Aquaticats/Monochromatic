# electron-infra

> **Paused** since 2026-12-26.
> It is out of the workspace and gets no work until the owner brings it back.
> [What paused means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#paused).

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

`expectFirstUseWithinTimesOfAnEmptyWindow` times an app until its window has drawn and its first input is answered,
in turns with an empty Electron window in the same compositor,
and fails when the app's fastest turn takes more than a stated multiple of the empty window's.
Its turn count is processor time of every live thread of every process in the app's process group,
read from Linux's `/proc/<pid>/task/<tid>/schedstat` before the app is ended,
so it holds no time spent waiting for a processor and stretches far less than the clock on a loaded computer.
The app gets the same `DISPLAY`-less,
offline session as a boundary test,
and each subject turn uses a fresh state file for the expected first-use state.
A caller names the compositor commands of the first use and the state entries proving it was answered;
the first subject turn prints the state it saw.
A caller may give `appEnvironment` and `firstUse` as functions of the run's throwaway fixture place,
`{ homePath, root }`,
to create the folder its app browses under that fixture before the app starts;
its home folder is the throwaway HOME the app gets and is removed with the fixture.
`runWaylandElectronBoundaryTest` takes `appEnvironment` and `steps` the same way,
so a boundary test also makes its folder in the run's throwaway place.
