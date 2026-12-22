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
   Fake built launcher artifact inside the package.
   */
  readonly launcherPath: string;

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
  const launcherPath = join(packageDirectory, 'bin', 'pi',);
  const processShellPath = join(packageDirectory, 'bin', 'pi-resource-process-shell',);
  await mkdir(agentDirectory, { recursive: true, },);
  await mkdir(join(packageDirectory, 'bin',), { recursive: true, },);
  await writeFile(launcherPath, '#!/bin/sh\n', { mode: 0o755, },);
  await writeFile(processShellPath, '#!/bin/sh\n', { mode: 0o755, },);
  await chmod(launcherPath, 0o755,);
  await chmod(processShellPath, 0o755,);
  return {
    home,
    agentDirectory,
    packageDirectory,
    launcherPath,
    processShellPath,
    options: {
      agentDirectory,
      packageDirectory,
      launcherPath,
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
      name: 'installSettings creates settings, processes, launcher, and private evidence from absent targets, and rollback restores absence',
      fn: async () => {
        const f = await fixture();
        await installSettings(f.options,);
        const settings = (await readJsonObject(join(f.agentDirectory, 'settings.json',),)) as SettingsDocument;
        expect(settings,).toEqual({ packages: [f.packageDirectory,], },);
        const processes = (await readJsonObject(join(f.agentDirectory, 'extensions', 'processes.json',),)) as ProcessesDocument;
        expect(processes,).toEqual({ execution: { shellPath: f.processShellPath, }, },);
        expect((await stat(join(f.agentDirectory, 'settings.json',),)).mode & 0o777,).toBe(0o600,);
        expect((await stat(join(f.agentDirectory, 'extensions', 'processes.json',),)).mode & 0o777,).toBe(0o600,);
        const launcherLink = join(f.agentDirectory, 'bin', 'pi',);
        expect(await readlink(launcherLink,),).toBe(f.launcherPath,);
        const stateDir = join(f.agentDirectory, '.pi-resource-limit-install',);
        expect((await stat(stateDir,)).mode & 0o777,).toBe(0o700,);
        expect((await stat(join(stateDir, 'transaction.json',),)).mode & 0o777,).toBe(0o600,);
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
      name: 'installSettings refuses an unrelated launcher symlink and a regular file without touching any target',
      fn: async () => {
        const f = await fixture();
        await mkdir(join(f.agentDirectory, 'bin',), { recursive: true, },);
        const linkPath = join(f.agentDirectory, 'bin', 'pi',);
        await symlink('/usr/bin/true', linkPath,);
        const error = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(error,).toBeInstanceOf(Error,);
        expect(error.message,).toContain('outside this package',);
        expect(await readlink(linkPath,),).toBe('/usr/bin/true',);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, 'extensions',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);

        const f2 = await fixture();
        await mkdir(join(f2.agentDirectory, 'bin',), { recursive: true, },);
        await writeFile(join(f2.agentDirectory, 'bin', 'pi',), 'not a link',);
        const error2 = await failureOf(function run2() {
          return installSettings(f2.options,);
        },);
        expect(error2.message,).toContain('not a symlink',);
        expect(await readFile(join(f2.agentDirectory, 'bin', 'pi',), 'utf8',),).toBe('not a link',);
      },
    },),
    it({
      name: 'installSettings accepts an owned link inside the package and rollback restores its prior target',
      fn: async () => {
        const f = await fixture();
        const oldTarget = join(f.packageDirectory, 'bin', 'old-launcher',);
        await writeFile(oldTarget, '#!/bin/sh\n', { mode: 0o755, },);
        await chmod(oldTarget, 0o755,);
        await mkdir(join(f.agentDirectory, 'bin',), { recursive: true, },);
        const linkPath = join(f.agentDirectory, 'bin', 'pi',);
        await symlink(oldTarget, linkPath,);
        await installSettings(f.options,);
        expect(await readlink(linkPath,),).toBe(f.launcherPath,);
        await rollbackSettings(f.options,);
        expect(await readlink(linkPath,),).toBe(oldTarget,);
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
          return installSettings({ ...f2.options, launcherPath: missing, },);
        },);
        expect(artifactError.message,).toContain('does not exist',);

        const f3 = await fixture();
        await chmod(f3.processShellPath, 0o644,);
        const executableError = await failureOf(function run3() {
          return installSettings(f3.options,);
        },);
        expect(executableError.message,).toContain('not executable',);

        const relativeError = await failureOf(function run4() {
          return installSettings({ ...f3.options, agentDirectory: 'relative/path', },);
        },);
        expect(relativeError.message,).toContain('must be absolute',);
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
        await mkdir(join(f.agentDirectory, 'bin',), { recursive: true, },);
        await chmod(join(f.agentDirectory, 'bin',), 0o500,);
        const error = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(error.message,).toContain('could not be published',);
        expect(await readFile(join(f.agentDirectory, 'settings.json',), 'utf8',),).toBe('{"theme":"dark"}\n',);
        expect(await existsIn(f.agentDirectory, 'extensions',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, 'bin/pi',),).toBe(false,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);
        await chmod(join(f.agentDirectory, 'bin',), 0o700,);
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
        const launcherPath = join(f.agentDirectory, 'bin', 'pi',);
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleProcesses = join(processesDir, '.processes.json.pi-resource-limit.tmp',);
        const staleLauncher = join(f.agentDirectory, 'bin', '.pi.pi-resource-limit.tmp',);
        const staleState = join(f.agentDirectory, '.pi-resource-limit-install', '.transaction.json.pi-resource-limit.tmp',);
        const settingsSibling = unrelatedContent('interrupted settings sibling',);
        const processesSibling = unrelatedContent('interrupted processes sibling',);
        const launcherSibling = unrelatedContent('interrupted launcher sibling',);
        const stateSibling = unrelatedContent('interrupted rollback sibling',);
        await writeFile(staleSettings, settingsSibling, 'utf8',);
        await writeFile(staleProcesses, processesSibling, 'utf8',);
        await writeFile(staleLauncher, launcherSibling, 'utf8',);
        await writeFile(staleState, stateSibling, 'utf8',);
        // Simulate an interruption after settings was written but before processes and link were applied.
        await writeFile(processesPath, beforeProcesses, 'utf8',);
        await rm(launcherPath,);
        const evidenceText = await readFile(join(f.agentDirectory, '.pi-resource-limit-install', 'transaction.json',), 'utf8',);
        const evidence = parseJsonObject(evidenceText,) as TransactionEvidence;
        expect(evidence.settings.before.text,).toBe(beforeSettings,);

        await installSettings(f.options,);
        expect(await readlink(launcherPath,),).toBe(f.launcherPath,);
        const completedProcesses = (await readJsonObject(processesPath,)) as ProcessesDocument;
        expect(completedProcesses.execution.shellPath,).toBe(f.processShellPath,);
        expect(await readText(staleSettings,),).toBe(settingsSibling,);
        expect(await readText(staleProcesses,),).toBe(processesSibling,);
        expect(await readText(staleLauncher,),).toBe(launcherSibling,);
        expect(await readText(staleState,),).toBe(stateSibling,);
        await rollbackSettings(f.options,);
        expect(await readFile(settingsPath, 'utf8',),).toBe(beforeSettings,);
        expect(await readFile(processesPath, 'utf8',),).toBe(beforeProcesses,);
        expect(await exists(launcherPath,),).toBe(false,);
        expect(await readText(staleSettings,),).toBe(settingsSibling,);
        expect(await readText(staleProcesses,),).toBe(processesSibling,);
        expect(await readText(staleLauncher,),).toBe(launcherSibling,);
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
      name: 'rollbackSettings leaves a foreign launcher and target replaced after activation',
      fn: async () => {
        const f = await fixture();
        await installSettings(f.options,);
        const linkPath = join(f.agentDirectory, 'bin', 'pi',);
        await rm(linkPath,);
        await symlink('/usr/bin/true', linkPath,);
        await rollbackSettings(f.options,);
        expect(await readlink(linkPath,),).toBe('/usr/bin/true',);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(false,);
      },
    },),
    it({
      name: 'installSettings supports an absent agent directory and rollback removes only directories it created',
      fn: async () => {
        const f = await fixture();
        await rm(f.agentDirectory, { recursive: true, },);
        await installSettings(f.options,);
        expect(await existsIn(f.agentDirectory, 'settings.json',),).toBe(true,);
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
        const binDir = join(f.agentDirectory, 'bin',);
        await mkdir(extensionsDir, { recursive: true, },);
        await mkdir(binDir, { recursive: true, },);
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleProcesses = join(extensionsDir, '.processes.json.pi-resource-limit.tmp',);
        const staleLauncher = join(binDir, '.pi.pi-resource-limit.tmp',);
        const unrelatedNote = join(f.agentDirectory, 'user-note.txt',);
        const settingsContent = unrelatedContent('settings sibling',);
        const processesContent = unrelatedContent('processes sibling',);
        const launcherContent = unrelatedContent('launcher sibling',);
        const noteContent = unrelatedContent('agent note',);
        await writeFile(staleSettings, settingsContent, 'utf8',);
        await writeFile(staleProcesses, processesContent, 'utf8',);
        await writeFile(staleLauncher, launcherContent, 'utf8',);
        await writeFile(unrelatedNote, noteContent, 'utf8',);

        await installSettings(f.options,);
        expect(await readText(staleSettings,),).toBe(settingsContent,);
        expect(await readText(staleProcesses,),).toBe(processesContent,);
        expect(await readText(staleLauncher,),).toBe(launcherContent,);
        expect(await readText(unrelatedNote,),).toBe(noteContent,);

        const stateDir = join(f.agentDirectory, '.pi-resource-limit-install',);
        const staleState = join(stateDir, '.transaction.json.pi-resource-limit.tmp',);
        const stateContent = unrelatedContent('rollback sibling',);
        await writeFile(staleState, stateContent, 'utf8',);
        await rollbackSettings(f.options,);
        expect(await readText(staleSettings,),).toBe(settingsContent,);
        expect(await readText(staleProcesses,),).toBe(processesContent,);
        expect(await readText(staleLauncher,),).toBe(launcherContent,);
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
        const binDir = join(f.agentDirectory, 'bin',);
        await mkdir(binDir, { recursive: true, },);
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleLauncher = join(binDir, '.pi.pi-resource-limit.tmp',);
        const settingsContent = unrelatedContent('failed settings sibling',);
        const launcherContent = unrelatedContent('failed launcher sibling',);
        await writeFile(staleSettings, settingsContent, 'utf8',);
        await writeFile(staleLauncher, launcherContent, 'utf8',);
        await chmod(binDir, 0o500,);
        const error = await failureOf(function run() {
          return installSettings(f.options,);
        },);
        expect(error.message,).toContain('could not be published',);
        expect(await readText(settingsPath,),).toBe('{"theme":"dark"}\n',);
        expect(await readText(staleSettings,),).toBe(settingsContent,);
        expect(await readText(staleLauncher,),).toBe(launcherContent,);
        expect(await existsIn(f.agentDirectory, '.pi-resource-limit-install',),).toBe(false,);
        await chmod(binDir, 0o700,);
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
      name: 'concurrent installs for two packages serialize and refuse the later unrelated launcher',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        await writeFile(settingsPath, '{"theme":"dark"}\n', 'utf8',);
        const secondPackage = join(f.home, 'second-package',);
        const secondLauncher = join(secondPackage, 'bin', 'pi',);
        const secondShell = join(secondPackage, 'bin', 'pi-resource-process-shell',);
        await mkdir(join(secondPackage, 'bin',), { recursive: true, },);
        await writeFile(secondLauncher, '#!/bin/sh\n', { mode: 0o755, },);
        await writeFile(secondShell, '#!/bin/sh\n', { mode: 0o755, },);
        await chmod(secondLauncher, 0o755,);
        await chmod(secondShell, 0o755,);
        const secondOptions: SettingsInstallOptions = {
          agentDirectory: f.agentDirectory,
          packageDirectory: secondPackage,
          launcherPath: secondLauncher,
          processShellPath: secondShell,
        };
        const staleSettings = join(f.agentDirectory, '.settings.json.pi-resource-limit.tmp',);
        const staleContent = unrelatedContent('concurrent sibling',);
        const launcherLink = join(f.agentDirectory, 'bin', 'pi',);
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
        const winnerPackage = firstWon ? f.packageDirectory : secondPackage;
        const winnerLauncher = firstWon ? f.launcherPath : secondLauncher;
        const failed = firstWon ? results[1] : results[0];
        expect(failed?.status,).toBe('rejected',);
        const reason: unknown = failed?.status === 'rejected'
          ? failed.reason
          : new Error('expected a rejection',);
        if (Error.isError(reason,)) {
          expect(reason.message,).toContain('outside this package',);
        }
        else {
          throw new Error('expected a rejection error', { cause: reason, },);
        }
        const settings = (await readJsonObject(settingsPath,)) as SettingsDocument;
        expect(settings.packages,).toEqual([winnerPackage,],);
        expect(await readlink(launcherLink,),).toBe(winnerLauncher,);
        expect(await readText(staleSettings,),).toBe(staleContent,);
        expect(await exists(lockPath,),).toBe(false,);
        const winnerOptions = firstWon ? f.options : secondOptions;
        await rollbackSettings(winnerOptions,);
        expect(await readText(settingsPath,),).toBe('{"theme":"dark"}\n',);
        expect(await existsIn(f.agentDirectory, 'bin/pi',),).toBe(false,);
      },
    },),
    it({
      name: 'concurrent install and rollback leave one coherent final state',
      fn: async () => {
        const f = await fixture();
        const settingsPath = join(f.agentDirectory, 'settings.json',);
        const launcherLink = join(f.agentDirectory, 'bin', 'pi',);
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
        expect(await exists(launcherLink,),).toBe(settingsExists,);
        expect(await exists(stateFile,),).toBe(settingsExists,);
        expect(await exists(lockPath,),).toBe(false,);
        expect(await readText(staleSettings,),).toBe(staleContent,);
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
