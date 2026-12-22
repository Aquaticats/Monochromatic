# Reproducing the guest ZFS doctor fixtures

The capture generator was disposable and is not committed.
These steps describe what ran on Node `v26.15.1` from the repository root at
commit `4a41056d5f0927d0543cc1a8cdb0cb0249f04242`.

1. Copy `package/git-policy/cli/bin` and `package/git-policy/cli/e2e`
   without `*.test.ts` into a disposable copy under `${HOME}/temp/agent`.
   Copy `package/git-policy/cli/package.json` beside them and link the real
   package's `node_modules` as the copy's `node_modules`.
2. Create inert placeholder files for every wrapper snapshot entry the copied
   `native-wrapper-snapshot.ts` reads under the copy's `package` root,
   keeping the copied `git-policy/cli/e2e` directory.
3. In the temporary copy only,
   replace the `const RECIPE_DRIVER = resolve(...)` expression in
   `bin/mvm-guest-recipe-step.ts` with the inert literal
   `/step-doctor-capture-inert/run-fixture.ts`.
4. Write one inert local Node stand-in script with mode `0755` and shebang
   `/usr/bin/node`.
   Symlink it as `mvm`,
   `node` and `tar` inside each case's fixed `PATH` folder.
   The stand-in records the invoked name,
   complete argument array and selected child environment variables,
   consumes one scripted answer per program call,
   and only writes files inside the disposable case folder.
5. For each case,
   create a disposable case folder with `bin`,
   `home`,
   `runtime` mode `0700`,
   `tmp`,
   the scripted `standin.json`,
   an optional provider record and an optional stale snapshot.
6. Run the copied driver through a disposable wrapper with `/usr/bin/node`,
   the case argv and only the case's fixed environment:
   `PATH` holding only the stand-in folder,
   disposable `HOME`,
   `XDG_RUNTIME_DIR`,
   `TMPDIR`,
   `LANG=C`,
   `LC_ALL=C`,
   and optional `MVM_BACKEND`,
   `MVM_PROVIDER_RECORDS_DIR` and `CHECK_HOME`.
   The wrapper catches an uncaught error and writes
   `Name: message` on standard error with status one.
7. Record the exit status,
   both streams,
   ordered calls with selected child environment,
   the chosen log folder record,
   log entries with modes and contents excluding snapshot children,
   snapshot existence and stale-file removal,
   the driver home tree and the optional check-home tree.
8. Normalize `<default-log-dir>`,
   `<case>` and `<repo>`.
   Run the capture twice into separate work and output folders and compare
   both with `diff -rq`.
   Both runs matched byte for byte.
9. Write `cases.json` and `constants.json` with two-space indentation and a
   trailing newline.
