# `doctor`'s route report on the checkout the page's migration made

Recorded 2026-12-04T22:29:07-05:00 by the round whose branch is
`test/git-policy-cli-doctor-reads-the-checkout-the-runbooks-migration-made-and-prints-the-route-it-serves`,
in one machine rented for that round and destroyed by it.
Unapproved and non-final:
the owner declares completion.

Runbook's step 19's guest arm runs the page's own commands on a layout the guest can throw away,
and the checkout the page's migration made stands in that guest between the page's
"Write the route's root-owned files" step and its "Roll back,
if a check fails" step.
No run had read `doctor`'s route report on that checkout,
so a report that answered there with a finding,
or with no section at all,
would have been met only after a person's first add had gone wrong
(`doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
"What this page has not shown",
and `doc/handover/cli-git-rust-implementation.md`,
the guest arms no run has shown).

This page records that reading:
the state on `main`,
the driver's steps that reach it,
`doctor`'s whole answer on the migrated checkout,
the four claims the arm requires,
the three planted faults that take it red,
and what was run and what was not.

## The state this reading rests on, on `main`

The section's marker is one constant,
`git monochromatic-git-policy-cli doctor: zfs route:`,
at `package/git-policy/cli/src/native/machine_route_facts/the_route_section.rs:72`,
and the marker line it starts the section with is built at `:109`:
`{ROUTE_SECTION_MARKER} the checks below were answered from one gather of this machine's facts`.
The one line a gather that could not name the route's own layout prints is built at `:176`:
`{ROUTE_SECTION_MARKER} no check could be answered: <why>`.

The section is printed only where the checkout Git reports for the working directory stands on a ZFS dataset.
The verdict is computed at `package/git-policy/cli/src/native/health/doctor.rs:619` and `:620`:
`crate::doctor_filesystem::the_checkout_is_a_zfs_dataset(viewpoint.checkout)`,
and the two lines that decide it are `:641`,
the helper `host_route_section_with`,
and `:649`,
`false => String::new()`.
A checkout on another file system prints no route section at all,
which is why the migration's switch has to be in place before the reading means anything
(`SPEC.md:941`,
`SPEC.md:1026` to `:1032`).

One gather answers every line:
`doctor` calls `gather_the_machine_route_facts` once per run
and passes its answer to `route_checks`,
which merged at `2a0a2933ec` (2026-12-04T17:14:06-05:00).
Nothing under `machine_route_facts/` or `health/` has changed on `origin/main` since that merge,
which is what the round's second command answer says:

```sh
# worktree root: the commits that changed the two folders since the merge named above
git log --since='2026-12-04 00:00:00' --oneline origin/main -- \
  package/git-policy/cli/src/native/machine_route_facts package/git-policy/cli/src/native/health
```

That command answers the two commits of the round that added the section's controls,
`96611cba89` (2026-12-04T19:52:24-05:00) and `4e54e072dc` (2026-12-04T20:45:13-05:00),
and both of them are test and style commits of that round's controls:
no line of the release code the reading exercises moved after `2a0a2933ec`.

The command the brief names verbatim,
`git log --since=2026-12-04 --oneline origin/main -- <the same two folders>`,
answers nothing at all,
and that is git's own reading of a bare date rather than a fact about the tree:
`--since=2026-12-04` is read as that date at the clock's current time of day
(2026-12-04T22:32:21-05:00 when it was typed),
so it asks for commits since 22:32 and the two above stand before that.
`--since=2026-12-04T00:00:00` and `--since='2026-12-04 00:00:00'` both answer the two commits,
and a run of the bare form is stated here so the next reader does not mistake the empty answer for an unchanged folder.

The migration's own steps are
`package/git-policy/cli/e2e/step-19-guest-arms/migration.ts:211` to `:225`
(the step `the-route-s-root-owned-files`,
which writes the route's configuration and records the migrated checkout at `:227`)
and `:247` (the step `roll-back`).
The reading this page records is a step between them,
and every line the round read with it is in the log named beside the claim below.

## The driver's steps up to the migrated checkout

The round ran the driver's own steps,
each inside one machine rented for the round and destroyed by it,
and no step of it ran on a local guest:

```sh
# worktree root: the driver's steps, in the order the brief gives them
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
node package/git-policy/cli/e2e/zfs-step-19-guest.ts create  --name co-r1 --log-dir <the round's keep folder>/logs-step19
node package/git-policy/cli/e2e/zfs-step-19-guest.ts prepare --name co-r1 --log-dir <the same folder>
node package/git-policy/cli/e2e/zfs-step-19-guest.ts layout  --name co-r1 --log-dir <the same folder>
node package/git-policy/cli/e2e/zfs-step-19-guest.ts build   --name co-r1 --log-dir <the same folder>
node package/git-policy/cli/e2e/zfs-step-19-guest.ts migration --name co-r1 --log-dir <the same folder>
```

The driver's `all` step was not run:
it performs the boot arms first and stops at them until the round that mends their driver's reboot is merged.

## `doctor`'s whole answer on the migrated checkout

Not yet read in this round;
the section below is written from the run of the `migration` step.

## The claims the arm requires

Not yet read in this round.

## The three planted faults

Not yet read in this round.

## What this round touched

Not yet written.

## What was not run, and what is open

Not yet written.
