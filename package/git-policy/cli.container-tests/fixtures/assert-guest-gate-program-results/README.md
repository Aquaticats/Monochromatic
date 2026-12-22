# Assert guest gate program results fixtures

Status:
unapproved and non-final.

This directory holds the deterministic inputs and expected results for
`tests/assert_guest_gate_program_results.rs`.

The expected values were checked against the active TypeScript modules in
`package/git-policy/cli/bin` before the Rust suite was written.
The TypeScript checks ran in disposable folders with a closed inert `PATH`
holding only the local runtimes and inert stand-ins.

The files are:

- `cases.json`:
  launcher path entries,
  check end marks and answer lines,
  deterministic gate and checks call inputs and outputs,
  the provider 500
  listing line,
  the ported gate program source list and the ordered step
  list shared by the workstation and rented gate programs.

No real provider,
machine,
container,
network or host service is reached.
No credential or host setting is read.
