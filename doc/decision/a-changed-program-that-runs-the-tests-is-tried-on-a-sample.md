# A changed program that runs the tests is tried on a sample of packages

Decided by the owner on 2026-12-26 at 00:50 (-05:00),
by choosing "A sample (Recommended)" in the question tool.
The two branches it stands on are on `main` since 2026-12-26T01:30-05:00;
until this is built,
such a push tests every package.

## The question

Some programs in `package/monorepo-task/core-exec` run the tests of the TypeScript packages on GitHub:
they start each test,
stop it at its time limit and set up the machine.
When one of them changes in a push to `main`,
does every package have to be tested right then?

## What was measured

Fourteen real pushes to `main` of 2026-12-25,
with the selection that follows the imports of the changed files:

- In three of them such a program had changed and nothing else called for nearly every package.
  They test all of about 230 packages today,
  and would test 13,
  44 and 54 without that rule.
- In two more only a program that chooses packages had changed,
  which the test job loads too:
  17 packages each without the rule.
- In three more such a program had changed as well,
  but the rest of the push reaches 227 packages or more by itself,
  so the rule makes no difference there.
- Testing every package takes about 107 machine-minutes in up to six of the 20 machines all sessions share.

## The decision

Such a push tests

- `core-exec` itself with all its tests,
- every package the push reaches,
- and one package for each way the tests run,
  such as plain Node,
  a window,
  a native library and a container.

The daily run at 04:17 UTC goes over every package as before.

## Why

Testing every package after such a change mainly finds the ones it turned red by mistake,
and the daily run finds those too,
at most a day later.
A program that makes a broken test look green is found by its own tests and not by running all packages.

What it gives up:
a package outside the sample that such a change turns red shows up to a day later than today.

## The other checks follow without a question

On 2026-12-26 at 02:29 (-05:00) the owner wrote:

> Even though I said to refine our CI setup,
> we must also keep in mind the principle of least waste as well.
> The "only affected" decision should have been automatic because of the rule.

The rule is the one in `AGENTS.md` that says to cut waste unasked.
So what a check goes over is decided by it and is no question for the owner:

- a push runs a check on what the push affects;
- a changed program that runs a check is tried on a sample of what it checks,
  in Oxlint,
  the closure rule,
  the browser tests and the Rust checks as in the TypeScript tests;
- a change of what a check applies,
  such as a setting of Oxlint,
  a lint rule or the Rust compiler,
  affects everything it judges,
  so the check goes over all of that.

**Written by Claude**:
the second point is what the owner's answer on the TypeScript tests says of the other checks once the rule decides,
and the third is its limit.
