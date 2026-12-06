# Intentional sequential process-state runs

## Rule and configuration

`package/config/oxlint/src/rule/correctness.ts:79` enables `eslint/no-await-in-loop` as a warning.
The installed Oxlint's configuration schema maps `eslint/no-await-in-loop` to its `RuleNoConfig`,
so the rule reads no option and offers no allow-list.
Turning it off for this package would exempt every other loop in its source and its tests,
so the one loop that needs it carries a statement-scoped suppression instead.

## The case that runs every process state

`src/verify-built-extension.unit.test.ts` runs `verifyBuiltExtension` once for every value
`PROCESS_STATE_HANDLINGS` admits and asserts `HOME` and the working folder are the ones it found.
A run for a state other than `'unchanged'` installs a throwaway `HOME` through the runner's
disposable, and the case puts `HOME` and the working folder back after every run.
Both are process-wide, so two runs at once would read and restore each other's state,
and a run that began before the last one put its state back would assert against a folder
the case never found.

These waits are causally sequential and never independent, which is the case `Promise.all` breaks.
The file's root `describe` states `concurrency: 1` for the same reason:
the cases around this one change and restore the same process-wide state.

No suppression hides a run that could have been parallel, and none changes the rule's severity
for the rest of the file.
