# What run-commit removes when its create fails or its run ends

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-18T11:00:00-05:00,
and its report cites no owner acceptance.
What is done:
every route that can leave a Beam machine `run-commit` created standing now
removes it,
except a refusal that the name already exists,
and says plainly when that removal fails and which two commands end the
machine by hand;
the README beside the Beam backend records what Beam's documentation says about
machines in state `error` against the account's limits.
What is checked:
the built `mvm` against the Beam CLI stand-in in
`package/mvm/cli/src/backend/beam/fixture.beam-cli-stand-in.ts`,
with controls in `beam-parts.unit.test.ts`,
`beam-backend.unit.test.ts` and `run-commit.unit.test.ts`;
Beam's pricing page,
Lifecycle page,
Troubleshooting page and CLI help read on 2026-12-18;
the package's built tests and lints named in the run's report.
No real Beam machine was made for this change,
so no provider listing was read and no real provider answer is claimed beyond
the documentation passages quoted below.
What is open:
whether Beam's gateway changes its mind about `error` machines counting against
the processor limit;
Beam publishes no direct sentence about that state.

## The routes that were left standing

On 2026-12-18 the account held 460 `go` machines (issue 7045):
419 in state `error` and 41 `paused`.
`run-commit` made its machine through `beamCreate`,
and `beamCreate` read a
refusal or an unreadable answer in several branches that all threw without
asking Beam's listing whether a machine of that name stood.
`run-commit` itself installed its signal handler and teardown guard only after
`beamCreate` returned,
so a create interrupted or ended at its deadline was entirely `beamCreate`'s to
clean up,
and it cleaned up nothing.
Once a machine existed,
`run-commit`'s guard and signal handler already ran one
teardown on success,
a thrown failure and `SIGINT`/`SIGTERM`,
and reported a destroy that did not confirm the machine gone;
those paths were already controlled by existing tests.

## What each route does now

`beamCreate` in `package/mvm/cli/src/backend/beam/create.ts` removes the machine
of the requested name through `discardBeamMachine`
(`package/mvm/cli/src/backend/beam/machine-presence.ts`),
which reads Beam's listing,
runs `beam vm rm` when the listing holds the name,
and waits until two listing reads find it gone.
It runs on every route below:

- a tier's create exits nonzero with a capacity refusal,
  before the next tier is
  tried;
- the shared tier refuses the size,
  before performance is tried;
- the account processor quota refusal (`concurrency_limit_reached`) once its
  caller's `--quota-wait-seconds` deadline passes,
  after waiting and retrying
  the same request until Beam accepts it or that deadline ends;
- any other nonzero create refusal;
- a create answer whose status is zero but whose JSON cannot be read or names
  another machine;
- a create answer whose status is zero and whose machine state is `error`;
- a create stopped at its deadline,
  which arrives in the other-refusal branch;
- `SIGINT` or `SIGTERM` while the create runs:
  the in-flight create is aborted,
  the leftover machine is removed,
  and then the signal is re-raised.

A refusal saying the name already exists is the one exception:
`isNameTakenRefusal` in
`package/mvm/cli/src/backend/beam/failure.ts` recognises it and the create
removes nothing,
because a machine of that name belongs to another caller and was not made by
this call.
That branch keeps the old wording naming `mvm --backend beam list` and
`mvm --backend beam destroy <name>`.

When `discardBeamMachine` removes the machine,
the error or the interruption
line says `<full name> was removed, so nothing is left billed.`.
When it fails,
the error names the full name,
`beam vm rm`'s masked words,
and both commands a person acts with:
`mvm --backend beam list` and `mvm --backend beam destroy <name>`.
The same sentence is written for an interrupted create whose removal failed.

`run-commit` passes `--quota-wait-seconds` through to `beamCreate`,
so its machine's create waits for room under the account processor quota the same way
and its signal handler still ends a running create or wait as before.

`run-commit` keeps one teardown shared by its guard,
its signal handler and its
own answer,
so a success,
a failed command,
a thrown failure in bring-back or
template work,
and a signal all destroy the machine once.
A run whose destroy cannot confirm the machine gone still prints the
`machine may still stand` sentence and ends nonzero.

`mvm run` on Beam uses the same `beamCreate`,
so a refused create there now
removes a machine it left before the refusal reaches `ephemeralRun`'s guard.

Beam's container sandbox route uses the shared core's teardown rather than
`beamCreate`:
the controls in
`package/mvm/cli/src/backend/asks-each-place-in-turn/run-commit-container-offers.unit.test.ts`
show its sandbox removed after a successful command,
a failed command,
a thrown exec failure and `SIGTERM`,
and the real sandbox probe recorded in
[what a Beam container run-commit starts from](what-a-beam-container-run-commit-starts-from.md)
was destroyed by the coordinating session after it had been idle.

## Machines in state error against Beam's limits

Beam's pricing page,
read on 2026-12-18 at <https://www.beam.cloud/pricing>,
says under Plans:

> Concurrent vCPUs is the total CPU running at once across VMs,
> sandboxes,
> and
> serverless apps,
> not a count of containers.
> A default VM uses 4 vCPUs,
> so the
> Developer plan can run 7 of them at once.
> Paused and stopped VMs don't count.

Beam's Lifecycle page,
read the same day at <https://docs.beam.cloud/v2/vm/lifecycle>,
lists the states:

> States include `starting`,
> `running`,
> `stopping`,
> `stopped`,
> `paused`,
> and
> `error`.

Its Troubleshooting page says only:

> `concurrency_limit_reached` or `cpu quota exceeded`:
> Check your workspace
> limits and running containers.

The pages name paused and stopped machines as not counting and define the limit
as CPU running at once.
They publish no sentence naming the `error` state in a limit.
By that definition an `error` machine is not running and does not count,
and the readings of the 2026-12-17 quota try recorded in
[what the Beam backend learns from Beam](what-the-beam-backend-learns-from-beam.md)
found the limit counting running vCPUs alone.
The installed `beam-client` 0.2.245 help
(`beam vm new --help`,
`beam vm list --help`,
`beam vm get --help`)
states no account limit and no `error` state at all.
The README beside the Beam backend carries this finding.
Even where an `error` machine might count,
mvm no longer leaves the ones its creates made.

## The controls

The stand-in `fixture.beam-cli-stand-in.ts` gained two scenarios:

- `newEndsInError`:
  `vm new` records the machine under the requested name with
  state `error`,
  then either answers the record as JSON (`exitStatus: 0`) or
  prints `Error: <message>` and exits nonzero.
  The error line's shape is the installed client's:
  `VM.wait()` raises the
  record's error text at `beta9/abstractions/vm/__init__.py:545-546` and the CLI
  turns it into a click error line at `beta9/cli/vm.py:54-55`.
  The message in each test is a stand-in's own words or the real captured
  `Error: concurrency_limit_reached: cpu quota exceeded` from
  [what the Beam backend learns from Beam](what-the-beam-backend-learns-from-beam.md).
- `newUnreadableAnswer`:
  `vm new` records the machine and prints output that is
  not JSON.

Each control was built and run red before the mend and green after it:

- `beam-parts.unit.test.ts`:
  `removes the machine a create that reached its deadline left` and
  `removes the machine a create left when its answer cannot be read`;
- `beam-backend.unit.test.ts`:
  `removes the error-state machine a create Beam refused left on the account quota refusal`,
  `removes the error-state machine a generic refused create left and says when that removal failed`,
  `removes the error-state machine a create answer reports on a zero status`,
  `removes the machine a capacity refusal left before trying the next tier`,
  and `removes the machine it made when a create is ended by SIGTERM midway`;
- `run-commit.unit.test.ts`:
  `removes the error-state machine a refused run-commit create left`,
  `names the destroy command when a refused run-commit create cannot remove its error-state machine`,
  `removes the machine it made when SIGTERM ends a run-commit create midway`,
  and `removes the machine it made when SIGTERM ends a running run-commit`.

The existing control `leaves a standing machine alone when a same-name create is
refused` stayed green,
and is the guard that a name-taken refusal removes
nothing.
