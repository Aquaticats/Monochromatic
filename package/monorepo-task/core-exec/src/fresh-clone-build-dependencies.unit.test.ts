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
import { spawnSync, } from 'node:child_process';
import {
  chmodSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { glob, readFile, } from 'node:fs/promises';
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
},): TaskSection[] {
  const lines = text.split('\n',);
  const prefix = `[${table}.`;
  const sections: TaskSection[] = [];
  let current: { name: string; lines: string[]; } | undefined;
  for (const line of lines) {
    if (line.startsWith(prefix,) && line.endsWith(']',)) {
      if (current !== undefined) sections.push({ name: current.name, body: current.lines.join('\n',), },);
      const inner = line.slice(prefix.length, -1,);
      const name = inner.startsWith('"',) && inner.endsWith('"',) ? inner.slice(1, -1,) : inner;
      current = { name, lines: [], };
      continue;
    }
    if (line.startsWith('[',)) {
      if (current !== undefined) sections.push({ name: current.name, body: current.lines.join('\n',), },);
      current = undefined;
      continue;
    }
    current?.lines.push(line,);
  }
  if (current !== undefined) sections.push({ name: current.name, body: current.lines.join('\n',), },);
  return sections;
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
  const match = /^depends\s*=\s*\[([^\]]*)\]/mu.exec(body,);
  if (match === null) return false;
  return match[1]!.split(',',).some(function namesEnsure(entry,) {
    return entry.trim().replaceAll('"', '').replaceAll("'", '',) === ENSURE_DEPENDENCY;
  },);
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
const packageTaskFiles: readonly { path: string; text: string; }[] = [];
for await (const path of glob('package/*/*/mise.toml', { cwd: repositoryRoot, },)) {
  packageTaskFiles.push({ path, text: await readFile(join(repositoryRoot, path,), 'utf8',), },);
}

/**
 The root task section that must install dependencies when `node_modules` is absent.
 */
function ensureTaskSection(): string {
  return `[tasks."${ENSURE_TASK}"]\n${configurationSpan({
    start: `[tasks."${ENSURE_TASK}"]\n`,
    end: '\n[tasks.',
  },).slice(`[tasks."${ENSURE_TASK}"]\n`.length,)}`;
}

/**
 The task template section carrying one root template.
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
        expect(ensure,).toBeDefined();
        expect(ensure!.body,).toContain('.modules.yaml',);
        expect(ensure!.body,).toContain('pnpm',);
        const build = rootTasks.find((section,) => section.name === 'build',);
        expect(build,).toBeDefined();
        expect(dependsOnEnsure(build!.body,),).toBe(true,);
      },
    },),
    it({
      name: 'gives every root build template the ensure dependency',
      fn: async () => {
        const templates = sectionsOf({ text: rootTaskFile, table: 'task_templates', },);
        for (const name of rootBuildTemplates) {
          const template = templates.find((section,) => section.name === name,);
          expect(template, `missing root template ${name}`,).toBeDefined();
          expect(dependsOnEnsure(template!.body,), `template ${name} must depend on ${ENSURE_TASK}`,).toBe(true,);
        }
      },
    },),
    it({
      name: 'makes every active package build:js task reach the ensure dependency',
      fn: async () => {
        const rootTemplates = new Map(sectionsOf({ text: rootTaskFile, table: 'task_templates', },)
          .map((section,) => [section.name, section,],),);
        const missing: string[] = [];
        let checked = 0;
        for (const file of packageTaskFiles) {
          const tasks = sectionsOf({ text: file.text, table: 'tasks', },);
          for (const task of tasks) {
            if (task.name !== 'build:js' && !task.name.startsWith('build:js:',)) continue;
            checked += 1;
            const extendsMatch = /^extends\s*=\s*"([^"]+)"/mu.exec(task.body,);
            if (extendsMatch !== null) {
              const parent = rootTemplates.get(extendsMatch[1]!);
              if (parent !== undefined && dependsOnEnsure(parent.body,)) continue;
            }
            if (dependsOnEnsure(task.body,)) continue;
            missing.push(`${file.path}: ${task.name}`);
          }
        }
        expect(checked,).toBeGreaterThan(0,);
        expect(missing, `build:js tasks missing ${ENSURE_TASK}: ${missing.join(', ')}`,).toEqual([],);
      },
    },),
    it({
      name: 'installs dependencies once before building in a disposable fresh monorepo',
      fn: async () => {
        const mise = await resolveMise();
        const root = mkdtempSync(join(scratchRoot(), 'fresh-clone-build-',),);
        try {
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
          const { mkdirSync, } = await import('node:fs',);
          mkdirSync(bin, { recursive: true, },);
          mkdirSync(packageRoot, { recursive: true, },);
          writeFileSync(join(root, 'mise.toml',), rootConfigText,);
          writeFileSync(join(packageRoot, 'mise.toml',), packageConfigText,);
          writeFileSync(join(root, 'build-step.mjs',), `import { appendFileSync, } from 'node:fs';\nappendFileSync(process.env.FRESH_CLONE_EVENTS, 'build-root\\n');\n`,);
          writeFileSync(join(packageRoot, 'build-step.mjs',), `import { appendFileSync, } from 'node:fs';\nappendFileSync(process.env.FRESH_CLONE_EVENTS, 'build-package\\n');\n`,);
          writeFileSync(join(bin, 'pnpm',), `#!/bin/sh
set -eu
echo pnpm >> "${events}"
mkdir -p node_modules
: > node_modules/.modules.yaml
: > node_modules/.pnpm-workspace-state-v1.json
`,);
          chmodSync(join(bin, 'pnpm',), 0o755,);
          // Point the copied build:js:node template at the fixture's build step.
          const templateText = templateSection('build:js:node',)
            .replace('rolldown --configLoader native --config rolldown.node.config.ts', `node ${join(packageRoot, 'build-step.mjs',)}`,);
          const rootWithFixtureRun = rootConfigText.replace(templateSection('build:js:node',), templateText,);
          writeFileSync(join(root, 'mise.toml',), rootWithFixtureRun,);
          const first = spawnSync(mise, ['run', 'build'], { cwd: root, env: environment, encoding: 'utf8', },);
          expect(first.status, first.stdout + first.stderr,).toBe(0,);
          const packageBuild = spawnSync(mise, ['run', '//package/fixture/demo:build:js:node'], { cwd: root, env: environment, encoding: 'utf8', },);
          expect(packageBuild.status, packageBuild.stdout + packageBuild.stderr,).toBe(0,);
          const ran = readFileSync(events, 'utf8',).trim().split('\n',);
          expect(ran,).toEqual(['pnpm', 'build-root', 'build-package',],);
          expect(existsSync(join(root, 'node_modules', '.modules.yaml',)),).toBe(true,);
          // A second run reuses node_modules and does not start pnpm again.
          const second = spawnSync(mise, ['run', 'build'], { cwd: root, env: environment, encoding: 'utf8', },);
          expect(second.status, second.stdout + second.stderr,).toBe(0,);
          expect(readFileSync(events, 'utf8',).trim().split('\n',),).toEqual(['pnpm', 'build-root', 'build-package', 'build-root',],);
        } finally {
          rmSync(root, { force: true, recursive: true, },);
        }
      },
    },),
  ],
},);
