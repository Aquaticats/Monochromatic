# What the virtual provider, its record and the LXO probe do

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-20T02:30:00-05:00,
updated 2026-12-22T14:15:04-05:00 for `run-commit`,
updated 2026-12-25 for the notification posted through
`@monochromatic-dev/desktop-notification-core`,
and its report cites no owner acceptance.
What is done:
the `auto` virtual provider tries this workstation under the `LXO`
lines,
then every fitting cloud offer with a zero quota wait,
cheapest first,
and spends the caller's quota wait when no offer is left,
records the provider in `provider-records/<name>.json`,
routes follow-ups through that record,
adopts or reconciles crashed creates,
sweeps all three providers on destroy and cleanup,
and tells the owner by a desktop notification plus a refusal record line when
all three refuse for capacity.
Its `run-commit` applies the same kind filter:
a container job tries this workstation's Podman under the `LXO` probe,
then the cheapest offer,
a virtual machine or Beam's container sandbox from its default Ubuntu image;
a virtual-machine job tries this workstation's libvirt,
then the cheapest virtual machine;
Google Cloud Run jobs are passed over with their no-standing-filesystem reason,
and the final refusal names every tried or passed-over offer and suggests
`--needs-vm` when the job needs a virtual machine.
What is checked:
unit tests with stand-in providers cover the record crash boundaries,
atomic rename,
resource shares just below,
at and just above `LXO_THRESHOLD_PERCENT`,
jobs on and past `LXO_JOB_THRESHOLD_PERCENT`,
the disks below ZFS,
mapped,
plain and btrfs filesystems held in memory,
missing and unreadable readings,
local-only requests run here at the threshold,
the last try on this workstation when no other place takes the job,
Beam capacity,
account quota,
shared-size,
name-taken,
timeout,
signal and unreadable answers,
the all-full notification and record line,
destroy sweeping all three providers,
and ephemeral-run teardown,
plus the `run-commit` container and Cloud Run refusal controls in
`src/backend/asks-each-place-in-turn/run-commit-container-offers.unit.test.ts`,
`lint.types`,
`lint`,
`test.unit` for `package/mvm/cli` and `package/mcp/mvm`.
What rests on what:
no real machine is made in these checks;
the provider shapes rest on the stand-ins in the tests,
Beam's failure classification on the existing Beam predicates and captures,
Google Cloud's error codes on the installed `gcloud` 596.0.1 source,
and the two lines on `AGENTS.md` rule `LXO`.
What is open:
no live create was run through the virtual provider,
the desktop notification was not shown on a real desktop:
this package's tests read what it posts through a stand-in,
and delivery rests on the tests and measurements of the notification package,
and no full live `run-commit` ran through the virtual provider.
