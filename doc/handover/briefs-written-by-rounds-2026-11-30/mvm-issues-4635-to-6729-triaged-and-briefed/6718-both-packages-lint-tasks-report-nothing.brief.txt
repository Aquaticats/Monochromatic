```text
NAME: mvm-cli-both-packages-lint-tasks-report-nothing-and-each-finding-is-answered
KIND: fix
ISSUES: 6718
TITLE: `lint:oxlint` reports nothing in `package/mvm/cli` and in `package/mcp/mvm`, each finding answered by the code shape its rule asks for.
 CPU: 400
MEMORY: 16G
QUOTE: AGENTS.md :: A package is complete only with `README.md`, zero lint errors, and passing tests covering every exported code path.
QUOTE: AGENTS.md :: Before suppressing a lint rule: inspect linter source + linted value; try config/allow-list.
QUOTE: AGENTS.md :: Remaining suppression: justified disable comment plus `.md` doc citing both,
QUOTE: AGENTS.md :: Never loosen lint rules without prior approval.
QUOTE: package/mvm/cli/mise.toml :: The same stale copy reaches the type-aware rules, which resolve the same imports:
QUOTE: package/mcp/mvm/mise.toml :: The same stale copy reaches the type-aware rules, which resolve the same imports, so every name an older build lacks reads as an
REPORT: each finding by rule with the code shape that answered it or the record its suppression cites, when each error arrived and what showed it, what would have caught the first one when it was written and whether you built it, both tasks' output before and after, and what you did not verify
```

BODY:

## What this is

Two packages in this repository are linted with Oxlint,
whose rules for this repository live in `package/config/oxlint` and are run by one task per package:

- `package/mvm/cli` builds `mvm`,
  the tool this repository uses to make,
  run commands in,
  copy files to and destroy virtual machines on this host (libvirt),
  on Hetzner Cloud and on OVHcloud Public Cloud.
  Its `window` is a CLI with three backends,
  a stand-in set of tools for its own tests,
  and a library of domain-XML builders.
- `package/mcp/mvm` is the MCP server that exposes `mvm`'s operations to agents as tools (`create_vm`,
  `run_in_vm`,
  `exec_in_vm`,
  `destroy_vm` and the rest).
  It imports `@monochromatic-dev/mvm-cli` and bundles it into its own build.

Both packages' `lint:oxlint` tasks are red on `main`.
The round that closed issue 6707 measured them on 2026-11-29,
on its tree with `main` at `3487c07d65` merged in,
after a build of each package (so a stale built copy is not the cause),
and rebuilding `//package/config/oxlint` first left the count unchanged:

- `mise run //package/mvm/cli:lint:oxlint` exits 1 with `Found 27 warnings and 21 errors.`
- `mise run //package/mcp/mvm:lint:oxlint` exits 1 with `Found 7 warnings and 0 errors.`

The findings the issue names are in `src/backend/ovh/create-plan.ts`,
`src/backend/ovh/sizes.unit.test.ts`,
`src/backend/hetzner/sizes.unit.test.ts`,
`src/backend/ovh/fixture.ovh-api-stand-in.ts`,
`src/fixture.cli-harness.ts`,
`src/spawn.ts` and others.
The same task reported 25 warnings and 21 errors the day before,
before a merge that added two warnings (`src/fixture.cli-harness.ts:423` and `src/backend/registry.ts:98`) and no error,
so the errors are older than the warnings and none of them is new.
The lines have moved since:
on `main` today the warning the issue points at in `src/fixture.cli-harness.ts` is the `LOCAL_BACKEND_WORDS` comment,
not line 423.

What the issue asks for,
in its own words:

> Asked for:
> both tasks at zero findings,
> each finding answered by the code shape its rule asks for and none by a suppression that has no record;
> and what would have caught the first of them when it was written.

Two things the issue says it does not know,
which your work answers:

> Not known:
> when each of the 21 errors arrived,
> and whether any is a rule that changed under the code rather than code that broke a rule.

Both tasks build the package before they read it,
because the type-aware rules resolve the imports the built declarations sit beside (`depends = ["build:js:node"]` in each package's `mise.toml`),
so a run of either task builds first and then lints;
that build is part of the task and not a separate step to skip.

## Your task

One thing:
both tasks at zero findings,
with every finding answered rather than silenced.

1. **Measure first,
   and keep it.**
   Run both tasks and keep each one's whole output in your scratch `keep/` folder,
   with the clock's time from `date --iso-8601=seconds`.
   Group the findings by rule and by file,
   and put both counts in your report.
   This is the red the rest of the work is measured against.
2. **Answer each finding.**
   For each one,
   name the rule and what it is for (the linter's own documentation or its source in `package/config/oxlint`),
   then write the code shape that satisfies it and the codebase together,
   as rule `LN2` of `AGENTS.md` says.
   A finding that is answered by a code shape is fixed;
   a finding whose only right answer is a suppression needs the record `LN3` asks for:
   a justified disable comment plus an `.md` document citing the rule and the value,
   proving the config and the allow-list were tried first.
   No suppression without that record,
   and no rule loosened (rule `LN7` of `AGENTS.md`:
   "Never loosen lint rules without prior approval.").
3. **Say when each error arrived.**
   For each of the 21 errors,
   `git log -S` or `git blame` the line it sits on and name the commit that introduced it,
   with the commit's own time (`git log --format=%cI -1 <commit>`).
   Where a finding is a rule that changed under code that did not,
   say which commit changed the rule:
   `git log --oneline -- package/config/oxlint` answers for the rule set,
   and a rule's own source line is beside the rule name.
   This is the issue's open question and your report is where it is answered.
4. **Say what would have caught the first one when it was written.**
   The oldest of the errors is the one the question is about.
   Answer it with what the repository has:
   was the task red in that package's own runs,
   was it reached by any aggregate task,
   did a merge land without it?
   Then build the thing that catches it,
   if the thing is yours to build and is small:
   a case that fails on the shape the rule refuses is one answer,
   and a task that already exists being reached is another.
   If the answer needs a change to a repository-wide task,
   a CI workflow or the daily update,
   put it in your report as a proposal and build nothing outside these two packages.
5. **Leave both tasks at zero** and the type checks green,
   since the packages' own `lint` tasks run the type check and the oxlint run in sequence.

Do not reformat or restructure code the findings do not name:
a reformat of a file you touch is fine only where the formatter does it (`mise run //package/<pkg>:format:oxlint` fixes only what the rules refuse).
Do not touch another package's findings:
the repository-wide lint is not yours to run.

## What the work has to meet

- **The red first.**
  Both tasks' output as it stands,
  saved whole.
  Then,
  after your last change,
  both tasks exit 0 and print no finding.
  A run that passes because the task skipped a directory,
  because a rule was turned off,
  or because a `dist` copy older than the sources was read is not a green:
  say for each package which build the task made and when (`ls --full-time` on the entry it builds).
- **Each finding accounted for.**
  A table in your report,
  in words rather than pipes (rule `MD5` of `AGENTS.md`):
  one line per finding,
  the rule,
  the file and line,
  and either the code shape that answered it or the path of the record its suppression cites.
  The counts must add up:
  21 errors and 27 warnings in one package,
  7 warnings in the other,
  unless your own measurement differs,
  in which case say by how much and why.
- **What a person sees afterwards.**
  Both commands exit 0 with no finding.
  Nobody reading the packages later meets a disable comment that does not say why it is there.

Run once after your last change,
from your worktree's root,
each in a scope of its own as your rules require:

```sh
# run in the worktree root
mise run //package/mvm/cli:lint
mise run //package/mcp/mvm:lint
```

Each of those runs the type check and then the oxlint run of its package,
each after the build both read.
If a change touches a unit test file,
run that package's `test:unit` once as well,
and say which cases ran;
do not run the repository's whole test aggregate.

## How this package's code and tests are written

`.agents/skills/testing-practices/SKILL.md` holds how a test file in this repository is written,
and `package/mvm/cli/README.md` is the package's own account of the tool and its architecture (section "Architecture" and the sections under it).
Read both before your first edit.
The findings themselves are the authority on the shapes the rules want;
where a rule's intent and the package's existing shape disagree,
rule `LN1` of `AGENTS.md` says restructure rather than silence either one,
and your report says which shape you chose and why.

## What your report must say

- both tasks' counts before and after,
  with the time of each run,
  and the saved path of each output;
- per finding:
  the rule,
  the file and line,
  the code shape that answered it or the record its suppression cites,
  and the commit that introduced the line;
- whether any error is a rule that changed under code that did not,
  and which commit changed it;
- what would have caught the oldest error when it was written,
  and whether you built that or proposed it;
- every disable comment you added,
  with the path of the record beside it;
- what each package's `lint` task answered after your last change,
  and in which scope;
- what you did not verify,
  and why.
