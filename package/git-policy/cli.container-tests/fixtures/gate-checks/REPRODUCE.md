# Reproducing the gate checks reference fixtures

Run from the repository root with Node that executes TypeScript source
(the capture used Node v26.15.1).
The capture probes were disposable scripts outside the worktree and are not committed.

1. Pair and main behavior:
   import `package/git-policy/cli/bin/native-gate-checks.ts` and
   `native-gate-main.ts` by file URL,
   call each exported function with the `input` records of `pair.json` and `main.json`,
   intercept `console.log` for printed lines and record caught error name and message.
2. Command behavior:
   import `package/git-policy/cli/bin/native-gate-run.ts`,
   run inert Node print,
   fail and sleep programs,
   and one missing program;
   replace the spawn error suffix with `<spawn-error>`.
3. Checks startup:
   place an inert `systemd-run` first on `PATH` that records its arguments and answers from fixed output,
   stderr and exit values,
   then call `checksUnitArguments` and `startChecksBesideGate` with each `checks-start.json` input.
   Replace the disposable case root with `<root>`.
4. Pass one:
   copy `inputs/pass-one-crate/` into a disposable folder,
   removing each `.fixture` suffix,
   then call `passOneFor` for each `pass-one.json` case.
5. Test base and download control:
   copy the covered TypeScript sources and `inputs/` files into a disposable mirror
   with `node_modules` links to the workspace packages,
   place inert Node and podman scripts first on `PATH` that record each argument array
   and pop their scripted response from a JSON queue,
   set `TMPDIR=/fixture-inherited-tmp` and `CONTAINER_LIMIT_DISK_WEIGHT=off`,
   then call the exported functions or import the download-control script with each case arguments.
6. Write each group with two-space JSON and a final newline.
   Run the whole capture twice into separate output directories and compare with `diff -ru`;
   the capture produced no differences.

The normalization limits and fixed stand-in values are recorded in `README.md` and `index.json`.
No unit,
container,
image pull,
image build or external network action was started.
