# Reproducing the planted controls command fixtures

## Source state

Capture the TypeScript implementation at commit `b2d331183bd3312fb277dc2ac5c9ea1e42f05fec`.
The captured sources are listed in `command.json` with their SHA-256 digests and byte sizes.
The capture used Node `v26.15.1`.

## Capture steps

The generator is not committed because the task forbids committing TypeScript generators.
A disposable Node script under `$HOME/temp/agent` did this for every case:

1. Create a fresh disposable workspace root and a workspace `bin` folder holding a Node `podman` stand-in.
2. Materialize the case directories and files,
   replacing `<harness>` in input proof records with the TypeScript implementation's harness identity.
3. Run `node package/git-policy/cli/bin/native-planted-controls-only.ts` with the case arguments,
   that root as working directory,
   and a fixed environment whose `PATH` starts with the stand-in folder followed by `/usr/bin:/bin`.
   `HOME`,
   `XDG_RUNTIME_DIR` and `TMPDIR` stand inside the disposable workspace,
   `CONTAINER_LIMIT_DISK_WEIGHT` is `off`,
   and `DBUS_SESSION_BUS_ADDRESS` is unset.
4. The stand-in records every argument array,
   answers image inspection from the case scenario,
   serves control source files containing exactly the control's `from` text,
   answers `create`,
   `cp`,
   `start` and `rm`,
   and runs no container or other program.
5. Restore unreadable fixtures and normalize only the fields named in `README.md`.
6. Write two-space indented JSON with one final newline to `command.json`.

Run the script twice into two different output directories:

```sh
# package/git-policy/cli.mutation/fixtures/planted-controls-command/REPRODUCE.md
node /path/to/disposable-capture.mjs <scratch>/capture-work-one <scratch>/capture-one
node /path/to/disposable-capture.mjs <scratch>/capture-work-two <scratch>/capture-two
diff --recursive <scratch>/capture-one <scratch>/capture-two
```

Both captures produced byte-identical `command.json`.
The disposable roots,
stand-in and context folders were removed after capture.
No TypeScript file,
real Podman,
container,
mutation campaign or systemd unit was changed or started.
