# Fresh build reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript fresh-build step;
open:
the Rust port and its test binding.

## Boundary and source revision

These fixtures freeze the behavior of
`package/git-policy/cli/bin/native-build-fresh.ts`,
`package/git-policy/cli/bin/native-build-fresh-steps.ts`
and `package/git-policy/cli/bin/native-build-fresh-workspace.ts`
at commit `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.

They cover:

- command-line words and the refusal before any build starts,
- the cargo metadata answer reader,
  member lookup and target directory refusal,
- the profile word parser and the build bounds,
- buildFresh's metadata,
  artifact removal,
  clean and build invocation order,
  result record and refusals,
- the package `BUILD` tasks that run the step and the proof task order.

They exclude the shared command runner's own capture limit,
container runs,
the real wrapper build and any machine-wide installation.

## Fixture files

- `profile.json`:
  `profileOfWords` cases and the exported bounds,
  default binary name and profile directories.
- `workspace.json`:
  `workspaceOf`,
  `memberOf` and `refuseAForeignTargetDirectory` cases,
  including accepted shapes and every refusal branch.
- `cli.json`:
  `native-build-fresh.ts` rejections before any build starts,
  with the exact status and both streams.
- `build.json`:
  `buildFresh` over disposable crate trees with inert cargo stand-ins,
  capturing result records,
  refusal classes and sentences,
  the artifact state and the exact stand-in invocation order.
- `tasks.json`:
  the `BUILD` targets `native.build`,
  `native.build.release`,
  `build` and both `test.service-manager` proof step lists.
- `package-tree/`:
  the sample manifest and Rust source kept as
  `Cargo.toml.fixture` and `main.rs.fixture`,
  materialized into a disposable crate by the replay tests.

## Capture and stability

The disposable Node probe imported the live TypeScript modules with Node `v26.15.1`.
Each build case wrote a disposable crate from the package tree,
planted the fixture artifact state,
ran `buildFresh` against an inert cargo stand-in and recorded the result.
The probe ran twice into separate output directories under the run's scratch folder,
and `diff -r` reported both output directories byte-identical,
including every rejection path.
The capture generator and the Node cargo stand-in are not committed.

## Normalization limits

Only these fields are normalized in the committed fixtures:

- The disposable case root in inputs and outputs is written `<root>`.
- The cargo stand-in program path in refusal sentences is written `<cargo>`.
- In a build refusal that names the file check's reading error,
  the operating system error between `reading it answered: ` and `); Cargo puts`
  is written `<runtime-error>`.
- The `SyntaxError` text from a malformed metadata answer is written `<runtime-error>`.
- The operating system error from a missing package directory is written `<runtime-error>`.

No timing,
temporary path,
host name,
process id or machine identifier appears in any expected value.
The `artifactPresentBefore` flags record whether the artifact path existed before each
stand-in call,
so removal happens before the clean call and no refusal before that point removes it.

## Limitations and gaps

- The cargo stand-in is an inert Node program in the capture only;
  the Rust replay uses a native test helper binary and compares outcomes,
  invocations and artifact bytes,
  never the stand-in's implementation.
- Node and Rust report operating system errors differently,
  so the two normalized error details above are compared as nonempty text,
  not exact sentences.
- The live TypeScript unit suite builds a three-line probe crate with real Cargo;
  that suite was not needed for the capture because the stand-in fixes the
  invocation order and the step's own decisions.
- The step's real deadlines are captured as constants;
  no case waits for a thirty-minute build bound.

## Reproduce

Recheck the Rust replay over the committed corpus from the repository root:

```sh
# package/git-policy/cli.container-tests/fixtures/fresh-build/README.md
pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test.selected -- fresh_build
```

Recheck the pure profile parser and workspace readers against the live TypeScript:

```js
// package/git-policy/cli.container-tests/fixtures/fresh-build/README.md
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
const root = process.cwd();
const base = 'package/git-policy/cli.container-tests/fixtures/fresh-build';
const importRepo = (path) => import(pathToFileURL(join(root, path)).href);
const steps = await importRepo('package/git-policy/cli/bin/native-build-fresh-steps.ts');
const workspaceModule = await importRepo('package/git-policy/cli/bin/native-build-fresh-workspace.ts');
const outcome = (attempt) => {
  try {
    const value = attempt();
    return { ok: true, value: value === undefined ? null : value };
  } catch (caught) {
    return {
      ok: false,
      error: { name: caught.name, message: caught.message },
    };
  }
};
const profile = JSON.parse(await readFile(`${base}/profile.json`, 'utf8'));
for (const item of profile.cases) {
  const actual = outcome(() => steps.profileOfWords({ words: item.input.words }));
  assert.deepEqual(actual, item.expected, item.name);
}
const workspace = JSON.parse(await readFile(`${base}/workspace.json`, 'utf8'));
for (const item of workspace.cases) {
  let actual;
  if (item.operation === 'workspace-of') {
    actual = outcome(() => workspaceModule.workspaceOf(item.input.printed));
  } else if (item.operation === 'member-of') {
    actual = outcome(() => workspaceModule.memberOf(item.input));
  } else {
    actual = outcome(() => steps.refuseAForeignTargetDirectory(item.input));
  }
  if (item.expected.ok === false && item.expected.error.message === '<runtime-error>') {
    assert.equal(actual.ok, false, item.name);
    assert.equal(actual.error.name, item.expected.error.name, item.name);
    assert.ok(actual.error.message.length > 0, item.name);
  } else {
    assert.deepEqual(actual, item.expected, item.name);
  }
}
console.log('fresh build pure fixtures match');
```
