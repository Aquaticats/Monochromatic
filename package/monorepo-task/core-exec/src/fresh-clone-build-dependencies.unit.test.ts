/**
 Guards the fresh-clone dependency chain of every `build:js` task and the root
 `build` task, and exercises the ensure task in a disposable monorepo.

 Without the ensure dependency a fresh clone reaches `rolldown` or `node` before
 `pnpm install` has created `node_modules`, so the first build fails with a missing
 executable. The guard reads the real root `mise.toml` and every active package
 task file; the fixture runs the real ensure task body against a stand-in `pnpm`.
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  spawnSync,
  type SpawnSyncReturns,
} from 'node:child_process';
import {
  chmodSync,
  existsSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import {
  glob,
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  configurationSpan,
  oneLineVariable,
  variableSection,
} from './build-and-test-fixture-config.ts';
import {
  fixtureEnvironment,
  resolveMise,
} from './build-and-test-fixture.ts';

/**
 Repository root holding root `mise.toml` and active package task files.
 */
const repositoryRoot = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 The task every JS build must depend on before it runs.
 */
const ENSURE_TASK = 'ensure:pnpm-dependencies';

/**
 The dependency spelling that names the root task from root and package files.
 */
const ENSURE_DEPENDENCY = `//:${ENSURE_TASK}`;

/**
 One parsed task table: its name and the lines of its body.
 */
type TaskSection = {
  readonly name: string;
  readonly body: string;
};

/**
 Splits a TOML task file into `[tasks.x]` and `[task_templates.x]` sections.

 @param options - file text and table kind to read

 @returns sections in file order

 @example
 ```ts
 sectionsOf({ text: '[tasks.build]\nrun = "x"\n', table: 'tasks', });
 ```
 */
function sectionsOf({ text, table, }: {
  readonly text: string;
  readonly table: 'tasks' | 'task_templates';
},): readonly TaskSection[] {
  const lines = text.split('\n',);
  const prefix = `[${table}.`;
  const headers: { readonly index: number; readonly name: string; }[] = [];
  for (const [index, line,] of lines.entries()) {
    if ((!line.startsWith(prefix,)) || (!line.endsWith(']',))) continue;
    const inner = line.slice(prefix.length, -1,);
    const quoted = inner.startsWith('"',) && inner.endsWith('"',);
    headers.push({
      index,
      name: quoted ? inner.slice(1, -1,) : inner,
    },);
  }
  return headers.map(function sectionOf(header, position,) {
    const next = headers[position + 1];
    const end = next === undefined ? lines.length : next.index;
    return {
      name: header.name,
      body: lines.slice(header.index + 1, end,).join('\n',),
    };
  },);
}

/**
 Whether a task body names the ensure task in its `depends` array.

 @param body - one task section body

 @returns true when `depends` includes the root ensure task

 @example
 ```ts
 dependsOnEnsure('depends = ["//:ensure:pnpm-dependencies"]'); // true
 ```
 */
function dependsOnEnsure(body: string,): boolean {
  for (const line of body.split('\n',)) {
    const trimmed = line.trimStart();
    if (!trimmed.startsWith('depends',)) continue;
    const opening = trimmed.indexOf('[',);
    const closing = trimmed.lastIndexOf(']',);
    if (opening === (-1)) return false;
    if (closing < opening) return false;
    return trimmed.slice(opening + 1, closing,)
      .split(',',)
      .some(function namesEnsure(entry,) {
        return entry.trim().replaceAll('"', '').replaceAll("'", '',) === ENSURE_DEPENDENCY;
      },);
  }
  return false;
}

/**
 The template name a task body extends, or an empty string when it extends none.

 @param body - one task section body

 @returns template name without its quotes

 @example
 ```ts
 extendsTemplate('extends = "build:js:node"'); // 'build:js:node'
 ```
 */
function extendsTemplate(body: string,): string {
  for (const line of body.split('\n',)) {
    const trimmed = line.trimStart();
    if (!trimmed.startsWith('extends = "',)) continue;
    const opening = trimmed.indexOf('"',);
    const closing = trimmed.lastIndexOf('"',);
    if (opening === (-1)) return '';
    if (closing <= opening) return '';
    return trimmed.slice(opening + 1, closing,);
  }
  return '';
}

/**
 Throws when a child process did not exit cleanly.

 @param options - spawn result and the step name for the message

 @returns nothing

 @throws Error when the child exited non-zero or by a signal

 @example
 ```ts
 assertSucceeded({ result, label: 'first build', });
 ```
 */
function assertSucceeded({ result, label, }: {
  readonly result: SpawnSyncReturns<string>;
  readonly label: string;
},): void {
  if (result.status !== 0) {
    throw new Error(`${label} exited ${String(result.status,)}: ${result.stdout}\n${result.stderr}`,);
  }
}

/**
 The root task templates that carry the dependency for package task files extending them.
 */
const rootBuildTemplates = ['build', 'build:js', 'build:js:browser', 'build:js:client', 'build:js:node',] as const;

/**
 Root `mise.toml` text, read once by the graph checks and fixture builder.
 */
const rootTaskFile = await readFile(join(repositoryRoot, 'mise.toml',), 'utf8',);

/**
 Every active package task file, read once.
 */
const packageTaskFiles: readonly { readonly path: string; readonly text: string; }[] = await Promise.all(
  (await Array.fromAsync(glob('package/*/*/mise.toml', { cwd: repositoryRoot, },),)).map(
    async function readTaskFile(path: string,) {
      return {
        path,
        text: await readFile(join(repositoryRoot, path,), 'utf8',),
      };
    },
  ),
);

/**
 The root task section that must install dependencies when `node_modules` is absent.

 @returns TOML for the ensure task section

 @example
 ```ts
 ensureTaskSection().startsWith('[tasks."ensure:pnpm-dependencies"]');
 ```
 */
function ensureTaskSection(): string {
  const header = `[tasks."${ENSURE_TASK}"]\n`;
  return `${header}${configurationSpan({ start: header, end: '\n[tasks.', },).slice(header.length,)}`;
}

/**
 The task template section carrying one root template.

 @param name - root template name

 @returns TOML for the template section

 @example
 ```ts
 templateSection('build:js:node');
 ```
 */
function templateSection(name: string,): string {
  return configurationSpan({
    start: `[task_templates."${name}"]\n`,
    end: '\n[task_templates.',
  },);
}

await describe({
  name: 'fresh clone build dependencies',
  concurrency: 1,
  timeout: 60_000,
  children: [
    it({
      name: 'declares the ensure task and makes the root build depend on it',
      fn: async () => {
        const rootTasks = sectionsOf({ text: rootTaskFile, table: 'tasks', },);
        const ensure = rootTasks.find((section,) => section.name === ENSURE_TASK,);
        if (ensure === undefined) throw new Error(`missing root task ${ENSURE_TASK}`,);
        expect(ensure.body,).toContain('.modules.yaml',);
        expect(ensure.body,).toContain('pnpm',);
        const build = rootTasks.find((section,) => section.name === 'build',);
        if (build === undefined) throw new Error('missing root build task',);
        expect(dependsOnEnsure(build.body,),).toBe(true,);
      },
    },),
    it({
      name: 'gives every root build template the ensure dependency',
      fn: async () => {
        const templates = sectionsOf({ text: rootTaskFile, table: 'task_templates', },);
        for (const name of rootBuildTemplates) {
          const template = templates.find((section,) => section.name === name,);
          if (template === undefined) throw new Error(`missing root template ${name}`,);
          expect(dependsOnEnsure(template.body,),).toBe(true,);
        }
      },
    },),
    it({
      name: 'makes every active package build:js task reach the ensure dependency',
      fn: async () => {
        const rootTemplates = new Map(sectionsOf({ text: rootTaskFile, table: 'task_templates', },)
          .map((section,) => [section.name, section,] as const,),);
        const missing: string[] = [];
        let checked = 0;
        for (const file of packageTaskFiles) {
          const tasks = sectionsOf({ text: file.text, table: 'tasks', },);
          for (const task of tasks) {
            if (!((task.name === 'build:js') || task.name.startsWith('build:js:',))) continue;
            checked += 1;
            const parentName = extendsTemplate(task.body,);
            const parent = parentName === '' ? undefined : rootTemplates.get(parentName,);
            if (parent !== undefined) {
              const parentDepends = dependsOnEnsure(parent.body,);
              if (parentDepends) continue;
            }
            if (dependsOnEnsure(task.body,)) continue;
            missing.push(`${file.path}: ${task.name}`);
          }
        }
        expect(checked,).toBeGreaterThan(0,);
        expect(missing,).toEqual([],);
      },
    },),
    it({
      name: 'installs dependencies once before building in a disposable fresh monorepo',
      fn: async () => {
        const mise = await resolveMise();
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'fresh-clone-build-',),);
        const root = await realpath(directory.path,);
        const bin = join(root, 'bin',);
        const events = join(root, 'events.txt',);
        const packageRoot = join(root, 'package', 'fixture', 'demo',);
        const environment = fixtureEnvironment({ root, mise, },);
        environment.PATH = `${bin}:${environment.PATH ?? ''}`;
        environment.FRESH_CLONE_EVENTS = events;
        const rootConfigText = `monorepo_root = true
[monorepo]
config_roots = ["package/*/*"]
[settings]
experimental = true
task.disable_spec_from_run_scripts = true
[vars]
${oneLineVariable('forwarded_arguments_marker',)}
${variableSection('refuse_forwarded_words_without_usage',)}
${ensureTaskSection()}
${templateSection('build:js:node',)}
[tasks.build]
depends = ["${ENSURE_DEPENDENCY}"]
run = "node build-step.mjs"
`;
        const packageConfigText = `[tasks."build:js:node"]
extends = "build:js:node"
`;
        await mkdir(bin, { recursive: true, },);
        await mkdir(packageRoot, { recursive: true, },);
        writeFileSync(join(root, 'mise.toml',), rootConfigText,);
        writeFileSync(join(packageRoot, 'mise.toml',), packageConfigText,);
        writeFileSync(
          join(root, 'build-step.mjs',),
          `import { appendFileSync, } from 'node:fs';\nappendFileSync(process.env.FRESH_CLONE_EVENTS, 'build-root\\n');\n`,
        );
        writeFileSync(
          join(packageRoot, 'build-step.mjs',),
          `import { appendFileSync, } from 'node:fs';\nappendFileSync(process.env.FRESH_CLONE_EVENTS, 'build-package\\n');\n`,
        );
        writeFileSync(join(bin, 'pnpm',), `#!/bin/sh
set -eu
echo pnpm >> "${events}"
mkdir -p node_modules
: > node_modules/.modules.yaml
: > node_modules/.pnpm-workspace-state-v1.json
`,);
        chmodSync(join(bin, 'pnpm',), 0o755,);
        const templateText = templateSection('build:js:node',)
          .replace(
          'rolldown --configLoader native --config rolldown.node.config.ts',
          `node ${join(packageRoot, 'build-step.mjs',)}`,
          );
        const rootWithFixtureRun = rootConfigText.replace(templateSection('build:js:node',), templateText,);
        writeFileSync(join(root, 'mise.toml',), rootWithFixtureRun,);
        const first = spawnSync(mise, ['run', 'build',], {
          cwd: root,
          env: environment,
          encoding: 'utf8',
          timeout: 60_000,
        },);
        assertSucceeded({ result: first, label: 'first root build', },);
        const packageBuild = spawnSync(mise, ['run', '//package/fixture/demo:build:js:node',], {
          cwd: root,
          env: environment,
          encoding: 'utf8',
          timeout: 60_000,
        },);
        assertSucceeded({ result: packageBuild, label: 'package build', },);
        const ran = readFileSync(events, 'utf8',).trim().split('\n',);
        expect(ran,).toEqual(['pnpm', 'build-root', 'build-package',],);
        const modulesMarker = join(root, 'node_modules', '.modules.yaml',);
        expect(existsSync(modulesMarker,),).toBe(true,);
        const second = spawnSync(mise, ['run', 'build',], {
          cwd: root,
          env: environment,
          encoding: 'utf8',
          timeout: 60_000,
        },);
        assertSucceeded({ result: second, label: 'second root build', },);
        expect(readFileSync(events, 'utf8',).trim().split('\n',),)
          .toEqual(['pnpm', 'build-root', 'build-package', 'build-root',],);
      },
    },),
  ],
},);
