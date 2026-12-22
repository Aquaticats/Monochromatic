# Service-death workload reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of
`package/git-policy/cli/e2e/scenario-phase-kill-fixture.ts`
and `package/git-policy/cli/e2e/scenario-service-kill-fixture.ts`.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These files are the durable oracle for the service-death scenarios:
the five phase-kill scenarios and the three service-kill scenarios.
They cover scenario metadata,
repository options from the suite's per-scenario generator fork,
seeded path bytes,
attempt and auxiliary ledger records,
wrapper invocations,
service calls,
service log expectations,
expectation names,
details,
holds flags,
service claim records,
the claim lease budget and rejected inputs.
They define no Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.

The capture runs the actual TypeScript scenario workloads through their
public `run` functions with inert process stand-ins.
It starts no wrapper,
commit service,
network or real user state.
Each case root is a disposable directory under the capture run's own
scratch tree with its own `HOME`,
`XDG_CONFIG_HOME`,
`XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C`,
`LC_ALL=C`,
no session bus address and isolated `PATH`.

## Captured revision

Captured from the checked-out tree at commit
`63a2f3e1edf08e978d3cb8f015de90bc5863381d`.
The last change to each captured TypeScript file is:

- `scenario-phase-kill-fixture.ts`:
  `46b78f5adbd50e757b75de4217700770d33d14e3`
- `scenario-service-kill-fixture.ts`:
  `e705439a390c703a24ceb7042530f7fe01a65c9f`
- `service-kill-lease.unit.test.ts`:
  `54bf3b28ce8b8d5ec1af048ac16c4e39516048c4`
- `scenario-phase-kill-fixture.unit.test.ts`:
  `46b78f5adbd50e757b75de4217700770d33d14e3`
- `scenario-helper-fixture.ts`:
  `f4c77274de734c29dd1312445c296ce586c7693d`

The capture ran with Node v26.15.1 and Git 2.56.1.
The scenario labels use the fixed Git version input `2.56.1`,
matching the committed `current-service` reports.

## Files

- `repository_options.json`:
  the eight scenario definitions in catalog order,
  their metadata and complete repository options for seeds `0`,
  `1` and `4294967295`.
  Each case records the root scenario seed,
  the repository and workload fork seeds,
  and the offset drawn by `planFaultOffset` for `sigkill-service-offset`.
  Seed file bytes use the Node `Buffer` JSON shape.
- `workload_cases.json`:
  all eight scenario workloads for seeds `0`,
  `1` and `4294967295`,
  four rejected inputs,
  and the matching rows copied from the committed
  `current-service` TypeScript reports.
  Each accepted case records the returned expectations,
  the sorted normalized ledger snapshot,
  the full workload digest,
  the service stand-in call order,
  the captured service log and the wrapper invocation list.
  Rejected cases record the thrown error name,
  code and normalized message.

## Determinism and normalization

Every capture ran the same unrecorded capture script twice in separate
output directories,
and `diff -r` compared both output directories with no differences.

Normalization applied before writing:

- Every occurrence of a case root in paths,
  environments,
  captured files and error messages is replaced by `<root>`.
- `startedAt` and every `outcome.durationMs` are replaced by `0`.
- Ledger attempts and wrapper invocations are sorted by label and argument
  text,
  because concurrent processes settle in operating-system order.
- The elapsed milliseconds in the killed-service expectation detail are
  replaced by `<elapsed>`.
- The workload digest is stored as the full SHA-256.
  The `current-service` report rows keep the first twelve hexadecimal digits
  the report prints.
- No timestamp,
  duration,
  process identifier,
  user,
  host or machine identifier appears in either file.
- Commit object IDs used by the stand-in repository are fixed strings in the
  inputs rather than values of a real repository.

## Reproduction steps

At revision `63a2f3e1edf08e978d3cb8f015de90bc5863381d`:

1. Run Node v26.15.1 with a capture script kept outside the repository.
2. Import `PHASE_KILL_SCENARIOS`,
   `FILE_BYTES`,
   `SERVICE_KILL_SCENARIOS`,
   `CLAIM_LEASE_MS`,
   `CLAIM_RECOVERY_MARGIN_MS`,
   `CLAIM_RECOVERY_BUDGET_MS`,
   `createSeededRandom`,
   `deriveSeed`,
   `planFaultOffset`,
   `createLedger`,
   `workloadDigest`,
   `pushBranchSuffix`
   and `pushRecordId`
   from the named TypeScript modules.
3. For every scenario and seed,
   derive the scenario seed from `${seed}:${name}@2.56.1`,
   fork `repository` for the definition's options and `workload` for the
   workload context.
4. For each workload case,
   create a disposable root with isolated directories,
   install executable Node stand-ins for `git` and the real Git path,
   place the requested claimed or done work records,
   and run the scenario's `run` function.
   The stand-ins answer the fixed queries,
   record their arguments,
   wait on a service socket for the queued scenario,
   and never run real Git or a real service.
5. Record each expectation,
   error,
   ledger snapshot,
   service call order,
   service log and wrapper invocation,
   then normalize as listed above.
6. Copy the matching rows of the committed
   `package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service/seed-*.json`
   reports into `liveReports`.
7. Serialize each document with two-space JSON indentation and a final
   newline,
   run the capture twice into separate output directories,
   and compare with `diff -r`.
   The two captures matched byte for byte,
   including every rejection case.

## Covered TypeScript tests

The captured modules have two dedicated TypeScript unit tests:

- `scenario-phase-kill-fixture.unit.test.ts`:
  the kept-reference expectations,
  kept and scratch namespaces,
  parsing of service keep lines and pruning logs,
  the fault-point list and the phase-kill scenario names.
- `service-kill-lease.unit.test.ts`:
  the one `CLAIM_LEASE` declaration in the wrapper sources,
  `CLAIM_LEASE_MS`,
  the recovery budget and its bounds between the lease and
  `SCENARIO_TIMEOUT_MS`.

The workload cases also cover the paths of
`scenario-phase-kill-fixture.ts` and
`scenario-service-kill-fixture.ts` that those unit tests do not execute:
the five phase-kill recovery flows,
the seeded offset inside a frozen-service batch,
the claimed after-commit work kill with and without a follow-up commit,
and the rejection of a refused restart,
a refused head read,
a missing wrapper executable and a missing branch reference.

## Limitations

- The capture uses inert process and service stand-ins.
  It does not run real Git,
  the wrapper binary or the commit service,
  and its fixed outputs do not pin operating-system scheduling.
- Real service and repository integration belongs to the live concurrent
  suite comparison against the `current-service` reports named under
  "Files".
- Rust error values are strings,
  so the Rust controls compare rejection conditions and stable message text
  rather than Node error constructor names.
- The capture script is not committed.
- The offset case's five-millisecond service window maps to one seeded
  inclusive integer draw;
  the capture records its value rather than a wall-clock result.
