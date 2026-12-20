# What the virtual provider, its record and the LXO probe do

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-20T02:30:00-05:00,
and its report cites no owner acceptance.
What is done:
the `local-beam-gcloud` virtual provider tries local libvirt under the `LXO`
60% probe,
then Beam with a zero quota wait,
then Google Cloud with the caller's quota wait,
records the provider in `provider-records/<name>.json`,
routes follow-ups through that record,
adopts or reconciles crashed creates,
sweeps all three providers on destroy and cleanup,
and tells the owner through `notify-send` plus a refusal record line when all
three refuse for capacity.
What is checked:
unit tests with stand-in providers cover the record crash boundaries,
atomic rename,
59/60/61 percent resource boundaries,
missing and unreadable readings,
local-only refusal at the threshold,
Beam capacity,
account quota,
shared-size,
name-taken,
timeout,
signal and unreadable answers,
the all-full notification and record line,
destroy sweeping all three providers,
and ephemeral-run teardown,
plus `lint.types`,
`lint`,
`test.unit` for `package/mvm/cli` and `package/mcp/mvm`.
What rests on what:
no real machine is made in these checks;
the provider shapes rest on the stand-ins in the tests,
Beam's failure classification on the existing Beam predicates and captures,
Google Cloud's error codes on the installed `gcloud` 596.0.1 source,
and the 60% threshold on `AGENTS.md` rule `LXO`.
What is open:
no live create was run through the virtual provider,
the desktop notification's real delivery rests on the test stand-in and the
existing settled-notification plugin's measurements,
and a `run-commit` operation is left to the later rounds of the plan.
