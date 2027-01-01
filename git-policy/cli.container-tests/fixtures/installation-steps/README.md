# Installation step reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript installation helpers;
open:
the Rust port and its binding.

## Boundary and source revision

These fixtures freeze the behavior of `package/git-policy/cli/bin/native-install-steps.ts`,
`package/git-policy/cli/bin/native-install-steps-the-release-version.ts`
and `package/git-policy/cli/bin/native-install-global-lock.ts` at commit `f87292823fbc2cbcbb2b0bcd235f6ab8b445d324`.

That covers:

- release metadata constants and version lines,
- release parsing,
  ordering and root-mode release floor answers,
- install step planning,
  step names and summary line filtering,
- timing record reading and report lines,
- journal `--since` formatting,
- machine-global lock path,
  row reading and repair planning,
- reading a checkout file and asking Git for the common directory.

The captured checks use only disposable fixture roots.
No installer,
package manager,
service manager or real installation runs.

## Normalizations

`release-version.json` and `steps.json` have no normalized fields.

`global-lock.json` and `file-operations.json` normalize only these fields:

- The disposable fixture root in inputs and outputs is written `<root>`.
- The runtime detail after `is not JSON this install can read: ` is written `<JSON.parse error>`.
- The runtime detail after `could not be read: ` is written `<os error>`.

The `machine-global-lock-repair` cases store an explicit environment object
with `<root>` placeholders and a `lockState` of `missing`,
`file` or `directory`.
A probe materializes that state under a disposable root and replay checks that the lock file keeps its previous bytes.

## Fixture files

- `release-version.json`:
  constants,
  version lines,
  comparison signs and root-mode answers.
  A comparison value is `Math.sign(compareReleases(left, right))`.
  Rejected versions record `NativeGateError` and its exact message.
- `steps.json`:
  summary filtering,
  newest timing line,
  timing report,
  journal timestamp formatting,
  step names and the three install steps.
- `global-lock.json`:
  lock path from explicit folders,
  row reader over absent and malformed JSON,
  and the repair planner over disposable lock states.
- `file-operations.json`:
  `readOrEmpty` over missing,
  regular and directory paths,
  plus `gitCommonDirectory` over a disposable main repository,
  a linked worktree and a plain directory.

## Capture and stability

The capture imported the TypeScript modules directly with Node `v26.15.1` and `--input-type=module-typescript`.
Every case ran twice under separate disposable `HOME`,
`XDG_RUNTIME_DIR` and scratch roots with `DBUS_SESSION_BUS_ADDRESS` unset.
`diff -r` of the two output directories reported no difference,
including every rejection message.
The capture generator is not committed.

## Reproduce

Run from the repository root.
This rechecks the pure release and step cases against the live TypeScript:

```js
// package/git-policy/cli.container-tests/fixtures/installation-steps/README.md
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
const root = process.cwd();
const base = 'package/git-policy/cli.container-tests/fixtures/installation-steps';
const importRepo = (path) => import(pathToFileURL(join(root, path)).href);
const steps = await importRepo('package/git-policy/cli/bin/native-install-steps.ts');
const release = await importRepo('package/git-policy/cli/bin/native-install-steps-the-release-version.ts');
const globalLock = await importRepo('package/git-policy/cli/bin/native-install-global-lock.ts');
const releaseFixture = JSON.parse(await readFile(`${base}/release-version.json`, 'utf8'));
const stepsFixture = JSON.parse(await readFile(`${base}/steps.json`, 'utf8'));
const lockFixture = JSON.parse(await readFile(`${base}/global-lock.json`, 'utf8'));
const outcomeOf = (fn) => {
  try {
    return { value: fn(), };
  }
  catch (error) {
    return { error: { name: error.name, message: error.message, }, };
  }
};
for (const item of releaseFixture.cases) {
  const { operation, input, expected, } = item;
  const actual = operation === 'compare-releases'
    ? outcomeOf(() => Math.sign(release.compareReleases(input)))
    : operation === 'release-answers-the-root-modes'
      ? outcomeOf(() => release.releaseAnswersTheRootModes(input))
      : outcomeOf(() => release[operation === 'wrapper-version-line'
        ? 'wrapperVersionLine'
        : 'rootModesVersionLine'](input));
  assert.deepEqual(actual, expected, item.name);
}
for (const item of stepsFixture.cases) {
  const handlers = {
    'summary-lines-of': () => [...steps.summaryLinesOf(item.input)],
    'newest-timing-line': () => steps.newestTimingLine(item.input),
    'timing-report-line': () => steps.timingReportLine(item.input),
    'journal-since': () => steps.journalSince({
      moment: new Date(item.input.unixMilliseconds),
    }),
    'step-name-of': () => steps.stepNameOf(item.input),
    'install-steps': () => steps.installSteps(item.input),
  };
  assert.deepEqual({ value: handlers[item.operation](), }, item.expected, item.name);
}
for (const item of lockFixture.cases) {
  if (item.operation === 'global-lock-path') {
    assert.deepEqual(
      outcomeOf(() => globalLock.globalLockPath(item.input)),
      item.expected,
      item.name,
    );
  }
  if (item.operation === 'global-lock-version') {
    const actual = outcomeOf(() => globalLock.globalLockVersion(item.input));
    assert.equal(actual.error?.name, item.expected.error?.name, item.name);
    if (item.expected.value === null) {
      assert.equal(actual.value, globalLock.NO_GLOBAL_LOCK_ROW, item.name);
    }
    else if (actual.error) {
      assert.ok(actual.error.message.startsWith(
        item.expected.error.message.split('<')[0],
      ), item.name);
    }
    else {
      assert.equal(actual.value, item.expected.value, item.name);
    }
  }
}
console.log('installation pure fixtures match');
```

Run it from the repository root with `node --input-type=module-typescript --no-warnings -e '<the block body>'`,
or pipe the block into `node --input-type=module-typescript --no-warnings -`.
The `machine-global-lock-repair` cases replay through the Rust tests with explicit disposable roots.

## Limitations

- The TypeScript environments for `machineGlobalLockRepair` read `process.env`.
  The Rust port takes the environment record explicitly.
- Git common-directory rounds were captured on a repository with one commit;
  no host Git configuration was read because the capture isolated `HOME`
  and set an empty global config.
- Error classes outside `NativeGateError` are not captured;
  every rejected captured input throws `NativeGateError`.
