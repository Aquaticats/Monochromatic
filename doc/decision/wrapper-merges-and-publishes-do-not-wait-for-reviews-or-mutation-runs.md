# Merges and publishes do not wait for reviews, mutation runs or a gate

## Status

The owner's standing rule,
said on 2026-11-04 for reviews and mutation runs,
and on 2026-11-23 for gates and passes before a merge;
recorded 2026-11-23T18:24:26-05:00.

## Performance and rare regressions at 2026-12-13T15:34:09+00:00

The owner gave the wrapper and shadow work discretion to take a performance improvement
when an accompanying defect is unlikely to arise in normal operation.
This qualifies the earlier direction to hold every regression for repair.
The decision depends on both the gain and the cost if the defect occurs.
An unlikely defect may still matter.

Codex's application of that discretion is to compare ordinary use with a control,
name the specific exception and what a caller would lose,
and keep a cheap fallback when it preserves the gain.
For instance,
sharing the compiler's version during a frozen Cargo install saved repeated probes.
Forcing a directory could also make a bad setting pass.
The [configuration controls][compiler-cost] distinguish the two effects.
Testing a way to keep the configured directory takes priority over rejecting reuse outright.

[compiler-cost]:
  ../../package/cargo-shadow/cli/doc/the-cost-of-asking-rustc-for-its-version-in-a-frozen-install-2026-12-13.md

## Release timing at 2026-12-13T14:25:15+00:00

The [release timing rule](../../AGENTS.md#when-to-release) applies to authorized dispatches.
Group changes already planned for the component.
A milestone or a critical fix can justify an earlier release.
The aim is to conserve GitHub Actions compute even where the runs have no charge.

## What the owner said

On 2026-11-23,
after the coordinating session reported that nothing had merged into `main` since about 05:00
because about eight branches waited on a container gate or a Sonnet pass:
"Merging to main shouldn't need a gate or a pass."

The earlier words are in the section "The owner's words of 2026-11-04 and before",
copied verbatim from lines 49,550 to 49,570 of the frozen old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md`),
where the sorter of that range found them held nowhere else.
The handover rewrite of 2026-11-23 left this rule out,
and the coordinating session then held merges on gates and passes it should not have.

## What follows

- A branch merges into `main` when its own round has ended and its report says what was done.
  No container gate,
  Sonnet pass,
  review or mutation run is a condition of the merge.
- A gate or a pass that is already running goes on as a check after the merge;
  what it finds becomes a fix round against `main`,
  not a verdict on the merge.
- Unchanged:
  the coordinating session still reads each round's report before merging it,
  and a merge whose branch is shown to answer worse than `main` waits for its fix round,
  because the owner's merge bar is that a branch may not make anything `main` does well worse.

## What runs after a merge, answered 2026-11-23

Asked in the question tool on 2026-11-23,
after four branches had merged under the rule above.

Passes.
The project chose "B:
pass only at a release":
"No pass per branch;
one Sonnet pass over everything merged since the last release,
before it ships.
Pros:
far fewer tokens.
Cons:
a defect sits on main longer,
and one pass over many branches reads each less closely."
Not chosen:
"A:
pass after each merge",
and "C:
no passes".
The passes running on three merged branches were stopped early,
each writing what it had found.

Gates.
The project chose "A:
one gate on main per batch (Recommended)":
"After a batch of merges,
one whole gate on main's tip;
a failure outside main's known baseline starts a fix round.
Pros:
one gate covers several branches;
a breakage shows within the hour.
Cons:
a failure has to be traced to one branch of the batch."
Not chosen:
"B:
gate only at a release",
and "C:
no gates".
A round runs no whole gate of its own;
it runs the host checks of the modules it touched.

A release may be dispatched from a tree newer than the gate's commit
while nothing under the paths it depends on moved since that commit:
the package being released,
the sources of the crates it names by path
(the ZFS request crate,
`jsonc-edit`,
`catalog-specifier`,
the scanner's `src/` and the linter),
`package/crate-release`
and the release workflow.
Measured on 2026-11-27 against `main` at `af1647ef36`,
before `0.6.1-alpha.51`'s dispatch,
so the tree that dispatch built was the gated one.
That reading of the gate is the coordinating session's practice and not the owner's answer,
with the owner's veto open.

Designs.
The project chose "A:
merge designs as proposals (Recommended)":
"A design branch merges when its round ends;
its status line says proposed,
and acceptance is recorded in doc/decision as now."
Not chosen:
"B:
designs wait for acceptance".
Design reads before acceptance are not passes on code,
and go on as before.

## The owner's words of 2026-11-04 and before

- Standing authorization (2026-10-13):
  "bump and publish any updates of the native wrapper crate and its `forbidden-strings` dependency during this session,
  after the gate,
  a dry-run publish and a real-credential commit have passed."
  It was given for that session;
  releases since have gone through `crate-release` under it.
  This session (2026-11-04) the owner said:
  "I'm authorizing you to bump and publish any updates this session."
  It covers every crate,
  a crate's first publication included;
  the owner,
  2026-11-04,
  on an earlier coordinator line that required approval for a first publication:
  "Didn't I always give you approval to publish?"
  and "By "first" I meant "first in this session of any crate"",
  and "didn't I also say reviews and mutation testings don't block publishing?".
  Earlier (session transcript):
  "Mutation runs don't block publish and release."
  So reviews and mutation campaigns never block a merge or a publish;
  their findings become follow-up fixes and later releases.

## Release dispatches, answered 2026-11-23

Asked whether the standing authorization to bump and publish covers a release dispatch,
now that a crate release is a workflow dispatch (`doc/decision/releases-run-in-ci.md`)
and no longer a local bump and push,
the owner answered on 2026-11-23:
"Yes cover release dispatches.
But only alphas.
Of everything."

Note of 2026-12-28:
the owner narrowed this to alphas for critical bug fix/perf work
(`AGENTS.md` rule `ALR`);
what follows is how it stood until then.

So an agent may bump a version and dispatch its release unasked when the release is an alpha,
for every package and tool the repository releases,
not only the Git wrapper.
A release that is not an alpha is still asked each time.
The question as it was put is in `doc/handover/questions-for-the-owner.md`'s history
(commit `43044b6fc3`),
with the options "Agents bump and dispatch unasked",
"Agents dispatch only what you name" and "Ask each time".

## Moved from the old handover

From lines 49602 to 49606 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

Owner (2026-11-02T21:58:07-05:00):
"This is expected and fine,
the correct answer is to release again combining all the changes."
So merge gated work as it passes and dispatch again with everything combined.

From lines 49645 to 49656 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- Reviews and merging:
  "If we have already decided on something just do it.
  Treat reviews as async."
  (2026-11-01T07:21:50-05:00);
  decided work merges after its gate,
  review findings become follow-up fixes.
  "Figure it out amongst yourselves who should own or do what.
  You have the tools."
  "You should (almost) never be waiting.
  There is always more work."
  and "Avoid wasting compute on stuff that would be shortly superseded."

From lines 49698 to 49701 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- Keep all lines going:
  the owner chose "Keep all lines" (2026-11-03T07:38:56-05:00):
  continue the parallel lines and release whenever a gate passes.
