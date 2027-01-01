# Reproducing the guest option helper fixtures

Run the script below from the repository root.
It reads only repository files and this fixture directory,
writes disposable fixtures and the inert recipe stand-in under `${HOME}/temp/agent` in a fresh folder,
and removes that folder when it finishes.
It exits zero only when every recorded case matches the TypeScript helpers,
and prints `mvm-guest-options fixtures match`.

No guest,
`mvm`,
service manager,
network or real user state is touched.

```sh
# repository root
node --input-type=module-typescript --no-warnings <<'NODE'
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { homedir } from 'node:os';
import { join, relative, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const repoRoot = process.cwd();
const fixtureDir = join(
  repoRoot,
  'package/git-policy/cli.container-tests/fixtures/mvm-guest-options',
);
const load = (path: string) => import(pathToFileURL(join(repoRoot, path)).href);
const loadJson = (name: string) => JSON.parse(readFileSync(join(fixtureDir, name), 'utf8'));
const scratchParent = join(homedir(), 'temp', 'agent');
mkdirSync(scratchParent, { recursive: true });
const workRoot = mkdtempSync(join(scratchParent, 'mvm-guest-options-reproduce-'));
const cleanup = () => rmSync(workRoot, { recursive: true, force: true });

const bounds = await load('package/git-policy/cli/bin/mvm-guest-bounds.ts');
const options = await load('package/git-policy/cli/bin/mvm-guest-options.ts');
const listing = await load('package/git-policy/cli/bin/mvm-guest-listing.ts');
const backend = await load('package/git-policy/cli/bin/mvm-guest-backend.ts');
const commandLine = await load('package/git-policy/cli/bin/mvm-guest-command-line.ts');
const recipeStep = await load('package/git-policy/cli/bin/mvm-guest-recipe-step.ts');
const reboot = await load('package/git-policy/cli/bin/mvm-guest-reboot-request.ts');
const errorModule = await load('package/git-policy/cli/bin/mvm-guest-error.ts');

const outcomeOf = (fn: () => unknown) => {
  try {
    return { ok: true, value: fn() };
  } catch (error) {
    const value = error as { name?: string; message?: string };
    return {
      ok: false,
      error: {
        name: value?.name ?? typeof error,
        message: value?.message ?? String(error),
      },
    };
  }
};
const outcomeOfAsync = async (fn: () => Promise<unknown>) => {
  try {
    await fn();
    return { ok: true };
  } catch (error) {
    const value = error as { name?: string; message?: string };
    return {
      ok: false,
      error: {
        name: value?.name ?? typeof error,
        message: value?.message ?? String(error),
      },
    };
  }
};

try {
  // Constants.
  const constants = loadJson('constants.json');
  const actualConstants = {
    hostCommandTimeoutMs: bounds.HOST_COMMAND_TIMEOUT_MS,
    guestTimeoutMarginSeconds: bounds.GUEST_TIMEOUT_MARGIN_SECONDS,
    pollIntervalMs: bounds.POLL_INTERVAL_MS,
    swapGibibytes: bounds.SWAP_GIBIBYTES,
    recipeStepTimeoutMs: bounds.RECIPE_STEP_TIMEOUT_MS,
    millisecondsPerSecond: bounds.MILLISECONDS_PER_SECOND,
    stepStartRecordWaitSeconds: bounds.STEP_START_RECORD_WAIT_SECONDS,
    stepStartRecordPollSeconds: bounds.STEP_START_RECORD_POLL_SECONDS,
    folderMode: bounds.FOLDER_MODE,
    logFileMode: bounds.LOG_FILE_MODE,
    guestBackendEnvVar: backend.GUEST_BACKEND_ENV_VAR,
    stepStartNeverRecordedStatus: commandLine.STEP_START_NEVER_RECORDED_STATUS,
    bootIdPath: reboot.bootIdPath,
    shownBootIdCharacters: reboot.shownBootIdCharacters,
  };
  assert.deepEqual(actualConstants, constants.constants, 'constants');

  // Options.
  const optionsFixture = loadJson('options.json');
  for (const testCase of optionsFixture.runArgumentsCases) {
    const read = options.runArguments({ argv: testCase.input.argv });
    assert.deepEqual(
      { step: read.step, values: [...read.values.entries()], flags: [...read.flags] },
      testCase.expected,
      `runArguments ${testCase.name}`,
    );
  }
  for (const testCase of optionsFixture.flagWordCases) {
    assert.equal(
      options.flagWord({
        read: options.runArguments({ argv: testCase.input.argv }),
        flag: testCase.input.flag,
        fallback: testCase.input.fallback,
      }),
      testCase.expected,
      `flagWord ${testCase.name}`,
    );
  }
  for (const testCase of optionsFixture.guestDriverOptionsCases) {
    assert.deepEqual(
      options.guestDriverOptions(testCase.input),
      testCase.expected,
      `guestDriverOptions ${testCase.name}`,
    );
  }

  // Listing.
  const listingFixture = loadJson('listing.json');
  for (const testCase of listingFixture.holdsGuestNameCases) {
    assert.equal(
      listing.holdsGuestName(testCase.input),
      testCase.expected,
      `holdsGuestName ${testCase.name}`,
    );
  }
  for (const testCase of listingFixture.namesOfThePrefixCases) {
    assert.deepEqual(
      listing.namesOfThePrefixInAListing(testCase.input),
      testCase.expected,
      `namesOfThePrefixInAListing ${testCase.name}`,
    );
  }

  // Backend.
  const backendFixture = loadJson('backend.json');
  const savedRecords = process.env.MVM_PROVIDER_RECORDS_DIR;
  const noRecords = join(workRoot, 'no-records');
  mkdirSync(noRecords, { recursive: true });
  process.env.MVM_PROVIDER_RECORDS_DIR = noRecords;
  for (const [kind, expected] of Object.entries(backendFixture.backendTable) as [string, any][]) {
    const record = backend.GUEST_BACKENDS[kind];
    assert.deepEqual({
      kind: record.kind,
      mvmArgumentWords: record.mvmArgumentWords,
      createMachineKindWords: record.createMachineKindWords,
      rootWords: record.rootWords,
      guestSharedFolder: record.guestSharedFolder,
      pushDestinationOfATarGz: record.pushDestinationOf('a.tar.gz'),
      hostnameOfGuestA: record.hostnameOf('guest-a'),
      makesTheSharedFolder: record.makesTheSharedFolder ?? null,
      commandsRunAsRoot: record.commandsRunAsRoot ?? null,
      actionWords: record.actionWords ?? null,
    }, expected, `backend ${kind}`);
  }
  for (const testCase of backendFixture.isGuestBackendKindCases) {
    assert.equal(backend.isGuestBackendKind(testCase.input), testCase.expected, testCase.name);
  }
  for (const testCase of backendFixture.resolveCases) {
    const raw = testCase.input.raw === null ? undefined : testCase.input.raw;
    let actual: unknown;
    try {
      const chosen = backend.resolveGuestBackend({ raw, env: testCase.input.env });
      actual = { ok: true, value: { kind: chosen.kind, mvmArgumentWords: chosen.mvmArgumentWords } };
    } catch (error) {
      const value = error as { name?: string; message?: string };
      actual = { ok: false, error: { name: value?.name ?? typeof error, message: value?.message ?? String(error) } };
    }
    assert.deepEqual(actual, testCase.expected, `resolveGuestBackend ${testCase.name}`);
  }
  for (const testCase of backendFixture.guestBackendWordCases) {
    assert.equal(backend.guestBackendWordOf(testCase.input), testCase.expected, `guestBackendWordOf ${testCase.name}`);
  }
  for (const testCase of backendFixture.virtualGuestHostnameCases) {
    assert.equal(
      backend.virtualGuestHostnameOf(testCase.input),
      testCase.expected,
      `virtualGuestHostnameOf ${testCase.input.provider}`,
    );
  }
  for (const testCase of backendFixture.recordedProviderCases) {
    const dir = join(workRoot, `provider-${testCase.name}`);
    mkdirSync(dir, { recursive: true });
    for (const file of testCase.input.files) {
      writeFileSync(join(dir, file.name), file.content);
    }
    const savedError = console.error;
    console.error = () => {};
    let actual: string;
    try {
      actual = backend.recordedProviderOf({ name: testCase.input.name, recordsDirectory: dir });
    } finally {
      console.error = savedError;
    }
    assert.equal(actual, testCase.expected, `recordedProviderOf ${testCase.name}`);
  }
  for (const testCase of backendFixture.machineProviderCases) {
    const dir = join(workRoot, `machine-provider-${testCase.name}`);
    mkdirSync(dir, { recursive: true });
    for (const file of testCase.input.files) {
      writeFileSync(join(dir, file.name), file.content);
    }
    process.env.MVM_PROVIDER_RECORDS_DIR = dir;
    assert.equal(
      backend.machineProviderNameOf({
        backend: backend.GUEST_BACKENDS[testCase.input.kind],
        name: testCase.input.name,
      }),
      testCase.expected,
      `machineProviderNameOf ${testCase.name}`,
    );
  }
  process.env.MVM_PROVIDER_RECORDS_DIR = noRecords;

  // Command line.
  const commandLineFixture = loadJson('command-line.json');
  for (const testCase of commandLineFixture.secondsCases) {
    assert.equal(commandLine.secondsOf(testCase.input), testCase.expected, 'secondsOf');
  }
  for (const testCase of commandLineFixture.quoteCases) {
    assert.equal(commandLine.shellQuote(testCase.input.script), testCase.expected, testCase.name);
  }
  for (const testCase of commandLineFixture.guestSecondsCases) {
    assert.equal(commandLine.guestSecondsOf(testCase.input), testCase.expected, 'guestSecondsOf');
  }
  for (const testCase of commandLineFixture.guestCommandLineCases) {
    assert.equal(
      commandLine.guestCommandLine({
        name: testCase.input.name,
        timeoutMilliseconds: testCase.input.timeoutMilliseconds,
        script: testCase.input.script,
        backend: backend.GUEST_BACKENDS[testCase.input.kind],
      }),
      testCase.expected,
      `guestCommandLine ${testCase.name}`,
    );
  }
  for (const testCase of commandLineFixture.stepStartRecordCases) {
    assert.equal(
      commandLine.stepStartRecordPathOf({
        log: testCase.input.log,
        backend: backend.GUEST_BACKENDS[testCase.input.kind],
      }),
      testCase.expected,
      'stepStartRecordPathOf',
    );
  }
  for (const testCase of commandLineFixture.detachedScriptCases) {
    const chosenBackend = testCase.input.customActionWords
      ? { ...backend.GUEST_BACKENDS[testCase.input.kind], actionWords: testCase.input.customActionWords }
      : backend.GUEST_BACKENDS[testCase.input.kind];
    assert.deepEqual(
      commandLine.detachedScriptFiles({
        name: testCase.input.name,
        script: testCase.input.script,
        log: testCase.input.log,
        timeoutMilliseconds: testCase.input.timeoutMilliseconds,
        nameCheck: testCase.input.nameCheck,
        backend: chosenBackend,
      }),
      testCase.expected,
      `detachedScriptFiles ${testCase.name}`,
    );
  }
  for (const testCase of commandLineFixture.endedLineCases) {
    assert.equal(commandLine.endedLineHolds({ text: testCase.input }), testCase.expected, 'endedLineHolds');
  }
  for (const testCase of commandLineFixture.doneStatusCases) {
    assert.deepEqual(commandLine.doneStatusOf({ text: testCase.input.text }), testCase.expected, `doneStatusOf ${testCase.name}`);
  }
  const shellFixture = commandLineFixture.shellCases;
  const roundTrip = spawnSync('sh', ['-c', `sh -ec ${commandLine.shellQuote(shellFixture.quotedScriptRoundTrip.input.script)}`], { encoding: 'utf8' });
  assert.deepEqual(
    { status: roundTrip.status, stdout: roundTrip.stdout },
    shellFixture.quotedScriptRoundTrip.expected,
    'shell quotedScriptRoundTrip',
  );
  const runStep = (input: any, caseName: string) => {
    const folder = join(workRoot, `shell-${caseName}`);
    const shared = join(folder, 'shared');
    mkdirSync(shared, { recursive: true });
    writeFileSync(join(folder, 'package.json'), '{"type":"commonjs"}\n');
    const hostnamePath = join(folder, 'hostname');
    writeFileSync(hostnamePath, `#!${process.execPath}\nconsole.log(${JSON.stringify(input.machineName)});\n`);
    chmodSync(hostnamePath, 0o700);
    const stepPath = join(shared, `${input.log}.step.sh`);
    const stepText = commandLine.detachedScriptFiles({
      name: input.name,
      backend: backend.GUEST_BACKENDS.libvirt,
      script: input.script,
      log: input.log,
      timeoutMilliseconds: input.timeoutMilliseconds,
      nameCheck: input.nameCheck,
    }).step.replaceAll('/mnt/shared/', `${shared}/`);
    writeFileSync(stepPath, stepText);
    const ran = spawnSync('sh', [stepPath], {
      encoding: 'utf8',
      env: { PATH: `${folder}:/usr/bin:/bin`, LANG: 'C.UTF-8' },
    });
    const logPath = join(shared, input.log);
    return {
      status: ran.status ?? -1,
      log: existsSync(logPath) ? readFileSync(logPath, 'utf8') : '(the run left no log)',
    };
  };
  assert.deepEqual(
    runStep(shellFixture.stepFileOnAnotherMachine.input, 'other-machine'),
    shellFixture.stepFileOnAnotherMachine.expected,
    'shell stepFileOnAnotherMachine',
  );
  assert.deepEqual(
    runStep(shellFixture.stepFileOnItsGuest.input, 'its-guest'),
    shellFixture.stepFileOnItsGuest.expected,
    'shell stepFileOnItsGuest',
  );

  // Reboot request.
  const rebootFixture = loadJson('reboot-request.json');
  for (const testCase of rebootFixture.rebootRequestLines) {
    assert.equal(
      reboot.rebootRequestLine({ name: testCase.input.name, backend: backend.GUEST_BACKENDS[testCase.input.kind] }),
      testCase.expected,
      `rebootRequestLine ${testCase.kind}`,
    );
  }
  for (const testCase of rebootFixture.bootIdReadLines) {
    assert.equal(
      reboot.bootIdReadLine({ name: testCase.input.name, backend: backend.GUEST_BACKENDS[testCase.input.kind] }),
      testCase.expected,
      `bootIdReadLine ${testCase.kind}`,
    );
  }
  for (const testCase of rebootFixture.bootIdInCases) {
    assert.deepEqual(outcomeOf(() => reboot.bootIdIn(testCase.input)), testCase.expected, `bootIdIn ${testCase.name}`);
  }
  for (const testCase of rebootFixture.shownBootIdCases) {
    assert.equal(reboot.shownBootId(testCase.input), testCase.expected, testCase.name);
  }
  for (const testCase of rebootFixture.bootIdChangedCases) {
    assert.equal(reboot.bootIdChanged(testCase.input), testCase.expected, 'bootIdChanged');
  }
  for (const testCase of rebootFixture.sameBootRefusals) {
    assert.equal(
      reboot.sameBootRefusal(testCase.input).message,
      testCase.expected,
      `sameBootRefusal ${testCase.name}`,
    );
  }

  // Error.
  const errorFixture = loadJson('error.json');
  const guestError = new errorModule.GuestDriverError('x');
  assert.deepEqual({
    name: guestError.name,
    message: guestError.message,
    string: String(guestError),
    isError: guestError instanceof Error,
  }, errorFixture.guestDriverError, 'GuestDriverError');
  const refusalInputs = new Map<string, { caught: unknown; same: boolean }>();
  const plainError = new Error('mvm exec exited 1');
  refusalInputs.set('plain-error-returned-unchanged', { caught: plainError, same: true });
  refusalInputs.set('guest-driver-error-returned-unchanged', { caught: guestError, same: true });
  refusalInputs.set('string-wrapped', { caught: 'plain refusal', same: false });
  refusalInputs.set('number-wrapped', { caught: 404, same: false });
  refusalInputs.set('null-wrapped', { caught: null, same: false });
  refusalInputs.set('undefined-wrapped', { caught: undefined, same: false });
  refusalInputs.set('boolean-wrapped', { caught: true, same: false });
  refusalInputs.set('object-to-string-wrapped', { caught: { toString() { return 'details'; } }, same: false });
  refusalInputs.set('array-wrapped', { caught: [1, 2], same: false });
  for (const testCase of errorFixture.refusalCases) {
    const chosen = refusalInputs.get(testCase.name);
    assert.ok(chosen, testCase.name);
    const result = errorModule.refusalOf({ caught: chosen.caught }) as {
      name?: string;
      message?: string;
      cause?: unknown;
    };
    const actual = {
      isSameObject: result === chosen.caught,
      isGuestDriverError: result instanceof errorModule.GuestDriverError,
      name: result.name ?? typeof result,
      message: result.message ?? String(result),
      string: String(result),
      causeText: 'cause' in result ? String(result.cause) : null,
      causeIsCaught: 'cause' in result ? result.cause === chosen.caught : false,
    };
    assert.deepEqual(actual, testCase.expected, `refusalOf ${testCase.name}`);
  }

  // Recipe step.
  const recipeFixture = loadJson('recipe-step.json');
  assert.deepEqual({
    relativeToRepo: relative(repoRoot, recipeStep.guestRecipePath()),
    exists: existsSync(recipeStep.guestRecipePath()),
  }, recipeFixture.guestRecipePath, 'guestRecipePath');
  const binDir = join(workRoot, 'bin');
  mkdirSync(binDir, { recursive: true });
  writeFileSync(join(binDir, 'package.json'), '{"type":"commonjs"}\n');
  const standInPath = join(binDir, 'node');
  writeFileSync(standInPath, `#!${process.execPath}
const fs = require('node:fs');
fs.writeFileSync(process.env.RECIPE_ARGV_RECORD, JSON.stringify(process.argv.slice(2)));
process.exit(Number(process.env.RECIPE_EXIT_CODE ?? '0'));
`);
  chmodSync(standInPath, 0o700);
  const argvRecord = join(workRoot, 'recipe-argv.json');
  const savedPath = process.env.PATH;
  process.env.PATH = `${binDir}:${process.env.PATH ?? ''}`;
  process.env.RECIPE_ARGV_RECORD = argvRecord;
  process.env.RECIPE_EXIT_CODE = '0';
  const normalizeRecipeWords = (words: string[]) => words.map((word) => (
    word.startsWith(`${repoRoot}/`) ? `<repo>${word.slice(repoRoot.length)}` : word
  ));
  const runRecipe = async (testCase: any) => {
    rmSync(argvRecord, { force: true });
    process.env.RECIPE_EXIT_CODE = String(testCase.input.exitCode ?? 0);
    const outcome = await outcomeOfAsync(() => recipeStep.runGuestRecipeStep({
      name: testCase.input.name,
      logDirectory: testCase.input.logDirectory,
      step: testCase.input.step,
      extraArgumentWords: testCase.input.extraArgumentWords,
      backend: backend.GUEST_BACKENDS[testCase.input.backendKind],
    }));
    const argumentWords = normalizeRecipeWords(JSON.parse(readFileSync(argvRecord, 'utf8')));
    process.env.RECIPE_EXIT_CODE = '0';
    assert.deepEqual({ outcome, argumentWords }, testCase.expected, testCase.name);
  };
  for (const testCase of recipeFixture.recipeStepCases) {
    await runRecipe(testCase);
  }
  await runRecipe(recipeFixture.failureCase);
  const savedBackendEnv = process.env.MVM_BACKEND;
  process.env.MVM_BACKEND = recipeFixture.recipeStepOfCase.input.environmentBackend;
  rmSync(argvRecord, { force: true });
  const closure = recipeStep.recipeStepOf({
    step: recipeFixture.recipeStepOfCase.input.step,
    extraArgumentWords: recipeFixture.recipeStepOfCase.input.extraArgumentWords,
  });
  const closureOutcome = await outcomeOfAsync(() => closure({ chosen: recipeFixture.recipeStepOfCase.input.chosen }));
  const closureWords = normalizeRecipeWords(JSON.parse(readFileSync(argvRecord, 'utf8')));
  if (savedBackendEnv === undefined) {
    delete process.env.MVM_BACKEND;
  } else {
    process.env.MVM_BACKEND = savedBackendEnv;
  }
  assert.deepEqual(
    { outcome: closureOutcome, argumentWords: closureWords },
    recipeFixture.recipeStepOfCase.expected,
    recipeFixture.recipeStepOfCase.name,
  );
  process.env.PATH = savedPath;
  if (savedRecords === undefined) {
    delete process.env.MVM_PROVIDER_RECORDS_DIR;
  } else {
    process.env.MVM_PROVIDER_RECORDS_DIR = savedRecords;
  }

  console.log('mvm-guest-options fixtures match');
} finally {
  cleanup();
}
NODE
```
