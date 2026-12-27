# Issue tracker: GitHub

Issues and PRDs for this repo live as GitHub issues.
Use the `gh` CLI for all operations.

## Conventions

- **Create an issue**:
   `gh issue create --title "..." --body "..."`.
   Use a heredoc for multi-line bodies.
- **Read an issue**:
   `gh issue view <number> --json number,title,state,labels,body,comments`,
   filtering by `jq`.
   When its output is not a terminal,
   `gh issue view <number> --comments` prints the comments alone,
   with no title and no body,
   and nothing at all for an issue without comments
   (`gh` 2.105.0,
   seen 2026-11-27);
   the `--json` form carries the body and the comments in one answer.
- **List issues**:
   `gh issue list --state open --json number,title,body,labels,comments --jq '[.[] | {number, title, body, labels: [.labels[].name], comments: [.comments[].body]}]'`
with appropriate `--label` and `--state` filters.
   With `--search` or `--label`,
   use the repository's present name:
   under a former one the list is empty and `gh` exits 0
   ([why](../troubleshooting/gh-issue-list-with-search-or-label-is-empty-under-a-renamed-owner.md)).
- **Comment on an issue**:
   `gh issue comment <number> --body "..."`
- **Apply / remove labels**:
   `gh issue edit <number> --add-label "..."` / `--remove-label "..."`
- Follow the [resolution workflow](#resolution-workflow) before closing an issue.
- **Mark blocked work**:
   an issue that waits on something carries a `blockedBy:<specific>` label,
   created when it does not exist yet;
   `doc/agent/triage-labels.md`,
   "Blocked work",
   has the rule.

Infer the repo from `git remote -v`;
`gh` does this automatically when run inside a clone.

## When a skill says "publish to the issue tracker"

Create a GitHub issue.

## When a skill says "fetch the relevant ticket"

Run `gh issue view <number> --json number,title,state,labels,body,comments`,
the form "Conventions" gives for reading an issue.

## Resolution workflow

When the user says "resolve issue N" (or links to a specific issue),
fix and commit the change.
Use `Refs #N` in commits and pull requests.
Avoid closing keywords and links that would close the issue on merge.

Keep the issue open until the fix is available through the normal production channel and users have used it.
For distributed software,
verify the published version and its downloads for the affected platforms.
For a service,
verify the live deployment.
A successful workflow can skip its publication job.
A local build used by the reporter can confirm the behavior while everyone else still gets the old version.

For a desktop app,
check which build the launcher starts and which build is running.
Installing a new binary can leave the old process running.
Even a successful restart and an agent's test leave actual use unconfirmed.

Verify that users exercised the affected behavior on the published or deployed version during normal use.
A user's report or existing production records can establish that.
If the evidence is missing or the problem persists,
leave the issue open.
Once verified,
close with `gh issue close <number> --comment "..."` and cite the delivery and use evidence without private details.

## How the work is laid out

The levels are Linear's,
by the owner's word of 2026-11-23.

- An **initiative** is a broad effort with a reason behind it.
  It lives on the handover page,
  one heading each under "Initiatives".
- A **sub-initiative** is one outcome inside an initiative that takes several runs to reach.
  It lives on the handover page under its initiative:
  the outcome,
  the state,
  what comes next,
  and where its records are.
- An **issue** is one run or one action with one end that can be checked.
  While it is being worked it is an entry in the coordinating session's task list,
  marked in progress only while a run on it is live.
  A defect,
  or work nobody is on,
  is a GitHub issue.

Neither an initiative nor a sub-initiative is ever an entry in the task list.

## Paused packages

A paused package gets no work:
"Pause means no work (Recommended)",
answered 2026-11-10T08:04:14-05:00.
The issue sweep skips anything whose code now lives under `package-paused`,
and those issues wait for an unpause.

## Quiet packages

A package whose README says that it is quiet gets no work that nobody asked for:
its open issues wait,
and the issue sweep skips them.
What a shared change breaks in it is repaired.
[When a package is active, quiet, paused or deprecated](../decision/when-a-package-is-active-quiet-paused-or-deprecated.md)
has the conditions.
