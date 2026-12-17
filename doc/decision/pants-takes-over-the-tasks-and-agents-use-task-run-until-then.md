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

Both conditions were met on 2026-12-16,
and agents switched the same evening (recorded 2026-12-16T22:35:41-05:00).
A test of `package/monorepo-task/core-exec` fails when the two lists of a package drift apart again.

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
