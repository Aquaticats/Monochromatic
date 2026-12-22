# Reproducing the test container workflow fixtures

The capture ran from the repository root with Node 26 executing TypeScript
source and disposable folders under `$HOME/temp/agent`.

1. Materialize the committed `inputs/repository/` template into a disposable
   case root,
   stripping the `.fixture` suffix,
   and copy the captured
   TypeScript `bin/` folder and `package.json` into that root.
2. Give the TypeScript package its workspace `node_modules` links and a
   disposable `node_modules/.monochromatic`.
3. Write inert Node stand-ins named `podman`,
   `cargo`,
   `rustup` and `node`
   in a disposable `fake-bin`,
   each with the absolute Node interpreter in its
   shebang.
   Validate every stand-in path and that `PATH` names only `fake-bin`
   before starting the script.
4. Write the case scenario and keep a call log in the disposable root.
   Set `CONTAINER_LIMIT_DISK_WEIGHT=off`,
   isolate `HOME` and
   `XDG_RUNTIME_DIR`,
   unset `DBUS_SESSION_BUS_ADDRESS`,
   and pass `GIT_POLICY_NATIVE_IMAGE_TAG` only for the tagged case.
5. Run `node bin/test-native-container.ts` with the case arguments from the
   disposable package directory.
6. Normalize the root,
   context,
   evidence and run id,
   sort concurrent `cargo metadata --no-deps` calls by wrapper crate order,
   strip Node stacks and source snippets,
   and record status,
   stdout,
   warnings,
   error,
   calls,
   evidence files and context removal.
7. Run the capture twice into separate output folders and compare with `diff -r`.
   The expected result is no differences.

The generator is not committed because the task forbids committing TypeScript
generators.
The committed `cases.json` is the durable oracle replayed by the
Rust nextest controls.
