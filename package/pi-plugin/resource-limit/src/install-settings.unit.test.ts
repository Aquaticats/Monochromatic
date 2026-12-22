/**
 Disposable unit tests for transactional Pi settings installation and rollback.

 Every case builds an isolated fixture home and a fake package installation tree under the test
 harness scratch root, then calls the built package entry point. Nothing touches the normal Pi
 settings, the real home directory, or a live activation. The tests cover the installation and
 rollback checks required by `doc/planning/pi-resource-limited-execution.md` while preserving
 unrelated settings, file layouts, and Pi overrides.

 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  chmod,
  lstat,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  readlink,
  rm,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  relative,
} from 'node:path';
import {
  describe,
  expect,
  expectTypeOf,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  installSettings,
  rollbackSettings,
  type SettingsInstallOptions,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 One isolated fixture home and its fake built package artifacts.
 */
type Fixture = {
  /**
   Isolated user home directory under the test scratch root.
   */
  readonly home: string;

  /**
   Pi agent directory below the isolated home.
   */
  readonly agentDirectory: string;

  /**
   Fake package directory below the isolated home.
   */
  readonly packageDirectory: string;

  /**
   Fake built process shell adapter inside the package.
   */
  readonly processShellPath: string;

  /**
   Options handed to the installer or rollback function.
   */
  readonly options: SettingsInstallOptions;
};

/**
 A parsed JSON object whose values are not yet narrowed.
 */
type JsonObject = Record<string, unknown>;

/**
 The Pi settings document fields these tests read or edit after installation.
 */
type SettingsDocument = JsonObject & {
  defaultProvider?: unknown;
  nested?: unknown;
  theme?: unknown;
  packages: unknown[];
  extra?: unknown;
};

/**
 The processes configuration fields these tests read or edit after installation.
 */
type ProcessesDocument = JsonObject & {
  execution: {
    shellPath?: unknown;
    extra?: unknown;
    nested?: unknown;
    [key: string]: unknown;
  };
  follow?: unknown;
};

/**
 The rollback evidence fields these tests inspect.
 */
type TransactionEvidence = JsonObject & {
  settings: {
    before: {
      text: unknown;
    };
  };
};

/**
 Creates one isolated fixture home, Pi agent directory, and fake package binaries.

 @returns the fixture paths and installer options
 */
async function fixture(): Promise<Fixture> {
  const home = await mkdtemp(join(scratchRoot(), 'settings-install-',),);
  const agentDirectory = join(home, '.pi', 'agent',);
  const packageDirectory = join(home, 'repo', 'package', 'pi-plugin', 'resource-limit',);
  const processShellPath = join(packageDirectory, 'bin', 'pi-resource-process-shell',);
  await mkdir(agentDirectory, { recursive: true, },);
  await mkdir(join(packageDirectory, 'bin',), { recursive: true, },);
  await writeFile(processShellPath, '#!/bin/sh\n', { mode: 0o755, },);
  await chmod(processShellPath, 0o755,);
  return {
    home,
    agentDirectory,
    packageDirectory,
    processShellPath,
    options: {
      agentDirectory,
      packageDirectory,
      processShellPath,
    },
  };
}

/**
 Runs an expected failing operation and returns the error it throws.

 @param action - operation expected to fail

 @returns the thrown error, narrowed to `Error`

 @throws Error when the operation resolves or throws a non-Error value
 */
async function failureOf(action: () => Promise<void>,): Promise<Error> {
  try {
    await action();
  }
  catch (error) {
    if (Error.isError(error)) {
      return error;
    }
    throw new Error('expected the operation to fail with an Error', { cause: error, },);
  }
  throw new Error('expected the operation to fail',);
}

/**
 Checks whether a path exists without following a symbolic link.

 @param path - path to inspect

 @returns whether a directory entry exists at the path
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await lstat(path,);
    return true;
  }
  catch (error) {
    if (!Error.isError(error)) {
      throw error;
    }
    return false;
  }
}

/**
 Checks whether a relative path exists inside one fixture directory.

 @param directory - fixture directory containing the entry

 @param relativePath - slash-separated path relative to the directory

 @returns whether a directory entry exists at the joined path
 */
async function existsIn(directory: string, relativePath: string,): Promise<boolean> {
  return exists(join(directory, relativePath,),);
}

/**
 Builds the reservation path this package uses beside an agent directory.

 @param f - fixture whose agent directory receives the reservation

 @returns absolute reservation path
 */
function lockPathOf(f: Fixture,): string {
  return join(
    dirname(f.agentDirectory,),
    `.${basename(f.agentDirectory,)}.pi-resource-limit-install.lock`,
  );
}

/**
 Builds unique text for one unrelated sibling file.

 @param label - short role named in the content

 @returns unique file content
 */
function unrelatedContent(label: string,): string {
  return `unrelated ${label} content for issue 470\n`;
}

/**
 Reads one file's text as UTF-8.

 @param path - file to read

 @returns complete text
 */
async function readText(path: string,): Promise<string> {
  return await readFile(path, 'utf8',);
}

/**
 Parses JSON text known to hold an object at the top level.

 @param text - complete JSON document text

 @returns the parsed object with unknown values

 @throws Error when the document is valid JSON but not an object
 */
function parseJsonObject(text: string,): JsonObject {
  const value: unknown = JSON.parse(text,);
  if ((typeof value) !== 'object') {
    throw new Error('expected a JSON object',);
  }
  if (value === null) {
    throw new Error('expected a JSON object',);
  }
  if (Array.isArray(value,)) {
    throw new Error('expected a JSON object',);
  }
  return value as JsonObject;
}

/**
 Reads a fixture JSON file and parses its top-level object.

 @param path - fixture file to read

 @returns the parsed object with unknown values
 */
async function readJsonObject(path: string,): Promise<JsonObject> {
  const text = await readFile(path, 'utf8',);
  return parseJsonObject(text,);
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    it({
      name: 'exports both settings functions with typed options and void promises',
      fn: async () => {
        expectTypeOf<Parameters<typeof installSettings>[0]>()
          .toEqualTypeOf<SettingsInstallOptions>();
        expectTypeOf<ReturnType<typeof installSettings>>()
          .toEqualTypeOf<Promise<void>>();
        expectTypeOf<Parameters<typeof rollbackSettings>[0]>()
          .toEqualTypeOf<SettingsInstallOptions>();
        expectTypeOf<ReturnType<typeof rollbackSettings>>()
          .toEqualTypeOf<Promise<void>>();
        expect(installSettings,).toBeTypeOf('function',);
        expect(rollbackSettings,).toBeTypeOf('function',);
      },
    },),
    it({
      name: 'installSettings creates settings, processes, and private evidence from absent targets, and rollback restores absence',
      fn: async () => {
        const f = await fixture();
        await installSettings(f.options,);
        const settings = (await readJsonObject(join(f.agentDirectory, 'settings.json',),)) as SettingsDocument;
        expect(settings,).toEqual({ packages: [f.packageDirectory,], },);
        const processes = (await readJsonObject(join(f.agentDirectory, 'extensions', 'processes.json',),)) as ProcessesDocument;
        expect(processes,).toEqual({ execution: { shellPath: f.processShellPath, }, },);
        expect((await stat(join(f.agentDirectory, 'settings.json',),)).mode & 0o777,).toBe(0o600,);
        expect((await stat(join(f.agentDirectory, 'extensions', 'processes.json',),)).mode & 0o777,).toBe(0o600,);
        expect(await existsIn(f.agentDirectory, 'bin',),).toBe(false,);
        const stateDir = join(f.agentDirectory, '.pi-resource-limit-install',);
        expect((await stat(stateDir,)).mode & 0o777,).toBe(0o700,);
        expect((await stat(join(stateDir, 'transaction.json',),)).mode & 0o777,).toBe(0o600,);
        const evidence = await readJsonObject(join(stateDir, 'transaction.json',),);
        expect(Object.hasOwn(evidence, 'launcher',),).toBe(false,);
        expect(Object.hasOwn(evidence, 'launcherPath',),).toBe(false,);
        expect(await existsIn(f.home, '.local/bin',),).toBe(false,);

        await rollbackSettings(f.options,);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, 'extensions',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, 'bin',),).toBe(false,);
        expect(await exists(stateDir,),).toBe(false,);
        expect(await exists(f.home,),).toBe(true,);
      },
    },),
    it({
      name: 'installSettings preserves unrelated JSON and formatting, de-duplicates owned entries, and rollback restores the exact prior file',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const beforeSettings = [
          '{',
          '    "defaultProvider": "custom",',
          '    "nested": { "keep": [1, 2, 3] },',
          `    "packages": [\n        "npm:other",\n        ${JSON.stringify(f.packageDirectory,)},\n        ${JSON.stringify(relative(f.agentDirectory, f.packageDirectory),)}\n    ],`,
          '    "theme": "dark"',
          '}',
        ].join('\n',);
        await writeFile(settingsPath, beforeSettings, { encoding: 'utf8', mode: 0o640, },);
        await chmod(settingsPath, 0o640,);
        const processesDir = join(f.agentDirectory, 'extensions',);
        await mkdir(processesDir, { recursive: true, },);
        const processesPath = join(processesDir, 'processes.json',);
        const beforeProcesses = '{\n  "follow": { "enabledByDefault": true },\n  "execution": { "shellPath": "/usr/bin/bash", "extra": 7 }\n}';
        await writeFile(processesPath, beforeProcesses, { encoding: 'utf8', mode: 0o644, },);
        await chmod(processesPath, 0o644,);

        await installSettings(f.options,);
        const afterSettingsText = await readFile(settingsPath, 'utf8',);
        const afterSettings = parseJsonObject(afterSettingsText,) as SettingsDocument;
        expect(afterSettings.defaultProvider,).toBe('custom',);
        expect(afterSettings.nested,).toEqual({ keep: [1, 2, 3], },);
        expect(afterSettings.theme,).toBe('dark',);
        expect(afterSettings.packages,).toEqual(['npm:other', f.packageDirectory,],);
        expect(afterSettingsText.startsWith('{\n    "defaultProvider"',),).toBe(true,);
        expect(afterSettingsText.endsWith('}',),).toBe(true,);
        const afterProcesses = (await readJsonObject(processesPath,)) as ProcessesDocument;
        expect(afterProcesses,).toEqual({
          follow: { enabledByDefault: true, },
          execution: { shellPath: f.processShellPath, extra: 7, },
        },);
        expect((await stat(processesPath,)).mode & 0o777,).toBe(0o644,);

        await rollbackSettings(f.options,);
        expect(await readFile(settingsPath, 'utf8',),).toBe(beforeSettings,);
        expect((await stat(settingsPath,)).mode & 0o777,).toBe(0o640,);
        expect(await readFile(processesPath, 'utf8',),).toBe(beforeProcesses,);
        expect((await stat(processesPath,)).mode & 0o777,).toBe(0o644,);
      },
    },),
    it({
      name: 'installSettings preserves CRLF, byte-order mark, and trailing newline style',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const before = '\uFEFF{\r\n\t"theme": "dark",\r\n\t"packages": ["npm:other"]\r\n}\r\n';
        await writeFile(settingsPath, before, 'utf8',);
        await installSettings(f.options,);
        const after = await readFile(settingsPath, 'utf8',);
        expect(after.startsWith('\uFEFF',),).toBe(true,);
        expect(after.includes('\r\n\t"packages"',),).toBe(true,);
        expect(after.endsWith('\r\n',),).toBe(true,);
        const afterBody = parseJsonObject(after.slice(1,),) as SettingsDocument;
        expect(afterBody.packages,).toEqual(['npm:other', f.packageDirectory,],);
        await rollbackSettings(f.options,);
        expect(await readFile(settingsPath, 'utf8',),).toBe(before,);
      },
    },),
    it({
      name: 'installSettings and rollbackSettings leave a user bin/pi and bin directory untouched even for foreign content',
      fn: async () => {
        const f = await fixture();
        const bin = join(f.agentDirectory, 'bin',);
        await mkdir(bin, { recursive: true, },);
        const linkPath = join(bin, 'pi',);
        await symlink('/usr/bin/true', linkPath,);
        const foreignSibling = join(bin, 'foreign-tool',);
        const foreignText = unrelatedContent('user bin sibling',);
        await writeFile(foreignSibling, foreignText, { encoding: 'utf8', mode: 0o751, },);
        await chmod(foreignSibling, 0o751,);
        await chmod(bin, 0o750,);
        const beforeEntries = (await readdir(bin,)).toSorted();
        const beforeBinInfo = await stat(bin,);
        await installSettings(f.options,);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(true,);
        expect((await readdir(bin,)).toSorted(),).toEqual(beforeEntries,);
        expect(await readlink(linkPath,),).toBe('/usr/bin/true',);
        expect(await readText(foreignSibling,),).toBe(foreignText,);
        expect((await stat(foreignSibling,)).mode & 0o777,).toBe(0o751,);
        const afterInstallBinInfo = await stat(bin,);
        expect(afterInstallBinInfo.ino,).toBe(beforeBinInfo.ino,);
        expect(afterInstallBinInfo.mode,).toBe(beforeBinInfo.mode,);
        expect(afterInstallBinInfo.mtimeMs,).toBe(beforeBinInfo.mtimeMs,);
        await rollbackSettings(f.options,);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(false,);
        expect((await readdir(bin,)).toSorted(),).toEqual(beforeEntries,);
        expect(await readlink(linkPath,),).toBe('/usr/bin/true',);
        expect(await readText(foreignSibling,),).toBe(foreignText,);
        expect((await stat(foreignSibling,)).mode & 0o777,).toBe(0o751,);
        const afterRollbackBinInfo = await stat(bin,);
        expect(afterRollbackBinInfo.ino,).toBe(beforeBinInfo.ino,);
        expect(afterRollbackBinInfo.mode,).toBe(beforeBinInfo.mode,);
        expect(afterRollbackBinInfo.mtimeMs,).toBe(beforeBinInfo.mtimeMs,);

        const f2 = await fixture();
        const bin2 = join(f2.agentDirectory, 'bin',);
        await mkdir(bin2, { recursive: true, },);
        const piFile = join(bin2, 'pi',);
        const piContent = unrelatedContent('user pi executable',);
        await writeFile(piFile, piContent, { encoding: 'utf8', mode: 0o700, },);
        await chmod(piFile, 0o700,);
        const beforeFileInfo = await stat(piFile,);
        const beforeBin2Info = await stat(bin2,);
        await installSettings(f2.options,);
        await rollbackSettings(f2.options,);
        expect(await readText(piFile,),).toBe(piContent,);
        const afterFileInfo = await stat(piFile,);
        expect(afterFileInfo.ino,).toBe(beforeFileInfo.ino,);
        expect(afterFileInfo.mode & 0o777,).toBe(0o700,);
        expect(afterFileInfo.mtimeMs,).toBe(beforeFileInfo.mtimeMs,);
        const afterBin2Info = await stat(bin2,);
        expect(afterBin2Info.ino,).toBe(beforeBin2Info.ino,);
        expect(afterBin2Info.mode,).toBe(beforeBin2Info.mode,);
        expect(afterBin2Info.mtimeMs,).toBe(beforeBin2Info.mtimeMs,);
      },
    },),
    it({
      name: 'installSettings rejects invalid JSON without raw JSON text in the error and writes nothing',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const secretText = 'SUPER_SECRET_SETTINGS_VALUE';
        const broken = `{ "secret": "${secretText}", broken`;
        await writeFile(settingsPath, broken, 'utf8',);
        const error = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(error.message,).toContain('is not valid JSON',);
        expect(error.message,).not.toContain(secretText,);
        expect(await readFile(settingsPath, 'utf8',),).toBe(broken,);
        expect(await existsIn(f.agentDirectory, 'extensions',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);
      },
    },),
    it({
      name: 'installSettings validates shapes and artifacts before mutation',
      fn: async () => {
        const f = await fixture();
        await writeFile(join(f.agentDirectory, 'settings.json',), '{"packages":"not an array"}\n', 'utf8',);
        const shapeError = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(shapeError.message,).toContain('not an array',);

        const f2 = await fixture();
        const missing = join(f2.packageDirectory, 'bin', 'missing',);
        const artifactError = await failureOf(function run2() {
          return installSettings({ ...f2.options, processShellPath: missing, },);
        },);
        expect(artifactError.message,).toContain('does not exist',);

        const f3 = await fixture();
        await chmod(f3.processShellPath, 0o644,);
        const executableError = await failureOf(function run3() {
          return installSettings(f3.options,);
        },);
        expect(executableError.message,).toContain('not executable',);

        const f4 = await fixture();
        const missingPackage = join(f4.home, 'missing-package',);
        const packageError = await failureOf(function runPackage() {
          return installSettings({ ...f4.options, packageDirectory: missingPackage, },);
        },);
        expect(packageError.message,).toContain('does not exist',);

        const relativeAgentError = await failureOf(function runRelativeAgent() {
          return installSettings({ ...f4.options, agentDirectory: 'relative/agent', },);
        },);
        expect(relativeAgentError.message,).toContain('agentDirectory path must be absolute',);
        const relativePackageError = await failureOf(function runRelativePackage() {
          return installSettings({ ...f4.options, packageDirectory: 'relative/package', },);
        },);
        expect(relativePackageError.message,).toContain('packageDirectory path must be absolute',);
        const relativeShellError = await failureOf(function runRelativeShell() {
          return installSettings({ ...f4.options, processShellPath: 'relative/shell', },);
        },);
        expect(relativeShellError.message,).toContain('processShellPath path must be absolute',);
        expect(await existsIn(f4.agentDirectory, 'settings.json',),).toBe(false,);
        expect(await existsIn(f4.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);
      },
    },),
    it({
      name: 'installSettings is idempotent and keeps the original rollback evidence',
      fn: async () => {
        const f = await fixture();
        await writeFile(join(f.agentDirectory, 'settings.json',), '{"theme":"dark"}\n', 'utf8',);
        await installSettings(f.options,);
        const settingsBefore = await readFile(join(f.agentDirectory, 'settings.json',), 'utf8',);
        const processesBefore = await readFile(join(f.agentDirectory, 'extensions', 'processes.json',), 'utf8',);
        const settingsInfoBefore = await stat(join(f.agentDirectory, 'settings.json',),);
        const evidenceBefore = await readFile(join(f.agentDirectory, '.pi-resource-limit-install', 'transaction.json',), 'utf8',);
        await installSettings(f.options,);
        expect(await readFile(join(f.agentDirectory, 'settings.json',), 'utf8',),).toBe(settingsBefore,);
        expect(await readFile(join(f.agentDirectory, 'extensions', 'processes.json',), 'utf8',),).toBe(processesBefore,);
        expect((await stat(join(f.agentDirectory, 'settings.json',),)).ino,).toBe(settingsInfoBefore.ino,);
        expect(await readFile(join(f.agentDirectory, '.pi-resource-limit-install', 'transaction.json',), 'utf8',),).toBe(evidenceBefore,);
        await rollbackSettings(f.options,);
        expect(await readFile(join(f.agentDirectory, 'settings.json',), 'utf8',),).toBe('{"theme":"dark"}\n',);
        expect(await existsIn(f.agentDirectory, 'extensions',),).toBe(false,);
      },
    },),
    it({
      name: 'installSettings rolls back all target changes when activation fails after earlier writes',
      fn: async () => {
        const f = await fixture();
        await writeFile(join(f.agentDirectory, 'settings.json',), '{"theme":"dark"}\n', 'utf8',);
        const extensionsDirectory = join(f.agentDirectory, 'extensions',);
        await mkdir(extensionsDirectory, { recursive: true, },);
        await chmod(extensionsDirectory, 0o500,);
        const error = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(error.message,).toContain('could not be written',);
        expect(await readFile(join(f.agentDirectory, 'settings.json',), 'utf8',),).toBe('{"theme":"dark"}\n',);
        expect(await existsIn(f.agentDirectory, 'extensions/processes.json',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, 'bin',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);
        await chmod(extensionsDirectory, 0o700,);
      },
    },),
    it({
      name: 'installSettings completes after an interrupted activation and a repeated rollback is a no-op',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const beforeSettings = '{"packages":["npm:other"],"theme":"dark"}\n';
        await writeFile(settingsPath, beforeSettings, 'utf8',);
        const processesDir = join(f.agentDirectory, 'extensions',);
        await mkdir(processesDir, { recursive: true, },);
        const processesPath = join(processesDir, 'processes.json',);
        const beforeProcesses = '{"execution":{"shellPath":"/usr/bin/bash"}}\n';
        await writeFile(processesPath, beforeProcesses, 'utf8',);
        await installSettings(f.options,);
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleProcesses = join(processesDir, '.processes.json.pi-resource-limit.tmp',);
        const staleState = join(f.agentDirectory, '.pi-resource-limit-install', '.transaction.json.pi-resource-limit.tmp',);
        const settingsSibling = unrelatedContent('interrupted settings sibling',);
        const processesSibling = unrelatedContent('interrupted processes sibling',);
        const stateSibling = unrelatedContent('interrupted rollback sibling',);
        await writeFile(staleSettings, settingsSibling, 'utf8',);
        await writeFile(staleProcesses, processesSibling, 'utf8',);
        await writeFile(staleState, stateSibling, 'utf8',);
        // Simulate an interruption after settings was written but before processes were applied.
        await writeFile(processesPath, beforeProcesses, 'utf8',);
        const evidenceText = await readFile(join(f.agentDirectory, '.pi-resource-limit-install', 'transaction.json',), 'utf8',);
        const evidence = parseJsonObject(evidenceText,) as TransactionEvidence;
        expect(evidence.settings.before.text,).toBe(beforeSettings,);

        await installSettings(f.options,);
        const completedProcesses = (await readJsonObject(processesPath,)) as ProcessesDocument;
        expect(completedProcesses.execution.shellPath,).toBe(f.processShellPath,);
        expect(await readText(staleSettings,),).toBe(settingsSibling,);
        expect(await readText(staleProcesses,),).toBe(processesSibling,);
        expect(await readText(staleState,),).toBe(stateSibling,);
        expect(await existsIn(f.agentDirectory, 'bin',),).toBe(false,);
        await rollbackSettings(f.options,);
        expect(await readFile(settingsPath, 'utf8',),).toBe(beforeSettings,);
        expect(await readFile(processesPath, 'utf8',),).toBe(beforeProcesses,);
        expect(await readText(staleSettings,),).toBe(settingsSibling,);
        expect(await readText(staleProcesses,),).toBe(processesSibling,);
        expect(await readText(staleState,),).toBe(stateSibling,);
        await rollbackSettings(f.options,);
        expect(await readFile(settingsPath, 'utf8',),).toBe(beforeSettings,);
      },
    },),
    it({
      name: 'rollbackSettings preserves unrelated edits made after activation while removing only owned values',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        await writeFile(settingsPath, '{\n  "packages": ["npm:other"]\n}\n', 'utf8',);
        const processesPath = join(f.agentDirectory, 'extensions', 'processes.json',);
        await mkdir(join(f.agentDirectory, 'extensions',), { recursive: true, },);
        await writeFile(processesPath, '{\n  "execution": { "shellPath": "/usr/bin/bash" }\n}\n', 'utf8',);
        await installSettings(f.options,);
        const editedSettings = (await readJsonObject(settingsPath,)) as SettingsDocument;
        editedSettings.packages.push('npm:added-later',);
        editedSettings.theme = 'light';
        await writeFile(settingsPath, `${JSON.stringify(editedSettings, null, 2)}\n`, 'utf8',);
        const editedProcesses = (await readJsonObject(processesPath,)) as ProcessesDocument;
        editedProcesses.follow = { enabledByDefault: true, };
        await writeFile(processesPath, `${JSON.stringify(editedProcesses, null, 2)}\n`, 'utf8',);
        await rollbackSettings(f.options,);
        const settings = (await readJsonObject(settingsPath,)) as SettingsDocument;
        expect(settings.packages,).toEqual(['npm:other', 'npm:added-later',],);
        expect(settings.theme,).toBe('light',);
        const processes = (await readJsonObject(processesPath,)) as ProcessesDocument;
        expect(processes.execution.shellPath,).toBe('/usr/bin/bash',);
        expect(processes.follow,).toEqual({ enabledByDefault: true, },);
      },
    },),
    it({
      name: 'installSettings supports an absent agent directory and rollback removes only directories it created',
      fn: async () => {
        const f = await fixture();
        await rm(f.agentDirectory, { recursive: true, },);
        await installSettings(f.options,);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(true,);
        expect(await existsIn(f.agentDirectory, 'bin',),).toBe(false,);
        await rollbackSettings(f.options,);
        expect(await exists(f.agentDirectory,),).toBe(false,);
        expect((await readdir(join(f.home, '.pi',),)).length,).toBe(0,);
      },
    },),
    it({
      name: 'installSettings and rollbackSettings preserve unrelated stale-looking temporary siblings',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        await writeFile(settingsPath, '{"theme":"dark"}\n', 'utf8',);
        const extensionsDir = join(f.agentDirectory, 'extensions',);
        await mkdir(extensionsDir, { recursive: true, },);
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleProcesses = join(extensionsDir, '.processes.json.pi-resource-limit.tmp',);
        const unrelatedNote = join(f.agentDirectory, 'user-note.txt',);
        const settingsContent = unrelatedContent('settings sibling',);
        const processesContent = unrelatedContent('processes sibling',);
        const noteContent = unrelatedContent('agent note',);
        await writeFile(staleSettings, settingsContent, 'utf8',);
        await writeFile(staleProcesses, processesContent, 'utf8',);
        await writeFile(unrelatedNote, noteContent, 'utf8',);

        await installSettings(f.options,);
        expect(await readText(staleSettings,),).toBe(settingsContent,);
        expect(await readText(staleProcesses,),).toBe(processesContent,);
        expect(await readText(unrelatedNote,),).toBe(noteContent,);

        const stateDir = join(f.agentDirectory, '.pi-resource-limit-install',);
        const staleState = join(stateDir, '.transaction.json.pi-resource-limit.tmp',);
        const stateContent = unrelatedContent('rollback sibling',);
        await writeFile(staleState, stateContent, 'utf8',);
        await rollbackSettings(f.options,);
        expect(await readText(staleSettings,),).toBe(settingsContent,);
        expect(await readText(staleProcesses,),).toBe(processesContent,);
        expect(await readText(unrelatedNote,),).toBe(noteContent,);
        expect(await readText(staleState,),).toBe(stateContent,);
        expect(await existsIn(stateDir, 'transaction.json',),).toBe(false,);
      },
    },),
    it({
      name: 'installSettings failed activation preserves unrelated stale-looking siblings and restores targets',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        await writeFile(settingsPath, '{"theme":"dark"}\n', 'utf8',);
        const extensionsDir = join(f.agentDirectory, 'extensions',);
        await mkdir(extensionsDir, { recursive: true, },);
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleProcesses = join(extensionsDir, '.processes.json.pi-resource-limit.tmp',);
        const settingsContent = unrelatedContent('failed settings sibling',);
        const processesContent = unrelatedContent('failed processes sibling',);
        await writeFile(staleSettings, settingsContent, 'utf8',);
        await writeFile(staleProcesses, processesContent, 'utf8',);
        await chmod(extensionsDir, 0o500,);
        const error = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(error.message,).toContain('could not be written',);
        expect(await readText(settingsPath,),).toBe('{"theme":"dark"}\n',);
        expect(await readText(staleSettings,),).toBe(settingsContent,);
        expect(await readText(staleProcesses,),).toBe(processesContent,);
        expect(await existsIn(f.agentDirectory, 'bin',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);
        await chmod(extensionsDir, 0o700,);
      },
    },),
    it({
      name: 'installSettings refuses a foreign transaction lock without deleting it and succeeds after removal',
      fn: async () => {
        const f = await fixture();
        const lockPath = lockPathOf(f,);
        const foreignContent = unrelatedContent('foreign lock',);
        await writeFile(lockPath, foreignContent, 'utf8',);
        const error = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(error.message,).toContain('not a record this package wrote',);
        expect(await readText(lockPath,),).toBe(foreignContent,);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);
        await rm(lockPath,);
        await installSettings(f.options,);
        expect(await exists(lockPath,),).toBe(false,);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(true,);
      },
    },),
    it({
      name: 'installSettings reclaims a transaction lock whose recorded process is gone',
      fn: async () => {
        const f = await fixture();
        const deadPidText = execFileSync(
          process.execPath,
          ['-e', 'process.stdout.write(String(process.pid))',],
          { encoding: 'utf8', },
        );
        const deadPid = Number(deadPidText.trim(),);
        const lockPath = lockPathOf(f,);
        await writeFile(
          lockPath,
          `${JSON.stringify({ format: 'pi-resource-limit-install-lock/1', pid: deadPid, nonce: 'dead-holder', })}\n`,
          'utf8',
        );
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleContent = unrelatedContent('stale lock sibling',);
        await writeFile(staleSettings, staleContent, 'utf8',);
        await installSettings(f.options,);
        expect(await exists(lockPath,),).toBe(false,);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(true,);
        expect(await readText(staleSettings,),).toBe(staleContent,);
      },
    },),
    it({
      name: 'concurrent installs for two packages serialize and refuse the later installation',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const beforeSettings = '{"theme":"dark"}\n';
        await writeFile(settingsPath, beforeSettings, 'utf8',);
        const secondPackage = join(f.home, 'second-package',);
        const secondShell = join(secondPackage, 'bin', 'pi-resource-process-shell',);
        await mkdir(join(secondPackage, 'bin',), { recursive: true, },);
        await writeFile(secondShell, '#!/bin/sh\n', { mode: 0o755, },);
        await chmod(secondShell, 0o755,);
        const secondOptions: SettingsInstallOptions = {
          agentDirectory: f.agentDirectory,
          packageDirectory: secondPackage,
          processShellPath: secondShell,
        };
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleContent = unrelatedContent('concurrent sibling',);
        const lockPath = lockPathOf(f,);
        await writeFile(staleSettings, staleContent, 'utf8',);
        const results = await Promise.allSettled([
          installSettings(f.options,),
          installSettings(secondOptions,),
        ],);
        const fulfilled = results.filter(function isFulfilled(result,) {
          return result.status === 'fulfilled';
        },);
        const rejected = results.filter(function isRejected(result,) {
          return result.status === 'rejected';
        },);
        expect(fulfilled,).toHaveLength(1,);
        expect(rejected,).toHaveLength(1,);
        const firstWon = results[0]?.status === 'fulfilled';
        const winnerOptions = firstWon ? f.options : secondOptions;
        const failed = firstWon ? results[1] : results[0];
        const reason: unknown = failed?.status === 'rejected'
          ? failed.reason
          : new Error('expected a rejection',);
        if (Error.isError(reason,)) {
          expect(reason.message,).toContain('different installation',);
        }
        else {
          throw new Error('expected a rejection error', { cause: reason, },);
        }
        const settings = (await readJsonObject(settingsPath,)) as SettingsDocument;
        expect(settings.packages,).toEqual([winnerOptions.packageDirectory,],);
        const processes = (await readJsonObject(join(f.agentDirectory, 'extensions', 'processes.json',),)) as ProcessesDocument;
        expect(processes.execution.shellPath,).toBe(winnerOptions.processShellPath,);
        expect(await readText(staleSettings,),).toBe(staleContent,);
        expect(await exists(lockPath,),).toBe(false,);
        expect(await existsIn(f.agentDirectory, 'bin',),).toBe(false,);
        await rollbackSettings(winnerOptions,);
        expect(await readText(settingsPath,),).toBe(beforeSettings,);
        expect(await existsIn(f.agentDirectory, 'extensions',),).toBe(false,);
      },
    },),
    it({
      name: 'concurrent install and rollback leave one coherent final state',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const processesPath = join(f.agentDirectory, 'extensions', 'processes.json',);
        const stateFile = join(f.agentDirectory, '.pi-resource-limit-install', 'transaction.json',);
        const lockPath = lockPathOf(f,);
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleContent = unrelatedContent('rollback race sibling',);
        await writeFile(staleSettings, staleContent, 'utf8',);
        await installSettings(f.options,);
        await Promise.all([
          installSettings(f.options,),
          rollbackSettings(f.options,),
        ],);
        const settingsExists = await exists(settingsPath,);
        expect(await exists(processesPath,),).toBe(settingsExists,);
        expect(await exists(stateFile,),).toBe(settingsExists,);
        expect(await exists(lockPath,),).toBe(false,);
        expect(await readText(staleSettings,),).toBe(staleContent,);
        expect(await existsIn(f.agentDirectory, 'bin',),).toBe(false,);
      },
    },),
    it({
      name: 'installSettings replaces a relative owned package entry and process config with a nested object form',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const rel = relative(f.agentDirectory, f.packageDirectory,);
        await writeFile(settingsPath, `${JSON.stringify({
          packages: [
            { source: rel, autoload: false, },
            'npm:other',
          ],
          extra: { deep: true, },
        }, null, 2)}\n`, 'utf8',);
        const processesPath = join(f.agentDirectory, 'extensions', 'processes.json',);
        await mkdir(join(f.agentDirectory, 'extensions',), { recursive: true, },);
        const beforeProcesses = `${JSON.stringify({
          execution: {
            shellPath: '/usr/bin/bash',
            nested: { keep: true, },
          },
        }, null, 2)}\n`;
        await writeFile(processesPath, beforeProcesses, 'utf8',);
        await installSettings(f.options,);
        const settings = (await readJsonObject(settingsPath,)) as SettingsDocument;
        expect(settings.packages,).toEqual(['npm:other', f.packageDirectory,],);
        expect(settings.extra,).toEqual({ deep: true, },);
        const processes = (await readJsonObject(processesPath,)) as ProcessesDocument;
        expect(processes.execution.shellPath,).toBe(f.processShellPath,);
        expect(processes.execution.nested,).toEqual({ keep: true, },);
        await rollbackSettings(f.options,);
        const restored = (await readJsonObject(settingsPath,)) as SettingsDocument;
        expect(restored.packages,).toEqual([{ source: rel, autoload: false, }, 'npm:other',],);
        expect(await readFile(processesPath, 'utf8',),).toBe(beforeProcesses,);
      },
    },),
    it({
      name: 'installSettings refuses a non-object processes execution value without mutation',
      fn: async () => {
        const f = await fixture();
        const processesDir = join(f.agentDirectory, 'extensions',);
        await mkdir(processesDir, { recursive: true, },);
        const processesPath = join(processesDir, 'processes.json',);
        await writeFile(processesPath, '{"execution":"bad"}\n', 'utf8',);
        const error = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(error.message,).toContain('execution value that is not an object',);
        expect(await readFile(processesPath, 'utf8',),).toBe('{"execution":"bad"}\n',);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);
      },
    },),
    it({
      name: 'rollbackSettings refuses evidence belonging to another installation and leaves targets unchanged',
      fn: async () => {
        const f = await fixture();
        await installSettings(f.options,);
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const afterInstall = await readFile(settingsPath, 'utf8',);
        const error = await failureOf(function run() {
          return rollbackSettings({ ...f.options, packageDirectory: join(f.home, 'other-package',), },);
        },);
        expect(error.message,).toContain('different installation',);
        expect(await readFile(settingsPath, 'utf8',),).toBe(afterInstall,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install/transaction.json',),).toBe(true,);
      },
    },),
    it({
      name: 'rollbackSettings discards an empty private directory with no record and does nothing when nothing exists',
      fn: async () => {
        const f = await fixture();
        await rollbackSettings(f.options,);
        expect(await exists(f.agentDirectory,),).toBe(true,);
        const stateDir = join(f.agentDirectory, '.pi-resource-limit-install',);
        await mkdir(stateDir, { recursive: true, },);
        await rollbackSettings(f.options,);
        expect(await exists(stateDir,),).toBe(false,);
      },
    },),
    it({
      name: 'rollbackSettings preserves an unrelated stale-looking sibling inside a private directory with no record',
      fn: async () => {
        const f = await fixture();
        const stateDir = join(f.agentDirectory, '.pi-resource-limit-install',);
        const staleState = join(stateDir, '.transaction.json.pi-resource-limit.tmp',);
        const staleContent = unrelatedContent('rollback directory sibling',);
        await mkdir(stateDir, { recursive: true, },);
        await writeFile(staleState, staleContent, 'utf8',);
        await rollbackSettings(f.options,);
        expect(await readText(staleState,),).toBe(staleContent,);
        expect(await existsIn(stateDir, 'transaction.json',),).toBe(false,);
      },
    },),
  ],
},);
