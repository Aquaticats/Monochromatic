# Process termination bound reference fixtures

Status:
captured from the TypeScript module before the new Rust controls were written.

## Boundary and revision

These fixtures capture the process bound behavior asserted in
`package/git-policy/cli/bin/native-verification-process.unit.test.ts`.
The source revision is `0b697af5a5f776069bcaab1e25d8bbf6fbbafc9d`.

The cases cover the assertions at source lines 333,
365,
431,
451,
544 and 611:
the deadline refusal and its elapsed bound,
the four process group combinations,
a successful captured command under a deadline,
a captured nonzero status and stderr under a deadline,
a detached child holding the command output under a deadline,
and the build environment keeping every other variable while setting `TMPDIR`.

## Inputs and normalizations

The TypeScript probe ran the real module with Node under a disposable `HOME`,
`XDG_RUNTIME_DIR` and `TMPDIR`,
and a closed inert `PATH`.
Only the Node executable path in a refusal sentence is replaced with `<node>`.
The elapsed bound is an assertion,
not a recorded duration,
because wall time varies with host load.

## Limitations

The probe starts only its own children and never contacts a service,
container engine,
network or host setting.
The elapsed checks bound the refuse time;
they do not compare exact stop latency.
The TypeScript probe stayed in the run scratch folder and is not committed.
