# Forced-act guest driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the forced-act guest driver.
The owner has not accepted the Rust port or these fixtures.
What was done,
what was checked and what stays open is stated in this file.

## Boundary

These files are the durable oracle for the forced-act guest driver:

- `arm-scripts.cases.json` records `armScript` and `releaseArmScript` outputs.
- `libtest-artifact.cases.json` records `executableOf` accepted and rejected builds.
- `driver-cli.cases.json` records the real driver process:
  exit code,
  stdout,
  stderr notices,
  thrown error name and message,
  stand-in calls in order,
  and files written into the log folder.
- `marker-lines.expected.json` records the driver markers,
  the arm phase names read from the Rust arm sources,
  the stated phase count and the formatter line fact.

The fixtures define no Rust names,
module layout or task bindings.
No live guest,
VM,
container service,
ZFS tool,
network,
credential,
installer or host state is used.

## Captured revision

Captured at commit `6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.
The TypeScript sources read by the capture are unchanged by the fixture commit:

- `package/git-policy/cli/e2e/forced-act-guest.ts`
- `package/git-policy/cli/e2e/forced-act-guest-arm-scripts.ts`
- `package/git-policy/cli/e2e/forced-act-guest-libtest-artifact.ts`
- `package/git-policy/cli/e2e/forced-act-guest-libtest-binary.ts`
- `package/git-policy/cli/e2e/forced-act-guest-measurement.ts`
- `package/git-policy/cli/e2e/forced-act-guest-stops-report.ts`
- the imported `package/git-policy/cli/bin/mvm-guest-*` modules

The capture ran with Node v26.15.1.

## Determinism and normalization

Each case ran twice in separate Node processes and both output folders were compared with `diff -r`.
The two runs matched byte for byte.
The fixtures contain no machine name,
user name,
process number,
timing or host path.
Only these values were normalized:

- the case folder becomes `<case>`;
- the temporary TypeScript copy becomes `<capture>`;
- the repository root becomes `<repo>`;
- the recipe driver path becomes `<recipe-driver>`;
- the linked node_modules path becomes `<node-modules>`;
- Node stack frames are omitted,
  and rejection fixtures keep the error name and message,
  stdout and stderr notice lines before the stack.

The capture ran the TypeScript copy with a fixed `PATH` holding only inert `mvm`,
`podman`,
`tar`,
`node` and `cp` stand-ins.
The temporary copy replaced the hard-wired ZFS recipe runner path with a local inert file before execution.
The stand-ins recorded their calls,
returned scripted answers and wrote only under the disposable case folder.
`CONTAINER_LIMIT_DISK_WEIGHT=off` pins the disk-weight switch because the real cgroup tree varies by host.
Cases whose name starts with `all-` delay the podman stand-in's call record by 250 ms
to pin the build and guest interleaving deterministically.

## Reproducing

The capture driver was a scratch Node TypeScript script and is not committed.
1. Copy `package/git-policy/cli/bin` and `package/git-policy/cli/e2e` beside a minimal package tree in a disposable folder.
2. Replace the recipe driver declaration in the temporary `bin/mvm-guest-recipe-step.ts` with a local inert file.
3. Put executable inert stand-ins for `mvm`,
   `podman`,
   `tar`,
   `node` and `cp` first in a fixed `PATH`.
4. Run the actual TypeScript modules and the driver process with only the disposable case tree,
   then normalize the paths listed above.
5. Compare two separate runs with `diff -r` before replacing the fixture files.

## Limitations

- The stand-ins pin command arguments,
  ordering and error paths,
  not the guest's own execution.
- `awaitDetachedGuestScript` timeout polling is not captured because every captured script ends at once.
- The local provider record case covers `local-beam-gcloud` only with a libvirt record.
- The default log folder path is not a CLI side-effect case because it would write inside the package target folder.
