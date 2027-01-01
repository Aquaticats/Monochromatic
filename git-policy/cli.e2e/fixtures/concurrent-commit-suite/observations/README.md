# The observations behind the concurrent verdicts

## TypeScript input captured at 2026-12-22T06:03:10-05:00

Codex ran the TypeScript consumer from `73aaa824c70` in a disposable copy.
The only extra operation in `scenario-model-fixture.ts` wrote the name,
Git version,
observation and ordered violations immediately after `checkInvariants`.
The image had Git `2.56.1` and the service cleanup change from `e60152a4df1`.
Podman ran with an init process,
no network,
two CPUs,
2 GiB and a limit of 512 processes.

Each file follows the [independent catalog][catalog] in order.
The original Git version selected 37 scenarios.
The two skips exercise versions without replay support and have no observation.
Seeds 0,
1 and 4294967295 produced 130,
129 and 128 attempts respectively.
The five violations per seed came from the suite's positive control.
The identifiers and content digests are from the disposable repositories.
Record order and the winner of a concurrent operation are observations of that run.

To repeat the comparison,
run `concurrent_observations_from_typescript` with the sidecar's `test.selected` target.
It compares every typed field the checker reads and the ordered findings before the expected violations are applied.
The [live comparison][comparison] checks what the other runner actually did.
The owner selected the [fixed seeds][seeds] and has not signed off on the implementation.

[catalog]: ../current-service/catalog.json
[comparison]: ../../../../../../doc/planning/git-wrapper-rust-port-current-work.md
[seeds]: ../../../../../../doc/decision/git-wrapper-typescript-port-and-current-scope.md
