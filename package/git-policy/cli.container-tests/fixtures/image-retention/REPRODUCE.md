# Reproducing the image retention, scratch, identity and ID file fixtures

Run the command from the repository root.
It imports the live TypeScript modules at the recorded source files,
runs every case in disposable folders under `/home/user/temp/agent`,
and exits zero only when the bytes it computes equal the committed `cases.json`.
It starts no real Podman or container and changes no image or machine state.

```sh
# package/git-policy/cli.container-tests/fixtures/image-retention/REPRODUCE.md
node --input-type=module-typescript <<'NODE'
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import {
  chmod, mkdir, mkdtemp, readFile, readdir, rm, stat, writeFile,
} from 'node:fs/promises';
import { existsSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, dirname, join, relative } from 'node:path';
import { pathToFileURL } from 'node:url';

const root = process.cwd();
const importRepo = (path) => import(pathToFileURL(join(root, path)).href);
const captureCommit = '392d0f685a746ea3fcd5407dd1d0f78d623cc1c1';
const sourceFiles = [
  'package/git-policy/cli/bin/native-image-retention.ts',
  'package/git-policy/cli/bin/native-container-scratch.ts',
  'package/git-policy/cli/bin/native-gate-container-identity.ts',
  'package/git-policy/cli/bin/native-gate-container-id-file.ts',
];
const sourceTestFiles = [
  'package/git-policy/cli/bin/native-image-retention.unit.test.ts',
  'package/git-policy/cli/bin/native-container-scratch.unit.test.ts',
  'package/git-policy/cli/bin/native-gate-container-identity.unit.test.ts',
  'package/git-policy/cli/bin/native-gate-container.unit.test.ts',
];

const retention = await importRepo('package/git-policy/cli/bin/native-image-retention.ts');
const scratch = await importRepo('package/git-policy/cli/bin/native-container-scratch.ts');
const identity = await importRepo('package/git-policy/cli/bin/native-gate-container-identity.ts');
const idFile = await importRepo('package/git-policy/cli/bin/native-gate-container-id-file.ts');

const scratchParent = join(homedir(), 'temp', 'agent');
await mkdir(scratchParent, { recursive: true, mode: 0o700 });
const disposableRoot = await mkdtemp(join(scratchParent, 'image-retention-capture-'));

const sha256 = (value) => createHash('sha256').update(value).digest('hex');
const ok = (value) => ({ kind: 'ok', value });
const refusal = (name, message) => ({ kind: 'error', name, message });

const containerId = '3f2a9c1e'.repeat(8);
const runId = 'native-HZPg8O';
const foreignRunId = 'native-OTHER1';

const cases = [];
const add = (entry) => {
  cases.push({
    id: entry.id,
    group: entry.group,
    sourceTest: entry.sourceTest,
    operation: entry.operation,
    input: entry.input,
    expected: entry.expected,
  });
};

const listing = [
  'a1b2c3d4e5f6 localhost/git-policy-native-test:development',
  'a1b2c3d4e5f6 localhost/git-policy-native-test:coordinator-tokio-062',
  '0f0f0f0f0f0f <none>:<none>',
  '999999999999 localhost/git-policy-native-test-base:9c2c03d16a57-97221c29742b',
  '',
  'no-name-here',
].join('\n');

const imageNameCases = [
  {
    id: 'image-names/standard-listing',
    name: 'reads one name per line, keeps the untagged marker, and drops a line it cannot read',
    input: { output: listing, },
  },
  {
    id: 'image-names/trims-and-keeps-first-space',
    name: 'trims each line and splits at the first space, leaving extra whitespace in the name',
    input: {
      output: [
        '  abc   repo:tag  ',
        'abc\trepo:tag',
        'abc\t repo:tag',
      ].join('\n'),
    },
  },
  {
    id: 'image-names/colon-in-repository',
    name: 'splits repository and tag at the last colon',
    input: { output: 'id registry:5000/team/repo:tag\n', },
  },
  {
    id: 'image-names/drops-malformed-lines',
    name: 'drops an empty line, a line without a space and a line without a colon',
    input: {
      output: [
        '',
        '   ',
        'no-name-here',
        'abc',
        'id ',
        'id repo',
        'id :tag',
        'id repo:',
        ' id repo',
      ].join('\n'),
    },
  },
  {
    id: 'image-names/crlf-and-javascript-whitespace',
    name: 'trims carriage returns and JavaScript whitespace around each line',
    input: { output: '\ufeffid repo:tag\r\n\u00a0id2\u00a0repo2:tag2\u00a0\n', },
  },
];
for (const item of imageNameCases) {
  add({
    id: item.id,
    group: 'image-names',
    sourceTest: `native-image-retention.unit.test.ts: imageNames: ${item.name}`,
    operation: 'imageNames',
    input: item.input,
    expected: ok(retention.imageNames({ output: item.input.output, },)),
  });
}

const unnamedCases = [
  {
    id: 'unnamed-image/untagged-marker-only',
    name: 'holds for an image only the untagged marker names',
    input: { listing, id: '0f0f0f0f0f0f', },
  },
  {
    id: 'unnamed-image/another-tag-still-names-it',
    name: 'fails while another tag still names the image',
    input: { listing, id: 'a1b2c3d4e5f6', },
  },
  {
    id: 'unnamed-image/absent-from-store',
    name: 'fails for an ID the store no longer lists',
    input: { listing, id: 'ffffffffffff', },
  },
  {
    id: 'unnamed-image/repeated-untagged-entries',
    name: 'holds when every entry of the ID is the untagged marker',
    input: {
      listing: 'abc <none>:<none>\nabc <none>:<none>\n',
      id: 'abc',
    },
  },
  {
    id: 'unnamed-image/other-untagged-tag',
    name: 'fails when a name has the untagged repository but another tag',
    input: { listing: 'abc <none>:other\n', id: 'abc', },
  },
  {
    id: 'unnamed-image/empty-store',
    name: 'fails in an empty store',
    input: { listing: '', id: 'abc', },
  },
];
for (const item of unnamedCases) {
  add({
    id: item.id,
    group: 'unnamed-image',
    sourceTest: `native-image-retention.unit.test.ts: isUnnamedImage: ${item.name}`,
    operation: 'isUnnamedImage',
    input: item.input,
    expected: ok(retention.isUnnamedImage({
      names: retention.imageNames({ output: item.input.listing, },),
      id: item.input.id,
    },)),
  });
}

const removeCases = [
  {
    id: 'images-to-remove/replaced-image-left-untagged',
    name: 'removes the image the build left untagged behind its tag',
    input: {
      beforeOutput: '0f0f0f0f0f0f localhost/git-policy-native-test:development\n',
      afterOutput: [
        'b2c3d4e5f6a1 localhost/git-policy-native-test:development',
        '0f0f0f0f0f0f <none>:<none>',
      ].join('\n'),
      name: 'localhost/git-policy-native-test:development',
    },
    expected: ['0f0f0f0f0f0f',],
  },
  {
    id: 'images-to-remove/foreign-tag-keeps-image',
    name: 'keeps an image another tag still names',
    input: {
      beforeOutput: 'a1b2c3d4e5f6 localhost/git-policy-native-test:development\n',
      afterOutput: [
        'b2c3d4e5f6a1 localhost/git-policy-native-test:development',
        'a1b2c3d4e5f6 localhost/git-policy-native-test:coordinator-tokio-062',
      ].join('\n'),
      name: 'localhost/git-policy-native-test:development',
    },
    expected: [],
  },
  {
    id: 'images-to-remove/build-reused-same-image',
    name: 'keeps the image when the build reused the one the tag already carried',
    input: {
      beforeOutput: 'a1b2c3d4e5f6 localhost/git-policy-native-test:development\n',
      afterOutput: 'a1b2c3d4e5f6 localhost/git-policy-native-test:development\n',
      name: 'localhost/git-policy-native-test:development',
    },
    expected: [],
  },
  {
    id: 'images-to-remove/tag-carried-no-image',
    name: 'removes nothing when no image carried the tag before the build',
    input: {
      beforeOutput: '',
      afterOutput: [
        'b2c3d4e5f6a1 localhost/git-policy-native-test:development',
        '0f0f0f0f0f0f <none>:<none>',
      ].join('\n'),
      name: 'localhost/git-policy-native-test:development',
    },
    expected: [],
  },
  {
    id: 'images-to-remove/current-name-still-holds-candidate',
    name: 'keeps a candidate the tag still carries after the build',
    input: {
      beforeOutput: 'a1b2c3d4e5f6 localhost/git-policy-native-test:development\n',
      afterOutput: [
        'a1b2c3d4e5f6 localhost/git-policy-native-test:development',
        'a1b2c3d4e5f6 <none>:<none>',
      ].join('\n'),
      name: 'localhost/git-policy-native-test:development',
    },
    expected: [],
  },
  {
    id: 'images-to-remove/two-carried-images-in-order',
    name: 'keeps carried order for two untagged replaced IDs',
    input: {
      beforeOutput: [
        '111111111111 localhost/git-policy-native-test:development',
        '222222222222 localhost/git-policy-native-test:development',
      ].join('\n'),
      afterOutput: [
        '333333333333 localhost/git-policy-native-test:development',
        '111111111111 <none>:<none>',
        '222222222222 <none>:<none>',
      ].join('\n'),
      name: 'localhost/git-policy-native-test:development',
    },
    expected: ['111111111111', '222222222222',],
  },
  {
    id: 'images-to-remove/after-empty-keeps-everything',
    name: 'removes nothing when the ID is absent from the after listing',
    input: {
      beforeOutput: '111111111111 localhost/git-policy-native-test:development\n',
      afterOutput: '',
      name: 'localhost/git-policy-native-test:development',
    },
    expected: [],
  },
  {
    id: 'images-to-remove/repeated-carried-id-preserved',
    name: 'preserves duplicate carried IDs the filter passes',
    input: {
      beforeOutput: [
        '111111111111 localhost/git-policy-native-test:development',
        '111111111111 localhost/git-policy-native-test:development',
      ].join('\n'),
      afterOutput: [
        '333333333333 localhost/git-policy-native-test:development',
        '111111111111 <none>:<none>',
      ].join('\n'),
      name: 'localhost/git-policy-native-test:development',
    },
    expected: ['111111111111', '111111111111',],
  },
  {
    id: 'images-to-remove/malformed-before-line-ignored',
    name: 'ignores a malformed before line while keeping readable named entries',
    input: {
      beforeOutput: [
        'no-name-here',
        '111111111111 localhost/git-policy-native-test:development',
        '222222222222 localhost/git-policy-native-test:development',
      ].join('\n'),
      afterOutput: [
        '333333333333 localhost/git-policy-native-test:development',
        '111111111111 localhost/git-policy-native-test:coordinator-tokio-062',
        '222222222222 <none>:<none>',
      ].join('\n'),
      name: 'localhost/git-policy-native-test:development',
    },
    expected: ['222222222222',],
  },
];
for (const item of removeCases) {
  add({
    id: item.id,
    group: 'images-to-remove',
    sourceTest: `native-image-retention.unit.test.ts: imagesToRemove: ${item.name}`,
    operation: 'imagesToRemove',
    input: item.input,
    expected: ok(retention.imagesToRemove({
      before: retention.imageNames({ output: item.input.beforeOutput, },),
      after: retention.imageNames({ output: item.input.afterOutput, },),
      name: item.input.name,
    },)),
  });
}

// Stand-in Podman cases for localImageNames.
const originalPath = process.env.PATH;
const originalStandInDirectory = process.env.IMAGE_RETENTION_PODMAN_STAND_IN_DIR;
const standInSource = `#!/usr/bin/env node
const fs = require('node:fs');
const path = require('node:path');
const directory = process.env.IMAGE_RETENTION_PODMAN_STAND_IN_DIR;
const args = process.argv.slice(2);
fs.appendFileSync(path.join(directory, 'invocations.jsonl'), JSON.stringify(args) + '\\n');
const outcome = JSON.parse(fs.readFileSync(path.join(directory, 'outcome.json'), 'utf8'));
if (outcome.stdout.length > 0) process.stdout.write(outcome.stdout);
if (outcome.stderr.length > 0) process.stderr.write(outcome.stderr);
process.exit(outcome.status);
`;
const localImageNameCases = [
  {
    id: 'local-image-names/listing-success',
    name: 'asks podman images for ID and name and parses its listing',
    outcome: { status: 0, stdout: `${listing}\n`, stderr: '', },
  },
  {
    id: 'local-image-names/nonzero-keeps-listing',
    name: 'allows a failed listing and parses whatever standard output it printed',
    outcome: {
      status: 125,
      stdout: 'abc localhost/git-policy-native-test:development\n',
      stderr: 'podman refused\n',
    },
  },
  {
    id: 'local-image-names/nonzero-empty-output',
    name: 'answers an empty store when podman fails with no standard output',
    outcome: { status: 1, stdout: '', stderr: 'no store\n', },
  },
  {
    id: 'local-image-names/start-failure-refuses',
    name: 'refuses when podman cannot start or its output cannot be read',
    startFailure: true,
  },
];
for (const item of localImageNameCases) {
  const caseDir = await mkdtemp(join(disposableRoot, 'local-'));
  const binDir = join(caseDir, 'bin');
  await mkdir(binDir, { recursive: true, mode: 0o700, });
  let expected;
  if (item.startFailure) {
    process.env.PATH = join(caseDir, 'empty-path');
    await mkdir(process.env.PATH, { recursive: true, });
    try {
      await retention.localImageNames();
      throw new Error('expected localImageNames to refuse');
    }
    catch (error) {
      expected = refusal(error.name, error.message);
    }
  }
  else {
    const program = join(binDir, 'podman');
    await writeFile(program, standInSource);
    await chmod(program, 0o700);
    await writeFile(
      join(caseDir, 'outcome.json'),
      JSON.stringify(item.outcome),
    );
    process.env.PATH = `${binDir}:${dirname(process.execPath)}:/usr/bin:/bin`;
    process.env.IMAGE_RETENTION_PODMAN_STAND_IN_DIR = caseDir;
    try {
      const names = await retention.localImageNames();
      const recorded = await readFile(
        join(caseDir, 'invocations.jsonl'),
        'utf8',
      );
      const invocations = recorded
        .split('\n')
        .filter((line) => line !== '')
        .map((line) => JSON.parse(line));
      expected = ok({
        names,
        invocations,
      });
    }
    finally {
      if (originalStandInDirectory === undefined) {
        delete process.env.IMAGE_RETENTION_PODMAN_STAND_IN_DIR;
      }
      else {
        process.env.IMAGE_RETENTION_PODMAN_STAND_IN_DIR =
          originalStandInDirectory;
      }
    }
  }
  process.env.PATH = originalPath;
  add({
    id: item.id,
    group: 'local-image-names',
    sourceTest: `native-image-retention.ts: localImageNames: ${item.name}`,
    operation: 'localImageNames',
    input: item.startFailure
      ? { startFailure: true, }
      : { outcome: item.outcome, },
    expected,
  });
  await rm(caseDir, { recursive: true, force: true, });
}

// Scratch context cases.
{
  const relativeBase = relative(root, scratch.nativeScratchBase).split('\\').join('/');
  add({
    id: 'scratch/default-base-relative-path',
    group: 'scratch',
    sourceTest: 'native-container-scratch.unit.test.ts: nativeScratchBase',
    operation: 'nativeScratchBase',
    input: { repositoryRelative: true, },
    expected: ok(relativeBase),
  });
}
{
  const fixture = await mkdtemp(join(disposableRoot, 'scratch-'));
  const prefix = 'monochromatic-git-policy-cli-test-';
  const base = join(fixture, '.monochromatic');
  const request = { base, prefix, };
  const observation = {
    baseAbsentBefore: !existsSync(base),
    firstParentIsBase: false,
    secondParentIsBase: false,
    firstHasPrefix: false,
    secondHasPrefix: false,
    contextsDistinct: false,
    entriesWhileBoth: [],
    entriesAfterSecond: [],
    entriesAfterAll: [],
    firstRemoved: false,
    secondRemoved: false,
    baseRemains: false,
  };
  let firstPath = '';
  let secondPath = '';
  {
    await using first = await scratch.createNativeContext(request,);
    firstPath = first.path;
    observation.firstParentIsBase = dirname(firstPath) === base;
    observation.firstHasPrefix = basename(firstPath).startsWith(prefix);
    await writeFile(join(base, 'keep.log'), 'earlier run');
    {
      await using second = await scratch.createNativeContext(request,);
      secondPath = second.path;
      observation.secondParentIsBase = dirname(secondPath) === base;
      observation.secondHasPrefix = basename(secondPath).startsWith(prefix);
      observation.contextsDistinct = secondPath !== firstPath;
      await writeFile(join(secondPath, 'Containerfile'), 'FROM scratch');
      observation.entriesWhileBoth = (await readdir(base))
        .map((name) => name === basename(firstPath)
          ? '<first>'
          : name === basename(secondPath) ? '<second>' : name)
        .toSorted();
    }
    observation.entriesAfterSecond = (await readdir(base))
      .map((name) => name === basename(firstPath) ? '<first>' : name)
      .toSorted();
    observation.secondRemoved = !existsSync(secondPath);
  }
  observation.entriesAfterAll = (await readdir(base)).toSorted();
  observation.firstRemoved = !existsSync(firstPath);
  observation.baseRemains = existsSync(base);
  add({
    id: 'scratch/overlapping-runs-keep-own-context',
    group: 'scratch',
    sourceTest: 'native-container-scratch.unit.test.ts: createNativeContext keeps overlapping runs separate and leaves no empty Git parent beside the logs',
    operation: 'createNativeContext',
    input: { scenario: 'overlapping', base: '.monochromatic', prefix, keepFile: 'keep.log', },
    expected: ok(observation),
  });
  await rm(fixture, { recursive: true, force: true, });
}
{
  const fixture = await mkdtemp(join(disposableRoot, 'scratch-'));
  const blocked = join(fixture, 'blocked');
  await writeFile(blocked, 'not a directory\n');
  let expected;
  try {
    await scratch.createNativeContext({
      base: blocked,
      prefix: 'image-retention-test-',
    },);
    throw new Error('expected createNativeContext to refuse a file base');
  }
  catch (error) {
    expected = {
      kind: 'error',
      name: error.name,
      code: error.code,
    };
  }
  add({
    id: 'scratch/base-is-a-file-refuses',
    group: 'scratch',
    sourceTest: 'native-container-scratch.unit.test.ts: createNativeContext rejection on an unusable base',
    operation: 'createNativeContext',
    input: { scenario: 'base-is-file', base: 'blocked', prefix: 'image-retention-test-', },
    expected,
  });
  await rm(fixture, { recursive: true, force: true, });
}
// The relative path of a scratch path inside the fixture root is normalized above.
void (await stat(scratchParent));

// Gate identity cases.
add({
  id: 'gate-identity/run-label-name',
  group: 'gate-identity',
  sourceTest: 'native-gate-container-identity.ts: gateRunLabelName',
  operation: 'gateRunLabelName',
  input: {},
  expected: ok(identity.gateRunLabelName),
});
const runIdCases = [
  { id: 'gate-identity/run-id-last-segment', input: { evidenceDirectory: `/repo/target/verification/${runId}`, }, },
  { id: 'gate-identity/run-id-trailing-slash', input: { evidenceDirectory: `/repo/target/verification/${runId}/`, }, },
  { id: 'gate-identity/run-id-bare-word', input: { evidenceDirectory: runId, }, },
  { id: 'gate-identity/run-id-empty', input: { evidenceDirectory: '', }, },
  { id: 'gate-identity/run-id-root', input: { evidenceDirectory: '/', }, },
  { id: 'gate-identity/run-id-double-slashes', input: { evidenceDirectory: '/repo//target//verification//', }, },
  { id: 'gate-identity/run-id-dot-dot', input: { evidenceDirectory: '/repo/target/..', }, },
];
for (const item of runIdCases) {
  add({
    id: item.id,
    group: 'gate-identity',
    sourceTest: 'native-gate-container-identity.unit.test.ts: gateRunIdOf',
    operation: 'gateRunIdOf',
    input: item.input,
    expected: ok(identity.gateRunIdOf(item.input,)),
  });
}
const identityCases = [
  { runId, role: 'suite', },
  { runId, role: 'clippy', },
  { runId: foreignRunId, role: 'suite', },
];
for (const item of identityCases) {
  const value = identity.gateContainerIdentityOf(item,);
  add({
    id: `gate-identity/identity-${item.role}-${item.runId}`,
    group: 'gate-identity',
    sourceTest: 'native-gate-container-identity.unit.test.ts: gateContainerIdentityOf',
    operation: 'gateContainerIdentityOf',
    input: item,
    expected: ok(value),
  });
  add({
    id: `gate-identity/arguments-${item.role}-${item.runId}`,
    group: 'gate-identity',
    sourceTest: 'native-gate-container-identity.unit.test.ts: gateContainerArgumentsOf',
    operation: 'gateContainerArgumentsOf',
    input: item,
    expected: ok(identity.gateContainerArgumentsOf({ identity: value, },)),
  });
}
for (const item of [
  { id: 'gate-identity/run-line', runId, },
  { id: 'gate-identity/run-line-foreign', runId: foreignRunId, },
]) {
  add({
    id: item.id,
    group: 'gate-identity',
    sourceTest: 'native-gate-container-identity.unit.test.ts: gateRunLineOf',
    operation: 'gateRunLineOf',
    input: { runId: item.runId, },
    expected: ok(identity.gateRunLineOf({ runId: item.runId, },)),
  });
}
const suiteIdentity = identity.gateContainerIdentityOf({ runId, role: 'suite', },);
const cidFileLabel = 'target/verification/native-HZPg8O/suite.cid';
add({
  id: 'gate-identity/container-line-suite',
  group: 'gate-identity',
  sourceTest: 'native-gate-container-identity.unit.test.ts: gateContainerLineOf',
  operation: 'gateContainerLineOf',
  input: { runId, role: 'suite', cidFile: cidFileLabel, },
  expected: ok(identity.gateContainerLineOf({
    identity: suiteIdentity,
    cidFile: cidFileLabel,
  },)),
});
add({
  id: 'gate-identity/container-id-line-suite',
  group: 'gate-identity',
  sourceTest: 'native-gate-container-identity.unit.test.ts: gateContainerIdLineOf',
  operation: 'gateContainerIdLineOf',
  input: { runId, role: 'suite', id: containerId, },
  expected: ok(identity.gateContainerIdLineOf({
    identity: suiteIdentity,
    id: containerId,
  },)),
});
add({
  id: 'gate-identity/container-not-created-line-suite',
  group: 'gate-identity',
  sourceTest: 'native-gate-container-identity.unit.test.ts: gateContainerNotCreatedLineOf',
  operation: 'gateContainerNotCreatedLineOf',
  input: { runId, role: 'suite', cidFile: cidFileLabel, },
  expected: ok(identity.gateContainerNotCreatedLineOf({
    identity: suiteIdentity,
    cidFile: cidFileLabel,
  },)),
});
for (const waited of [120_000, 0, 20]) {
  add({
    id: `gate-identity/container-no-id-line-${waited}`,
    group: 'gate-identity',
    sourceTest: 'native-gate-container-identity.unit.test.ts: gateContainerNoIdLineOf',
    operation: 'gateContainerNoIdLineOf',
    input: { runId, role: 'suite', cidFile: cidFileLabel, waitedMilliseconds: waited, },
    expected: ok(identity.gateContainerNoIdLineOf({
      identity: suiteIdentity,
      cidFile: cidFileLabel,
      waitedMilliseconds: waited,
    },)),
  });
}

// ID-file wait and announcement cases.
add({
  id: 'container-id-file/deadline-constant',
  group: 'container-id-file',
  sourceTest: 'native-gate-container.unit.test.ts: containerIdDeadlineMilliseconds',
  operation: 'containerIdDeadlineMilliseconds',
  input: {},
  expected: ok(idFile.containerIdDeadlineMilliseconds),
});

const normalizeRoot = (text, caseRoot) => {
  return text.split(caseRoot).join('<root>');
};
const normalizeIdMessage = (message, caseRoot) => {
  const rooted = normalizeRoot(message, caseRoot);
  const marker = "so the container cannot be named by its ID: ";
  const index = rooted.indexOf(marker);
  assert.ok(index >= 0, `ID refusal carries the stable marker: ${rooted}`);
  return `${rooted.slice(0, index + marker.length)}<os error>`;
};

const waitCases = [
  {
    id: 'container-id-file/written-before-look',
    name: 'answers at once with an ID its client wrote before this wait looked',
    input: { fileState: 'written', ended: 'pending', wait: 'none', recordWaitCalls: true, },
  },
  {
    id: 'container-id-file/written-during-wait',
    name: 'reads an ID its client writes while the gate waits',
    input: { fileState: 'missing', ended: 'pending', wait: 'write-id', recordWaitCalls: true, },
  },
  {
    id: 'container-id-file/ends-with-id-written-before-race',
    name: 'looks once more when the client ended, so an ID written before it ended is read',
    input: { fileState: 'missing', ended: 'resolved', wait: 'write-id', recordWaitCalls: true, },
  },
  {
    id: 'container-id-file/client-ended-without-id',
    name: 'answers that the client ended when no ID was ever written',
    input: { fileState: 'missing', ended: 'resolved', wait: 'return', recordWaitCalls: true, },
  },
  {
    id: 'container-id-file/empty-file-client-ended',
    name: 'treats an empty file as no ID and answers that the client ended',
    input: { fileState: 'empty', ended: 'resolved', wait: 'return', recordWaitCalls: true, },
  },
  {
    id: 'container-id-file/whitespace-trimmed',
    name: 'trims the ID file with JavaScript whitespace rules',
    input: { fileState: 'written', fileContent: ` \t${containerId}\r\n\n `, ended: 'pending', wait: 'none', recordWaitCalls: true, },
  },
  {
    id: 'container-id-file/deadline',
    name: 'answers at its own bound when the client neither ends nor writes an ID',
    input: { fileState: 'missing', ended: 'pending', wait: 'default', deadlineMilliseconds: 20, },
  },
  {
    id: 'container-id-file/unreadable-directory-refuses',
    name: 'refuses to name a container when its ID file is there and cannot be read',
    input: { fileState: 'directory', ended: 'pending', wait: 'none', },
  },
];
for (const item of waitCases) {
  const caseDir = await mkdtemp(join(disposableRoot, 'wait-'));
  const cidPath = join(caseDir, 'cid');
  const input = item.input;
  if (input.fileState === 'written') {
    await writeFile(
      cidPath,
      input.fileContent ?? `${containerId}\n`,
    );
  }
  else if (input.fileState === 'empty') {
    await writeFile(cidPath, '');
  }
  else if (input.fileState === 'directory') {
    await mkdir(cidPath);
  }
  const ended = input.ended === 'resolved'
    ? Promise.resolve()
    : new Promise(() => {});
  const waitCalls = [];
  let wait;
  if (input.wait === 'none') {
    wait = async function none(milliseconds) {
      waitCalls.push(milliseconds);
      return undefined;
    };
  }
  else if (input.wait === 'return') {
    wait = async function immediate(milliseconds) {
      waitCalls.push(milliseconds);
      return undefined;
    };
  }
  else if (input.wait === 'write-id') {
    wait = async function writing(milliseconds) {
      waitCalls.push(milliseconds);
      writeFileSync(cidPath, `${containerId}\n`);
      return undefined;
    };
  }
  let expected;
  try {
    const waited = await idFile.containerIdWhenWritten({
      cidFile: cidPath,
      ended,
      ...(input.deadlineMilliseconds === undefined
        ? {}
        : { deadlineMilliseconds: input.deadlineMilliseconds, }),
      ...(wait === undefined ? {} : { wait, }),
    },);
    const value = { ...waited, };
    if (input.recordWaitCalls === true) {
      value.waitMillisecondsCalled = waitCalls;
    }
    expected = ok(value);
  }
  catch (error) {
    expected = refusal(
      error.name,
      normalizeIdMessage(error.message, caseDir),
    );
  }
  add({
    id: item.id,
    group: 'container-id-file',
    sourceTest: `native-gate-container.unit.test.ts: containerIdWhenWritten: ${item.name}`,
    operation: 'containerIdWhenWritten',
    input,
    expected,
  });
  await rm(caseDir, { recursive: true, force: true, });
}

const announceCases = [
  {
    id: 'container-id-file/announce-written',
    name: 'prints the ID its client wrote and hands it to the run as soon as it is read',
    input: { fileState: 'written', ended: 'pending', },
  },
  {
    id: 'container-id-file/announce-client-ended',
    name: 'prints that a client which ended before writing an ID created no container',
    input: { fileState: 'missing', ended: 'resolved', },
  },
  {
    id: 'container-id-file/announce-deadline',
    name: 'prints the name and label left to stop a container by when no ID arrived in the time it waited',
    input: { fileState: 'missing', ended: 'pending', deadlineMilliseconds: 20, },
  },
];
for (const item of announceCases) {
  const caseDir = await mkdtemp(join(disposableRoot, 'announce-'));
  const cidPath = join(caseDir, 'suite.cid');
  const input = item.input;
  if (input.fileState === 'written') {
    await writeFile(cidPath, `${containerId}\n`);
  }
  const running = input.ended === 'resolved'
    ? Promise.resolve()
    : new Promise(() => {});
  const lines = [];
  const started = [];
  const originalLog = console.log;
  console.log = (...args) => {
    lines.push(args.map((arg) => String(arg)).join(' '));
  };
  try {
    await idFile.announceContainerId({
      identity: suiteIdentity,
      cidFile: cidPath,
      running,
      onStarted: async function recorded(id) {
        started.push(id);
      },
      ...(input.deadlineMilliseconds === undefined
        ? {}
        : { deadlineMilliseconds: input.deadlineMilliseconds, }),
    },);
  }
  finally {
    console.log = originalLog;
  }
  add({
    id: item.id,
    group: 'container-id-file',
    sourceTest: `native-gate-container.unit.test.ts: announceContainerId: ${item.name}`,
    operation: 'announceContainerId',
    input,
    expected: ok({
      lines: lines.map((line) => normalizeRoot(line, caseDir)),
      started,
    }),
  });
  await rm(caseDir, { recursive: true, force: true, });
}

await rm(disposableRoot, { recursive: true, force: true, });

const corpus = {
  schemaVersion: 1,
  about: 'Recorded TypeScript behavior of the image retention decision, container scratch ownership, gate container identity and container ID file wait modules.',
  captureCommit,
  sourceFiles,
  sourceTestFiles,
  normalizedFields: [
    'A disposable fixture directory path in an error message or printed line is recorded as <root>.',
    'The operating-system error detail after the stable ID-file unreadable prefix is recorded as <os error>.',
    'A random mkdtemp context directory name is recorded as <first> or <second>; only prefix, parent and presence are recorded.',
    'A real clock reading or wait duration of the deadline case is not recorded; only the deadline outcome kind is recorded.',
  ],
  gaps: [
    'No live Podman, container, image or machine state is read or changed. localImageNames is captured with an inert stand-in program in a disposable fixture folder.',
    'The TypeScript localImageNames has no deadline; the Rust port adds a bounded wait through the shared program supervisor and reports that as a port limitation.',
    'The TypeScript capture limit of 64 MiB for captured command output is not reproduced by the shared Rust bounded runner, which keeps the last 8 MiB; no oversized listing case is captured.',
    'The async onStarted callback of announceContainerId is captured as a recorded ID list; the Rust integration point and synchronous evidence order are described in the fixture README.',
    'Only the environment and explicit inputs of the captured runs are recorded; host paths, timings and machine identifiers are absent.',
  ],
  cases,
};

const digest = sha256(JSON.stringify(corpus));
const outputPath = process.argv[2];
const corpusText = `${JSON.stringify(corpus, null, 2)}\n`;
if (outputPath === undefined) {
  const committed = await readFile(
    join(root, 'package/git-policy/cli.container-tests/fixtures/image-retention/cases.json'),
    'utf8',
  );
  assert.equal(corpusText, committed, 'committed corpus matches the deterministic TypeScript capture');
  console.log(`verified ${cases.length} cases across ${sourceFiles.length} source files; sha256 ${digest}`);
}
else {
  await writeFile(outputPath, corpusText);
  console.log(`captured ${cases.length} cases; sha256 ${digest}`);
}

NODE
```
