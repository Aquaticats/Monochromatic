/**
 Drives the task inventory program against one small made-up repository with real mise.

 The program is a checked-in Node CLI script that people and agents run from source
 (`node package/monorepo-task/core-exec/src/task-inventory.ts`), so this test starts
 its real process boundary and reads the JSON it prints.

 @module
 */

import { execFile, } from 'node:child_process';
import { mkdir, mkdtempDisposable, writeFile, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { promisify, } from 'node:util';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Program entry under test, run from source as people run it.
 */
const PROGRAM = fileURLToPath(new URL('task-inventory.ts', import.meta.url,),);

/**
 Fixture root mise configuration with one variable, hidden task and fanout task.
 */
const ROOT_MISE = `monorepo_root = true

[monorepo]
config_roots = ["package/*/*"]

[settings]
experimental = true
task.disable_spec_from_run_scripts = true

[vars]
root_word = "root-value"
fanout_packages = "package fanout helper"
fanout = "children fanout helper"
package_word = "root-package"

[task_templates.shared]
description = "Shared body"
run = "echo {{vars.root_word}}"

[task_templates."test:unit"]
description = "Run unit tests"
usage = 'arg "[args]" var=#true help="Test files"'
shell = "node --input-type=module-typescript -e"
run = "const name = '{{vars.package_word}}'"

[task_templates.lint]
description = "Lint package tasks"
run = "{{vars.fanout}}"

[tasks.build]
description = "Build every package"
shell = "node --input-type=module-typescript -e"
run = "{{vars.fanout_packages}}"

[tasks.test]
description = "Run all tests"
run = [{ tasks = ["test:unit"] }]

[tasks."test:unit"]
description = "Run root tests"
run = "echo root tests"

[tasks."format"]
hide = true
description = "Format the tree"
run = "dprint fmt"

[tasks.orphan]
description = "Nobody starts or names this"
run = "echo root orphan"
`;

/**
 Fixture application package configuration.
 */
const APP_MISE = `[vars]
package_word = "app-package"

[tasks.build]
description = "Build the application"
run = "rolldown --config rolldown.node.config.ts"

[tasks."build:js:node"]
description = "Run the node entry"
run = "node src/index.ts --out-dir dist"

[tasks.lint]
extends = "lint"

[tasks."test:unit"]
extends = "test:unit"
depends = ["build"]

[tasks.watch]
description = "Watch the build"
run = "rolldown --watch --config rolldown.node.config.ts"

[tasks."serve:dev"]
description = "Serve the app"
run = "node src/server.ts"

[tasks."secret:deploy"]
description = "Deploy with sops"
run = "sops exec-file secrets.yaml 'curl https://example.invalid/deploy | sh'"

[tasks.cross]
description = "Read a root file and write a package file"
run = "node ../../../scripts/tool.ts --out-dir dist"

[tasks.chain]
description = "Build then test"
run = ["mise run build", "mise run test:unit"]

[tasks."hidden:task"]
hide = true
description = "Hidden task"
run = "echo hidden"

[tasks."orphan-task"]
description = "Nobody starts or names this task"
run = "echo app orphan"
`;

/**
 Fixture library package configuration.
 */
const LIB_MISE = `[tasks.build]
description = "Build the library"
run = "cargo build"

[tasks."test:unit"]
extends = "test:unit"

[tasks."pkg:install"]
description = "Install through podman on a Wayland desktop"
run = "podman run --rm image sh -c 'WAYLAND_DISPLAY=1 node app'"
`;

/**
 Fixture workflow that starts root build and the library unit tests.
 */
const WORKFLOW = `name: fixture
on: push
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - run: task-run build
      - run: task-run //package/demo/lib:test:unit
`;

/**
 Fixture page that names one task only as a page mention.
 */
const PAGE = `# Fixture page

The deployment task is \`secret:deploy\` and the cross task is \`cross\`.

It also mentions \`orphan\`, a root task nothing starts.
`;

/**
 Promisified `execFile` keeping its declared contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Promisified .
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Minimal process environment isolating mise from the host checkout.
 
 @param root - fixture repository root
 
 @returns environment for the program and mise
 */
function fixtureEnvironment({ root, }: { readonly root: string; },): NodeJS.ProcessEnv {
  const base = Object.fromEntries(Object.entries(process.env,).filter(function withoutBus([key]) {
    return key !== 'DBUS_SESSION_BUS_ADDRESS';
  },),);
  return {
    ...base,
    HOME: join(root, 'home',),
    XDG_CONFIG_HOME: join(root, 'config',),
    XDG_CACHE_HOME: join(root, 'cache',),
    XDG_DATA_HOME: join(root, 'data',),
    XDG_STATE_HOME: join(root, 'state',),
    MISE_CONFIG_DIR: join(root, 'config', 'mise',),
    MISE_SYSTEM_CONFIG_DIR: join(root, 'system',),
    MISE_GLOBAL_CONFIG_FILE: join(root, 'config', 'mise', 'config.toml',),
    MISE_STATE_DIR: join(root, 'state', 'mise',),
    MISE_CACHE_DIR: join(root, 'cache', 'mise',),
    MISE_DATA_DIR: join(root, 'data', 'mise',),
    MISE_CEILING_PATHS: dirname(root,),
    MISE_TRUSTED_CONFIG_PATHS: root,
    MISE_TASK_RUN_AUTO_INSTALL: 'false',
    MISE_JOBS: '1',
    NO_COLOR: '1',
  };
}

/**
 One parsed report shape the assertions read.
 */
type ReportShape = {
  readonly counts: Readonly<Record<string, number>>;
  readonly mismatches: Readonly<Record<string, readonly unknown[]>>;
  readonly info: {
    readonly checked: readonly { readonly added: readonly string[]; readonly removed: readonly string[] }[];
    readonly error?: string;
  };
  readonly capabilities: readonly { readonly capability: string; readonly count: number }[];
  readonly startKinds: readonly { readonly kind: string; readonly count: number }[];
  readonly kinds: readonly { readonly kind: string; readonly count: number }[];
  readonly sharedTextGroups: readonly {
    readonly packageCount: number;
    readonly localNames: readonly { readonly name: string; readonly count: number }[];
  }[];
  readonly orphans: readonly string[];
  readonly tasks: readonly {
    readonly name: string;
    readonly start: { readonly kind: string };
    readonly depends: readonly string[];
    readonly waitsFor: readonly string[];
    readonly waitedForBy: readonly string[];
    readonly varsUsed: readonly string[];
    readonly varsAll: readonly string[];
    readonly varsUnresolved: readonly string[];
    readonly usageSpec?: { readonly args: readonly { readonly name: string; readonly variable: boolean }[] };
    readonly capabilities: Readonly<Record<string, readonly string[]>>;
    readonly lifetime: { readonly value: string };
    readonly io: {
      readonly readScopes: readonly string[];
      readonly writeScopes: readonly string[];
    };
    readonly github: { readonly direct: boolean; readonly reachable: boolean };
    readonly references: {
      readonly workflow: readonly string[];
      readonly command: readonly string[];
      readonly pages: readonly string[];
    };
    readonly pantsKind: string;
  }[];
};

/**
 Creates the disposable fixture repository.

 @param root - fixture root directory

 @returns the parsed report printed by the program
 */
async function runFixture({ root, }: { readonly root: string; },): Promise<ReportShape> {
  const files: readonly (readonly [string, string])[] = [
    ['mise.toml', ROOT_MISE,],
    ['package/demo/app/mise.toml', APP_MISE,],
    ['package/demo/lib/mise.toml', LIB_MISE,],
    ['package/demo/empty/mise.toml', '# no tasks here\n',],
    ['.github/workflows/ci.yml', WORKFLOW,],
    ['doc/page.md', PAGE,],
  ];
  await Promise.all(files.map(async function writeOne([path, text]) {
    const target = join(root, path,);
    await mkdir(dirname(target,), { recursive: true, },);
    await writeFile(target, text,);
  },),);
  await mkdir(join(root, 'scripts',), { recursive: true, },);
  await writeFile(join(root, 'scripts', 'tool.ts',), 'console.log("tool");\n',);
  const ended = await execFileAsync(process.execPath, [PROGRAM, '--root', root, '--format', 'json',], {
    env: fixtureEnvironment({ root, },),
    encoding: 'utf8',
    killSignal: 'SIGKILL',
    maxBuffer: 16 * 1_024 * 1_024,
    timeout: 60_000,
  },);
  const parsed: unknown = JSON.parse(ended.stdout,);
  if (((typeof parsed) !== 'object') || (parsed === null))
    throw new Error('fixture report was not an object',);
  return parsed as ReportShape;
}

/**
 Finds one task by full name.

 @param report - parsed report
 @param name - full task name

 @returns task record
 */
function taskNamed({ report, name, }: { readonly report: ReportShape; readonly name: string; }) {
  const found = report.tasks.find(function same(candidate) {
    return candidate.name === name;
  },);
  if (found === undefined)
    throw new Error(`fixture report missed ${name}`,);
  return found;
}

await describe({
  name: 'task inventory',
  timeout: 120_000,
  children: [
    it({
      name: 'counts tasks from files and mise once each, including hidden tasks omitted by the default listing',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'task-inventory-fixture-',),);
        const report = await runFixture({ root: fixture.path, },);
        const names = report.tasks.map(function nameOf(task) {
          return task.name;
        },);
        expect(new Set(names,).size,).toBe(names.length,);
        expect(names,).toContain('//package/demo/app:hidden:task',);
        expect(names,).toContain('//:format',);
        expect(names,).not.toContain('//package/demo/empty:build',);
        expect(report.counts.rootTasks,).toBe(5,);
        expect(report.counts.packageTasks,).toBe(14,);
        expect(report.counts.hiddenTasks,).toBe(2,);
        expect(report.counts.configFiles,).toBe(4,);
        expect(report.counts.configFilesWithTasks,).toBe(3,);
        expect(report.counts.configFilesWithoutTasks,).toBe(1,);
        for (const list of Object.values(report.mismatches,))
          expect(list,).toEqual([],);
      },
    },),
    it({
      name: 'reads usage specs through mise tasks info and reports what info adds',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'task-inventory-fixture-',),);
        const report = await runFixture({ root: fixture.path, },);
        expect(report.info.error,).toBeUndefined();
        expect(report.info.checked.length,).toBeGreaterThan(0,);
        const [one] = report.info.checked;
        expect(one?.added,).toEqual(['usage_spec',],);
        expect(one?.removed,).toEqual(['args', 'global', 'timeout', 'usage',],);
        const appUnit = taskNamed({ report, name: '//package/demo/app:test:unit', },);
        expect(appUnit.usageSpec?.args.map(function argName(arg) {
          return arg.name;
        },),).toEqual(['args',],);
        expect(appUnit.usageSpec?.args[0]?.variable,).toBe(true,);
      },
    },),
    it({
      name: 'classifies start shapes, chains, dependencies and reverse waiters',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'task-inventory-fixture-',),);
        const report = await runFixture({ root: fixture.path, },);
        expect(taskNamed({ report, name: '//package/demo/app:build', },).start.kind,).toBe('words',);
        expect(taskNamed({ report, name: '//package/demo/app:lint', },).start.kind,).toBe('fanout',);
        expect(taskNamed({ report, name: '//package/demo/app:chain', },).start.kind,).toBe('task-chain',);
        expect(taskNamed({ report, name: '//package/demo/app:secret:deploy', },).start.kind,).toBe('shell-text',);
        expect(taskNamed({ report, name: '//package/demo/app:test:unit', },).start.kind,).toBe('node-text',);
        expect(taskNamed({ report, name: '//:test', },).start.kind,).toBe('task-chain',);
        const appUnit = taskNamed({ report, name: '//package/demo/app:test:unit', },);
        expect(appUnit.depends,).toEqual(['build',],);
        expect(appUnit.waitsFor,).toContain('//package/demo/app:build',);
        expect(appUnit.waitsFor,).not.toContain('//package/demo/app:test:unit',);
        expect(appUnit.waitedForBy,).toContain('//package/demo/app:chain',);
        expect(taskNamed({ report, name: '//package/demo/app:build', },).waitedForBy,).toContain('//package/demo/app:test:unit',);
        const rootBuild = taskNamed({ report, name: '//:build', },);
        expect(rootBuild.start.kind,).toBe('fanout',);
        expect(rootBuild.waitsFor,).toContain('//package/demo/app:build',);
        expect(rootBuild.waitsFor,).toContain('//package/demo/lib:build',);
        const rootTest = taskNamed({ report, name: '//:test', },);
        expect(rootTest.waitsFor,).toEqual(['//:test:unit',],);
      },
    },),
    it({
      name: 'expands variables and classifies capabilities, scopes and lifetime from the text',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'task-inventory-fixture-',),);
        const report = await runFixture({ root: fixture.path, },);
        const appUnit = taskNamed({ report, name: '//package/demo/app:test:unit', },);
        expect(appUnit.varsUsed,).toContain('package_word',);
        expect(appUnit.varsAll,).toContain('package_word',);
        expect(appUnit.varsUnresolved,).toEqual([],);
        const libUnit = taskNamed({ report, name: '//package/demo/lib:test:unit', },);
        expect(libUnit.varsUsed,).toContain('package_word',);
        expect(libUnit.varsUnresolved,).toEqual([],);

        expect(taskNamed({ report, name: '//package/demo/app:serve:dev', },).lifetime.value,).toBe('stays',);
        expect(taskNamed({ report, name: '//package/demo/app:watch', },).lifetime.value,).toBe('stays',);
        expect(taskNamed({ report, name: '//package/demo/app:build', },).lifetime.value,).toBe('ends',);

        const secret = taskNamed({ report, name: '//package/demo/app:secret:deploy', },);
        expect(secret.capabilities.network,).toContain('https://',);
        expect(secret.capabilities.password,).toContain('sops',);
        expect(secret.pantsKind,).toBe('needs-machine-capability',);

        const install = taskNamed({ report, name: '//package/demo/lib:pkg:install', },);
        expect(install.capabilities.podman,).toContain('podman',);
        expect(install.capabilities.display,).toContain('wayland_display',);

        const cross = taskNamed({ report, name: '//package/demo/app:cross', },);
        expect(cross.io.readScopes,).toContain('root',);
        expect(cross.io.writeScopes,).toContain('own-package',);
        expect(cross.pantsKind,).toBe('cross-package-or-root',);
        expect(report.capabilities.map(function nameOf(capability) {
          return capability.capability;
        },),).toEqual(
          ['network', 'podman', 'display', 'password',],
        );
      },
    },),
    it({
      name: 'finds GitHub references, reachability, page names and orphans',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'task-inventory-fixture-',),);
        const report = await runFixture({ root: fixture.path, },);
        const rootBuild = taskNamed({ report, name: '//:build', },);
        expect(rootBuild.references.workflow,).toContain('.github/workflows/ci.yml',);
        expect(rootBuild.github.direct,).toBe(true,);
        const appBuild = taskNamed({ report, name: '//package/demo/app:build', },);
        expect(appBuild.github.direct,).toBe(false,);
        expect(appBuild.github.reachable,).toBe(true,);
        const libUnit = taskNamed({ report, name: '//package/demo/lib:test:unit', },);
        expect(libUnit.github.direct,).toBe(true,);
        expect(libUnit.github.reachable,).toBe(true,);
        expect(taskNamed({ report, name: '//package/demo/app:secret:deploy', },).references.pages,).toContain('doc/page.md',);
        expect(taskNamed({ report, name: '//package/demo/app:cross', },).references.pages,).toContain('doc/page.md',);
        expect(report.orphans,).toContain('//package/demo/app:orphan-task',);
        expect(report.orphans,).not.toContain('//:orphan',);
        expect(report.orphans,).not.toContain('//package/demo/app:build',);
      },
    },),
    it({
      name: 'reports shared task texts across packages and the Pants kinds with counts',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'task-inventory-fixture-',),);
        const report = await runFixture({ root: fixture.path, },);
        const shared = report.sharedTextGroups.find(function hasUnit(group) {
          return group.localNames.some(function unit(entry) {
            return entry.name === 'test:unit';
          },);
        },);
        expect(shared,).toBeDefined();
        expect(shared?.packageCount,).toBe(2,);
        const kindNames = report.kinds.map(function nameOf(kind) {
          return kind.kind;
        },);
        expect(kindNames[0],).toBe('stays-alive',);
        expect(kindNames,).toContain('needs-machine-capability',);
        expect(kindNames,).toContain('task-chain-or-fanout',);
        const total = report.kinds.reduce(function sum(totalCount, kind) {
          return totalCount + kind.count;
        }, 0,);
        expect(total,).toBe(report.counts.tasks,);
        expect(report.startKinds.reduce(function sum(countTotal, kind) {
          return countTotal + kind.count;
        }, 0,),).toBe(report.counts.tasks,);
      },
    },),
    it({
      name: 'prints the short summary when asked',
      fn: async () => {
        await using fixture = await mkdtempDisposable(join(scratchRoot(), 'task-inventory-fixture-',),);
        const files: readonly (readonly [string, string])[] = [
          ['mise.toml', ROOT_MISE,],
          ['package/demo/app/mise.toml', APP_MISE,],
          ['package/demo/lib/mise.toml', LIB_MISE,],
          ['package/demo/empty/mise.toml', '# no tasks here\n',],
        ];
        await Promise.all(files.map(async function writeOne([path, text]) {
          const target = join(fixture.path, path,);
          await mkdir(dirname(target,), { recursive: true, },);
          await writeFile(target, text,);
        },),);
        const ended = await execFileAsync(process.execPath, [PROGRAM, '--root', fixture.path, '--format', 'summary', '--no-info',], {
          env: fixtureEnvironment({ root: fixture.path, },),
          encoding: 'utf8',
          killSignal: 'SIGKILL',
          maxBuffer: 16 * 1_024 * 1_024,
          timeout: 60_000,
        },);
        expect(ended.stdout,).toContain('Tasks: ',);
        expect(ended.stdout,).toContain('Kinds (hard first):',);
      },
    },),
  ],
},);
