# Pants takes over the tasks, and agents use task-run until then

## Status

Accepted by the owner on 2026-12-16,
recorded 2026-12-16T21:48:12-05:00.

Asked whether agents may start tasks with `task-run` where a package has a `task.ts`,
with the choice between that,
waiting for a mend in `mise`,
and waiting for the Pants pilot,
the owner wrote:
"Use task-run for now,
and migrate to pants asap."

## What is decided

- Pants becomes the owner of the tasks.
  The migration is no longer a question that waits for the pilot's numbers.
  What the pilot finds shapes how it is done.
- Until a task is migrated,
  agents start it with `task-run` where its package has a `task.ts`,
  and with `mise run` everywhere else.
- For people nothing changes before the migration reaches them:
  `mise`,
  its tasks and their commands stay.
  This opens the point that [mise-free CI](mise-free-ci.md) had left to the owner.

The option the owner picked said that agents switch only when both task lists of a package are shown to match,
because one package had a list that left six test files out (issue 3384).

Agents switched on 2026-12-16 in the evening.
The condition on the two lists was met only in part then,
which showed within minutes (recorded 2026-12-16T22:50:28-05:00):
many packages name in `task.ts` only the tasks GitHub runs,
so `task-run` refused `lint:types`,
`lint:oxlint` or `test:unit` there.
The trial before the switch had used `build` alone.
Since the same evening `task-run` hands every task that `task.ts` does not name over to `mise run`,
in one line on standard error.
Such a task works and costs what `mise run` costs;
only the tasks `task.ts` names are cheaper.
A test of `package/monorepo-task/core-exec` compares the tasks both lists name and fails when they drift apart;
it does not ask for a task that only `mise.toml` names.

`task-run` is dropped as soon as Pants runs the tasks.
After that fault the owner wrote on 2026-12-16,
recorded 2026-12-16T22:53:16-05:00:
"Yeah I know our task-run is pretty bad,
and that's why we're migrating to Pants and dropping it asap."
So no work goes into `task-run` beyond what keeps today's tasks starting.

The migration to Pants is done only when `task-run` is gone entirely.
The owner wrote on 2026-12-18,
recorded 2026-12-18T05:09:23-05:00:
"task-run must be completely removed for Pants migration to be done."
So the last wave removes the `task-run` program and its package (`package/monorepo-task/cli`),
every `task.ts` file,
and every place that starts or names `task-run`:
scripts,
workflows,
rules of `AGENTS.md` such as `CM3` and `CM5`,
agent briefs and package documents.
A package left on `task-run` because its tasks start a container or another host tool
needs a Pants route before the migration counts as done.

## Four answers on how the last packages are proven and moved

Recorded 2026-12-18T11:12:08-05:00.
The steps are in `doc/planning/the-end-of-task-run.md`,
whose section "Open questions" the owner answered that day:

- Tasks that publish a release,
  create a cloud machine or call a paid provider are proven by a probe that compares the command and environment each
  runner would start,
  stopping before anything is created or published.
  The owner chose "Probe,
  create nothing" over one live run per backend and over leaving them on `task-run`.
- Tasks whose output differs between two runs
  (live listings,
  the DNS cache,
  generated provider facts,
  font build timestamps)
  are compared with the changing fields masked.
  The owner chose "Compare with fields masked",
  against the recommendation to pin them with fixtures and a fixed date;
  what it gives up is that a real difference inside a masked field goes unseen.
- Watch tasks become runnable Pants targets with a long timeout,
  started with `pants run`.
  The owner chose "Through pants run" over keeping `mise run` until Mise is removed.
- Historical records
  (decision records,
  audits,
  dated handovers,
  troubleshooting pages)
  and the paused package that names `task-run` keep their wording;
  the check that `task-run` is gone reads only live files.
  The owner chose "Keep history as written".

## The cause of slow first runs comes before the move

Recorded 2026-12-17T01:23:44-05:00.
The trial's numbers went to the owner with three ways to go on:
find out first why a first run under Pants is so slow,
move now and speed it up later,
or stop Pants and look for another tool.
The owner chose "Find the cause first (Recommended)".
So nothing of Pants goes to `main` before that cause is known and the times are measured again,
and the question comes back to the owner then.
`task-run` and `mise` stay until that answer.

What the answer stood on,
medians of five rounds in one container
(`task-run` today,
a first run under Pants,
a stored result with the background process running):

- type check of a small package:
  3.8 s,
  12.0 s,
  0.5 s;
- unit tests of a small package:
  8.9 s,
  17.1 s,
  0.5 s;
- lint of a small package:
  11.2 s,
  21.4 s,
  0.5 s;
- lint of a large package:
  36.1 s,
  105.4 s,
  0.6 s.

Without the background process a stored result takes 8 to 11 s.
With it,
Pants saves time once 49 to 72 percent of all starts find a stored result.
Over the agents' sessions of 2026-12-15 and 2026-12-16,
3 to 4 percent would have found one from another checkout.
Beside that,
22 percent repeated a task in the same session with nothing changed between,
and 47 percent at most:
the first number leaves out every pair with a command between that might have written a file,
the second only those with an edit between.

The trial's page with its method is on the branch `docs/what-pants-costs-with-many-checkouts-and-one-package`.

## The move begins

Recorded 2026-12-17T09:52:25-05:00.
The cause is known:
the root `.gitignore` was no input of Pants' sandbox,
so every tool in it read far more files than it should.
The times were measured again with Pants' background process running,
and went to the owner with four ways to go on:
migrate now,
speed up the slower tasks first,
move only the tasks that are fast,
or keep `task-run`.
The owner chose "Migrate now (Recommended)".

What the chosen option said:

- The generator writes Pants' task lists from today's `mise.toml` files.
  It covers 2,930 of 3,253 tasks,
  and the rest comes first.
- Then the packages move in groups,
  and `task-run` goes at the end.
- A first type check takes about 2 s longer,
  a first lint of a large package about 10 s,
  and each checkout in use keeps about 150 MB of memory.

Medians in one container
(`task-run`,
a first run with the process running,
an unchanged repeat):

- lint of a small package:
  2.7 s,
  2.7 s,
  0.2 s;
- unit tests of a small package:
  2.8 s,
  2.4 s,
  0.2 s;
- type check of a small package:
  0.8 s,
  2.9 s,
  0.2 s;
- lint of a large package:
  17 s,
  26 s,
  0.3 s.

The method and the ranges are in the trial's page,
[`task-slice-pants-pilot.md`](../planning/task-slice-pants-pilot.md).

## The other jobs of Mise wait for the tasks

Beside running tasks,
Mise gives the agents' shells their search path and variables,
hands programs the secrets of `.env.local.json` and hides them in output,
and runs a few watchers
([what Mise still does](../planning/what-mise-still-does-once-the-tasks-have-moved.md)).
Asked on 2026-12-17 when these jobs should move,
the owner chose "After Pants":
nothing of it starts until the tasks have moved.

The same day the owner wrote:
"Also chromapm shouldn't own env var injection."
and then,
to make the boundary exact:
"Yes it doesn't already inject env vars.
It merely configures and declares them.
There is a difference."
So `chromapm` goes on declaring the variables its tools need,
in its lock and in the file it writes for whoever reads them;
putting them into a shell or a program is another program's job.
Today that is Mise.
Which one it will be was not decided.

## A task's environment may be fixed in the program

Recorded 2026-12-18T19:45:34-05:00.
When the comparison showed tasks whose environment differs between the two runners
(`crate-release/cli`'s release programs finding tools only through the `PATH` Mise builds,
and `config/tofu` reading provider credentials),
the owner wrote:
"Sometimes changing the actual application or the config in the actual app is the correct answer - for env vars."
So a variable a task's environment differs by is first judged in the program:
a value the program should not take from its environment at all,
such as a tool path that only works because a runner put a folder on `PATH`,
is fixed in the program or its own configuration.
Making the runners or the comparison carry an accident of one runner is not the answer by default.

The coordinating session first wrote that a credential a provider reads is still passed through by name.
At 2026-12-18T19:46:49-05:00 the owner corrected it:
"sometimes it's still not.
There is a reason many of my packages already read sops themselves."
Those packages read the keys they need from the SOPS-encrypted `.env.local.json`
with `@monochromatic-dev/env-local-json-core`
(`package/env-local-json/core/README.md`),
which returns only the requested keys,
never puts them into the process environment
and never logs or throws a value,
so a secret does not sit in an environment every child process inherits.
A task that needs a credential therefore reads it that way where the program can,
and passing a credential's name through a runner is the exception,
taken only with its reason written beside the declaration.

The owner added:
"We might also need new packages and whatever."
So such a fix may add a package,
for example a shared way for programs to find the project's installed tools without a runner's `PATH`,
the way `env-local-json/core` is the shared way to read secrets;
a new package goes under `package/<category>/<name>` as `AGENTS.md` says
and is placed under Pants from the start.

## The generated `BUILD` files are committed

Recorded 2026-12-17T19:34:00-05:00,
adopted by the coordinating session from the repository's own practice,
with the owner's veto open.
The pilot's generator writes 258 `BUILD` files
(12.7 MB of text,
336 KiB packed in Git)
in about 0.7 seconds
([pilot](../planning/task-slice-pants-pilot.md),
"The generator package").
The repository already commits the files it generates,
`CLAUDE.md` from `AGENTS.md` and each package's licence text among them,
and keeps them current with `file-enforcer`;
the owner wrote of that tool:
"The entire point of file-enforcer is auto manage drifted files and auto apply them."
So a package's `BUILD` file is committed when the package is cut over,
after its tasks are shown to give the same results under both runners,
and a changed task list rewrites it the way `file-enforcer` rewrites its other files,
rather than a check that only fails.
Until a package is cut over its file is not committed.

## Why

Each `mise run` reads the tasks of the whole repository before it starts its own.
With about fifteen agents at work the starts of `mise` took almost four processor cores,
and single starts waited ten to thirty-five seconds.
The same tasks through `task-run` took between a half and a seventh of the processor time.
The numbers are in [the migration plan](../planning/task-slice-pants-migration.md),
"Where the plan stands on 2026-12-16".

## What stays open

- What the pilot finds about memory with many checkouts,
  about the shared store of results,
  and about tasks that run in the checkout itself.
  A finding that Pants cannot work here goes to the owner before anything is built around it.
- `meow` was named on 2026-10-29 as the later owner of the tasks,
  after Pants.
  Nothing in this decision changes that.
