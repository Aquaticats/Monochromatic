/**
 Controls for the Pants BUILD-file generator over made-up mise task files.

 The hard cases are words holding spaces, quotes, newlines and dollar signs, a variable inside a variable, a chain
 through several tasks, and a task name with several colons. Refusals are checked by name and reason, and a dependent
 of a refused task is refused too instead of naming a target that does not exist.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import {
  expandVariables,
  parseShellWords,
  parseTomlText,
  planPackageTasks,
  renderPackageBuild,
} from '../dist/final/node/pants-build.mjs';

//region Fixture helpers

/**
 Planned and rendered package output for one pair of made-up task files.

 @param options - root text, package text, package path and optional package files

 @returns rendered generation

 @example
 ```ts
 const generation = await generationOf({ rootText: '', packageText: '[tasks.x]\nrun = "node x.ts"', });
 ```
 */
async function generationOf({
  rootText = '',
  packageText,
  packagePath = 'package/fixture/demo',
}: {
  readonly rootText?: string;
  readonly packageText: string;
  readonly packagePath?: string;
},): Promise<ReturnType<typeof renderPackageBuild>> {
  const rootConfig = await parseTomlText(rootText,);
  const packageConfig = await parseTomlText(packageText,);
  const plans = planPackageTasks({ rootConfig, packageConfig, packagePath, },);
  return renderPackageBuild({ packagePath, plans, },);
}

/**
 Whether one rendered BUILD file contains a target with a name.

 @param build - rendered BUILD text

 @param name - Pants target name

 @returns true when a target block declares that name

 @example
 ```ts
 hasTarget(build, 'build.js.node');
 ```
 */
function hasTarget(build: string, name: string,): boolean {
  return build.includes(`    name="${name}",\n`,);
}

//endregion Fixture helpers

await describe({
  name: '',
  children: [
    describe({
      name: parseShellWords.name,
      children: [
        {
          name: 'splits words with spaces, quotes and escaped spaces',
          command: String.raw`node script.ts "a b" 'c d' e\ f`,
          words: ['node', 'script.ts', 'a b', 'c d', 'e f',],
        },
        {
          name: 'joins adjacent quoted segments and keeps a quote inside a word',
          command: String.raw`node script.ts "say \"hi\"" 'it'"'"'s' ""`,
          words: ['node', 'script.ts', 'say "hi"', "it's", '',],
        },
        {
          name: 'keeps newlines inside quoted words and drops a backslash-newline',
          command: 'node script.ts "line1\nline2" \'line3\nline4\' line5\\\nline6',
          words: ['node', 'script.ts', 'line1\nline2', 'line3\nline4', 'line5line6',],
        },
        {
          name: 'keeps literal dollar signs from single quotes, escapes and a bare dollar',
          command: String.raw`node script.ts '$HOME' "\$HOME" \$HOME "$"`,
          words: ['node', 'script.ts', '$HOME', '$HOME', '$HOME', '$',],
        },
      ].map(function splitCase(testCase,) {
        return it({
          name: testCase.name,
          fn: async (): Promise<void> => {
            const result = parseShellWords(testCase.command,);
            expect(result,).toEqual({ ok: true, words: testCase.words, },);
          },
        },);
      },),
    }),
    describe({
      name: 'refuses shell syntax without a shell',
      children: [
        {
          name: 'double-quoted variable expansion',
          command: 'node script.ts "$HOME"',
          reason: 'shell variable expansion "$HOME"',
        },
        {
          name: 'unquoted variable expansion',
          command: 'node script.ts $usage_index_sense',
          reason: 'shell variable expansion "$usage_index_sense"',
        },
        {
          name: 'command substitution',
          command: 'node script.ts $(pwd)',
          reason: 'command substitution',
        },
        {
          name: 'pipeline operator',
          command: 'node script.ts a | node b.ts',
          reason: 'shell operator "|"',
        },
        {
          name: 'output redirection',
          command: 'node script.ts > out.txt',
          reason: 'shell operator ">"',
        },
        {
          name: 'unquoted newline',
          command: 'node script.ts a\nnode b.ts',
          reason: 'unquoted newline',
        },
        {
          name: 'unterminated quote',
          command: "node script.ts 'unfinished",
          reason: 'unterminated single quote',
        },
        {
          name: 'shell comment',
          command: 'node script.ts # comment',
          reason: 'shell comment',
        },
        {
          name: 'unquoted glob',
          command: 'node script.ts *.ts',
          reason: 'unquoted shell expansion "*"',
        },
      ].map(function refusalCase(testCase,) {
        return it({
          name: `refuses ${testCase.name}`,
          fn: async (): Promise<void> => {
            const result = parseShellWords(testCase.command,);
            expect(result.ok,).toBe(false,);
            if (!result.ok) {
              expect(result.reason,).toContain(testCase.reason,);
            }
          },
        },);
      },),
    }),
    describe({
      name: expandVariables.name,
      children: [
        it({
          name: 'expands a variable whose value names another variable',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              rootText: '[vars]\ninner = "deep value"\nmiddle = "[{{vars.inner}}]"\nouter = "<{{vars.middle}}>"\n',
              packageText: '[tasks.echo]\nrun = \'node script.ts "{{vars.outer}}"\'\n',
            },);
            expect(generation.refused,).toEqual([],);
            expect(generation.text,).toContain('    args=["script.ts", "<[deep value]>"],\n',);
          },
        },),
        it({
          name: 'uses a package variable that refers to a root variable and overrides it locally',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              rootText: '[vars]\nbase = "root"\n',
              packageText: '[vars]\nlocal = "{{vars.base}} plus"\nbase = "package"\n\n[tasks.echo]\nrun = \'node script.ts "{{vars.local}}"\'\n',
            },);
            expect(generation.refused,).toEqual([],);
            expect(generation.text,).toContain('    args=["script.ts", "package plus"],\n',);
          },
        },),
        it({
          name: 'refuses a cycle between variables',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              rootText: '[vars]\na = "{{vars.b}}"\nb = "{{vars.a}}"\n',
              packageText: '[tasks.echo]\nrun = \'node script.ts "{{vars.a}}"\'\n',
            },);
            expect(generation.refused,).toHaveLength(1,);
            expect(generation.refused[0]?.reason,).toContain('variable expansion cycle',);
          },
        },),
        it({
          name: 'refuses a placeholder that names no variable value',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              packageText: '[tasks.echo]\nrun = \'node script.ts "{{vars.missing}}"\'\n',
            },);
            expect(generation.refused,).toHaveLength(1,);
            expect(generation.refused[0]?.reason,).toContain('variable "missing" is not a string',);
          },
        },),
        it({
          name: 'refuses a config_root placeholder in a run body',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              packageText: '[tasks.echo]\nrun = "node {{config_root}}/script.ts"\n',
            },);
            expect(generation.refused[0]?.reason,).toContain('unresolved template placeholder',);
          },
        },),
      ],
    }),
    describe({
      name: 'task graph',
      children: [
        it({
          name: 'keeps a dependency chain through three tasks',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              packageText: [
                '[tasks.c]',
                'run = "node c.ts"',
                '',
                '[tasks.b]',
                'depends = ["c"]',
                'run = "node b.ts"',
                '',
                '[tasks.a]',
                'depends = ["b"]',
                'run = "node a.ts"',
                '',
              ].join('\n',),
            },);
            expect(generation.refused,).toEqual([],);
            expect(generation.text,).toContain('    name="b",\n',);
            expect(generation.text,).toContain('    name="c",\n',);
            expect(generation.text,).toContain('    execution_dependencies=[":sources", ":b"],\n',);
            expect(generation.text,).toContain('    execution_dependencies=[":sources", ":c"],\n',);
          },
        },),
        it({
          name: 'chains a run array of three task steps in order',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              packageText: [
                '[tasks.one]',
                'run = "node one.ts"',
                '',
                '[tasks.two]',
                'run = "node two.ts"',
                '',
                '[tasks.three]',
                'run = "node three.ts"',
                '',
                '[tasks.chain]',
                'run = ["mise run one", "mise run two", "mise run three"]',
                '',
              ].join('\n',),
            },);
            expect(generation.refused,).toEqual([],);
            expect(generation.text,).toContain('    name="_chain_step_0",\n',);
            expect(generation.text,).toContain('    name="_chain_step_1",\n',);
            expect(generation.text,).toContain('    name="_chain_step_2",\n',);
            expect(generation.text,).toContain('    name="chain",\n',);
            expect(generation.text,).toContain('    execution_dependencies=[":_chain_step_2"],\n',);
          },
        },),
        it({
          name: 'renames a task name holding several colons in its target and references',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              packageText: [
                '[tasks."lint:types"]',
                'run = "node types.ts"',
                '',
                '[tasks."lint:types:deep:extra"]',
                'depends = ["lint:types"]',
                'run = ["mise run lint:types"]',
                '',
              ].join('\n',),
            },);
            expect(generation.refused,).toEqual([],);
            expect(generation.text,).toContain('    name="lint.types.deep.extra",\n',);
            expect(generation.text,).toContain('    execution_dependencies=[":sources", ":lint.types"],\n',);
          },
        },),
        it({
          name: 'fans out over direct child tasks only',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              rootText: [
                '[task_templates.fanout]',
                'shell = "node --input-type=module-typescript -e"',
                'run = "{{vars.fanout}}"',
                '',
              ].join('\n',),
              packageText: [
                '[tasks.build]',
                'extends = "fanout"',
                '',
                '[tasks."build:js"]',
                'extends = "fanout"',
                '',
                '[tasks."build:js:node"]',
                'run = "rolldown --config rolldown.node.config.ts"',
                '',
              ].join('\n',),
            },);
            expect(generation.refused,).toEqual([],);
            expect(generation.text,).toContain('    name="build",\n',);
            expect(generation.text,).toContain('    execution_dependencies=[":build.js"],\n',);
            expect(generation.text,).toContain('    execution_dependencies=[":build.js.node"],\n',);
          },
        },),
        it({
          name: 'renders one timeout for each task with its own override',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              packageText: [
                '[tasks.default]',
                'run = "node default.ts"',
                '',
                '[tasks.seconds]',
                'run = "node seconds.ts"',
                'timeout = "45s"',
                '',
                '[tasks.minutes]',
                'run = "node minutes.ts"',
                'timeout = "2m"',
                '',
                '[tasks.number]',
                'run = "node number.ts"',
                'timeout = 30',
                '',
              ].join('\n',),
            },);
            expect(generation.refused,).toEqual([],);
            expect(generation.text,).toContain('    timeout=45,\n',);
            expect(generation.text,).toContain('    timeout=120,\n',);
            expect(generation.text,).toContain('    timeout=30,\n',);
            expect(generation.text.split('timeout=900,').length - 1,).toBe(1,);
          },
        },),
        it({
          name: 'renders dir and env entries with variables expanded',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              rootText: '[vars]\nwhere = "sub"\nvalue = "one two"\n',
              packageText: [
                '[tasks.echo]',
                'dir = "{{config_root}}/{{vars.where}}"',
                'env = { FIXTURE_VALUE = "{{vars.value}}" }',
                'run = "node echo.ts"',
                '',
              ].join('\n',),
            },);
            expect(generation.refused,).toEqual([],);
            expect(generation.text,).toContain('    workdir="sub",\n',);
            expect(generation.text,).toContain('"FIXTURE_VALUE=one two"',);
          },
        },),
      ],
    }),
    describe({
      name: 'refusals',
      children: [
        it({
          name: 'refuses each unexpressible task by name, with its reason, and refuses its dependents',
          fn: async (): Promise<void> => {
            const generation = await generationOf({
              packageText: [
                '[tasks."bad-shell"]',
                'run = "node a.ts | node b.ts"',
                '',
                '[tasks."bad-variable"]',
                'run = \'node a.ts "$HOME"\'',
                '',
                '[tasks."bad-timeout"]',
                'run = "node a.ts"',
                'timeout = "nope"',
                '',
                '[tasks."bad-shell-field"]',
                'shell = "bash"',
                'run = "echo hi"',
                '',
                '[tasks."bad-missing"]',
                'depends = ["nope"]',
                'run = "node a.ts"',
                '',
                '[tasks.parent]',
                'depends = ["bad-shell"]',
                'run = "node parent.ts"',
                '',
                '[tasks.good]',
                'run = "node good.ts"',
                '',
              ].join('\n',),
            },);
            const refused = new Map(generation.refused.map(function byName(refusal,) {
              return [refusal.taskName, refusal.reason,] as const;
            },),);
            expect([...refused.keys(),].toSorted(),).toEqual([
              'bad-missing',
              'bad-shell',
              'bad-shell-field',
              'bad-timeout',
              'bad-variable',
              'parent',
            ],);
            expect(refused.get('bad-shell'),).toContain('shell operator "|"',);
            expect(refused.get('bad-variable'),).toContain('shell variable expansion "$HOME"',);
            expect(refused.get('bad-timeout'),).toContain('timeout "nope"',);
            expect(refused.get('bad-shell-field'),).toContain('unsupported shell "bash"',);
            expect(refused.get('bad-missing'),).toContain('reference names missing task "nope"',);
            expect(refused.get('parent'),).toContain('uses refused task "bad-shell"',);
            expect(generation.text,).toContain('# Refused task "bad-shell": ',);
            expect(hasTarget(generation.text, 'bad-shell',),).toBe(false,);
            expect(hasTarget(generation.text, 'parent',),).toBe(false,);
            expect(hasTarget(generation.text, 'good',),).toBe(true,);
          },
        },),
      ],
    }),
    describe({
      name: 'command line',
      children: [
        it({
          name: 'writes the package BUILD and the root BUILD naming its binaries from made-up task files',
          fn: async (): Promise<void> => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'pants-build-',),);
            const root = fixture.path;
            await mkdir(join(root, 'package', 'fixture', 'demo',), { recursive: true, },);
            await writeFile(join(root, 'mise.toml',), '',);
            await writeFile(join(root, 'package', 'fixture', 'demo', 'mise.toml',), [
              '[tasks.build]',
              'run = "node build.ts"',
              '',
              '[tasks."lint:types"]',
              'run = "cargo check"',
              '',
            ].join('\n',),);
            const child = spawn(process.execPath, [
              join(import.meta.dirname, '..', 'dist', 'final', 'node', 'pants-build.mjs',),
              '--root',
              root,
              '--package',
              'package/fixture/demo',
              '--write',
            ], { stdio: ['ignore', 'pipe', 'pipe',], },);
            const [stdout, stderr,] = await Promise.all([
              text(child.stdout,),
              text(child.stderr,),
              once(child, 'close',),
            ],);
            expect(child.exitCode,).toBe(0,);
            expect(stdout,).toBe('',);
            expect(stderr,).toBe('',);
            const packageBuild = await readFile(join(root, 'package', 'fixture', 'demo', 'BUILD',), 'utf8',);
            expect(hasTarget(packageBuild, 'build',),).toBe(true,);
            expect(hasTarget(packageBuild, 'lint.types',),).toBe(true,);
            const rootBuild = await readFile(join(root, 'BUILD',), 'utf8',);
            expect(rootBuild,).toContain('system_binary(name="cargo", binary_name="cargo")',);
            expect(rootBuild,).toContain('system_binary(name="node", binary_name="node")',);
          },
        },),
      ],
    }),
  ],
},);
