# Reproducing the gate manifest reference fixtures

Run from the repository root.
The captured TypeScript modules run directly through Node's type stripping,
with no TypeScript compiler and no package build.
The probe writes disposable fixtures under `${HOME}/temp/agent` and touches
no container,
guest,
service manager,
network or live credential.

## Capture steps

1. Create one disposable run directory under `${HOME}/temp/agent`.
2. Materialize each case's setup actions below its own case directory.
3. Call the live TypeScript module operation and record its value or error
   name and code.
4. Replace the disposable case root in expected strings with `<root>` and
   list directory trees by relative path.
5. Repeat the whole capture into a second run directory and run
   `diff -r` on the two output trees.
   Both runs must be byte-identical.
6. Commit only the JSON fixtures,
   this file and `README.md`;
   the disposable probe is not committed.

The probe imports these files directly:

- `package/git-policy/cli/bin/native-gate-manifest.ts`
- `package/git-policy/cli/bin/native-gate-manifest-writer.ts`
- `package/git-policy/cli/bin/native-gate-run-manifest.ts`
- `package/git-policy/cli/bin/native-gate-run-containers.ts`
- `package/git-policy/cli/bin/native-gate-evidence-directory.ts`
- `package/git-policy/cli/bin/native-gate-fixture-root.ts`
- `package/git-policy/cli/bin/native-gate-image-tag.ts`
- `package/git-policy/cli/bin/native-gate-paths.ts`

## Representative recheck

This inline check keeps the constants,
fixture-root arguments,
one manifest byte text,
one evidence line and one path result against the committed fixtures.
It writes its manifest in a disposable folder under `${HOME}/temp/agent` and
removes nothing outside that folder.

```sh
# repository root
node --input-type=module-typescript --no-warnings <<'NODE'
import { mkdirSync, mkdtempSync, readFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

const root = 'package/git-policy/cli.container-tests/fixtures/gate-manifest';
const read = (name) => JSON.parse(readFileSync(join(root, name), 'utf8'));
const constants = read('constants.json');
const fixtures = await import(
  './package/git-policy/cli/bin/native-gate-fixture-root.ts'
);
if (fixtures.gateFixtureRoot !== constants.values.gateFixtureRoot)
  throw new Error('fixture root constant drift');
const fixtureCases = read('fixture-root.json');
if (JSON.stringify([...fixtures.fixtureRootArguments()])
  !== JSON.stringify(fixtureCases.cases[0].expected))
  throw new Error('fixture root arguments drift');
const evidence = await import(
  './package/git-policy/cli/bin/native-gate-evidence-directory.ts'
);
const evidenceFixture = read('evidence-directory.json');
const lineCase = evidenceFixture.cases.find(
  (c) => c.name === 'accepted-evidence-line-among-lines',
);
const gotLine = evidence.evidenceDirectoryOf({ logText: lineCase.input.logText });
if (gotLine !== lineCase.expected.value)
  throw new Error('evidence line drift');
const paths = await import('./package/git-policy/cli/bin/native-gate-paths.ts');
const pathFixture = read('paths.json');
const pathCase = pathFixture.cases.find(
  (c) => c.name === 'accepted-worktree-path-bare-name',
);
const gotPath = paths.gateWorktreePath(pathCase.input);
if (gotPath !== pathCase.expected)
  throw new Error('worktree path drift');
const manifestModule = await import(
  './package/git-policy/cli/bin/native-gate-manifest.ts'
);
const writeFixture = read('manifest-writes.json');
const writeCase = writeFixture.cases.find(
  (c) => c.name === 'accepted-written-manifest-empty-containers',
);
const scratchParent = join(homedir(), 'temp', 'agent');
mkdirSync(scratchParent, { recursive: true });
const directory = mkdtempSync(join(scratchParent, 'gate-manifest-recheck-'));
const evidenceDirectory = join(directory, 'evidence');
mkdirSync(evidenceDirectory);
await manifestModule.writeGateManifest({
  ...writeCase.input.manifest,
  evidenceDirectory,
});
const expectedText = writeCase.expected.files.find(
  (f) => f.path === 'evidence/manifest.json',
).text;
const gotText = readFileSync(join(evidenceDirectory, 'manifest.json'), 'utf8');
if (gotText !== expectedText)
  throw new Error('manifest text drift');
console.log('gate-manifest fixtures match');
NODE
```

The full rejected,
malformed,
changed and interrupted cases are replayed by the Rust nextest tests:

```sh
# repository root
pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected -- gate_manifest
```
