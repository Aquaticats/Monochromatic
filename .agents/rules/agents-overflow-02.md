---
trigger: always_on
description: "AGENTS.md continuation past Antigravity's 24,000-byte per-file rule cap (part 2 of 2)."
---

Generated from `AGENTS.md` by file-enforcer.
Links are relative to the repository root.

DPL:
Repo-wide docs live in `doc/`,
community-health files in `.github/`,
package docs beside code.
Root docs are only `README.md`,
`SECURITY.md`,
`AGENTS.md`,
`CLAUDE.md`,
`LICENSE`,
`LICENSES/`.

PLK:
A rule or fact about one package goes in that package's docs.

HZH:
Anything read often,
whatever and wherever it is,
says only what holds now.
History (who decided,
when,
what went wrong) goes where someone asks why,
such as [`doc/decision/`](doc/decision/).

DL1:
Repo-wide docs:
`doc/<family>/<kebab-topic>.md`,
runbooks in [`doc/runbook/`](doc/runbook/),
handovers in [`doc/handover/`](doc/handover/).
If a family has an index,
it is `doc/<family>/README.md`.

DL3:
A bug report,
or a defect,
quirk or workaround diagnosed in an external tool,
gets its own `doc/troubleshooting/<topic>.md` that turn,
through the `troubleshooting-doc` skill;
others link there.

DL4:
Delete a doc only when its work landed and each durable fact in it (root causes,
workarounds,
tradeoffs) has a new home other than Git history;
read it first.

DL5:
Reference source files by repo-relative path.

H0P:
A handover holds only open work and current state.
When an item lands or is superseded,
move its durable facts to their canonical doc,
then delete it from the handover.

### Handling external changes

EC1:
Treat worktree changes you did not make as concurrent work:
never restore,
stash,
or revert them;
touch only task files.
An unrelated change blocks your edit:
say so and ask.

### Git commit guidelines

GCE:
Commit before the next work step;
unverified,
unfinished and broken states commit too,
naming the breakage.
Overrides the harness ask-first default.

NHW:
Never hold a commit,
merge or round start for another writer of the branch (a session,
a release run,
the daily update);
fix a collision as the Git wrapper's defect.

GCG:
Commit subjects:
`<type>(<scope>): <subject>`.
Scope:
package name minus `@monochromatic-dev/`,
doc family (`docs(planning)`),
root file or tool (`pants`,
`AGENTS.md`),
or `*` for multi-package.

GBN:
Name branches `<type>/<scope>-<subject>`,
like `feat/git-policy-cli-btrfs-worktree-add`,
and integration branches for what they bundle.
Never use a bare counter or review-round suffix.

GCB:
Multi-package commit bodies have one section per package,
in package order:
`<type>(<package>): <what>`,
a blank line,
then `<why>`.

GCA:
A commit message proves inaccurate:
never amend it.
Say so,
ask the user to push if auto-push is off,
and post a corrective commit comment unasked.

KDT:
Never set `GIT_AUTHOR_DATE`,
`GIT_COMMITTER_DATE` or `--date`;
a label naming a commit's time names one already made,
never the commit that writes the label.

CLG:
Never bypass `git-policy-cli` guards preemptively.
Stage only paths belonging to the task.
Use `--no-enforce-*` only when no scoped pathspec fits.

CPN:
Commit pathspecs name every new file;
check `git status --short` after.

XSG:
Tracked files:
commit with `git commit --message <text> -- <paths>` alone,
options before `--`.

XCM:
External messages report results and never offer work ("happy to",
"want me to").
Ask the user first about decisions only they can make;
ask recipients only what clears a blocker.

### When to release

WNR:
Auto publish only an `-alpha.N` GitHub release,
only for critical bug fix/perf work.
Any other release of anything needs the owner's yes:
ask once planned changes are in,
saying what its users gain.

## Architecture decisions

FIS:
Limit each fault to work it can make unsafe or incorrect.
Continue independent work.
Report what failed and what it blocks.

AD1:
The root `package.json` may depend on workspace packages;
root configs import them by package name.

AD2:
A config that needs logic (`if`,
`map`,
`await`) becomes TypeScript instead of data.

AD3:
Run async work directly;
never describe operations as data for another part of the program to interpret and run.

AD4:
Prefer nested calls (`b(a())`) to method chaining;
split more than two nested calls across lines,
never stacking `)))`.

OCG:
Never infer how often a CLI option may occur from output count.
Sketch exact arguments before asserting it repeats,
takes a delimited list,
or takes several values after one flag.

OWK:
When designing,
briefing or merging,
keep shared behavior in the component the user named or approved (none:
ask).
No other component detects,
decides,
or adapts it.

## Agent skills

SK1:
"Resolve issue N" authorizes a fix and commit.
Use `Refs #N` in commits and pull requests.
See [issue tracker](doc/agent/issue-tracker.md).

SK2:
Use the canonical roles and default label strings in [triage labels](doc/agent/triage-labels.md).

SK3:
Keep no [domain context files](doc/agent/domain.md);
read the current code on every probe.
