# The `lint:oxlint` findings of the Pi packages, counted on 2026-12-01

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Unapproved and non-final:
the owner declares completion.
What this record does:
it counts the `lint:oxlint` findings of every package under `package/pi-plugin`,
`package/pi-shared`,
`package/agent-harness-shared` and `package/search-fetch/pi-plugin` that carries the task,
it names the issues that already hold some of them,
and it points at the one issue filed for the rest and at the comment recorded on issue 291.
What it does not do:
it mends no finding,
it changes no source file,
and it measures nothing about the shared fake host issue 291 also asks about.

## Why this record exists

Issue 291,
"fix(pi-plugins):
update ExtensionAPI verification mocks for registerEntryRenderer",
was closed on 2026-12-01T01:07:34Z on its type-drift criterion by merge `2cb603e81d`,
and it carries a comment recorded on 2026-12-01 that states both acceptance items and hands the second one on.
One of the two items is quoted whole here:
"The four `lint:types` and `lint:oxlint` tasks pass."
That item holds for `lint:types`,
whose twenty plugin trees all exit 0,
and it does not hold for `lint:oxlint`.
The round that closed the issue measured that half and filed nothing for it,
and its own figures for it did not agree with each other.
This record is the count taken afterwards,
and issue 6800 is the issue it was filed as.

## What was run

For each of the 33 packages,
one at a time:

```sh
# Repository root; the package's own build first, then the task under test
mise run //package/<path>:build:js:node
mise run //package/<path>:lint:oxlint
```

Each command ran in a scope of its own:

```sh
systemd-run --user --scope --slice=agent-work.slice --quiet --expand-environment=no \
  --property=MemoryMax=6G --property=CPUQuota=200% --property=TasksMax=512 \
  --property=IOWeight=1 --property=RuntimeMaxSec=1800 \
  --working-directory=<worktree> -- mise run //package/<path>:lint:oxlint
```

The recorded run is the one on `main` at `d43f2a3efb92aecbbcceeda97a7f01d9f07ced0d`,
from 05:29:57-05:00 to 05:35:59-05:00 on 2026-12-01.
The same sweep ran earlier that morning on `main` at `e0562ced4c067e5c095679f5ec42ded557027d55`,
from 05:09:28-05:00 to 05:15:10-05:00,
and gave an identical count package for package and rule for rule;
issue 6800 names the earlier commit because it was filed from that measurement,
and carries the later one as its re-check.

A finding is one block oxlint's graphical reporter prints,
`x <rule>` for an error and `! <rule>` for a warning,
and every package's block count equals the `Found N warnings and M errors.` line its run printed.
Warnings fail the task as errors do:
`denyWarnings` is on at `package/config/oxlint/src/config-base.ts:31`,
and `package/agent-harness-shared/terminal-title` is red on one warning alone.

The build is part of the measurement because a worktree's `dist` is a copy of the main checkout's ignored build,
and three of these packages' unit tests import their own built artifact,
which is the false failure issue 6409 records:

- `package/agent-harness-shared/advisor`:
  without its own build,
  135 findings (46 errors and 89 warnings);
  with it,
  6.
- `package/agent-harness-shared/neuralwatt-listing`:
  without its build,
  44 findings;
  with it,
  0.
- `package/agent-harness-shared/qwen-token-plan-individual-listing`:
  without its build,
  130 findings;
  with it,
  0.
- `package/agent-harness-shared/shell-command-analyzer`:
  without its build,
  286 findings;
  with it,
  0.

Those findings read against a stale artifact are `typescript(no-unsafe-*)` and `typescript(TS2305|TS2307|TS2724|TS7006|TS2339|TS2353|TS18046)` on imports of `../dist/final/node/index.mjs`.
No other package's count moved between the two sweeps.

## The count by package

Twenty-one of the 33 packages exit 1,
on 227 findings:
208 errors and 19 warnings.

- `package/agent-harness-shared/advisor`:
  exits 1,
  6 errors,
  on `typescript(explicit-function-return-type)` 3 and `typescript(no-meaningless-void-operator)` 3.
- `package/agent-harness-shared/current-time-context`:
  exits 0.
- `package/agent-harness-shared/model-selection`:
  exits 0.
- `package/agent-harness-shared/neuralwatt-listing`:
  exits 0.
- `package/agent-harness-shared/qwen-token-plan-individual-listing`:
  exits 0.
- `package/agent-harness-shared/session-discovery`:
  exits 1,
  4 errors,
  on `test-import(require-eventual-artifact)` 4.
- `package/agent-harness-shared/shell-command-analyzer`:
  exits 0.
- `package/agent-harness-shared/terminal-title`:
  exits 1,
  0 errors and 1 warning,
  on `eslint(no-lone-blocks)` 1.
- `package/agent-harness-shared/text-scan`:
  exits 1,
  4 errors,
  on `test-import(require-eventual-artifact)` 4.
- `package/agent-harness-shared/truncate`:
  exits 0.
- `package/agent-harness-shared/usage-projection`:
  exits 1,
  1 error,
  on `test-import(require-eventual-artifact)` 1.
- `package/pi-plugin/advisor`:
  exits 1,
  17 errors and 1 warning,
  on `typescript(no-meaningless-void-operator)` 10,
  `typescript(explicit-function-return-type)` 4,
  `no-restricted-syntax(require-destructured-params)` 1,
  `prefer-readonly-parameter-type(prefer-readonly-parameter-types)` 1,
  `tsdoc(require-tsdoc)` 1 and `stylistic(array-element-per-line)` 1.
- `package/pi-plugin/agent-settled-notification`:
  exits 1,
  1 error and 1 warning,
  on `stylistic(chain-per-line)` 1 and `typescript(no-meaningless-void-operator)` 1.
- `package/pi-plugin/ask-user-question`:
  exits 1,
  1 error and 7 warnings,
  on `stylistic(argument-per-line)` 5,
  `typescript(explicit-function-return-type)` 1,
  `typescript(dot-notation)` 1 and `typescript(no-unsafe-class-instance-assignment)` 1.
- `package/pi-plugin/auto-mode`:
  exits 0.
- `package/pi-plugin/bash-poke`:
  exits 0.
- `package/pi-plugin/cost-dismissal`:
  exits 0.
- `package/pi-plugin/current-time-context`:
  exits 1,
  13 errors and 2 warnings,
  on `typescript(no-meaningless-void-operator)` 9,
  `test-import(require-eventual-artifact)` 4,
  `tsdoc(require-param)` 1 and `tsdoc(require-returns)` 1.
- `package/pi-plugin/goal`:
  exits 1,
  5 errors,
  on `typescript(explicit-function-return-type)` 4 and `typescript(no-meaningless-void-operator)` 1.
- `package/pi-plugin/guardrail`:
  exits 1,
  15 errors,
  on `typescript(no-meaningless-void-operator)` 11 and `typescript(explicit-function-return-type)` 4.
- `package/pi-plugin/model-retirement`:
  exits 1,
  6 errors,
  on `typescript(explicit-function-return-type)` 5 and `typescript(no-meaningless-void-operator)` 1.
- `package/pi-plugin/neuralwatt`:
  exits 1,
  1 error and 5 warnings,
  on `typescript(no-unsafe-type-assertion)` 3,
  `promise(prefer-await-to-then)` 1,
  `promise(prefer-catch)` 1 and `typescript(explicit-function-return-type)` 1.
- `package/pi-plugin/openai-fast`:
  exits 1,
  3 errors,
  on `typescript(explicit-function-return-type)` 3.
- `package/pi-plugin/qwen-token-plan-individual`:
  exits 1,
  14 errors,
  on `typescript(no-meaningless-void-operator)` 13 and `typescript(explicit-function-return-type)` 1.
- `package/pi-plugin/rate-limit-fallback`:
  exits 1,
  4 errors and 2 warnings,
  on `typescript(no-meaningless-void-operator)` 4,
  `stylistic(import-per-line)` 1 and `typescript(no-unsafe-type-assertion)` 1.
- `package/pi-plugin/refresh-before-load`:
  exits 0.
- `package/pi-plugin/spawn`:
  exits 1,
  26 errors,
  on `test-import(require-eventual-artifact)` 15,
  `typescript(no-meaningless-void-operator)` 9 and `typescript(explicit-function-return-type)` 2.
- `package/pi-plugin/statusline`:
  exits 1,
  7 errors,
  on `test-import(require-eventual-artifact)` 5 and `typescript(no-meaningless-void-operator)` 2.
- `package/pi-plugin/terminal-title`:
  exits 1,
  2 errors,
  on `test-import(require-eventual-artifact)` 1 and `prefer-readonly-parameter-type(prefer-readonly-parameter-types)` 1.
- `package/pi-plugin/thinking-default`:
  exits 1,
  18 errors,
  on `typescript(no-meaningless-void-operator)` 12 and `test-import(require-eventual-artifact)` 6.
- `package/pi-shared/model-review`:
  exits 0.
- `package/pi-shared/subagent-driver`:
  exits 0.
- `package/search-fetch/pi-plugin`:
  exits 1,
  60 errors,
  on `typescript(explicit-function-return-type)` 49 and `typescript(no-meaningless-void-operator)` 11.

## The count by rule

Eighteen rules report the 227 findings.

- `typescript(no-meaningless-void-operator)`:
  87.
- `typescript(explicit-function-return-type)`:
  77.
- `test-import(require-eventual-artifact)`:
  40.
- `stylistic(argument-per-line)`:
  5.
- `typescript(no-unsafe-type-assertion)`:
  4.
- `prefer-readonly-parameter-type(prefer-readonly-parameter-types)`:
  2.
- `eslint(no-lone-blocks)`:
  1.
- `no-restricted-syntax(require-destructured-params)`:
  1.
- `tsdoc(require-tsdoc)`:
  1.
- `stylistic(array-element-per-line)`:
  1.
- `stylistic(chain-per-line)`:
  1.
- `typescript(dot-notation)`:
  1.
- `typescript(no-unsafe-class-instance-assignment)`:
  1.
- `tsdoc(require-param)`:
  1.
- `tsdoc(require-returns)`:
  1.
- `promise(prefer-await-to-then)`:
  1.
- `promise(prefer-catch)`:
  1.
- `stylistic(import-per-line)`:
  1.

## What the earlier figures were, and why they differ

The round that closed issue 291 left three figures,
and none of them is wrong about what it measured,
though they do not agree:

- 191 errors and 17 warnings over the twenty plugin trees at `4b2110551c`,
  from its own sweep,
  with `pi-plugin/cost-dismissal` exiting 1 on the analyzer-crash guard with no findings at all.
  The same twenty trees give 193 errors and 18 warnings on the recorded run,
  and the difference is not a new red:
  `package/pi-plugin/advisor` gained four findings,
  three errors and a warning,
  in `src/verify-host-results.ts`,
  which grew from 294 to 350 lines over five commits merged after `4b2110551c`;
  `package/pi-plugin/current-time-context` lost the one `typescript(TS2322)` that issue 291's own mend removed;
  and the analyzer crash of `package/pi-plugin/cost-dismissal` did not recur,
  which moves no count.
- 194 is the same 191 plus the three errors `thinking-default` carried before that issue's mend (21 findings there rather than 18).
- 184 unnamed is the 191 less the seven that issues 6719 and 6725 hold inside the plugin trees,
  which is arithmetically right about that sweep and says nothing of the packages outside `package/pi-plugin` and `package/search-fetch/pi-plugin`.
- 155 findings no issue names matches no measurement here.
  Neither of the other figures is 155,
  the sweep's own logs give 191 and 17,
  and the question file that states 155 is not reachable from this machine's scratch folders any more,
  so what it subtracted cannot be told from what is left.

The 13 packages under `package/pi-shared` and `package/agent-harness-shared` were never in that sweep,
and they add 15 errors and 1 warning.

## What the existing issues hold

- Issue 6719 holds `package/pi-plugin/openai-fast`'s three `typescript(explicit-function-return-type)` findings at `src/priority-provider.ts:159:5`,
  `:180:5` and `:201:5`,
  which are all three that package has.
- Issue 6725 holds four of the eight `typescript(no-meaningless-void-operator)` findings it counts,
  at `package/pi-plugin/rate-limit-fallback/src/member-attempt-options.ts:48:3` to `:51:3`;
  that package's two other findings are not named there.
- Issue 6726 names `package/pi-shared/subagent-driver`'s 104 errors and 9 warnings.
  The task exits 0 there today,
  after its own build,
  so nothing of this count is left for it.
- Issue 1651 tracks the rule `test-import(require-eventual-artifact)` across the repository through its own classifier's 317 sites in 189 files and 41 packages,
  and names none of the 40 sites counted here;
  both issues close when the rule's sites are gone.
- Issue 6268 names the panic that retires the semantic bridge of `prefer-readonly-parameter-type` and leaves the rule unanswered;
  two of the 227 findings are that rule's and are counted here rather than subtracted.

That leaves 220 of the 227 findings,
in 20 of the 21 red packages,
named by no issue.
They are issue 6800:
"lint:oxlint ends 1 in 21 of the 33 Pi packages on main,
on 227 findings,
and no issue names 220 of them".

## What the round posted

- Issue 6800,
  filed 2026-12-01 with the tally by package and by rule,
  the command that shows it and what done means,
  and a comment recording the re-check at `d43f2a3efb`.
- The comment on issue 291 at `https://github.com/Aquaticats/Monochromatic/issues/291#issuecomment-7308266523`,
  which states both acceptance items,
  gives the type half as met and measured on 2026-12-01,
  gives the `lint:oxlint` half as not met,
  names issue 6800 for the 220 unnamed findings,
  and explains the difference from the round's own three figures.
  Issue 291 stays closed and was not reopened.

## What done means

Every one of the 33 packages' `mise run //package/<path>:lint:oxlint` exits 0,
each after its own `build:js:node`,
with no error and no warning.
Either shape of the mending is acceptable:
issue 6800 answered whole,
or split by rule and folder into issues that each name their own count and sites,
with issue 6800 closed when the last of them is,
which is the shape issue 6726 states for its own package.

## Limits of this count

- Every package ran once per sweep,
  on this machine,
  under other agents' load,
  and nothing was measured twice in the same sweep,
  so neither sweep says how much a count moves between runs.
  The two sweeps on two commits of `main` agree exactly,
  which is one comparison and not a spread.
- One run reported findings it could not finish:
  `package/pi-plugin/current-time-context` printed `Found 2 warnings and 13 errors.` and then the analysis child of `prefer-readonly-parameter-type` panicked (issue 6268),
  so the wrapper's crash guard ended the run 1 and the rule is unanswered on that package's files beyond the findings already reported.
  The same crash did not reach `package/pi-plugin/cost-dismissal` in either sweep.
- The 40 `test-import(require-eventual-artifact)` sites are counted as findings while issue 1651 counts the same class at 317 sites across the repository;
  the two numbers answer different questions and no one has reconciled their scopes.
- The count is of findings,
  not of mending effort:
  deleting a `void` operator alone is not a fix,
  because `noUnusedParameters` is on at `package/config/typescript/tsconfig.options.json:58`,
  so the operand of a removed `void` reads as an unused parameter and the type check turns red.
- Nothing here measures the shared fake host issue 291 asks about;
  issue 621 holds that decision.
- No finding was mended and no source file changed,
  so this record says nothing about whether a mended tree stays green.

## The evidence beside this record

`doc/audit/the-lint-oxlint-findings-of-the-pi-packages-2026-12-01-evidence/findings-by-package-rule-and-place.tsv` holds one row per finding:
its package,
its rule,
and the `file:line:column` oxlint reported,
in the order the tally read them.
It was read out of the recorded sweep's logs,
which expire with the run's scratch folder;
a fresh run of the command in "What was run" rebuilds both the logs and these rows.
