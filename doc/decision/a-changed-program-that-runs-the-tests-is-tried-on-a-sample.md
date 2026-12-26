# A changed program that runs the tests is tried on a sample of packages

Decided by the owner on 2026-12-26 at 00:50 (-05:00),
by choosing "A sample (Recommended)" in the question tool.
Built once the two branches it stands on are on `main`;
until then such a push tests every package.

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

## What it does not cover

The other checks that go over every package when their own programs change,
which are Oxlint,
the closure rule and the browser tests,
stay as they are.
