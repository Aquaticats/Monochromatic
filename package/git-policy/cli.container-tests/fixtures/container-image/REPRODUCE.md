# Reproducing the container image fixtures

Run the command from the repository root.
It reads only repository files and this fixture directory.
It writes disposable settings directories under `$HOME/temp/agent`.
It exits zero only when every recorded case matches the actual TypeScript functions.
It sets `CONTAINER_LIMIT_DISK_WEIGHT=off` for the wrapper limit calls described in `README.md`.

```sh
# package/git-policy/cli.container-tests/fixtures/container-image/REPRODUCE.md
CONTAINER_LIMIT_DISK_WEIGHT=off node --input-type=module-typescript <<'NODE'
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdir, mkdtemp, readFile, writeFile } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';

const root = process.cwd();
const fixtureDir = join(
  root,
  'package/git-policy/cli.container-tests/fixtures/container-image',
);
const importRepo = (path) => import(pathToFileURL(join(root, path)).href);
const readFixture = (path) => readFile(join(fixtureDir, path));
const loadJson = async (path) => JSON.parse(await readFixture(path),);
const sha256 = (value) => createHash('sha256').update(value).digest('hex');
const outcomeOf = (fn) => {
  try {
    return { ok: true, value: fn(), };
  }
  catch (error) {
    return {
      ok: false,
      error: {
        name: error?.name ?? typeof error,
        message: error?.message ?? String(error),
      },
    };
  }
};
const problemOutcome = (value) => value === fuzzBase.NO_PROBLEM
  ? { accepted: true, }
  : { accepted: false, message: value, };
const refusalOutcome = (input) => {
  try {
    fuzzBase.refusePinnedContainerfile(input,);
    return { accepted: true, };
  }
  catch (error) {
    return {
      accepted: false,
      error: {
        name: error?.name ?? typeof error,
        message: error?.message ?? String(error),
      },
    };
  }
};

process.env.CONTAINER_LIMIT_DISK_WEIGHT = 'off';
const repo = 'package/git-policy/cli/bin/';
const limits = await importRepo(`${repo}container-limits.ts`);
const coreLimits = await importRepo(
  'package/container-limit/core/src/index.ts',
);
const gate = await importRepo(`${repo}native-gate-container-limits.ts`);
const base = await importRepo(
  `${repo}native-test-base-the-base-image.ts`,
);
const locked = await importRepo(
  'package/test-harness/core-matrix/src/locked-rust-toolchain.ts',
);
const fuzzBase = await importRepo(`${repo}native-fuzz-base-image.ts`);
const containerfileModule = await importRepo(
  `${repo}native-test-containerfile.ts`,
);
const layered = await importRepo(`${repo}native-layered-build.ts`);
const wrapperSnapshot = await importRepo(
  `${repo}native-wrapper-snapshot.ts`,
);
const settingsFile = await importRepo(
  `${repo}native-test-settings-file.ts`,
);
const verification = await importRepo(
  `${repo}native-verification-process.ts`,
);
let checks = 0;

// Verify the recorded digests of every fixture file.
const index = await loadJson('index.json');
for (const item of index.fixtures) {
  const bytes = await readFixture(item.path);
  assert.equal(sha256(bytes), item.sha256, `sha256 ${item.path}`);
  assert.equal(bytes.length, item.bytes, `bytes ${item.path}`);
  checks += 1;
}

// Verify parseContainerLimitOptions accepted and rejected cases.
const parserFixture = await loadJson('limits/parser-cases.json');
for (const testCase of parserFixture.cases) {
  const actual = outcomeOf(
    () => limits.parseContainerLimitOptions(testCase.input),
  );
  const normalized = actual.ok
    ? { ok: true, result: actual.value, }
    : actual;
  assert.deepEqual(normalized, testCase.outcome, testCase.name);
  checks += 1;
}

// Verify container-limit constants, values and argument arrays.
const argumentsFixture = await loadJson('limits/arguments-and-values.json');
assert.deepEqual(
  argumentsFixture.constants.defaultContainerLimits,
  limits.defaultContainerLimits,
);
assert.equal(
  argumentsFixture.constants.defaultMemory,
  limits.defaultMemory,
);
assert.equal(argumentsFixture.constants.defaultCpus, limits.defaultCpus);
assert.equal(
  argumentsFixture.constants.defaultPidsLimit,
  limits.defaultPidsLimit,
);
assert.equal(
  argumentsFixture.constants.cpuPeriodMicroseconds,
  limits.cpuPeriodMicroseconds,
);
assert.equal(
  argumentsFixture.constants.lowestDiskWeight,
  limits.lowestDiskWeight,
);
checks += 1;
const limitFunctions = {
  memoryBytes: (...args) => limits.memoryBytes(...args),
  cpuQuotaMicroseconds: (...args) => limits.cpuQuotaMicroseconds(...args),
  parallelJobs: (...args) => limits.parallelJobs(...args),
  memoryArguments: (...args) => limits.memoryArguments(...args),
  buildLimitArguments: (...args) => limits.buildLimitArguments(...args),
  diskWeightArguments: (...args) => limits.diskWeightArguments(...args),
  runLimitArguments: (...args) => limits.runLimitArguments(...args),
  containerLimitArguments: (...args) => limits.containerLimitArguments(...args),
  'core.diskWeightArguments': (...args) => coreLimits.diskWeightArguments(...args),
};
for (const operation of argumentsFixture.operations) {
  const actual = outcomeOf(
    () => limitFunctions[operation.op](...operation.args),
  );
  assert.deepEqual(actual, operation.outcome, operation.name);
  checks += 1;
}

// Verify native-gate-container-limits functions.
const gateFixture = await loadJson('limits/gate-limits.json');
assert.equal(
  gateFixture.constants.gateContainerCpus,
  gate.gateContainerCpus,
);
assert.equal(
  gateFixture.constants.gateBuildMemory,
  gate.gateBuildMemory,
);
assert.equal(
  gateFixture.constants.gateClippyMemory,
  gate.gateClippyMemory,
);
assert.equal(
  gateFixture.constants.gateSuiteMemory,
  gate.gateSuiteMemory,
);
assert.equal(
  gateFixture.constants.processesPerTestThread,
  gate.processesPerTestThread,
);
assert.deepEqual(
  gateFixture.constants.gateContainerLimitOptions,
  gate.gateContainerLimitOptions,
);
assert.deepEqual(
  gateFixture.constants.gateContainerLimits,
  gate.gateContainerLimits,
);
checks += 1;
for (const item of gateFixture.processesForTestThreads) {
  assert.equal(gate.processesForTestThreads(item.input), item.output);
  checks += 1;
}
for (const testCase of gateFixture.gateLimitsFrom) {
  const result = gate.gateLimitsFrom({
    given: testCase.input.given,
    givenFlags: testCase.input.givenFlags,
  });
  const actual = {
    limits: result.limits,
    clippyLimits: result.clippyLimits,
    buildLimits: result.buildLimits,
    raised: result.raised === undefined ? null : result.raised,
  };
  assert.deepEqual(actual, testCase.outcome, testCase.name);
  checks += 1;
}
for (const item of gateFixture.buildMemoryLine) {
  assert.equal(gate.buildMemoryLine(item.input), item.output, item.name);
  checks += 1;
}
assert.deepEqual(
  gate.gateContainerBounds(gateFixture.gateContainerBounds.input),
  gateFixture.gateContainerBounds.output,
);
checks += 1;

// Verify base image repository names, argument names and normalized host paths.
const hostConstants = await loadJson('base/host-constants.json');
assert.equal(hostConstants.repositories.gateRepository, base.gateRepository);
assert.equal(
  hostConstants.repositories.endToEndRepository,
  base.endToEndRepository,
);
assert.equal(
  hostConstants.buildArguments.browserslistDataLockArgument,
  base.browserslistDataLockArgument,
);
assert.equal(
  hostConstants.buildArguments.browserslistDataDownloadArgument,
  base.browserslistDataDownloadArgument,
);
assert.equal(
  hostConstants.buildArguments.rustToolchainArgument,
  locked.RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME,
);
assert.equal(
  hostConstants.hostBuildEnvironment.PODMAN_BUILD_TEMP_DIRECTORY,
  verification.PODMAN_BUILD_TEMP_DIRECTORY,
);
const relativePath = (value) => {
  assert.ok(value.startsWith(`${root}/`), value);
  return value.slice(root.length + 1).split('\\').join('/');
};
assert.deepEqual(hostConstants.hostPaths, {
  gateContainerfilePath: relativePath(base.gateContainerfilePath),
  browserslistDataLockPath: relativePath(base.browserslistDataLockPath),
  browserslistDataDownloadPath: relativePath(
    base.browserslistDataDownloadPath,
  ),
  endToEndContainerfilePath: relativePath(
    base.endToEndContainerfilePath,
  ),
});
checks += 1;

// Verify lockedRustToolchainFromText accepted and rejected cases.
const repoLockText = await readFile(
  join(root, 'chromapm.lock.json'),
  'utf8',
);
const lockFixture = await loadJson('base/lock-toolchain.json');
for (const testCase of lockFixture.cases) {
  const text = testCase.input.text ?? repoLockText;
  if (testCase.input.sha256 !== undefined) {
    assert.equal(sha256(repoLockText), testCase.input.sha256);
  }
  const actual = outcomeOf(
    () => locked.lockedRustToolchainFromText(text),
  );
  const normalizedError = !testCase.outcome.ok
    && testCase.outcome.error.message.includes('<JSON.parse error>');
  if (normalizedError) {
    assert.equal(actual.ok, false, testCase.name);
    assert.equal(
      actual.error.name,
      testCase.outcome.error.name,
      testCase.name,
    );
    const message = actual.error.message.replace(
      /is not JSON: .*/u,
      'is not JSON: <JSON.parse error>',
    );
    assert.equal(message, testCase.outcome.error.message, testCase.name);
  }
  else {
    assert.deepEqual(actual, testCase.outcome, testCase.name);
  }
  checks += 1;
}

// Verify testBaseTag vectors.
const tagFixture = await loadJson('base/tag-vectors.json');
const tagInputs = new Map();
for (const testCase of tagFixture.cases) {
  if (testCase.input.inputFiles !== undefined) {
    for (const [name, description] of Object.entries(
      testCase.input.inputFiles,
    )) {
      const bytes = await readFixture(description.path);
      assert.equal(
        sha256(bytes),
        description.sha256,
        `${testCase.name} ${name}`,
      );
      tagInputs.set(name, bytes.toString('utf8'));
    }
  }
}
for (const testCase of tagFixture.cases) {
  let input = testCase.input;
  if (testCase.input.inputFiles !== undefined) {
    const toolchain = locked.lockedRustToolchainFromText(repoLockText);
    input = {
      repository: testCase.input.repository,
      cachyosImageId: testCase.input.cachyosImageId,
      containerfileText: tagInputs.get('containerfile'),
      buildArgumentsText: [
        `${base.browserslistDataLockArgument}=`
        + `${tagInputs.get('browserslistDataLock')}`,
        `${base.browserslistDataDownloadArgument}=`
        + `${tagInputs.get('browserslistDataDownload')}`,
        `${locked.RUST_TOOLCHAIN_BUILD_ARGUMENT_NAME}=${toolchain}`,
      ].join('\n'),
    };
  }
  assert.equal(base.testBaseTag(input), testCase.output, testCase.name);
  if (testCase.sameOutputAs !== undefined) {
    assert.equal(
      base.testBaseTag(testCase.sameOutputAs),
      testCase.output,
      testCase.name,
    );
  }
  if (testCase.equalsOutputOf !== undefined) {
    assert.equal(
      base.testBaseTag(testCase.equalsOutputOf),
      testCase.output,
      testCase.name,
    );
  }
  if (testCase.differentFrom !== undefined) {
    assert.notEqual(
      base.testBaseTag(testCase.differentFrom),
      testCase.output,
      testCase.name,
    );
  }
  checks += 1;
}

// Verify base image name and Containerfile base rules.
const baseNameFixture = await loadJson('base/base-name-validation.json');
assert.deepEqual(
  fuzzBase.baseImageInstructions(),
  baseNameFixture.baseImageInstructions,
);
for (const item of baseNameFixture.bareImageIdCases) {
  const fn = item.op === 'isABareImageId'
    ? fuzzBase.isABareImageId
    : fuzzBase.holdsABareImageId;
  assert.equal(fn(item.input), item.output, JSON.stringify(item.input));
  checks += 1;
}
for (const item of baseNameFixture.baseImageNameProblem) {
  assert.deepEqual(
    problemOutcome(fuzzBase.baseImageNameProblem({ base: item.input, },)),
    item.outcome,
    item.name,
  );
  checks += 1;
}
for (const item of baseNameFixture.containerfileBaseProblem) {
  const text = item.input.text
    ?? (await readFixture(item.input.textSource)).toString('utf8');
  assert.deepEqual(
    problemOutcome(fuzzBase.containerfileBaseProblem({
      containerfile: item.input.containerfile,
      text,
    },)),
    item.outcome,
    item.name,
  );
  checks += 1;
}
for (const item of baseNameFixture.refusePinnedContainerfile) {
  assert.deepEqual(refusalOutcome(item.input), item.outcome, item.name);
  checks += 1;
}

// Verify generated test Containerfile text and its inputs.
const generatedInputs = await loadJson(
  'containerfile/generated-containerfile-inputs.json',
);
assert.equal(
  generatedInputs.host.imageRootDirectory,
  layered.imageRootDirectory,
);
assert.equal(
  generatedInputs.guest.imagePackageRoot,
  layered.imagePackageRoot,
);
assert.equal(
  generatedInputs.constants.subjectCrate,
  wrapperSnapshot.subjectCrate,
);
assert.deepEqual(
  generatedInputs.constants.pathCrates,
  wrapperSnapshot.pathCrates,
);
assert.deepEqual(
  generatedInputs.constants.wrapperCrates,
  wrapperSnapshot.wrapperCrates,
);
assert.deepEqual(
  generatedInputs.constants.runArguments,
  containerfileModule.runArguments,
);
for (const testCase of generatedInputs.cases) {
  const generated = containerfileModule.testContainerfile(testCase.input);
  const expected = (await readFixture(
    testCase.outputFile,
  )).toString('utf8');
  assert.equal(generated, expected, testCase.name);
  assert.equal(sha256(generated), testCase.sha256, testCase.name);
  checks += 1;
}

// Verify generated builder prelude and touched source instruction text.
const layeredFixture = await loadJson(
  'containerfile/layered-build-vectors.json',
);
assert.equal(
  layeredFixture.imageRootDirectory,
  layered.imageRootDirectory,
);
assert.equal(
  layeredFixture.imagePackageRoot,
  layered.imagePackageRoot,
);
for (const item of layeredFixture.builderPreludeLines) {
  assert.deepEqual(
    layered.builderPreludeLines(item.input),
    item.output,
    item.name,
  );
  checks += 1;
}
for (const item of layeredFixture.touchedCargoRun) {
  assert.equal(
    layered.touchedCargoRun(item.input),
    item.output,
    item.name,
  );
  checks += 1;
}

// Verify settings-file lookup with disposable directories.
const settingsFixture = await loadJson(
  'containerfile/settings-file-cases.json',
);
await mkdir(join(homedir(), 'temp/agent'), { recursive: true, });
const settingsBase = await mkdtemp(
  join(homedir(), 'temp/agent/container-image-reproduce-'),
);
for (const testCase of settingsFixture.cases) {
  const caseDir = await mkdtemp(join(settingsBase, 'case-'));
  for (const fileName of testCase.input.existingFiles) {
    await writeFile(join(caseDir, fileName), '{}\n');
  }
  const answer = await settingsFile.repositorySettingsFileName({
    root: caseDir,
  });
  assert.equal(answer, testCase.output, testCase.name);
  checks += 1;
}

console.log(`verified ${checks} checks across ${index.fixtures.length} fixture files`);
NODE
```
