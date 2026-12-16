# Task labels need filename encoding before execution

## Exact diagnostic

The Node research logger in public run `39141147245` used the task label
`//package/module/test:build` in a log basename after replacing only colons.
Node `fs.writeFileSync` emitted `ENOENT` on both Mac and Windows
for a path ending in `004-/package/module/test-build.log`
(with the corresponding Windows separators).
The child had already executed,
but its output and receipt row were not retained.
Those lost rows do not qualify the complete shared-build or logger owner.
The immutable first-handoff raw logs are retained in `depot-current-host-first-handoff-2026-10-18.evidence.json.gz`.
`depot-current-host-first-handoff-2026-10-18.evidence.json.gz` left the tree on 2026-11-13.
`doc/audit/removed-archives-and-where-history-holds-each.md` holds the commit and the command that prints it.

Note 2026-12-15T17:59:04-05:00:
the task label in this run was `//package/module/test:build`;
the logger's `name.replaceAll(':','-')` produced `//package/module/test-build`,
and `path.join(evidence, '004-' + that + '.log')` gave the recorded path.
A later mechanical rewrite changed the label to the moved task path `//package/test-harness/core:build`
(`592d78b143`),
which cannot produce this path.

## Root cause and verified correction

A task label is not a filesystem basename.
The generated logger left slashes in the label,
creating unintended path components.
The corrected harness `aa501f4a5c0e74a0a993b668c98b00fe3be2da19` replaces non-basename characters,
limits the basename length,
verifies the basename and exclusively creates the log before child execution.
An existing destination therefore prevents child execution before output can be lost.
The actual unchanged logger function passed a bounded local adversarial-name control.
Its negative existing-log control produced `EEXIST` and its child marker remained absent.
The control used Node26.12,
2 CPU,
2 GiB,
128 PIDs,
no network,
a read-only root and a 90-second bound;
its owned container is absent.
The public recovery artifact independently retains all 63 Mac command logs with matching byte hashes.

Note 2026-12-15T17:59:04-05:00:
the 63 Mac command logs belong to the recovery Mac receipt recorded in
`doc/planning/depot-complete-coverage-research.md`;
this record names no repository path or link for that receipt.
The linked `depot-current-host-first-handoff-2026-10-18.evidence.json.gz`
held 61 recorded commands across its public Mac and Windows jobs,
not 63 Mac command logs.

## Remaining boundaries

This correction qualifies research logging,
not application test success.
The recovered Mac logger owner still has two failed file-batch children.
Its Nextest owner reports 1,495 executions,
1,468 passed and 27 failed,
with one skipped.
Passing shared builds and an emitted binary version consumer do not erase these source failures.
The separate hidden-root upload correction is documented in
[`github-artifact-hidden-sdk-resources.md`](github-artifact-hidden-sdk-resources.md).

## Upstream filing decision

This is an integration filename-encoding error,
not an established Node filesystem defect.
No upstream issue or external comment was sent.
