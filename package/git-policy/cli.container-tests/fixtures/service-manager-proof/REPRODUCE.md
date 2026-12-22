# Reproducing the service-manager proof fixtures

Run the capture from the repository root with Node 26 and a disposable folder
under `$HOME/temp/agent`.
The disposable generator and fake `podman` are not committed.

## Capture steps

1. Copy the listed TypeScript files into a disposable tree with the same
   `package/git-policy/cli/bin` layout.
   Create its real `package/git-policy/cli/node_modules` folder and symlink
   `@monochromatic-dev` from the checkout inside it,
   so `nativeScratchBase` stays inside the disposable tree.
2. Write a disposable `podman` executable first on `PATH`.
   It appends every invocation's argument array to a JSONL record,
   reads a per-case state file,
   never starts a container,
   and answers only the captured script shapes from that state.
   It materializes heredoc unit files and fake wrapper copies under a
   disposable fake container root.
3. For each full proof run,
   start a fresh Node process with:
   `HOME` and `XDG_RUNTIME_DIR` in the case folder,
   `DBUS_SESSION_BUS_ADDRESS` unset,
   `CONTAINER_LIMIT_DISK_WEIGHT=off`,
   `GPC_CANDIDATE_WRAPPER` where the case names one,
   and the fake `podman` state,
   record and scenario variables.
   The process imports the copied proof module after replacing `console` and
   `process.argv` and records the returned or thrown outcome.
4. Capture the pure cases by importing the copied exported modules directly.
5. Materialize the `inside`,
   `askedOrNothing` and `stopMachine` cases through
   the copied machine module with the fake `podman` first on `PATH`.
6. Replace the derived container name with `<container>`,
   the machine identity scratch path with `<scratch>`,
   keep `podman` as the implied program word,
   and write each JSON file with two-space indentation and one trailing newline.
7. Run the whole capture twice into separate disposable output folders and run
   `diff -r` on them.
   The two outputs were byte-identical,
   with no differences.

No real container,
service manager,
session bus,
installation or network is touched.

## Recheck

The Rust nextest fixtures under `package/git-policy/cli.container-tests/tests`
replay these committed JSON files directly and never regenerate the corpus.
