# Reproducing the guest control word fixtures

Run the command below from the repository root.
It reads only repository files,
writes disposable cases and outputs under `${HOME}/temp/agent`
in a fresh folder and removes that folder when it finishes.
It exits zero only when every regenerated fixture file is byte-identical to
this directory,
and prints `guest-control-words fixtures match`.

No guest,
cloud provider,
network or real user state is touched.

```sh
# repository root
node --input-type=module-typescript --no-warnings <<'NODE'
import { createHash } from 'node:crypto';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { homedir } from 'node:os';
import {
  basename as posixBasename,
  dirname,
  join,
  relative,
} from 'node:path';
import { pathToFileURL } from 'node:url';

const nodeJoin = join;
const posixJoin = join;


const repoRoot: string = process.cwd();
const CAPTURE_REVISION = 'ce365d5d720bc7de3d96568c809fa2a108bbd734';
const SOURCE_FILES = [
  'package/git-policy/cli/bin/mvm-guest-script.ts',
  'package/git-policy/cli/bin/mvm-guest-detached-script.ts',
  'package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts',
  'package/git-policy/cli/bin/mvm-guest-step-command.ts',
  'package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts',
  'package/git-policy/cli/bin/mvm-guest-arm-log.ts',
  'package/git-policy/cli/bin/mvm-guest-shared-folder.ts',
];
const DEPENDENCY_INPUT_FILES = [
  'package/git-policy/cli/bin/mvm-guest-backend.ts',
  'package/git-policy/cli/bin/mvm-guest-bounds.ts',
  'package/git-policy/cli/bin/mvm-guest-command-line.ts',
  'package/git-policy/cli/bin/mvm-guest-error.ts',
];
const loadRepo = async (path: string): Promise<Record<string, unknown>> => {
  return await import(pathToFileURL(join(repoRoot, path)).href) as Record<string, unknown>;
};
const sha256 = (value: string | Buffer): string => createHash('sha256').update(value).digest('hex');

const outcomes = (fn: () => unknown): Record<string, unknown> => {
  try {
    return { ok: true, value: fn(), };
  }
  catch (error) {
    const value = error as { name?: string; message?: string; };
    return {
      ok: false,
      error: {
        name: value?.name ?? typeof error,
        message: value?.message ?? String(error),
      },
    };
  }
};
const outcomesAsync = async (fn: () => Promise<unknown>): Promise<Record<string, unknown>> => {
  try {
    return { ok: true, value: await fn(), };
  }
  catch (error) {
    const value = error as { name?: string; message?: string; };
    return {
      ok: false,
      error: {
        name: value?.name ?? typeof error,
        message: value?.message ?? String(error),
      },
    };
  }
};

const replaceStrings = (value: unknown, search: string, replacement: string): unknown => {
  if (typeof value === 'string')
    return value.split(search).join(replacement);
  if (Array.isArray(value))
    return value.map((item) => replaceStrings(item, search, replacement));
  if ((typeof value === 'object') && (value !== null)) {
    const mapped: Record<string, unknown> = {};
    for (const [key, item] of Object.entries(value as Record<string, unknown>))
      mapped[key] = replaceStrings(item, search, replacement);
    return mapped;
  }
  return value;
};

let casesRoot: string = '';
const prepareCasesRoot = (): void => {
  rmSync(casesRoot, { recursive: true, force: true, });
  mkdirSync(casesRoot, { recursive: true, mode: 0o700, });
};

const MVM_STAND_IN = [
  `#!${process.execPath}`,
  "const fs = require('node:fs');",
  'const words = process.argv.slice(2);',
  "fs.appendFileSync('mvm-calls.jsonl', JSON.stringify(words) + '\\n');",
  "const calls = fs.readFileSync('mvm-calls.jsonl', 'utf8').split('\\n').filter((line) => line.length > 0);",
  "const config = JSON.parse(fs.readFileSync('stand-in-answers.json', 'utf8'));",
  'const index = calls.length - 1;',
  'const answer = config.answers[index] ?? config.default ?? {};',
  "if (Object.hasOwn(answer, 'copy_to_last')) fs.writeFileSync(words[words.length - 1], answer.copy_to_last);",
  "if (answer.stdout) process.stdout.write(answer.stdout);",
  "if (answer.stderr) process.stderr.write(answer.stderr);",
  'process.exit(answer.status ?? 0);',
  '',
].join('\n');

let caseCounter = 0;
const withCase = async (
  name: string,
  body: (caseDir: string) => Promise<unknown> | unknown,
): Promise<unknown> => {
  const previousCwd: string = process.cwd();
  const folderName = `${String(caseCounter).padStart(3, '0')}-${name.replace(/[^A-Za-z0-9_-]/gu, '-')}`;
  caseCounter += 1;
  const caseDir = join(casesRoot, folderName);
  mkdirSync(caseDir, { recursive: true, mode: 0o700, });
  mkdirSync(join(caseDir, 'logs'), { recursive: true, mode: 0o700, });
  mkdirSync(join(caseDir, 'bin'), { recursive: true, mode: 0o700, });
  const standInPath = join(caseDir, 'bin', 'mvm');
  writeFileSync(standInPath, MVM_STAND_IN, { mode: 0o755, });
  chmodSync(standInPath, 0o755,);
  writeFileSync(join(caseDir, 'stand-in-answers.json'), `${JSON.stringify({ answers: [], },)}\n`);
  process.env.PATH = `${join(caseDir, 'bin')}:/usr/bin:/bin`;
  process.chdir(caseDir);
  const actualDir: string = process.cwd();
  try {
    const value = await body(actualDir);
    return replaceStrings(value, actualDir, '<case>');
  }
  finally {
    process.chdir(previousCwd);
    delete process.env.MVM_BACKEND;
    delete process.env.MVM_PROVIDER_RECORDS_DIR;
    delete process.env.CHECK_HOME;
  }
};

const configureStandIn = (answers: readonly Record<string, unknown>[]): void => {
  writeFileSync('stand-in-answers.json', `${JSON.stringify({ answers, },)}\n`);
};

const readCalls = (): readonly (readonly string[])[] => {
  if (!existsSync('mvm-calls.jsonl'))
    return [];
  return readFileSync('mvm-calls.jsonl', 'utf8')
    .split('\n')
    .filter((line) => line.length > 0)
    .map((line) => JSON.parse(line) as string[]);
};

const fileRecord = (path: string): Record<string, unknown> => {
  if (!existsSync(path))
    return { exists: false, };
  const stats = statSync(path);
  if (stats.isDirectory())
    return { exists: true, directory: true, };
  return {
    exists: true,
    mode: stats.mode & 0o777,
    content: readFileSync(path, 'utf8'),
  };
};

const recordRelativeFile = (relativePath: string): Record<string, unknown> => {
  return {
    path: `<case>/${relativePath.split('\\').join('/')}`,
    ...fileRecord(relativePath),
  };
};

const listScriptFiles = (directory: string): Record<string, unknown>[] => {
  const found: Record<string, unknown>[] = [];
  const walk = (folder: string): void => {
    for (const entry of readdirSync(folder, { withFileTypes: true, })) {
      const full: string = join(folder, entry.name);
      if (entry.isDirectory()) {
        walk(full,);
        continue;
      }
      if (entry.name.endsWith('.step.sh') || entry.name.endsWith('.launch.sh')) {
        const stats = statSync(full);
        found.push({
          path: `<case>/${relative(directory, full).split('\\').join('/')}`,
          mode: stats.mode & 0o777,
          content: readFileSync(full, 'utf8'),
        });
      }
    }
  };
  walk(directory,);
  found.sort((left, right) => String(left.path).localeCompare(String(right.path)));
  return found;
};
const { captureArmLog, captureSharedFolder } = await (async () => {

const backendModule = await loadRepo('package/git-policy/cli/bin/mvm-guest-backend.ts');
const armLog = await loadRepo('package/git-policy/cli/bin/mvm-guest-arm-log.ts');
const sharedFolder = await loadRepo('package/git-policy/cli/bin/mvm-guest-shared-folder.ts');

const GUEST_BACKENDS = backendModule.GUEST_BACKENDS as Record<string, Record<string, unknown>>;
const forgetPreparedGuests = sharedFolder.forgetPreparedGuests as () => void;

const backendFacts = (
  kind: string,
  options: { readonly recordedProvider?: string; readonly actionWords?: readonly string[]; } = {},
): Record<string, unknown> => {
  const backend = GUEST_BACKENDS[kind];
  if (backend === undefined)
    throw new Error(`unknown backend ${kind}`);
  const actionWords = options.actionWords ?? (backend.actionWords as readonly string[] | undefined);
  return {
    kind: backend.kind,
    mvmArgumentWords: [...(backend.mvmArgumentWords as readonly string[])],
    rootWords: [...(backend.rootWords as readonly string[])],
    actionWords: actionWords === undefined ? null : [...actionWords],
    guestSharedFolder: backend.guestSharedFolder,
    makesTheSharedFolder: backend.makesTheSharedFolder === undefined
      ? null
      : [...(backend.makesTheSharedFolder as readonly string[])],
    pushDestinationPrefix: (backend.pushDestinationOf as (file: string) => string)(''),
    hostnameRule: kind === 'libvirt'
      ? 'the-name-itself'
      : (kind === 'local-beam-gcloud' ? 'from-provider' : 'prefixed-with-mvm'),
    recordedProvider: options.recordedProvider ?? null,
  };
};

const writeProviderRecord = (name: string, provider: string | undefined): void => {
  mkdirSync('provider-records', { recursive: true, mode: 0o700, });
  process.env.MVM_PROVIDER_RECORDS_DIR = 'provider-records';
  if (provider !== undefined)
    writeFileSync(nodeJoin('provider-records', `${name}.json`), JSON.stringify({ provider, },),);
};

const captureArmLog = (): Record<string, unknown> => {
  const cases: Record<string, unknown>[] = [];
  const add = (name: string, operation: string, input: Record<string, unknown>, expected: unknown): void => {
    cases.push({ name, operation, input, expected, });
  };
  const holdsLine = armLog.holdsLineStartingWith as (input: { readonly text: string; readonly word: string; }) => boolean;
  const missingMarkers = armLog.missingMarkers as (input: { readonly text: string; readonly markers: readonly string[]; }) => readonly string[];
  const requireMarkers = armLog.requireMarkers as (input: { readonly text: string; readonly markers: readonly string[]; readonly subject: string; readonly because: string; }) => void;
  const requireText = armLog.requireAPulledLogHoldsText as (input: { readonly text: string; readonly subject: string; readonly because: string; }) => void;
  for (const item of [
    { name: 'holds-first-line', text: 'SKIPPED: no ZFS here\nok', word: 'SKIPPED', expected: true, },
    { name: 'holds-after-newline', text: 'ok\nSKIP\nmore', word: 'SKIP', expected: true, },
    { name: 'holds-last-line-no-newline', text: 'ok\nSKIP', word: 'SKIP', expected: true, },
    { name: 'ignores-inside-line', text: 'the arm printed SKIPPED once\nok', word: 'SKIPPED', expected: false, },
    { name: 'ignores-middle-of-line', text: 'DOCTOR-GUEST SKIP inside\n', word: 'SKIP', expected: false, },
    { name: 'ignores-indented', text: '  SKIPPED\n', word: 'SKIPPED', expected: false, },
    { name: 'empty-log', text: '', word: 'SKIPPED', expected: false, },
    { name: 'word-longer-than-line', text: 'SKIP\n', word: 'SKIPPED', expected: false, },
    { name: 'empty-word-empty-log', text: '', word: '', expected: true, },
    { name: 'empty-word-text', text: 'abc', word: '', expected: true, },
    { name: 'holds-with-carriage-return', text: 'line\r\nSKIP\r\n', word: 'SKIP', expected: true, },
    { name: 'holds-after-leading-newline', text: '\nSKIP', word: 'SKIP', expected: true, },
    { name: 'ignores-space-before-word', text: 'x\n SKIP', word: 'SKIP', expected: false, },
    { name: 'ignores-non-ascii-prefix', text: '\u00e9SKIP', word: 'SKIP', expected: false, },
    { name: 'holds-after-non-ascii-line', text: '\u00e9\nSKIP\u00e9', word: 'SKIP', expected: true, },
  ]) {
    const input = { text: item.text, word: item.word, };
    add(item.name, 'holdsLineStartingWith', input, holdsLine(input));
  }
  for (const item of [
    {
      name: 'all-markers-present',
      text: 'FORCEDACT phase=path-holder-asked\nFORCEDACT phase=arm-finished\n',
      markers: ['FORCEDACT phase=path-holder-asked', 'FORCEDACT phase=arm-finished',],
    },
    {
      name: 'names-missing-in-order',
      text: 'FORCEDACT phase=arm-finished\n',
      markers: ['FORCEDACT phase=path-holder-asked', 'FORCEDACT phase=arm-finished', 'FORCEDACT phase=none',],
    },
    { name: 'empty-log-all-missing', text: '', markers: ['SLOT-STATE done', 'REPAIR pruned registration=gone',], },
    { name: 'marker-inside-longer-line', text: '     1  DEFERRED done\n', markers: ['DEFERRED done',], },
    { name: 'no-markers', text: 'anything', markers: [], },
    { name: 'empty-marker-is-present', text: 'anything', markers: ['',], },
    { name: 'duplicate-missing-markers', text: 'a', markers: ['b', 'b',], },
    { name: 'marker-with-newline', text: 'one\ntwo\n', markers: ['one\ntwo',], },
    { name: 'unicode-marker', text: 'ligne \u00e9 done\n', markers: ['ligne \u00e9 done', 'ligne \u00e8 done',], },
  ]) {
    const input = { text: item.text, markers: item.markers, };
    add(item.name, 'missingMarkers', input, missingMarkers(input));
  }
  for (const item of [
    { name: 'require-markers-pass', text: 'ARM started\nARM done\n', markers: ['ARM started', 'ARM done',], subject: 'the arm log', because: 'the arm did not run', },
    { name: 'require-markers-first-missing', text: 'ARM started\n', markers: ['ARM started', 'ARM done',], subject: 'the arm log', because: 'the arm did not run', },
    { name: 'require-markers-empty-text', text: '', markers: ['ARM started', 'ARM done',], subject: 'the pulled lock log', because: 'the guest ran the arm without performing it', },
    { name: 'require-markers-none-listed', text: '', markers: [], subject: 'the arm log', because: 'unused', },
    { name: 'require-markers-quotes-in-subject', text: 'x', markers: ['y'], subject: "the 'pulled' log", because: 'the guest said "no"', },
  ]) {
    const input = { text: item.text, markers: item.markers, subject: item.subject, because: item.because, };
    add(item.name, 'requireMarkers', input, outcomes(() => requireMarkers(input)));
  }
  for (const item of [
    { name: 'require-text-pass', text: 'ARM started\nARM done\nDONE=0\n', subject: 'the pulled build log', because: 'the guest wrote nothing to it', },
    { name: 'require-text-empty', text: '', subject: 'the pulled build log', because: 'the guest wrote nothing to it, so a slow step is not the explanation', },
    { name: 'require-text-space-only-passes', text: ' ', subject: 'the pulled pool log', because: 'nothing of this run has anything to report', },
    { name: 'require-text-pool-empty', text: '', subject: 'the pulled pool log', because: 'nothing of this run has anything to report', },
  ]) {
    const input = { text: item.text, subject: item.subject, because: item.because, };
    add(item.name, 'requireAPulledLogHoldsText', input, outcomes(() => requireText(input)));
  }
  return {
    about: 'Pulled guest arm log markers, line prefixes and refusals',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES,
    cases,
  };
};

const captureSharedFolder = async (): Promise<Record<string, unknown>> => {
  const cases: Record<string, unknown>[] = [];
  const ensureShared = sharedFolder.ensureTheGuestSharedFolder as (input: Record<string, unknown>) => Promise<void>;
  const injected = async (name: string, script: readonly Record<string, unknown>[]): Promise<void> => {
    const captured = await withCase(`shared-${name}`, async () => {
      const runCalls: Record<string, unknown>[] = [];
      const saidCalls: Record<string, unknown>[] = [];
      const caseOutcomes: Record<string, unknown>[] = [];
      for (const step of script) {
        if (step.reset === true)
          forgetPreparedGuests();
        const chosen = step.chosen as { readonly name: string; readonly logDir: string; };
        const backend = GUEST_BACKENDS[step.backendKind as string];
        const status = Number(step.status ?? 0);
        const saidText = String(step.said ?? '');
        const run = async (argsRead: { readonly chosen: { readonly name: string; readonly logDir: string; }; readonly argumentWords: readonly string[]; }): Promise<number> => {
          runCalls.push({ chosen: argsRead.chosen, argumentWords: [...argsRead.argumentWords], },);
          return status;
        };
        const said = async (argsRead: { readonly chosen: { readonly name: string; readonly logDir: string; }; }): Promise<string> => {
          saidCalls.push({ chosen: argsRead.chosen, });
          return saidText;
        };
        caseOutcomes.push(await outcomesAsync(async () => {
          await ensureShared({
            chosen,
            backend,
            run,
            said: step.useDefaultSaid === true ? undefined : said,
          },);
        },),);
      }
      return { outcomes: caseOutcomes, runCalls, saidCalls, };
    });
    cases.push({ name, operation: 'ensureWithInjected', input: { script, }, expected: captured, });
  };
  const withDefault = async (name: string, script: readonly Record<string, unknown>[]): Promise<void> => {
    const captured = await withCase(`shared-default-${name}`, async (caseDir) => {
      configureStandIn(script.flatMap((step) => (step.answers as Record<string, unknown>[] | undefined) ?? []));
      const caseOutcomes: Record<string, unknown>[] = [];
      for (const step of script) {
        if (step.reset === true)
          forgetPreparedGuests();
        if (step.makeLogDirectory === true)
          mkdirSync(nodeJoin('logs', 'guest-shared-folder.log'), { recursive: true, mode: 0o700, });
        if (typeof step.writeLogText === 'string')
          writeFileSync(nodeJoin('logs', 'guest-shared-folder.log'), step.writeLogText, { mode: 0o600, });
        const chosenInput = step.chosen as { readonly name: string; readonly logDir: string; };
        const chosen = { name: chosenInput.name, logDir: chosenInput.logDir.replace('<case>', caseDir), };
        const backend = GUEST_BACKENDS[step.backendKind as string];
        caseOutcomes.push(await outcomesAsync(async () => {
          if (step.withInjectedRun === true) {
            await ensureShared({
              chosen,
              backend,
              run: async () => Number(step.status ?? 0),
            },);
            return;
          }
          await ensureShared({ chosen, backend, },);
        },),);
      }
      return { outcomes: caseOutcomes, calls: readCalls(), sharedLog: recordRelativeFile('logs/guest-shared-folder.log'), };
    });
    cases.push({ name, operation: 'ensureWithDefaultRun', input: { script, }, expected: captured, });
  };
  await injected('libvirt-runs-nothing', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'libvirt', status: 0, },
  ]);
  await injected('ovh-makes-folder-once', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 0, },
    { chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 0, },
    { chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 0, },
  ]);
  await injected('asks-again-for-another-guest', [
    { reset: true, chosen: { name: 'guest-b', logDir: '<case>/logs', }, backendKind: 'ovh', status: 0, },
    { chosen: { name: 'guest-c', logDir: '<case>/logs', }, backendKind: 'ovh', status: 0, },
  ]);
  await injected('refuses-status-2', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 2, said: '', },
  ]);
  await injected('carries-mvm-answer', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 1, said: 'mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error\n', },
  ]);
  await injected('answer-whitespace-trimmed', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 1, said: ' \n\t\u00a0', },
  ]);
  await injected('answer-inner-newlines-kept', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 1, said: ' line1 \n line2 \n', },
  ]);
  await injected('failure-marks-prepared', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 1, said: '', },
    { chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 0, said: '', },
  ]);
  await injected('forget-runs-again', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 0, },
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 0, },
  ]);
  await injected('negative-status', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'gcloud', status: -1, said: 'x', },
  ]);
  await injected('missing-default-answer-on-missing-log', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', status: 1, useDefaultSaid: true, },
  ]);
  await withDefault('ovh-success', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', answers: [{ status: 0, },], },
  ]);
  await withDefault('ovh-failure-carries-log', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', answers: [{ status: 2, stderr: 'mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error\n', },], },
  ]);
  await withDefault('missing-log-read-as-empty', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', withInjectedRun: true, status: 1, },
  ]);
  await withDefault('directory-log-read-as-empty', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', makeLogDirectory: true, withInjectedRun: true, status: 1, },
  ]);
  await withDefault('whitespace-log-read-as-empty', [
    { reset: true, chosen: { name: 'guest-a', logDir: '<case>/logs', }, backendKind: 'ovh', writeLogText: ' \n\u00a0\n', withInjectedRun: true, status: 1, },
  ]);
  return {
    about: 'Guest shared-folder preparation, argument words and refusals',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES,
    cases,
  };
};
return { captureArmLog, captureSharedFolder, };
})();

const { captureStepCommand } = await (async () => {

const stepCommand = await loadRepo('package/git-policy/cli/bin/mvm-guest-step-command.ts');
const stepEnding = await loadRepo('package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts');
const stepTextOf = stepEnding.stepTextOf as (input: { readonly program: string; readonly argumentWords: readonly string[]; }) => string;
const failedStepRefusal = stepEnding.failedStepRefusal as (input: Record<string, unknown>) => string;
const keepFailed = stepEnding.keepTheFailedStepsOutput as (input: { readonly logDirectory: string; readonly log: string; }) => Promise<Record<string, unknown>>;
const runRequired = stepCommand.runRequiredStepCommand as (input: Record<string, unknown>) => Promise<void>;

const captureStepCommand = async (): Promise<Record<string, unknown>> => {
  const cases: Record<string, unknown>[] = [];
  for (const item of [
    { name: 'single-word', program: 'mvm', argumentWords: ['list',], },
    { name: 'no-arguments', program: 'mvm', argumentWords: [], },
    { name: 'spaces-in-args', program: 'mvm', argumentWords: ['push', 'guest a', '/logs/a b',], },
    { name: 'quotes-and-newlines', program: "pro'gram name", argumentWords: ["o'brien", 'line1\nline2', '', '$HOME `id`',], },
    { name: 'unicode-arguments', program: 'm\u00f6vm', argumentWords: ['\u00e9', '\u6f22\u5b57', '\ud83d\ude80',], },
  ]) {
    cases.push({
      name: `step-text-${item.name}`,
      operation: 'stepTextOf',
      input: item,
      expected: stepTextOf({ program: item.program, argumentWords: item.argumentWords, }),
    });
  }
  for (const item of [
    {
      name: 'empty-tail',
      step: 'mvm push',
      status: 1,
      log: 'guest-push.log',
      failed: { kept: '/logs/guest-push.log.failed', tail: [], },
    },
    {
      name: 'one-line-tail',
      step: 'mvm push',
      status: 255,
      log: 'guest-push.log',
      failed: { kept: '/logs/guest-push.log.failed', tail: ['mvm: provider answered 500',], },
    },
    {
      name: 'multi-line-tail',
      step: "mvm push guest a 'x'",
      status: 2,
      log: 'a b.log',
      failed: { kept: '/logs/a b.log.failed', tail: ['line one', '  line two  ', 'DONE=3',], },
    },
    {
      name: 'negative-status',
      step: 'mvm exec',
      status: -1,
      log: 'x.log',
      failed: { kept: 'logs/x.log.failed', tail: ['signal'], },
    },
    {
      name: 'zero-status-still-renders',
      step: 'mvm',
      status: 0,
      log: '',
      failed: { kept: '', tail: [], },
    },
    {
      name: 'step-with-newline',
      step: 'mvm push line1\nline2',
      status: 1,
      log: 'log',
      failed: { kept: 'kept', tail: ['a\nb',], },
    },
  ]) {
    cases.push({
      name: `failed-refusal-${item.name}`,
      operation: 'failedStepRefusal',
      input: item,
      expected: failedStepRefusal(item),
    });
  }
  const keepTexts = [
    { name: 'two-lines', text: 'line1\nline2\n', log: 'step.log', logDirectory: '<case>/logs', },
    { name: 'provider-line', text: 'mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error\n', log: 'guest-push.log', logDirectory: '<case>/logs', },
    { name: 'empty', text: '', log: 'empty.log', logDirectory: '<case>/logs', },
    { name: 'whitespace-only', text: ' \n\t\n\u00a0\n', log: 'whitespace.log', logDirectory: '<case>/logs', },
    { name: 'nel-and-bom-trim-boundary', text: '\u0085\n\uFEFFx\uFEFF\n x\u200By \n', log: 'trim.log', logDirectory: '<case>/logs', },
    { name: 'twelve-lines-keeps-last-ten', text: '1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n', log: 'many.log', logDirectory: '<case>/logs', },
    { name: 'blank-lines-between', text: 'a\n\nb\n \n c \n', log: 'blank.log', logDirectory: '<case>/logs', },
    { name: 'crlf-lines', text: '  a  \r\nb\r\n', log: 'crlf.log', logDirectory: '<case>/logs', },
    { name: 'weird-name', text: 'said\n', log: "a b'c.log", logDirectory: '<case>/logs', },
    { name: 'normalized-log-directory', text: 'x\n', log: 'n.log', logDirectory: '<case>/logs/../logs', },
  ];
  for (const item of keepTexts) {
    const captured = await withCase(`keep-${item.name}`, async (caseDir) => {
      const logDirectory = item.logDirectory.replace('<case>', caseDir);
      const logPath = join(logDirectory, item.log);
      mkdirSync(join(logPath, '..'), { recursive: true, mode: 0o700, });
      writeFileSync(logPath, item.text, { mode: 0o600, });
      const outcome = await outcomesAsync(async () => await keepFailed({ logDirectory, log: item.log, }));
      const keptPath = join(logDirectory, `${item.log}.failed`);
      return { outcome, kept: fileRecord(keptPath), };
    });
    cases.push({
      name: `keep-${item.name}`,
      operation: 'keepTheFailedStepsOutput',
      input: { logDirectory: item.logDirectory, log: item.log, written: item.text, },
      expected: captured,
    });
  }
  const PROVIDER_500_LINE = 'mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error';
  const PUSHED_LINE = 'pushed /logs/rented-action.log.step.sh -> /mnt/shared/rented-action.log.step.sh in VM mvm-zh-r1';
  const requiredCases = [
    {
      name: 'provider500-then-success',
      program: 'mvm',
      argumentWords: ['--backend', 'ovh', 'push', 'zh-r1', '/logs/rented-action.log.step.sh', '/mnt/shared/rented-action.log.step.sh',],
      log: 'guest-push-rented-action.log.log',
      timeoutMilliseconds: 7_200_000,
      answers: [
        { status: 1, stderr: `${PROVIDER_500_LINE}\n`, },
        { status: 0, stdout: `${PUSHED_LINE}\n`, },
      ],
    },
    {
      name: 'two-empty-failures',
      program: 'mvm',
      argumentWords: ['--backend', 'ovh', 'push', 'zh-r1', '/logs/rented-action.log.step.sh', '/mnt/shared/rented-action.log.step.sh',],
      log: 'guest-push-rented-action.log.log',
      timeoutMilliseconds: 7_200_000,
      answers: [
        { status: 1, },
        { status: 1, },
      ],
    },
    {
      name: 'many-lines-then-success',
      program: 'mvm',
      argumentWords: ['push', 'guest-a', 'from', 'to',],
      log: 'guest-push-build.log.log',
      timeoutMilliseconds: 120_000,
      answers: [
        { status: 2, stdout: '1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n\u00a0trimmed\u00a0\n', },
        { status: 0, stdout: 'ok\n', },
      ],
    },
    {
      name: 'argument-boundaries',
      program: 'mvm',
      argumentWords: ['push', 'guest a', "o'brien", 'line1\nline2', '',],
      log: "a b'c.log",
      timeoutMilliseconds: 120_000,
      answers: [
        { status: 255, stdout: 'only stdout\n', },
      ],
    },
    {
      name: 'whitespace-only-output-failure',
      program: 'mvm',
      argumentWords: ['list',],
      log: 'blank.log',
      timeoutMilliseconds: 120_000,
      answers: [
        { status: 1, stdout: ' \n\t\n\u0085\n', },
      ],
    },
  ];
  for (const item of requiredCases) {
    const captured = await withCase(`required-${item.name}`, async (caseDir) => {
      const logDirectory = join(caseDir, 'logs');
      configureStandIn(item.answers);
      const frames: Record<string, unknown>[] = [];
      for (const _answer of item.answers) {
        const outcome = await outcomesAsync(async () => {
          await runRequired({
            logDirectory,
            program: item.program,
            argumentWords: item.argumentWords,
            log: item.log,
            timeoutMilliseconds: item.timeoutMilliseconds,
          },);
        });
        frames.push({
          outcome,
          logFile: recordRelativeFile(`logs/${item.log}`),
          failedFile: recordRelativeFile(`logs/${item.log}.failed`),
        },);
      }
      return { frames, calls: readCalls(), };
    });
    cases.push({
      name: `required-${item.name}`,
      operation: 'runRequiredStepCommand',
      input: {
        logDirectory: '<case>/logs',
        program: item.program,
        argumentWords: item.argumentWords,
        log: item.log,
        timeoutMilliseconds: item.timeoutMilliseconds,
        answers: item.answers,
      },
      expected: captured,
    });
  }
  return {
    about: 'Guest step command text, failure refusals and kept failed logs',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES,
    cases,
  };
};
return { captureStepCommand, };
})();

const { captureGuestScript, captureDetachedStart } = await (async () => {

const backendModule = await loadRepo('package/git-policy/cli/bin/mvm-guest-backend.ts');
const guestScript = await loadRepo('package/git-policy/cli/bin/mvm-guest-script.ts');
const detachedLogFiles = await loadRepo('package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts');
const GUEST_BACKENDS = backendModule.GUEST_BACKENDS as Record<string, Record<string, unknown>>;
const guest = guestScript.guest as (input: Record<string, unknown>) => Promise<string>;

const backendFacts = (
  kind: string,
  options: { readonly recordedProvider?: string; readonly actionWords?: readonly string[]; } = {},
): Record<string, unknown> => {
  const backend = GUEST_BACKENDS[kind];
  if (backend === undefined)
    throw new Error(`unknown backend ${kind}`);
  const actionWords = options.actionWords ?? (backend.actionWords as readonly string[] | undefined);
  return {
    kind: backend.kind,
    mvmArgumentWords: [...(backend.mvmArgumentWords as readonly string[])],
    rootWords: [...(backend.rootWords as readonly string[])],
    actionWords: actionWords === undefined ? null : [...actionWords],
    guestSharedFolder: backend.guestSharedFolder,
    makesTheSharedFolder: backend.makesTheSharedFolder === undefined
      ? null
      : [...(backend.makesTheSharedFolder as readonly string[])],
    pushDestinationPrefix: (backend.pushDestinationOf as (file: string) => string)(''),
    hostnameRule: kind === 'libvirt'
      ? 'the-name-itself'
      : (kind === 'local-beam-gcloud' ? 'from-provider' : 'prefixed-with-mvm'),
    recordedProvider: options.recordedProvider ?? null,
  };
};

const captureGuestScript = async (): Promise<Record<string, unknown>> => {
  const cases: Record<string, unknown>[] = [];
  const guestCase = async (
    name: string,
    input: {
      readonly backendKind: string;
      readonly recordedProvider?: string;
      readonly name: string;
      readonly logDir: string;
      readonly script: string;
      readonly log: string;
      readonly timeoutMilliseconds: number;
      readonly answers: readonly Record<string, unknown>[];
    },
  ): Promise<void> => {
    const captured = await withCase(`guest-${name}`, async (caseDir) => {
      process.env.MVM_BACKEND = input.backendKind;
      if (input.backendKind === 'local-beam-gcloud') {
        mkdirSync('provider-records', { recursive: true, mode: 0o700, });
        process.env.MVM_PROVIDER_RECORDS_DIR = 'provider-records';
        if (input.recordedProvider !== undefined)
          writeFileSync(join('provider-records', `${input.name}.json`), JSON.stringify({ provider: input.recordedProvider, },),);
      }
      configureStandIn(input.answers);
      const chosen = { name: input.name, logDir: input.logDir.replace('<case>', caseDir), };
      const outcome = await outcomesAsync(async () => await guest({
        chosen,
        script: input.script,
        log: input.log,
        timeoutMilliseconds: input.timeoutMilliseconds,
      },));
      return { outcome, calls: readCalls(), logFile: recordRelativeFile(`logs/${input.log}`), };
    });
    cases.push({
      name,
      operation: 'guest',
      input: {
        backend: backendFacts(input.backendKind, { recordedProvider: input.recordedProvider, }),
        chosen: { name: input.name, logDir: input.logDir, },
        script: input.script,
        log: input.log,
        timeoutMilliseconds: input.timeoutMilliseconds,
        answers: input.answers,
      },
      expected: captured,
    });
  };
  await guestCase('libvirt-success', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', script: 'zpool list', log: 'guest-pool.log', timeoutMilliseconds: 1_800_000,
    answers: [{ status: 0, stdout: 'GUEST OUTPUT\n', },],
  });
  await guestCase('libvirt-nonzero', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', script: 'zpool list', log: 'guest-pool.log', timeoutMilliseconds: 1_800_000,
    answers: [{ status: 1, stderr: 'mvm: refused\n', },],
  });
  await guestCase('ovh-quoted-script', {
    backendKind: 'ovh', name: 'issue-6612-guest', logDir: '<case>/logs', script: "echo 'a b'\nprintf '%s' '$HOME `id`' a\\b", log: 'arm.log', timeoutMilliseconds: 900_000,
    answers: [{ status: 0, stdout: 'ok\n', },],
  });
  for (const timeout of [0, 999, 30_000, 60_000, 60_001, 70_000, 900_999,]) {
    await guestCase(`timeout-${timeout}`, {
      backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'true.log', timeoutMilliseconds: timeout,
      answers: [{ status: 0, stdout: 'done\n', },],
    });
  }
  for (const item of [
    { name: 'empty-script', script: '', log: 'empty.log', timeoutMilliseconds: 900_000, },
    { name: 'single-quote', script: "echo 'hi'", log: 'quote.log', timeoutMilliseconds: 900_000, },
    { name: 'dollar-backtick-backslash', script: 'echo $HOME `id` a\\b', log: 'shell.log', timeoutMilliseconds: 900_000, },
    { name: 'newline', script: 'set -eu\ntrue', log: 'newline.log', timeoutMilliseconds: 900_000, },
    { name: 'unicode-tabs', script: 'printf \'%s\' \'\u00e9 \u6f22\u5b57 \ud83d\ude80\'\n\t\ttrue', log: 'unicode.log', timeoutMilliseconds: 900_000, },
  ]) {
    await guestCase(item.name, {
      backendKind: 'libvirt', name: 'issue-6612-guest', logDir: '<case>/logs', script: item.script, log: item.log, timeoutMilliseconds: item.timeoutMilliseconds,
      answers: [{ status: 0, stdout: 'answered\n', },],
    });
  }
  await guestCase('name-space-unquoted', {
    backendKind: 'libvirt', name: 'guest a', logDir: '<case>/logs', script: 'true', log: 'name.log', timeoutMilliseconds: 900_000,
    answers: [{ status: 0, stdout: 'ok\n', },],
  });
  await guestCase('name-quote-unquoted', {
    backendKind: 'ovh', name: "guest's", logDir: '<case>/logs', script: 'true', log: 'name.log', timeoutMilliseconds: 900_000,
    answers: [{ status: 0, stdout: 'ok\n', },],
  });
  await guestCase('log-dir-normalized', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs/./../logs/', script: 'true', log: 'normalized.log', timeoutMilliseconds: 900_000,
    answers: [{ status: 0, stdout: 'normalized\n', },],
  });
  await guestCase('local-beam-gcloud-provider-libvirt', {
    backendKind: 'local-beam-gcloud', recordedProvider: 'libvirt', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'local.log', timeoutMilliseconds: 900_000,
    answers: [{ status: 0, stdout: 'ok\n', },],
  });
  await guestCase('local-beam-gcloud-provider-beam', {
    backendKind: 'local-beam-gcloud', recordedProvider: 'beam', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'local.log', timeoutMilliseconds: 900_000,
    answers: [{ status: 0, stdout: 'ok\n', },],
  });
  await guestCase('local-beam-gcloud-no-record', {
    backendKind: 'local-beam-gcloud', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'local.log', timeoutMilliseconds: 900_000,
    answers: [{ status: 0, stdout: 'ok\n', },],
  });
  return {
    about: 'One guest script run through mvm exec: argument words, output and refusals',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES,
    cases,
  };
};

const captureDetachedStart = async (): Promise<Record<string, unknown>> => {
  const sharedFolder = await loadRepo('package/git-policy/cli/bin/mvm-guest-shared-folder.ts');
  const forgetPreparedGuests = sharedFolder.forgetPreparedGuests as () => void;
  const startDetached = detachedLogFiles.startDetachedGuestScript as (input: Record<string, unknown>) => Promise<void>;
  const cases: Record<string, unknown>[] = [];
  const startCase = async (
    name: string,
    input: {
      readonly backendKind: string;
      readonly recordedProvider?: string;
      readonly actionWords?: readonly string[];
      readonly name: string;
      readonly logDir: string;
      readonly script: string;
      readonly log: string;
      readonly timeoutMilliseconds: number;
      readonly nameCheck: 'launcher' | 'step' | 'none';
      readonly answers: readonly Record<string, unknown>[];
    },
  ): Promise<void> => {
    const captured = await withCase(`start-${name}`, async (caseDir) => {
      forgetPreparedGuests();
      mkdirSync(dirname(join(caseDir, 'logs', `guest-push-${input.log}.log`)), { recursive: true, mode: 0o700, });
      if (input.backendKind === 'local-beam-gcloud') {
        mkdirSync('provider-records', { recursive: true, mode: 0o700, });
        process.env.MVM_PROVIDER_RECORDS_DIR = 'provider-records';
        if (input.recordedProvider !== undefined)
          writeFileSync(join('provider-records', `${input.name}.json`), JSON.stringify({ provider: input.recordedProvider, },),);
      }
      configureStandIn(input.answers);
      const baseBackend = GUEST_BACKENDS[input.backendKind];
      const backend = input.actionWords === undefined
        ? baseBackend
        : { ...baseBackend, actionWords: [...input.actionWords], };
      const chosen = { name: input.name, logDir: input.logDir.replace('<case>', caseDir), };
      const outcome = await outcomesAsync(async () => {
        await startDetached({
          chosen,
          script: input.script,
          log: input.log,
          timeoutMilliseconds: input.timeoutMilliseconds,
          nameCheck: input.nameCheck,
          backend,
        },);
      });
      const listFiles = (): Record<string, unknown>[] => {
        const found: Record<string, unknown>[] = [];
        const walk = (folder: string): void => {
          for (const entry of readdirSync(folder, { withFileTypes: true, })) {
            const full: string = join(folder, entry.name);
            if (entry.isDirectory()) {
              walk(full,);
              continue;
            }
            if (entry.name.endsWith('.step.sh') || entry.name.endsWith('.launch.sh')) {
              const stats = statSync(full);
              found.push({
                path: `<case>/${relative(caseDir, full).split('\\').join('/')}`,
                mode: stats.mode & 0o777,
                content: readFileSync(full, 'utf8'),
              });
            }
          }
        };
        walk(caseDir,);
        found.sort((left, right) => String(left.path).localeCompare(String(right.path)));
        return found;
      };
      return { outcome, calls: readCalls(), files: listFiles(), };
    });
    cases.push({
      name,
      operation: 'startDetachedGuestScript',
      input: {
        backend: backendFacts(input.backendKind, { recordedProvider: input.recordedProvider, actionWords: input.actionWords, }),
        chosen: { name: input.name, logDir: input.logDir, },
        script: input.script,
        log: input.log,
        timeoutMilliseconds: input.timeoutMilliseconds,
        nameCheck: input.nameCheck,
        answers: input.answers,
      },
      expected: captured,
    });
  };
  for (const nameCheck of ['launcher', 'step', 'none',] as const) {
    await startCase(`libvirt-${nameCheck}`, {
      backendKind: 'libvirt', name: 'issue-6612-guest', logDir: '<case>/logs', script: 'echo one', log: 'arm.log', timeoutMilliseconds: 900_000, nameCheck,
      answers: [{ status: 0, }, { status: 0, }, { status: 0, },],
    });
  }
  await startCase('ovh-launcher', {
    backendKind: 'ovh', name: 'guest-a', logDir: '<case>/logs', script: "echo 'a b'", log: 'build.log', timeoutMilliseconds: 900_000, nameCheck: 'launcher',
    answers: [{ status: 0, }, { status: 0, }, { status: 0, }, { status: 0, },],
  });
  await startCase('beam-action-words-step', {
    backendKind: 'beam', actionWords: ['runuser', '--user', 'ubuntu', '--',], name: 'guest-a', logDir: '<case>/logs', script: 'echo one', log: 'arm.log', timeoutMilliseconds: 900_000, nameCheck: 'step',
    answers: [{ status: 0, }, { status: 0, }, { status: 0, }, { status: 0, },],
  });
  await startCase('gcloud-none', {
    backendKind: 'gcloud', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'g.log', timeoutMilliseconds: 900_000, nameCheck: 'none',
    answers: [{ status: 0, }, { status: 0, }, { status: 0, }, { status: 0, },],
  });
  await startCase('local-beam-gcloud-provider-libvirt', {
    backendKind: 'local-beam-gcloud', recordedProvider: 'libvirt', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'local.log', timeoutMilliseconds: 900_000, nameCheck: 'launcher',
    answers: [{ status: 0, }, { status: 0, }, { status: 0, }, { status: 0, },],
  });
  await startCase('local-beam-gcloud-provider-beam', {
    backendKind: 'local-beam-gcloud', recordedProvider: 'beam', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'local.log', timeoutMilliseconds: 900_000, nameCheck: 'step',
    answers: [{ status: 0, }, { status: 0, }, { status: 0, }, { status: 0, },],
  });
  await startCase('local-beam-gcloud-no-record', {
    backendKind: 'local-beam-gcloud', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'local.log', timeoutMilliseconds: 900_000, nameCheck: 'none',
    answers: [{ status: 0, }, { status: 0, }, { status: 0, }, { status: 0, },],
  });
  for (const item of [
    { name: 'timeout-0', timeoutMilliseconds: 0, script: 'true', log: 't.log', nameCheck: 'none' as const, },
    { name: 'timeout-30000', timeoutMilliseconds: 30_000, script: 'true', log: 't.log', nameCheck: 'step' as const, },
    { name: 'timeout-60000', timeoutMilliseconds: 60_000, script: 'true', log: 't.log', nameCheck: 'launcher' as const, },
    { name: 'timeout-900999', timeoutMilliseconds: 900_999, script: 'true', log: 't.log', nameCheck: 'none' as const, },
    { name: 'script-empty', timeoutMilliseconds: 900_000, script: '', log: 'empty.log', nameCheck: 'none' as const, },
    { name: 'script-single-quote', timeoutMilliseconds: 900_000, script: "echo 'hi'", log: 'quote.log', nameCheck: 'step' as const, },
    { name: 'script-shell-boundaries', timeoutMilliseconds: 900_000, script: "printf '%s' \"'\"\nprintf '%s' '$HOME `id`'\nprintf '%s' 'two words'", log: 'shell.log', nameCheck: 'none' as const, },
    { name: 'script-unicode-tabs', timeoutMilliseconds: 900_000, script: 'printf \'%s\' \'\u00e9 \u6f22\u5b57 \ud83d\ude80\'\n\t\ttrue', log: 'unicode.log', nameCheck: 'step' as const, },
    { name: 'log-space', timeoutMilliseconds: 900_000, script: 'true', log: 'a b.log', nameCheck: 'launcher' as const, },
    { name: 'log-quote', timeoutMilliseconds: 900_000, script: 'true', log: "a'b.log", nameCheck: 'step' as const, },
    { name: 'log-parent', timeoutMilliseconds: 900_000, script: 'true', log: '../weird.log', nameCheck: 'none' as const, },
    { name: 'log-empty', timeoutMilliseconds: 900_000, script: 'true', log: '', nameCheck: 'launcher' as const, },
    { name: 'name-space', timeoutMilliseconds: 900_000, script: 'true', log: 'n.log', nameCheck: 'launcher' as const, },
  ]) {
    await startCase(item.name, {
      backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', script: item.script, log: item.log, timeoutMilliseconds: item.timeoutMilliseconds, nameCheck: item.nameCheck,
      answers: [{ status: 0, }, { status: 0, }, { status: 0, },],
    });
  }
  await startCase('name-with-space', {
    backendKind: 'libvirt', name: 'guest a', logDir: '<case>/logs', script: 'true', log: 'n.log', timeoutMilliseconds: 900_000, nameCheck: 'step',
    answers: [{ status: 0, }, { status: 0, }, { status: 0, },],
  });
  for (const status of [1, 2, 3, 255,]) {
    await startCase(`launcher-status-${status}`, {
      backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'build.log', timeoutMilliseconds: 900_000, nameCheck: 'launcher',
      answers: [{ status: 0, }, { status: 0, }, { status, },],
    });
  }
  await startCase('launcher-status-3-ovh', {
    backendKind: 'ovh', name: 'guest-a', logDir: '<case>/logs', script: 'true', log: 'build.log', timeoutMilliseconds: 900_000, nameCheck: 'step',
    answers: [{ status: 0, }, { status: 0, }, { status: 3, },],
  });
  await startCase('log-dir-normalized', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs/./../logs/', script: 'true', log: 'norm.log', timeoutMilliseconds: 900_000, nameCheck: 'none',
    answers: [{ status: 0, }, { status: 0, }, { status: 0, },],
  });
  return {
    about: 'Detached guest script files, pushes, launcher and refusals',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES,
    cases,
  };
};
return { captureGuestScript, captureDetachedStart, };
})();

const { captureGuestLogFiles, captureDetachedAwait, captureHostPathHelpers } = await (async () => {

const backendModule = await loadRepo('package/git-policy/cli/bin/mvm-guest-backend.ts');
const detachedScript = await loadRepo('package/git-policy/cli/bin/mvm-guest-detached-script.ts');
const detachedLogFiles = await loadRepo('package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts');
const GUEST_BACKENDS = backendModule.GUEST_BACKENDS as Record<string, Record<string, unknown>>;
const lastLineFromTheGuest = detachedLogFiles.lastLineFromTheGuest as (input: Record<string, unknown>) => Promise<string>;
const pullGuestLog = detachedLogFiles.pullGuestLog as (input: Record<string, unknown>) => Promise<string>;
const discardGuestLog = detachedLogFiles.discardGuestLog as (input: Record<string, unknown>) => Promise<void>;
const awaitDetached = detachedScript.awaitDetachedGuestScript as (input: Record<string, unknown>) => Promise<string>;

const backendFacts = (kind: string): Record<string, unknown> => {
  const backend = GUEST_BACKENDS[kind];
  if (backend === undefined)
    throw new Error(`unknown backend ${kind}`);
  return {
    kind: backend.kind,
    mvmArgumentWords: [...(backend.mvmArgumentWords as readonly string[])],
    rootWords: [...(backend.rootWords as readonly string[])],
    actionWords: backend.actionWords === undefined ? null : [...(backend.actionWords as readonly string[])],
    guestSharedFolder: backend.guestSharedFolder,
    makesTheSharedFolder: backend.makesTheSharedFolder === undefined
      ? null
      : [...(backend.makesTheSharedFolder as readonly string[])],
    pushDestinationPrefix: (backend.pushDestinationOf as (file: string) => string)(''),
    hostnameRule: kind === 'libvirt'
      ? 'the-name-itself'
      : (kind === 'local-beam-gcloud' ? 'from-provider' : 'prefixed-with-mvm'),
    recordedProvider: null,
  };
};

const captureGuestLogFiles = async (): Promise<Record<string, unknown>> => {
  const cases: Record<string, unknown>[] = [];
  const lastLineCase = async (
    name: string,
    input: {
      readonly backendKind: string;
      readonly name: string;
      readonly logDir: string;
      readonly file: string;
      readonly answers: readonly Record<string, unknown>[];
    },
  ): Promise<void> => {
    const captured = await withCase(`lastline-${name}`, async (caseDir) => {
      configureStandIn(input.answers);
      const chosen = { name: input.name, logDir: input.logDir.replace('<case>', caseDir), };
      const backend = GUEST_BACKENDS[input.backendKind];
      const outcome = await outcomesAsync(async () => await lastLineFromTheGuest({ chosen, file: input.file, backend, },));
      return { outcome, calls: readCalls(), };
    });
    cases.push({
      name: `last-line-${name}`,
      operation: 'lastLineFromTheGuest',
      input: {
        backend: backendFacts(input.backendKind),
        chosen: { name: input.name, logDir: input.logDir, },
        file: input.file,
        answers: input.answers,
      },
      expected: captured,
    });
  };
  await lastLineCase('libvirt-done', { backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', answers: [{ status: 0, stdout: 'DONE=0\n', },], });
  await lastLineCase('libvirt-nonzero-still-returns-stdout', { backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', answers: [{ status: 1, stdout: 'partial line\n', },], });
  await lastLineCase('libvirt-empty-output', { backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', answers: [{ status: 0, stdout: '', },], });
  await lastLineCase('ovh-args', { backendKind: 'ovh', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', answers: [{ status: 0, stdout: 'DONE=1\n', },], });
  await lastLineCase('file-quotes-spaces', { backendKind: 'libvirt', name: 'guest a', logDir: '<case>/logs', file: "a b'c.log", answers: [{ status: 0, stdout: 'DONE=0', },], });
  await lastLineCase('file-parent-path', { backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: '../up.log', answers: [{ status: 0, stdout: '', },], });

  const pullCase = async (
    name: string,
    input: {
      readonly backendKind: string;
      readonly name: string;
      readonly logDir: string;
      readonly file: string;
      readonly log: string;
      readonly answers: readonly Record<string, unknown>[];
    },
  ): Promise<void> => {
    const captured = await withCase(`pull-${name}`, async (caseDir) => {
      configureStandIn(input.answers);
      const chosen = { name: input.name, logDir: input.logDir.replace('<case>', caseDir), };
      const backend = GUEST_BACKENDS[input.backendKind];
      const outcome = await outcomesAsync(async () => await pullGuestLog({ chosen, file: input.file, log: input.log, backend, },));
      return { outcome, calls: readCalls(), };
    });
    cases.push({
      name: `pull-${name}`,
      operation: 'pullGuestLog',
      input: {
        backend: backendFacts(input.backendKind),
        chosen: { name: input.name, logDir: input.logDir, },
        file: input.file,
        log: input.log,
        answers: input.answers,
      },
      expected: captured,
    });
  };
  await pullCase('copied', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', log: 'host-pull-build.log',
    answers: [{ status: 0, copy_to_last: 'DONE=0\n', },],
  });
  await pullCase('copied-empty-file', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', log: 'host-pull-build.log',
    answers: [{ status: 0, copy_to_last: '', },],
  });
  await pullCase('absent', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', log: 'host-pull-build.log',
    answers: [{ status: 1, }, { status: 1, },],
  });
  await pullCase('held', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', log: 'host-pull-build.log',
    answers: [{ status: 1, }, { status: 0, },],
  });
  await pullCase('unaskable-255', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', log: 'host-pull-build.log',
    answers: [{ status: 1, }, { status: 255, },],
  });
  await pullCase('unknown-2', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', log: 'host-pull-build.log',
    answers: [{ status: 2, }, { status: 2, },],
  });
  await pullCase('ovh-held', {
    backendKind: 'ovh', name: 'guest-a', logDir: '<case>/logs', file: 'build.log', log: "pull'log",
    answers: [{ status: 1, }, { status: 0, },],
  });
  await pullCase('weird-paths', {
    backendKind: 'libvirt', name: 'guest a', logDir: '<case>/logs/./../logs/', file: "a b'c.log", log: 'host-pull.log',
    answers: [{ status: 0, copy_to_last: 'content\n', },],
  });

  const discardCase = async (
    name: string,
    input: {
      readonly backendKind: string;
      readonly name: string;
      readonly logDir: string;
      readonly file: string;
      readonly answers: readonly Record<string, unknown>[];
    },
  ): Promise<void> => {
    const captured = await withCase(`discard-${name}`, async (caseDir) => {
      configureStandIn(input.answers);
      const chosen = { name: input.name, logDir: input.logDir.replace('<case>', caseDir), };
      const backend = GUEST_BACKENDS[input.backendKind];
      const outcome = await outcomesAsync(async () => await discardGuestLog({ chosen, file: input.file, backend, },));
      return { outcome, calls: readCalls(), };
    });
    cases.push({
      name: `discard-${name}`,
      operation: 'discardGuestLog',
      input: {
        backend: backendFacts(input.backendKind),
        chosen: { name: input.name, logDir: input.logDir, },
        file: input.file,
        answers: input.answers,
      },
      expected: captured,
    });
  };
  await discardCase('libvirt-success', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log',
    answers: [{ status: 0, },],
  });
  await discardCase('ovh-success', {
    backendKind: 'ovh', name: 'guest-a', logDir: '<case>/logs', file: 'build.log',
    answers: [{ status: 0, },],
  });
  await discardCase('libvirt-failure', {
    backendKind: 'libvirt', name: 'guest-a', logDir: '<case>/logs', file: 'build.log',
    answers: [{ status: 1, },],
  });
  await discardCase('ovh-failure-weird-file', {
    backendKind: 'ovh', name: 'guest a', logDir: '<case>/logs', file: "a'b.log",
    answers: [{ status: 255, },],
  });
  return {
    about: 'Detached guest log last-line, pull, probe and discard behavior',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES,
    cases,
  };
};

const captureDetachedAwait = async (): Promise<Record<string, unknown>> => {
  const cases: Record<string, unknown>[] = [];
  const awaitCase = async (
    name: string,
    input: {
      readonly chosen: { readonly name: string; readonly logDir: string; };
      readonly log: string;
      readonly finishTimeoutMilliseconds: number;
      readonly lastLineAnswers: readonly { readonly value?: string; readonly error?: string; }[];
      readonly pullAnswers: readonly { readonly value?: string; readonly error?: string; }[];
    },
  ): Promise<void> => {
    const captured = await withCase(`await-${name}`, async (caseDir) => {
      const chosen = { name: input.chosen.name, logDir: input.chosen.logDir.replace('<case>', caseDir), };
      const lastLineCalls: Record<string, unknown>[] = [];
      const pullCalls: Record<string, unknown>[] = [];
      let lastLineIndex = 0;
      let pullIndex = 0;
      const lastLine = async (argsRead: { readonly chosen: { readonly name: string; readonly logDir: string; }; readonly file: string; }): Promise<string> => {
        lastLineCalls.push({ chosen: argsRead.chosen, file: argsRead.file, });
        const answer = input.lastLineAnswers[lastLineIndex];
        lastLineIndex += 1;
        if (answer === undefined)
          throw new Error('no scripted last-line answer');
        if (answer.error !== undefined)
          throw new Error(answer.error);
        return answer.value ?? '';
      };
      const pull = async (argsRead: { readonly chosen: { readonly name: string; readonly logDir: string; }; readonly file: string; readonly log: string; }): Promise<string> => {
        pullCalls.push({ chosen: argsRead.chosen, file: argsRead.file, log: argsRead.log, });
        const answer = input.pullAnswers[pullIndex];
        pullIndex += 1;
        if (answer === undefined)
          throw new Error('no scripted pull answer');
        if (answer.error !== undefined)
          throw new Error(answer.error);
        return answer.value ?? '';
      };
      const outcome = await outcomesAsync(async () => await awaitDetached({
        chosen,
        log: input.log,
        finishTimeoutMilliseconds: input.finishTimeoutMilliseconds,
        lastLine,
        pull,
      },));
      return { outcome, lastLineCalls, pullCalls, };
    });
    cases.push({ name, operation: 'awaitDetachedGuestScript', input, expected: captured, });
  };
  const baseChosen = { name: 'guest-a', logDir: '<case>/logs', };
  await awaitCase('done-returns-pulled-text', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: 'DONE=0\n', },],
  });
  await awaitCase('done-empty-pulled-text', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: '', },],
  });
  await awaitCase('done-pulled-without-status', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: 'no done line\n', },],
  });
  await awaitCase('done-pulled-nonzero', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: 'DONE=1\n', },],
  });
  await awaitCase('done-pulled-first-valid-status', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: 'DONE=0\nDONE=2\n', },],
  });
  await awaitCase('done-pulled-padded-status', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: 'DONE=00\n', },],
  });
  await awaitCase('done-pulled-crlf-status', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: 'DONE=0\r\n', },],
  });
  await awaitCase('done-pulled-indented-status', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: '  DONE=0\n', },],
  });
  await awaitCase('done-pulled-blank-then-status', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: '\nDONE=0\n', },],
  });
  await awaitCase('done-pulled-status-no-newline', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: 'DONE=0', },],
  });
  await awaitCase('done-pulled-empty-status', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ value: 'DONE=\n', },],
  });
  await awaitCase('timeout-zero-nonempty', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 0,
    lastLineAnswers: [],
    pullAnswers: [{ value: 'some\n', },],
  });
  await awaitCase('timeout-negative', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: -1,
    lastLineAnswers: [],
    pullAnswers: [{ value: 'some\n', },],
  });
  await awaitCase('timeout-zero-empty-pulled', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 0,
    lastLineAnswers: [],
    pullAnswers: [{ value: '', },],
  });
  await awaitCase('timeout-zero-pulled-done-status', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 0,
    lastLineAnswers: [],
    pullAnswers: [{ value: 'DONE=0\n', },],
  });
  await awaitCase('last-line-whitespace-trimmed', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: ' \n\tDONE=0 \n', },],
    pullAnswers: [{ value: 'DONE=0\n', },],
  });
  await awaitCase('poll-second-look-finishes', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: '', }, { value: 'DONE=0', },],
    pullAnswers: [{ value: 'DONE=0\n', },],
  });
  await awaitCase('last-line-error-propagates', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ error: 'last-line failed', },],
    pullAnswers: [{ value: 'DONE=0\n', },],
  });
  await awaitCase('pull-error-propagates', {
    chosen: baseChosen, log: 'build.log', finishTimeoutMilliseconds: 60_000,
    lastLineAnswers: [{ value: 'DONE=0', },],
    pullAnswers: [{ error: 'pull failed', },],
  });
  await awaitCase('log-name-boundary', {
    chosen: baseChosen, log: "a b'c.log", finishTimeoutMilliseconds: 0,
    lastLineAnswers: [],
    pullAnswers: [{ value: 'some\n', },],
  });
  return {
    about: 'Awaiting a detached guest script log: pull order, refusals and polling',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES,
    cases,
  };
};

const captureHostPathHelpers = (): Record<string, unknown> => {
  const cases: Record<string, unknown>[] = [];
  for (const partList of [
    ['/logs', 'x',],
    ['/logs/', 'x',],
    ['/logs', '../x',],
    ['/logs', './x',],
    ['', 'x',],
    ['/logs', '',],
    ['a', 'b',],
    ['/logs', '/abs',],
    ['/logs', '/abs', 'x',],
    ['/a/b', '../../x',],
    ['a', '..',],
    ['', '',],
    ['/',],
    ['/logs', '.',],
    ['a//b', 'c',],
  ]) {
    cases.push({
      name: `join-${JSON.stringify(partList)}`,
      operation: 'joinPosix',
      input: { parts: partList, },
      expected: posixJoin(...partList),
    });
  }
  for (const value of ['a/b', 'a/b/', '/', '', 'a//b', '.', '..', 'a/b/..', 'a/b/.', 'a\\b', '/a/b',]) {
    cases.push({
      name: `basename-${JSON.stringify(value)}`,
      operation: 'basenamePosix',
      input: { value, },
      expected: posixBasename(value),
    });
  }
  return {
    about: 'Node POSIX path.join and path.basename vectors used by the guest script helpers',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES,
    cases,
  };
};
return { captureGuestLogFiles, captureDetachedAwait, captureHostPathHelpers, };
})();


const fixtureDirectory: string = join(
  repoRoot,
  'package/git-policy/cli.container-tests/fixtures/guest-control-words',
);
const scratchParent: string = join(homedir(), 'temp', 'agent');
mkdirSync(scratchParent, { recursive: true, });
const workRoot: string = mkdtempSync(join(scratchParent, 'guest-control-words-reproduce-'));
try {
  process.argv = [
    process.argv[0] ?? '',
    process.argv[1] ?? '',
    join(workRoot, 'actual'),
    workRoot,
  ];
  casesRoot = join(workRoot, 'cases');
  prepareCasesRoot();
  const fixtures: Record<string, unknown> = {
    'arm-log.json': captureArmLog(),
    'shared-folder.json': await captureSharedFolder(),
    'step-command.json': await captureStepCommand(),
    'guest-script.json': await captureGuestScript(),
    'detached-start.json': await captureDetachedStart(),
    'guest-log-files.json': await captureGuestLogFiles(),
    'detached-await.json': await captureDetachedAwait(),
    'host-path-helpers.json': captureHostPathHelpers(),
  };
  const actualDirectory: string = join(workRoot, 'actual');
  mkdirSync(actualDirectory, { recursive: true, });
  const index = {
    about: 'Deterministic reference corpus captured from the live TypeScript before the Rust port',
    captureRevision: CAPTURE_REVISION,
    sources: SOURCE_FILES.map((path) => ({
      path,
      sha256: sha256(readFileSync(join(repoRoot, path))),
    })),
    dependencyInputs: DEPENDENCY_INPUT_FILES.map((path) => ({
      path,
      role: 'test-input facts and constants only; its own API is outside this corpus',
      sha256: sha256(readFileSync(join(repoRoot, path))),
    })),
    fixtures: [] as Record<string, unknown>[],
  };
  const written: Record<string, string> = {};
  for (const name of Object.keys(fixtures).sort()) {
    const text = `${JSON.stringify(fixtures[name], null, 2)}\n`;
    writeFileSync(join(actualDirectory, name), text);
    written[name] = text;
    index.fixtures.push({
      path: name,
      sha256: sha256(text),
      bytes: Buffer.byteLength(text),
    });
  }
  const indexText = `${JSON.stringify(index, null, 2)}\n`;
  written['index.json'] = indexText;
  let checks = 0;
  for (const name of Object.keys(written).sort()) {
    const expected: Buffer = readFileSync(join(fixtureDirectory, name));
    const actual: Buffer = Buffer.from(written[name] as string);
    if (!expected.equals(actual))
      throw new Error(`fixture mismatch: ${name}`);
    checks += 1;
  }
  console.log(`guest-control-words fixtures match (${String(checks)} files)`);
}
finally {
  rmSync(workRoot, { recursive: true, force: true, });
}
NODE
```
