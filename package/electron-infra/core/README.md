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
