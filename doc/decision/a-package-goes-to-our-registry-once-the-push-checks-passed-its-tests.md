# A package goes to our registry once the push checks passed its tests

## Status

Decided by the owner on 2026-12-24 at 23:17 (-05:00),
in the question tool of the session "CI setup coverage and rule enforcement".
Built on 2026-12-25
(Written by Claude,
not reviewed by the owner):
`.github/workflows/push-checks.yml` starts `.github/workflows/pnpr-publish.yml`,
as [the registry package's README](../../package/config/pnpr/README.md) describes.
The first run (run 51748270337) ended 89 minutes after the push:
65 of them were the push checks,
which tested nearly every package,
and 12 a wait for a machine.
It sent out 105 versions and held 4 for red tests of theirs or of what they need.
On 2026-12-25 at 12:22 it held `mvm/cli` back and with it a package that depends on it,
and named the reason and the commit (run 51820875334).

## The question

When may a package go to the private registry (`pnpr.c.aquati.cat`)?
Until then every push to `main` that raised a version published it about two minutes later,
tested or not,
and the push checks tested the same package afterwards.

## The answer

"After the push checks (Recommended)",
whose text was:

> A package is published once the push checks have passed its tests;
> one that fails is held back,
> with the packages that
> need it.
> Pro:
> no broken package,
> and no added machine time.
> Con:
> slower.
> Main's last two full runs took 47 and 52
> minutes,
> and a push can wait for the run before it,
> so about one to two hours after a big change;
> small pushes are
> shorter,
> not measured yet.
> Has to be built,
> reusing most of tonight's branch.
> Not checked yet:
> whether the registry
> accepts a publish that another workflow started.
> First,
> because it costs nothing twice.

## What was not chosen

- "Test first,
  but not mvm":
  tests right before the publish,
  and packages whose tests take many minutes published with a warning.
  About four hours more machine time a day.
- "Test everything first":
  about eleven hours more machine time a day,
  most of it for `mvm/cli`.
- "As today":
  a package that fails its tests can be installed until the next version.

## The measurements behind it

- 563 successful publish runs from 2026-12-18 to 2026-12-25,
  about 80 a day,
  with two packages in the median run
  (every tenth run read).
- Trigger to finish took 114 s at the median and 313 s at the 90th percentile.
- With tests before the publish,
  trial runs of three and four packages took 4 min 42 s and 6 min 39 s,
  and the most frequent set with `mvm/cli`,
  in about 40% of the runs,
  14 min 56 s.
- Machine time rose from about 1.7 to 4.7 minutes for a set of four packages,
  and to about 19 for the set with `mvm/cli`.
  The hours a day are worked out from these numbers,
  not measured.
