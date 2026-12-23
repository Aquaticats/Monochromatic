# Reproducing the guest managed-lock fixtures

The capture probe is a disposable Node program kept outside the repository and is not committed.

From the repository root at the capture worktree,
create a disposable folder under `${HOME}/temp/agent`.
Inside it,
make a temporary copy of `package/git-policy/cli/bin` and `package.json` at the same
`package/git-policy/cli` relative layout,
copy `e2e/managed-git-lock-guest.ts` with its first shebang line removed,
symlink `node_modules` to the repository package's own folder,
and write one fixed `source` file for each entry of the wrapper snapshot list.
Put executable inert stand-ins named `mvm`,
`tar` and `node` in one fixed `PATH` folder;
each stand-in records its argument array and replays its case answers from a per-case folder.

For every case in `cli_cases.json`:

1. Make a fresh case folder with isolated `HOME`,
   `XDG_RUNTIME_DIR` and `TMPDIR`,
   the case's stand-in answers and provider records,
   and a copy of the case environment.
2. Run Node v26.15.1 on an inline module launcher that sets
   `process.argv` to `[node, driverPath, ...caseArguments]` and imports the copied driver,
   catching a top-level rejection and writing `<name>: <message>` to standard error.
3. Record the exit status,
   standard output,
   standard error,
   the stand-in calls in order and the inspected file records,
   replacing the case folder with `<case>` and the copy root with `<repo>`.

Run the whole sequence twice into separate folders and compare the two output files byte for byte.
The two captures of the committed cases matched exactly,
including every rejection path.
No guest,
VM,
container,
ZFS command,
service manager,
network or real user state is touched.
