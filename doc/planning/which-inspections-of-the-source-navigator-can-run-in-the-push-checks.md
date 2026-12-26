# Which inspections of the source navigator can run in the push checks, and in how much time

Status:
unapproved and non-final,
written by Claude on 2026-12-26,
no review by another vendor has read it.

The question:
for each of the 21 `inspect.*` tasks of `package/ide/app`
in the two groups of `ci-push-checks-lint-inspect-tasks-no-job-runs.data.ts`
that begin "runs the source navigator's bundle checks"
and "builds the source navigator in a bounded Podman container",
does it run green,
run red,
or is it impossible on a machine with no graphics card and no desktop,
from one run each with its deciding lines,
and how long does it take.

Measurement is in progress.
