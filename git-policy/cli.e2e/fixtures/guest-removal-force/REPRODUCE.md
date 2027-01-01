# Reproducing the guest removal-force fixtures

The TypeScript capture program is not committed.
It ran twice in separate output and work folders under `${HOME}/temp/agent`,
each time from the repository root with the real Node executable and a fixed `PATH` of inert local stand-ins.
The capture copied the driver and its reachable TypeScript helpers into a disposable repository-shaped mirror per case,
replaced the hard-wired recipe runner path with the literal `<recipe-driver>`,
created no runner file,
and seeded placeholder files for every wrapper snapshot entry.
Inert stand-ins named `node`,
`mvm` and `tar` recorded every complete argument array and replayed each case's scripted answers.
Each case ran with a cleaned environment holding only `PATH`,
disposable `HOME`,
`XDG_RUNTIME_DIR`,
`TMPDIR`,
`LANG=C`,
`LC_ALL=C`,
the stand-in case folder and that case's backend or provider variable.
No guest,
VM,
container service,
ZFS tool,
network,
rental,
credential,
installer or system state was used,
and no stand-in executed a shell script.

Both runs wrote the same bytes for `arms_cases.json`,
`scripts_cases.json` and `driver_cases.json`,
and the committed files are the first run's files.
The Rust tests under `package/git-policy/cli.e2e/tests/` read this fixture without Node.
