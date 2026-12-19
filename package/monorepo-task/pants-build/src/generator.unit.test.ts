/**
 The generator's classification, rendering, write and check behavior, and the
 guards over every target's `.gitignore` input and timeout.
 */

/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable eslint/prefer-named-capture-group -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-unused-expressions -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/prefer-describe-function-ref-name -- scoped suppression justified in README.md */


import {
  spawnSync,
} from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { fixtureGitEnvironment, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  checkBuilds,
  generateRepository,
  planTask,
  readToml,
  runCli,
  simpleArgv,
  writeBuilds,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 One disposable repository root.
 */
type Fixture = {
  readonly root: string;
};

/**
 Write a file under a fixture root, creating parent folders.

 @param root - fixture repository root
 @param relativePath - file path relative to the root
 @param text - file contents
 */
async function writeFixtureFile(root: string, relativePath: string, text: string,): Promise<void> {
  const absolute = join(root, relativePath,);
  await mkdir(join(absolute, '..',), { recursive: true, },);
  await writeFile(absolute, text,);
}

/**
 Package name of the fixture's external dependency.
 */
const FIXTURE_STORE_PACKAGE = '@demo/dep';

/**
 Version of the fixture's external dependency.
 */
const FIXTURE_STORE_VERSION = '1.2.3';

/**
 Write a lockfile naming one external dependency and one workspace link.

 @param root - fixture repository root
 */
async function writeDependencyLockfile(root: string,): Promise<void> {
  await writeFixtureFile(
    root,
    'pnpm-lock.yaml',
    `lockfileVersion: '9.0'
importers:
  .:
    dependencies:
      '${FIXTURE_STORE_PACKAGE}':
        specifier: ${FIXTURE_STORE_VERSION}
        version: ${FIXTURE_STORE_VERSION}
  package/demo/ts:
    dependencies:
      '@monochromatic-dev/config-typescript':
        specifier: 'workspace:*'
        version: link:../../config/typescript
`,
  );
}

/**
 Write one package directory into a fixture store slot and link it from node_modules.

 @param root - fixture repository root

 @param storeRoot - fixture store links root

 @param hash - graph-hash slot folder name

 @param link - whether to create the checkout's node_modules link
 */
async function writeStoreSlot({ root, storeRoot, hash, link, }: {
  readonly root: string;
  readonly storeRoot: string;
  readonly hash: string;
  readonly link: boolean;
},): Promise<void> {
  const packageDir = join(
    storeRoot,
    FIXTURE_STORE_PACKAGE,
    FIXTURE_STORE_VERSION,
    hash,
    'node_modules',
    FIXTURE_STORE_PACKAGE,
  );
  await mkdir(packageDir, { recursive: true, },);
  await writeFile(
    join(packageDir, 'package.json',),
    `${JSON.stringify({ name: FIXTURE_STORE_PACKAGE, version: FIXTURE_STORE_VERSION, })}\n`,
  );
  if (!link) {
    return;
  }
  const linkPath = join(
    root,
    'node_modules',
    FIXTURE_STORE_PACKAGE,
  );
  await mkdir(join(linkPath, '..',), { recursive: true, },);
  await symlink(packageDir, linkPath, 'dir',);
}

/**
 Run the built generator's sandbox-deps writer in a child process.

 @param root - fixture repository root

 @param storeRoot - fixture store root

 @returns spawn result
 */
function runSandboxDepsWriter({ root, storeRoot, }: {
  readonly root: string;
  readonly storeRoot: string;
},): ReturnType<typeof spawnSync> {
  return spawnSync(
    process.execPath,
    [
      join(import.meta.dirname, '../dist/final/node/generate.mjs',),
      '--write',
      '--sandbox-deps-only',
      '--root',
      root,
    ],
    {
      encoding: 'utf8',
      env: {
        ...process.env,
        PNPM_STORE_DIR: storeRoot,
      },
    },
  );
}

/**
 Build a small repository with a root config and two packages: one TypeScript
 package with a writer task and one Rust package with a sandboxed build.

 @returns fixture paths
 */
async function makeFixture(): Promise<Fixture> {
  const directory = await mkdtempDisposable(join(scratchRoot(), 'pants-build-',),);
  const root = directory.path;
  await writeFixtureFile(root, 'pants.toml', '[GLOBAL]\npants_version = "2.33.2"\n',);
  await mkdir(join(root, 'node_modules',), { recursive: true, },);
  await writeFixtureFile(root, 'pnpm-lock.yaml', "lockfileVersion: '9.0'\nimporters:\n  .:\n",);
  await writeFixtureFile(root, 'package/monorepo-task/pants-build/src/sandbox-setup.ts', '// fixture setup\n',);
  await writeFixtureFile(root, 'mise.toml', `
[vars]
tool = "node"

[task_templates.sample]
shell = "node --input-type=module-typescript -e"
run = "console.log('sample')"

[tasks.build]
shell = "node --input-type=module-typescript -e"
run = "{{vars.fanout_packages}}\\n"

[tasks."watch:build"]
shell = "node --input-type=module-typescript -e"
run = "{{vars.fanout_packages}}\\n"

[task_templates."lint:types"]
shell = "node --input-type=module-typescript -e"
run = "console.log('typecheck')"

[tasks."lint:root"]
run = "dprint check"
`,);
  await writeFixtureFile(root, 'package/demo/ts/package.json', '{"name":"@demo/ts"}\n',);
  await writeFixtureFile(root, 'package/config/oxlint/src/index.ts', 'export {};\n',);
  await writeFixtureFile(root, 'package/oxlint-plugin/shared/package.json', '{"name":"@demo/oxlint-plugin"}\n',);
  await writeFixtureFile(root, 'package/oxlint-plugin/shared/mise.toml', `
[tasks.build]
run = "rolldown --configLoader native --config rolldown.node.config.ts"
`,);
  await writeFixtureFile(root, 'package/demo/ts/mise.toml', `
[tasks.build]
depends = ["build:js:node"]

[tasks."build:js:node"]
run = "rolldown --configLoader native --config rolldown.node.config.ts"

[tasks."watch:build"]
run = "rolldown --watch --configLoader native --config rolldown.node.config.ts"

[tasks."format:oxlint"]
run = "node format.ts"

[tasks.test]
run = ["mise run build:js:node", "node test.ts --filter 'a{b}'"]

[tasks."lint:types"]
shell = "node --input-type=module-typescript -e"
run = "console.log('tsrs-filter')"

[tasks."lint:oxlint"]
shell = "node --input-type=module-typescript -e"
run = "ensureOxlintConfig()"

[tasks."test:unit"]
run = "node test-unit.ts"

[tasks."check:unit"]
run = "node check-unit.ts"

[tasks.check]
run = "{{vars.fanout}}"

[tasks.buildAndCheck]
run = ["mise run build:js:node", "mise run check"]

[tasks."test:after-build"]
depends = ["build:js:node"]
run = "node after-build.ts"

[tasks.run]
run = "node run.ts"

[tasks."dependencies:lock"]
run = "pnpm install --filter @demo/ts --lockfile-only --ignore-scripts --offline"

[tasks."fixture:builtin-catalog"]
shell = "node --input-type=module-typescript -e"
run = "writeFileSync('./src/builtin-catalog.fixture.json', '{}')"

[tasks."fuzz:coverage"]
description = "Coverage gate; --write refreezes the baseline"
usage = 'flag "--write" help="Refreeze the baseline"'
shell = "node --input-type=module-typescript -e"
run = "console.log('check')"

[tasks."fixture:url-written"]
shell = "node --input-type=module-typescript -e"
run = "writeFileSync(new URL('./src/generated.ts', import.meta.url), '{}')"

[tasks."git:log"]
shell = "node --input-type=module-typescript -e"
run = """
import { execFileSync } from 'node:child_process'
execFileSync('git', ['log', '-1'])
"""

[tasks."git:argv"]
run = "git status"

[tasks."config-root:import"]
shell = "node --input-type=module-typescript -e"
run = "import { probe } from '{{config_root}}/src/probe.ts'"
`,);
  await writeFixtureFile(root, 'package/demo/extends/mise.toml', `
[tasks."lint:types"]
run = ["mise run lint:types:check"]

[tasks."lint:types:check"]
extends = "lint:types"
`,);
  await writeFixtureFile(root, 'package/demo/tofu/main.tf', 'terraform {}\n',);
  await writeFixtureFile(root, 'package/demo/tofu/mise.toml', `
[tasks.plan]
run = "tofu plan"

[tasks."probe:usage"]
usage = '''
arg "host" default="nginx.org" help="Hostname to resolve"
flag "--count <n>" default="20" help="Count"
'''
run = "node probe.ts"
`,);
  await writeFixtureFile(root, 'package/demo/crate/Cargo.toml', '[package]\nname = "crate"\n\n[dependencies]\ndep = { path = "../crate-dep" }\n',);
  await writeFixtureFile(root, 'package/demo/crate-dep/Cargo.toml', '[package]\nname = "crate-dep"\n',);
  await writeFixtureFile(root, 'package/demo/crate-dep/mise.toml', '[tasks.build]\nrun = "cargo build"\n',);
  await writeFixtureFile(root, 'package/demo/crate/mise.toml', `
[tasks.build]
run = "cargo build --locked"

[tasks.lint]
depends = ["build"]
`,);
  await writeFixtureFile(root, 'package/demo/rust/mise.toml', `
[vars]
flag = "release"

[tasks.build]
run = "cargo build --{{vars.flag}}"
dir = "{{config_root}}/rust"

[tasks.lint]
depends = ["build"]

[tasks."lint:clippy"]
run = "cargo clippy"
depends = ["//package/demo/ts:build:js:node"]
env = { CARGO_BUILD_JOBS = "2" }

[tasks."config-root:nested"]
dir = "{{config_root}}/rust"
shell = "node --input-type=module-typescript -e"
run = "import { probe } from '{{config_root}}/src/probe.ts'"

[tasks."test:unit"]
run = "mise run //package/demo/ts:lint:types"
`,);
  return { root, };
}

/**
 Put every file of a fixture into a Git commit, so its checkout has a tracked set.

 @param root - fixture repository root
 */
async function commitFixtureCheckout(root: string,): Promise<void> {
  for (const args of [
    ['init', '--quiet',],
    ['add', '--all',],
    ['-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.invalid', 'commit', '--quiet', '--message', 'initial',],
  ]) {
    const result = spawnSync('git', args, {
      cwd: root,
      encoding: 'utf8',
      env: fixtureGitEnvironment(),
    },);
    expect(result.status,).toBe(0,);
  }
}

/**
 Add a tracked bundle and a check:bundle task to the TypeScript fixture package.

 @param options - fixture to extend and whether check:bundle depends on the build
 */
async function addBundleTask({ fixture, dependsOnBuild = true, }: {
  readonly fixture: Fixture;
  readonly dependsOnBuild?: boolean;
},): Promise<void> {
  const configPath = join(fixture.root, 'package/demo/ts/mise.toml',);
  const currentConfig = await readFile(configPath, 'utf8',);
  const dependsLine = dependsOnBuild ? 'depends = ["build:js:node"]\n' : '';
  await writeFixtureFile(
    fixture.root,
    'package/demo/ts/mise.toml',
    `${currentConfig}\n[tasks."check:bundle"]\n${dependsLine}run = "node check.ts"\n`,
  );
  await writeFixtureFile(fixture.root, 'package/demo/ts/bundle/node/index.mjs', 'bundle\n',);
}

//endregion Fixtures

//region Classification checks

await describe({
  name: '',
  children: [
    describe({
      name: simpleArgv.name,
      children: [
        it({
          name: 'keeps quoted braces and escapes words without a shell',
          fn: async () => {
            expect(
              simpleArgv("node bin.ts --asset-template '{crate}-{version}' \"a b\"",),
            ).toEqual(['node', 'bin.ts', '--asset-template', '{crate}-{version}', 'a b',],);
          },
        },),
        it({
          name: 'refuses unquoted shell syntax, variable expansion and unbalanced quotes',
          fn: async () => {
            expect(simpleArgv('echo a | cat',),).toBeNull();
            expect(simpleArgv('echo "$HOME"',),).toBeNull();
            expect(simpleArgv("echo 'unterminated",),).toBeNull();
          },
        },),
      ],
    },),
    describe({
      name: 'planTask',
      children: [
        it({
          name: 'resolves package-local vars, dir, env, timeout and cross-package depends',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/rust\0lint:clippy',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.workdir,).toBe('.',);
            expect(plan?.timeout,).toBe(900,);
            expect(plan?.extraEnv,).toMatchObject({ CARGO_BUILD_JOBS: '2', },);
            const buildText = generation.files.get('package/demo/rust/BUILD',) ?? '';
            expect(buildText,).toContain('//package/demo/ts:build.js.node',);
          },
        },),
        it({
          name: 'maps config_root and sibling dir to a Pants workdir and expands vars',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/rust\0build',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.workdir,).toBe('/package/demo/rust/rust',);
            expect(plan?.argv,).toEqual(['cargo', 'build', '--release',],);
          },
        },),
        it({
          name: 'makes config_root a relative path from the task working directory',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const rustText = generation.files.get('package/demo/rust/BUILD',) ?? '';
            expect(tsText,).toContain("import { probe } from './src/probe.ts'",);
            expect(rustText,).toContain("import { probe } from '../src/probe.ts'",);
          },
        },),
        it({
          name: 'turns a task with only depends into a dependency target and names unknown depends',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/rust\0lint',);
            expect(plan?.kind,).toBe('sequence',);
            expect(plan?.steps?.[0],).toMatchObject({ kind: 'task', address: ':build', },);
          },
        },),
        it({
          name: 'turns sh -c with exec and forwarded usage arguments into its no-argument argv',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/rust/mise.toml', `
[tasks."test:filter"]
usage = 'arg "[args]" var=#true help="Arguments"'
run = 'sh -c "exec cargo nextest run --release --features test-seams $usage_args"'
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/rust\0test:filter',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.argv,).toEqual(['cargo', 'nextest', 'run', '--release', '--features', 'test-seams',],);
            expect(plan?.usage,).toBe(true,);
            expect(generation.notices.some((line) => line.includes('//package/demo/rust:test:filter',),),).toBe(true,);
          },
        },),
        it({
          name: 'names an unsupported task instead of omitting it',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/rust/mise.toml', `
[tasks.unsupported]
run = "FOO=1 node x.ts"
`,);
            const generation = generateRepository(fixture.root,);
            expect(generation.notices.some((line) => line.includes('//package/demo/rust:unsupported',),),).toBe(true,);
            const text = generation.files.get('package/demo/rust/BUILD',) ?? '';
            expect(text,).toContain('name="unsupported"',);
            expect(text,).toContain('cannot run under Pants',);
          },
        },),
        it({
          name: 'emits shell syntax as an sh target that copies the variables it reads',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/rust/mise.toml', `
[tasks.shelled]
run = "node script.ts \\"$usage_target\\" && echo done"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/rust\0shelled',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.argv,).toEqual([
              'sh',
              '-c',
              'node script.ts "$usage_target" && echo done',
            ],);
            expect(plan?.extraEnvNames,).toEqual(['usage_target',],);
            const text = generation.files.get('package/demo/rust/BUILD',) ?? '';
            expect(text,).toContain('runnable="//:sh"',);
            expect(text,).toContain('"usage_target"',);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('system_binary(name="sh", binary_name="sh", fingerprint_args=["-c","true"])',);
          },
        },),
        it({
          name: 'emits a relative command as a shell target in the task working directory',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/rust/mise.toml', `
[tasks.relative]
run = "./gradlew build --no-daemon"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/rust\0relative',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.argv,).toEqual(['sh', '-c', './gradlew build --no-daemon',],);
            const text = generation.files.get('package/demo/rust/BUILD',) ?? '';
            const block = text.split('adhoc_tool(',)
              .find((part) => part.includes('name="relative"',),) ?? '';
            expect(block,).toContain('runnable="//:sh"',);
            expect(block,).toContain('workdir="."',);
          },
        },),
        it({
          name: 'turns a usage placeholder into an environment expansion and copies the variable',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/rust/mise.toml', `
[tasks.fuzz]
usage = '''
arg "target" help="Target name"
arg "[args]" var=#true help="Extra flags"
'''
run = "cargo fuzz run {{ target }} corpus/{{ target }} -- {{ args() }}"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/rust\0fuzz',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.argv,).toEqual([
              'sh',
              '-c',
              `cargo fuzz run \${usage_target} corpus/\${usage_target} -- \${usage_args}`,
            ],);
            expect(plan?.extraEnvNames,).toEqual(['usage_args', 'usage_target',],);
            expect(generation.notices.some((line) => line.includes('placeholder',),),).toBe(false,);
          },
        },),
        it({
          name: 'forwards fixed arguments to an argv or inline Node task of another package',
          fn: async () => {
            const fixture = await makeFixture();
            const configPath = join(fixture.root, 'package/demo/ts/mise.toml',);
            const currentConfig = await readFile(configPath, 'utf8',);
            await writeFixtureFile(fixture.root, 'package/demo/ts/mise.toml', `${currentConfig}
[tasks."forward:target"]
shell = "node --input-type=module-typescript -e"
run = '''
console.log(process.execArgv.at(-1))
// mise appends forwarded arguments after this comment
'''
`,);
            const rustPath = join(fixture.root, 'package/demo/rust/mise.toml',);
            const rustConfig = await readFile(rustPath, 'utf8',);
            await writeFixtureFile(fixture.root, 'package/demo/rust/mise.toml', `${rustConfig}
[tasks."forward:argv"]
run = "mise run //package/demo/ts:test:unit -- 'file one.ts' file2.ts"

[tasks."forward:node"]
run = "mise run //package/demo/ts:forward:target -- --max-warnings 0 'a b.ts'"

[tasks.buildAndTest]
run = ["mise run build", "mise run forward:argv"]
`,);
            await writeFixtureFile(fixture.root, 'package/demo/rust/package.json', JSON.stringify({
              name: '@demo/rust',
              pants: {
                tasks: {
                  'forward:argv': { env: ['DECLARED_FOR_FORWARD',], },
                },
              },
            },),);
            const generation = generateRepository(fixture.root,);
            const argvPlan = generation.packagePlans.get('package/demo/rust\0forward:argv',);
            expect(argvPlan?.kind,).toBe('argv',);
            expect(argvPlan?.argv,).toEqual([
              'node',
              'test-unit.ts',
              'file one.ts',
              'file2.ts',
            ],);
            expect(argvPlan?.workdir,).toBe('/package/demo/ts',);
            expect(argvPlan?.workspaceReason,).toContain('fixed forwarded arguments',);
            expect(argvPlan?.extraEnv?.MISE_TASK_NAME,).toBe('//package/demo/ts:test:unit',);
            expect(argvPlan?.extraEnvNames,).toContain('DECLARED_FOR_FORWARD',);
            expect(argvPlan?.extraInvalidationPackages,).toEqual(['package/demo/ts',],);
            const nodePlan = generation.packagePlans.get('package/demo/rust\0forward:node',);
            expect(nodePlan?.kind,).toBe('node-inline',);
            expect(nodePlan?.workdir,).toBe('/package/demo/ts',);
            expect(nodePlan?.args?.[2],).toContain('// mise appends forwarded arguments after this comment --max-warnings 0',);
            expect(nodePlan?.args?.[2],).toContain("'a b.ts'",);
            const rustBuild = generation.files.get('package/demo/rust/BUILD',) ?? '';
            expect(rustBuild,).toContain('workdir="/package/demo/ts"',);
            expect(rustBuild,).toContain('../ts/mise.toml',);
            const testStep = rustBuild.split('adhoc_tool(',)
              .find((part) => part.includes('name="_buildAndTest_step_1"',),) ?? '';
            expect(testStep,).toContain('":_buildAndTest_step_0"',);
            expect(testStep,).toContain('file one.ts',);
            expect(testStep,).not.toContain('":forward.argv"',);
          },
        },),
        it({
          name: 'marks a formatter as a session writer and builds as invalidated workspace targets',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const rustText = generation.files.get('package/demo/rust/BUILD',) ?? '';
            expect(tsText,).toContain('name="format.oxlint"',);
            expect(/name="format\.oxlint"[\s\S]*environment="workspace"[\s\S]*cache_scope="session"/u.test(tsText,),).toBe(true,);
            expect(/name="build"[\s\S]*environment="workspace"[\s\S]*cache_scope="success"[\s\S]*workspace_invalidation_sources=/u.test(rustText,),).toBe(true,);
            const crateText = generation.files.get('package/demo/crate/BUILD',) ?? '';
            expect(/name="build"[\s\S]*environment="workspace"[\s\S]*cache_scope="success"/u.test(crateText,),).toBe(true,);
            expect(crateText,).toContain('HOME',);
            expect(crateText,).toContain('CARGO_HOME',);
            expect(crateText,).toContain('../crate-dep/Cargo.toml',);
          },
        },),
        it({
          name: 'excludes a Gradle package build folder from package sources',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/ts/build.gradle.kts', '',);
            await mkdir(join(fixture.root, 'package/demo/ts/build',), { recursive: true, },);
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            expect(tsText,).toContain('files(name="sources", sources=["**/*", "!dist/**", "!target/**", "!build/**", "!**/build/**"])',);
            expect(tsText,).not.toContain('"build/**"',);
          },
        },),
        it({
          name: 'excludes generated sources from package sources',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/ts/.gitignore', '/src/generated/\n',);
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            expect(tsText,).toContain('files(name="sources", sources=["**/*", "!dist/**", "!target/**", "!src/generated/**"])',);
          },
        },),
        it({
          name: 'keeps the retired package task mirror out of sources and invalidation lists',
          fn: async () => {
            const fixture = await makeFixture();
            const retiredMirrorName = ['task', '.ts',].join('',);
            await writeFixtureFile(fixture.root, `package/demo/ts/${retiredMirrorName}`, 'export default {};\n',);
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            expect(tsText,).not.toContain(`"${retiredMirrorName}"`,);
          },
        },),
        it({
          name: 'excludes generated sources named by the root gitignore',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, '.gitignore', '/package/demo/ts/src/generated/\n',);
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            expect(tsText,).toContain('files(name="sources", sources=["**/*", "!dist/**", "!target/**", "!src/generated/**"])',);
          },
        },),
        it({
          name: 'runs watch build tasks in the workspace so their writes reach the checkout',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const watchBlock = tsText.split('adhoc_tool(',).find((block) => block.includes('name="watch.build"',),) ?? '';
            expect(watchBlock,).toContain('environment="workspace"',);
          },
        },),
        it({
          name: 'runs check:bundle in the workspace because it reads Git metadata',
          fn: async () => {
            const fixture = await makeFixture();
            await addBundleTask({ fixture, dependsOnBuild: false, },);
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const checkBlock = tsText.split('adhoc_tool(',).find((block) => block.includes('name="check.bundle"',),) ?? '';
            expect(checkBlock,).toContain('environment="workspace"',);
          },
        },),
        it({
          name: 'runs a sequence step that resolves to check:bundle in the workspace and invalidates on bundle changes',
          fn: async () => {
            const fixture = await makeFixture();
            await addBundleTask({ fixture, },);
            const configPath = join(fixture.root, 'package/demo/ts/mise.toml',);
            const currentConfig = await readFile(configPath, 'utf8',);
            await writeFixtureFile(
              fixture.root,
              'package/demo/ts/mise.toml',
              `${currentConfig}\n[tasks.verifybundle]\nrun = ["mise run check:bundle"]\n`,
            );
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const stepBlock = tsText.split('adhoc_tool(',).find((block) => block.includes('name="_verifybundle_step_0"',),) ?? '';
            const checkBlock = tsText.split('adhoc_tool(',).find((block) => block.includes('name="check.bundle"',),) ?? '';
            expect(stepBlock,).toContain('environment="workspace"',);
            expect(stepBlock,).not.toContain('sandbox-setup.ts',);
            expect(stepBlock,).toContain('":build.js.node"',);
            expect(stepBlock,).toContain('bundle/**',);
            expect(checkBlock,).toContain('bundle/**',);
          },
        },),
        it({
          name: 'keeps tracked bundles out of build inputs and hands them to sandboxed tasks',
          fn: async () => {
            const fixture = await makeFixture();
            await addBundleTask({ fixture, },);
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const buildBlock = tsText.split('adhoc_tool(',).find((block) => block.includes('name="build.js.node"',),) ?? '';
            const unitBlock = tsText.split('adhoc_tool(',).find((block) => block.includes('name="test.unit"',),) ?? '';
            const rustText = generation.files.get('package/demo/rust/BUILD',) ?? '';
            expect(tsText,).toContain('files(name="bundle", sources=["bundle/**"])',);
            expect(tsText).toContain('"!bundle/**"',);
            expect(rustText,).not.toContain('"!bundle/**"',);
            expect(buildBlock,).not.toContain('"bundle/**"',);
            expect(buildBlock,).not.toContain('":bundle"',);
            expect(unitBlock,).toContain('":bundle"',);
          },
        },),
        it({
          name: 'gives workspace Cargo targets no sandbox inputs or build_outputs manifest',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const crateText = generation.files.get('package/demo/crate/BUILD',) ?? '';
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            expect(crateText,).not.toContain('build_outputs',);
            expect(crateText,).not.toContain('//:sandbox_',);
            expect(tsText,).toContain('build_outputs',);
            expect(tsText,).toContain('//:sandbox_setup',);
          },
        },),
        it({
          name: 'gives a sandboxed task build_outputs when package.json names dist and the build runs a node script',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/font/package.json', JSON.stringify({
              name: '@demo/font',
              files: ['dist/',],
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/font/mise.toml', `
[tasks.build]
run = "node src/build-font.ts"

[tasks."test:unit"]
run = "node test-unit.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const fontText = generation.files.get('package/demo/font/BUILD',) ?? '';
            expect(fontText,).toContain('files(name="build_outputs", sources=["dist/**"])',);
            const unitBlock = fontText.split('adhoc_tool(',).find((block) => block.includes('name="test.unit"',),) ?? '';
            expect(unitBlock,).toContain('":build_outputs"',);
          },
        },),
        it({
          name: 'caches a read-only task in the sandbox without an implicit build dependency',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const unitBlock = tsText.split('adhoc_tool(',).find((block) => block.includes('name="test.unit"',),) ?? '';
            expect(unitBlock,).toContain('cache_scope="success"',);
            expect(unitBlock,).not.toContain('environment="workspace"',);
            expect(unitBlock,).toContain('sandbox-setup.ts',);
            expect(unitBlock,).not.toContain('":build"',);
          },
        },),
        it({
          name: 'runs a read-only task that depends on build in the sandbox with its build output and build dependency',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/built/package.json', JSON.stringify({
              name: '@demo/built',
              files: ['dist/',],
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/built/mise.toml', `
[tasks.build]
run = "node build.ts"

[tasks."test:unit"]
depends = ["build"]
run = "node test-unit.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/built\0test:unit',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.workspaceReason,).toBeUndefined();
            const text = generation.files.get('package/demo/built/BUILD',) ?? '';
            const unitBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.unit"',),) ?? '';
            expect(unitBlock,).not.toContain('environment="workspace"',);
            expect(unitBlock,).toContain('cache_scope="success"',);
            expect(unitBlock,).toContain('":build"',);
            expect(unitBlock,).toContain('":build_outputs"',);
            expect(unitBlock,).toContain('sandbox-setup.ts',);
          },
        },),
        it({
          name: 'keeps a task that depends on another package build in the workspace',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/cross/package.json', '{"name":"@demo/cross"}\n',);
            await writeFixtureFile(fixture.root, 'package/demo/cross/mise.toml', `
[tasks.build]
run = "node build.ts"

[tasks.lint]
run = "node lint.ts"
`,);
            await writeFixtureFile(fixture.root, 'package/demo/client/package.json', '{"name":"@demo/client"}\n',);
            await writeFixtureFile(fixture.root, 'package/demo/client/mise.toml', `
[tasks."test:unit"]
depends = ["//package/demo/cross:build"]
run = "node test-unit.ts"

[tasks."test:lint-dependency"]
depends = ["//package/demo/cross:lint"]
run = "node test-lint-dependency.ts"

[tasks."test:local-build"]
depends = ["build"]
run = "node test-local-build.ts"

[tasks.build]
run = "node build.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const text = generation.files.get('package/demo/client/BUILD',) ?? '';
            expect(text,).toContain('# Workspace: runs after another package build task whose outputs stay in the checkout',);
            const unitBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.unit"',),) ?? '';
            expect(unitBlock,).toContain('environment="workspace"',);
            expect(unitBlock).toContain('//package/demo/cross:build',);
            expect(unitBlock,).not.toContain('sandbox-setup.ts',);
            const lintDepBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.lint-dependency"',),) ?? '';
            expect(lintDepBlock,).not.toContain('environment="workspace"',);
            expect(lintDepBlock,).toContain('//package/demo/cross:lint',);
            const localBuildBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.local-build"',),) ?? '';
            expect(localBuildBlock,).not.toContain('environment="workspace"',);
            expect(localBuildBlock,).toContain('":build"',);
          },
        },),
        it({
          name: 'keeps a task that depends on an own build whose package build depends on another package build in the workspace',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/cross/package.json', '{"name":"@demo/cross"}\n',);
            await writeFixtureFile(fixture.root, 'package/demo/cross/mise.toml', `
[tasks.build]
run = "node build.ts"
`,);
            await writeFixtureFile(fixture.root, 'package/demo/chain/package.json', '{"name":"@demo/chain"}\n',);
            await writeFixtureFile(fixture.root, 'package/demo/chain/mise.toml', `
[tasks.build]
run = "node build.ts"

[tasks."build:js:node"]
depends = ["//package/demo/cross:build"]
run = "node bundle.js"

[tasks."test:unit"]
depends = ["build"]
run = "node test-unit.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const text = generation.files.get('package/demo/chain/BUILD',) ?? '';
            const unitBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.unit"',),) ?? '';
            expect(unitBlock,).toContain('environment="workspace"',);
            expect(unitBlock,).not.toContain('sandbox-setup.ts',);
          },
        },),
        it({
          name: 'inherits a fanout task declared dependency into its descendant targets',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/fanout/package.json', '{"name":"@demo/fanout"}\n',);
            await writeFixtureFile(fixture.root, 'package/demo/fanout/mise.toml', `
[tasks.build]
run = "{{vars.fanout}}"
depends = ["generate:facts"]

[tasks."build:js"]
run = "{{vars.fanout}}"

[tasks."build:js:node"]
run = "node bundle.ts"

[tasks."generate:facts"]
run = "node generate-facts.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const text = generation.files.get('package/demo/fanout/BUILD',) ?? '';
            const blocks = text.split('adhoc_tool(',);
            const blockOf = new Map(blocks.map(function namedBlock(block: string,) {
              const name = /name="([^"]*)"/u.exec(block,)?.[1] ?? '';
              return [name, block,] as const;
            },),);
            expect(blockOf.get('build',),).toContain('":generate.facts"',);
            expect(blockOf.get('build.js',),).toContain('":generate.facts"',);
            expect(blockOf.get('build.js.node',),).toContain('":generate.facts"',);
          },
        },),
        it({
          name: 'names repository inputs a package declares in its external input target and sandbox dependencies',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, '.root-policy.json', '{}\n',);
            await writeFixtureFile(fixture.root, 'doc/root-rule.md', '# rule\n',);
            await writeFixtureFile(fixture.root, 'package/demo/declared/package.json', JSON.stringify({
              name: '@demo/declared',
              pants: {
                inputs: ['./.root-policy.json', 'doc/root-rule.md', 'doc/', './missing.md', '', '/abs', '../up', 42, 'package/demo/declared/src/own.ts',],
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/declared/src/own.ts', 'export {};\n',);
            await writeFixtureFile(fixture.root, 'package/demo/declared/mise.toml', `
[tasks."test:unit"]
run = "node test-unit.ts"
`,);
            await writeFixtureFile(fixture.root, 'package/demo/edge/package.json', JSON.stringify({
              name: '@demo/edge',
              pants: { inputs: 'not-an-array', },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/edge/mise.toml', `
[tasks."test:unit"]
run = "node test-unit.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('files(name="external_inputs_package_demo_declared", sources=[".root-policy.json", "doc/**", "doc/root-rule.md"])',);
            expect(rootBuild,).not.toContain('external_inputs_package_demo_edge',);
            const text = generation.files.get('package/demo/declared/BUILD',) ?? '';
            const unitBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.unit"',),) ?? '';
            expect(unitBlock,).toContain('//:external_inputs_package_demo_declared',);
          },
        },),
        it({
          name: 'tags a task manual when its package declares manual on that task',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/manual/package.json', JSON.stringify({
              name: '@demo/manual',
              pants: {
                tasks: {
                  check: { manual: true, },
                  verify: { manual: false, },
                },
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/manual/mise.toml', `
[tasks.check]
run = "node check.ts"

[tasks.verify]
run = "node verify.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/manual\0check',);
            expect(plan?.tags,).toEqual(['manual'],);
            const text = generation.files.get('package/demo/manual/BUILD',) ?? '';
            const manualBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="check"',),) ?? '';
            const plainBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="verify"',),) ?? '';
            expect(manualBlock,).toContain('tags=["manual"]',);
            expect(plainBlock,).not.toContain('tags=',);
          },
        },),
        it({
          name: 'reads task declarations from a pants-tasks.json sidecar when a package has no package.json',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/rust-only/pants-tasks.json', JSON.stringify({
              tasks: {
                'test:functional': {
                  workspace: true,
                  session: true,
                  manual: true,
                  binaries: ['ip', 'ip6tables'],
                },
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/rust-only/Cargo.toml', '[package]\nname = "rust-only"\nversion = "0.0.1"\n',);
            await writeFixtureFile(fixture.root, 'package/demo/rust-only/mise.toml', `
[tasks."test:functional"]
run = "node test-functional.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/rust-only\0test:functional',);
            expect(plan?.tags,).toEqual(['manual'],);
            expect(plan?.extraBinaries,).toEqual(['ip', 'ip6tables'],);
            expect(plan?.session,).toBe(true,);
            expect(plan?.workspaceReason,).toBe('runs host programs or toolchains from the workspace',);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('system_binary(name="ip", binary_name="ip", fingerprint_args=["-Version"])',);
            expect(rootBuild,).toContain('system_binary(name="ip6tables", binary_name="ip6tables", fingerprint_args=["--version"])',);
            const text = generation.files.get('package/demo/rust-only/BUILD',) ?? '';
            const block = text.split('adhoc_tool(',).find((candidate) => candidate.includes('name="test.functional"',),) ?? '';
            expect(block,).toContain('tags=["manual"]',);
            expect(block,).toContain('runnable_dependencies=["//:ip", "//:ip6tables"]',);
            expect(block,).toContain('environment="workspace"',);
            expect(block,).toContain('cache_scope="session"',);
          },
        },),
        it({
          name: 'declares host programs a task runs as system binaries and runnable dependencies',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/programs/package.json', JSON.stringify({
              name: '@demo/programs',
              pants: {
                tasks: {
                  check: { binaries: ['ip', 'ip6tables', 'bash', 'bad/name', '', 42,], },
                },
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/programs/mise.toml', `
[tasks.check]
run = "node check.ts"

[tasks.plain]
run = "node plain.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/programs\0check',);
            expect(plan?.extraBinaries,).toEqual(['bash', 'ip', 'ip6tables',],);
            expect(plan?.session,).toBe(true,);
            expect(plan?.workspaceReason,).toBe('runs host programs or toolchains from the workspace',);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            for (const binary of ['bash', 'ip', 'ip6tables',]) {
              const args = binary === 'ip' ? ['-Version',] : ['--version',];
              expect(rootBuild,).toContain(`system_binary(name="${binary}", binary_name="${binary}", fingerprint_args=${JSON.stringify(args,)})`,);
            }
            const text = generation.files.get('package/demo/programs/BUILD',) ?? '';
            const checkBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="check"',),) ?? '';
            const plainBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="plain"',),) ?? '';
            expect(checkBlock,).toContain('runnable_dependencies=["//:bash", "//:ip", "//:ip6tables"]',);
            expect(checkBlock,).toContain('environment="workspace"',);
            expect(checkBlock,).toContain('cache_scope="session"',);
            expect(plainBlock,).not.toContain('runnable_dependencies=',);
            expect(plainBlock,).toContain('cache_scope="success"',);
          },
        },),
        it({
          name: 'leaves a host program Pants cannot probe on PATH',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/unprobed/package.json', JSON.stringify({
              name: '@demo/unprobed',
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/unprobed/mise.toml', `
[tasks.check]
shell = "node --input-type=module-typescript -e"
run = """
const { spawnSync } = await import('node:child_process')
spawnSync('dbus-send', ['--session', '--type=signal', '/x', 'org.example.X.Ping'])
"""
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/unprobed\0check',);
            expect(plan?.extraBinaries,).toContain('dbus-send',);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).not.toContain('system_binary(name="dbus-send"',);
            const text = generation.files.get('package/demo/unprobed/BUILD',) ?? '';
            expect(text,).not.toContain('//:dbus-send',);
          },
        },),
        it({
          name: 'passes the host session environment to a task that declares a display terminal',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/terminal/package.json', JSON.stringify({
              name: '@demo/terminal',
              pants: {
                tasks: {
                  'verify:terminal': { binaries: ['odytty',], },
                },
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/terminal/mise.toml', `
[tasks."verify:terminal"]
run = "node verify.js"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/terminal\0verify:terminal',);
            expect(plan?.extraEnvNames,).toEqual([
              'DBUS_SESSION_BUS_ADDRESS',
              'DISPLAY',
              'WAYLAND_DISPLAY',
              'XDG_CURRENT_DESKTOP',
              'XDG_RUNTIME_DIR',
              'XDG_SESSION_TYPE',
            ],);
            const text = generation.files.get('package/demo/terminal/BUILD',) ?? '';
            const block = text.split('adhoc_tool(',).find((candidate) => candidate.includes('name="verify.terminal"',),) ?? '';
            expect(block,).toContain('environment="workspace"',);
            expect(block,).toContain('"WAYLAND_DISPLAY"',);
          },
        },),
        it({
          name: 'ignores host programs named only in inline TypeScript comments',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/commented/package.json', JSON.stringify({
              name: '@demo/commented',
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/commented/mise.toml', `
[tasks."comments:inline"]
shell = "node --input-type=module-typescript -e"
run = """
// cargo-mutants is mentioned here only
/* ffmpeg is mentioned here only */
console.log('ok')
"""
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/commented\0comments:inline',);
            expect(plan?.kind,).toBe('node-inline',);
            expect(plan?.extraBinaries,).toEqual([],);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).not.toContain('system_binary(name="cargo-mutants"',);
            expect(rootBuild,).not.toContain('system_binary(name="ffmpeg"',);
          },
        },),
        it({
          name: 'ignores host programs named only in shell comments',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/commented/package.json', JSON.stringify({
              name: '@demo/commented',
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/commented/mise.toml', `
[tasks."comments:shell"]
run = "echo ok && true # cargo-mutants"
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/commented\0comments:shell',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.extraBinaries,).toEqual([],);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).not.toContain('system_binary(name="cargo-mutants"',);
          },
        },),
        it({
          name: 'still counts host programs named by real commands',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/commented/package.json', JSON.stringify({
              name: '@demo/commented',
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/commented/mise.toml', `
[tasks."real:inline"]
shell = "node --input-type=module-typescript -e"
run = """
const opener = '/*'
execFileSync('ffmpeg', ['-version'])
"""

[tasks."real:shell"]
run = "podman ps"
`,);
            const generation = generateRepository(fixture.root,);
            const inlinePlan = generation.packagePlans.get('package/demo/commented\0real:inline',);
            const shellPlan = generation.packagePlans.get('package/demo/commented\0real:shell',);
            expect(inlinePlan?.extraBinaries,).toEqual(['ffmpeg'],);
            expect(shellPlan?.extraBinaries,).toEqual(['podman'],);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('system_binary(name="ffmpeg", binary_name="ffmpeg", fingerprint_args=["-version"])',);
            expect(rootBuild,).toContain('system_binary(name="podman", binary_name="podman", fingerprint_args=["--version"])',);
          },
        },),
        it({
          name: 'keeps comment-like text in strings, templates and regular expressions',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/commented/package.json', JSON.stringify({
              name: '@demo/commented',
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/commented/mise.toml', `
[tasks."comment-like:inline"]
shell = "node --input-type=module-typescript -e"
run = """
const ratio = 4 / 2
const pattern = /[/*]/u
const opener = '/*'
const url = 'https://example.test/a//b'
const template = \`/* opener \${1 /* cargo-mutants */} // end */\`
// cargo-mutants
/* ffmpeg */
execFileSync('podman', ['--version'])
"""
`,);
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/commented\0comment-like:inline',);
            expect(plan?.kind,).toBe('node-inline',);
            expect(plan?.extraBinaries,).toEqual(['podman'],);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('system_binary(name="podman", binary_name="podman", fingerprint_args=["--version"])',);
            expect(rootBuild,).not.toContain('system_binary(name="cargo-mutants"',);
            expect(rootBuild,).not.toContain('system_binary(name="ffmpeg"',);
          },
        },),
        it({
          name: 'gives sequence and array tasks session scope when a step starts a privileged program',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/sequence/package.json', JSON.stringify({
              name: '@demo/sequence',
            },),);
            await writeFixtureFile(
              fixture.root,
              'package/demo/sequence/src/helper.ts',
              "import { spawn } from 'node:child_process'\nspawn('sudo', ['id'])\n",
            );
            await writeFixtureFile(
              fixture.root,
              'package/demo/sequence/src/integration.ts',
              "import './helper.ts';\n",
            );
            await writeFixtureFile(fixture.root, 'package/demo/sequence/mise.toml', `
[tasks.child]
run = "podman ps"

[tasks.middle]
run = ["mise run child"]

[tasks."nested:outer"]
run = ["mise run middle"]

[tasks."array:script"]
run = ["mise run child", "node src/integration.ts"]

[tasks."array:argv"]
run = ["sudo id"]
`,);
            const generation = generateRepository(fixture.root,);
            const text = generation.files.get('package/demo/sequence/BUILD',) ?? '';
            for (const [taskName, targetName,] of [
              ['middle', 'middle',],
              ['nested:outer', 'nested.outer',],
              ['array:script', 'array.script',],
              ['array:argv', 'array.argv',],
            ] as const) {
              const plan = generation.packagePlans.get(`package/demo/sequence\0${taskName}`,);
              expect(plan?.session,).toBe(true,);
              expect(plan?.workspaceReason,).toBeDefined();
              const block = text.split('adhoc_tool(',).find((candidate) => candidate.includes(`name="${targetName}"`,),) ?? '';
              expect(block,).toContain('environment="workspace"',);
              expect(block,).toContain('cache_scope="session"',);
            }
            const middleStep = text.split('adhoc_tool(',).find((candidate) => candidate.includes('name="_middle_step_0"',),) ?? '';
            expect(middleStep,).toContain('cache_scope="session"',);
          },
        },),
        it({
          name: 'gives a task only the host programs its own script and its relative imports reach',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/scoped/package.json', JSON.stringify({
              name: '@demo/scoped',
            },),);
            await writeFixtureFile(
              fixture.root,
              'package/demo/scoped/src/entry.ts',
              "import './helper.ts';\n",
            );
            await writeFixtureFile(
              fixture.root,
              'package/demo/scoped/src/helper.ts',
              "import { spawn } from 'node:child_process'\nspawn('podman', ['ps'])\n",
            );
            await writeFixtureFile(
              fixture.root,
              'package/demo/scoped/src/unrelated.ts',
              "import { spawn } from 'node:child_process'\nspawn('notify-send', ['title'])\n",
            );
            await writeFixtureFile(
              fixture.root,
              'package/demo/scoped/src/example.unit.test.ts',
              'console.log("test");\n',
            );
            await writeFixtureFile(fixture.root, 'package/demo/scoped/mise.toml', `
[tasks.entry]
run = "node src/entry.ts"

[tasks.unrelated]
run = "node src/unrelated.ts"

[tasks.tests]
run = "node src/example.unit.test.ts"
`,);
            const generation = generateRepository(fixture.root,);
            for (const [taskName, expected,] of [
              ['entry', ['podman',],],
              ['unrelated', ['notify-send',],],
              ['tests', [],],
            ] as const) {
              const plan = generation.packagePlans.get(`package/demo/scoped\0${taskName}`,);
              expect(plan?.extraBinaries,).toEqual(expected,);
            }
            const text = generation.files.get('package/demo/scoped/BUILD',) ?? '';
            const testsBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="tests"',),) ?? '';
            expect(testsBlock,).not.toContain('runnable_dependencies=',);
            const entryBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="entry"',),) ?? '';
            expect(entryBlock,).toContain('runnable_dependencies=["//:podman"]',);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('system_binary(name="podman"',);
            expect(rootBuild,).toContain('system_binary(name="notify-send"',);
          },
        },),
        it({
          name: 'passes declared environment names through beside shell-read names and leaves undeclared names out',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/env/package.json', JSON.stringify({
              name: '@demo/env',
              pants: {
                tasks: {
                  read: { env: ['NAME_ONE', 'NAME_TWO', 'NAME_ONE',], },
                  shelled: { env: ['DECLARED_SHELL',], },
                },
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/env/src/read.ts', 'export const naming = process.env.UNDECLARED_NAME;\n',);
            await writeFixtureFile(fixture.root, 'package/demo/env/mise.toml', `
[tasks.read]
run = "node read.ts"

[tasks.shelled]
run = "node shelled.ts \\"$SHELL_NAME\\" && echo done"

[tasks.plain]
run = "node plain.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const readPlan = generation.packagePlans.get('package/demo/env\0read',);
            const shelledPlan = generation.packagePlans.get('package/demo/env\0shelled',);
            const plainPlan = generation.packagePlans.get('package/demo/env\0plain',);
            expect(readPlan?.extraEnvNames,).toEqual(['NAME_ONE', 'NAME_TWO',],);
            expect(shelledPlan?.extraEnvNames,).toEqual(['DECLARED_SHELL', 'SHELL_NAME',],);
            expect(plainPlan?.extraEnvNames,).toEqual([],);
            const text = generation.files.get('package/demo/env/BUILD',) ?? '';
            const readBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="read"',),) ?? '';
            const shelledBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="shelled"',),) ?? '';
            const plainBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="plain"',),) ?? '';
            expect(readBlock,).toContain('"NAME_ONE"',);
            expect(readBlock,).toContain('"NAME_TWO"',);
            expect(readBlock.split('"NAME_ONE"',).length - 1,).toBe(1,);
            expect(shelledBlock,).toContain('"DECLARED_SHELL"',);
            expect(shelledBlock,).toContain('"SHELL_NAME"',);
            expect(plainBlock,).not.toContain('"NAME_ONE"',);
            expect(plainBlock,).not.toContain('"UNDECLARED_NAME"',);
          },
        },),
        it({
          name: 'marks declared outputs as workspace session writers, excludes them from package sources, and carries the writer through sequences',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/out/package.json', JSON.stringify({
              name: '@demo/out',
              pants: {
                tasks: {
                  'write:review': {
                    outputs: ['key-helper-service', './key-helper-service', 'questions/current.html', 'questions/evidence/gboard-*', 'logs/',],
                  },
                  sea: { outputs: ['key-helper-service',], },
                },
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/out/mise.toml', `
[tasks."write:review"]
run = "node write-review.mjs build"

[tasks.sea]
run = "node src/sea.ts"

[tasks.binary]
run = ["mise run sea"]
`,);
            const generation = generateRepository(fixture.root,);
            const reviewPlan = generation.packagePlans.get('package/demo/out\0write:review',);
            const seaPlan = generation.packagePlans.get('package/demo/out\0sea',);
            const binaryPlan = generation.packagePlans.get('package/demo/out\0binary',);
            expect(reviewPlan?.writer,).toBe(true,);
            expect(seaPlan?.writer,).toBe(true,);
            expect(binaryPlan?.writer,).toBe(true,);
            const text = generation.files.get('package/demo/out/BUILD',) ?? '';
            expect(text,).toContain('files(name="sources", sources=["**/*", "!dist/**", "!target/**", "!key-helper-service", "!logs/**", "!questions/current.html", "!questions/evidence/gboard-*"])',);
            const reviewBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="write.review"',),) ?? '';
            expect(reviewBlock,).toContain('environment="workspace"',);
            expect(reviewBlock,).toContain('cache_scope="session"',);
            expect(reviewBlock,).not.toContain('workspace_invalidation_sources=',);
            const seaBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="sea"',),) ?? '';
            expect(seaBlock,).toContain('environment="workspace"',);
            expect(seaBlock,).toContain('cache_scope="session"',);
            expect(seaBlock,).not.toContain('sandbox-setup.ts',);
            const binaryBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="binary"',),) ?? '';
            expect(binaryBlock,).toContain('environment="workspace"',);
            expect(binaryBlock,).toContain('cache_scope="session"',);
            expect(binaryBlock,).not.toContain('workspace_invalidation_sources=',);
          },
        },),
        ...([
          {
            label: 'non-array',
            outputs: 'questions/current.html',
            expected: /pants\.tasks\.check\.outputs must be a list of package-relative paths/u,
          },
          {
            label: 'non-string entry',
            outputs: [42,],
            expected: /pants\.tasks\.check\.outputs has a non-string entry 42/u,
          },
          {
            label: 'absolute path',
            outputs: ['/abs.html',],
            expected: /pants\.tasks\.check\.outputs names invalid path "\/abs\.html"/u,
          },
          {
            label: 'parent path',
            outputs: ['../up.html',],
            expected: /pants\.tasks\.check\.outputs names invalid path "\.\.\/up\.html"/u,
          },
          {
            label: 'empty path',
            outputs: [' '],
            expected: /pants\.tasks\.check\.outputs names invalid path " "/u,
          },
        ] as const).map(function invalidOutputCase(testCase,) {
          return it({
            name: `refuses a declared output ${testCase.label} and names the task`,
            fn: async () => {
              const fixture = await makeFixture();
              await writeFixtureFile(fixture.root, 'package/demo/out/package.json', JSON.stringify({
                name: '@demo/out',
                pants: {
                  tasks: {
                    check: { outputs: testCase.outputs, },
                  },
                },
              },),);
              await writeFixtureFile(fixture.root, 'package/demo/out/mise.toml', `
[tasks.check]
run = "node check.ts"
`,);
              expect(() => generateRepository(fixture.root,),).toThrow(testCase.expected,);
            },
          },);
        },),
        ...([
          {
            label: 'invalid name',
            env: ['BAD-NAME',],
            expected: /pants\.tasks\.check\.env names invalid environment variable "BAD-NAME"/u,
          },
          {
            label: 'non-array',
            env: 'NAME_ONE',
            expected: /pants\.tasks\.check\.env must be a list/u,
          },
          {
            label: 'non-string entry',
            env: [42,],
            expected: /pants\.tasks\.check\.env has a non-string entry 42/u,
          },
        ] as const).map(function invalidCase(testCase,) {
          return it({
            name: `refuses a declared environment ${testCase.label} and names the task`,
            fn: async () => {
              const fixture = await makeFixture();
              await writeFixtureFile(fixture.root, 'package/demo/env/package.json', JSON.stringify({
                name: '@demo/env',
                pants: {
                  tasks: {
                    check: { env: testCase.env, },
                  },
                },
              },),);
              await writeFixtureFile(fixture.root, 'package/demo/env/mise.toml', `
[tasks.check]
run = "node check.ts"
`,);
              expect(() => generateRepository(fixture.root,),).toThrow(testCase.expected,);
            },
          },);
        },),
        it({
          name: 'honours a package task placement declaration for workspace and session runs',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/placed/package.json', JSON.stringify({
              name: '@demo/placed',
              pants: {
                tasks: {
                  'test:unit': { workspace: true, session: true, },
                  'test:session': { session: true, },
                  'test:empty': { workspace: false, session: false, },
                  'test:bad': 'not-an-object',
                },
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/placed/mise.toml', `
[tasks."test:unit"]
run = "node test-unit.ts"

[tasks."test:session"]
run = "node test-session.ts"

[tasks."test:empty"]
run = "node test-empty.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const text = generation.files.get('package/demo/placed/BUILD',) ?? '';
            const unitBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.unit"',),) ?? '';
            const sessionBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.session"',),) ?? '';
            const emptyBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="test.empty"',),) ?? '';
            expect(text,).toContain('# Workspace: package declares this task runs in the workspace',);
            expect(unitBlock,).toContain('environment="workspace"',);
            expect(unitBlock,).toContain('cache_scope="session"',);
            expect(unitBlock,).toContain('workspace_invalidation_sources=',);
            expect(sessionBlock,).not.toContain('environment="workspace"',);
            expect(sessionBlock,).toContain('cache_scope="session"',);
            expect(emptyBlock,).not.toContain('environment="workspace"',);
            expect(emptyBlock,).toContain('cache_scope="success"',);
          },
        },),
        it({
          name: 'inlines a fanout task step after the previous ordered step so it cannot race the build',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const blocks = tsText.split('adhoc_tool(',);
            const blockOf = new Map(blocks.map(function namedBlock(block: string,) {
              const name = /name="([^"]*)"/u.exec(block,)?.[1] ?? '';
              return [name, block,] as const;
            },),);
            const checkStep = blockOf.get('_buildAndCheck_step_1',) ?? '';
            expect(checkStep,).toContain('":_buildAndCheck_step_0"',);
            expect(checkStep,).toContain('check-unit.ts',);
            expect(checkStep,).not.toContain('":check"',);
          },
        },),
        it({
          name: 'runs write-carrying, Oxlint-config, watch-build and post-build tasks in the workspace',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const blocks = tsText.split('adhoc_tool(',);
            const blockOf = new Map(blocks.map(function namedBlock(block: string,) {
              const name = /name="([^"]*)"/u.exec(block,)?.[1] ?? '';
              return [name, block,] as const;
            },),);
            for (const name of ['lint.types', 'lint.oxlint', 'watch.build',]) {
              const block = blockOf.get(name,) ?? '';
              expect(block,).toContain('environment="workspace"',);
              expect(block,).not.toContain('sandbox-setup.ts',);
            }
            const afterBuild = blockOf.get('test.after-build',) ?? '';
            expect(afterBuild,).not.toContain('environment="workspace"',);
            expect(afterBuild,).toContain('":build.js.node"',);
            expect(afterBuild,).toContain('":build_outputs"',);
            expect(afterBuild,).toContain('sandbox-setup.ts',);
            for (const name of ['dependencies.lock', 'fixture.builtin-catalog', 'fixture.url-written',]) {
              const block = blockOf.get(name,) ?? '';
              expect(block,).toContain('environment="workspace"',);
              expect(block,).toContain('cache_scope="session"',);
            }
            expect(blockOf.get('lint.oxlint',),).toContain('../../config/oxlint/src/**',);
            expect(blockOf.get('lint.types',),).toContain('cache_scope="success"',);
          },
        },),
        it({
          name: 'keeps a read-only task whose usage names --write in the sandbox',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/ts\0fuzz:coverage',);
            expect(plan?.writer,).toBe(false,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const block = tsText.split('adhoc_tool(',)
              .find((candidate) => candidate.includes('name="fuzz.coverage"',),) ?? '';
            expect(block,).not.toContain('environment="workspace"',);
            expect(block,).toContain('cache_scope="success"',);
          },
        },),
        it({
          name: 'runs OpenTofu packages in the workspace so provider cache and state stay in the checkout',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/tofu\0plan',);
            expect(plan?.kind,).toBe('argv',);
            const text = generation.files.get('package/demo/tofu/BUILD',) ?? '';
            const block = text.split('adhoc_tool(',).find((part) => part.includes('name="plan"',),) ?? '';
            expect(block,).toContain('environment="workspace"',);
            expect(block,).not.toContain('sandbox-setup.ts',);
          },
        },),
        it({
          name: 'passes usage spec defaults to targets as mise usage_ variables',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/tofu\0probe:usage',);
            expect(plan?.kind,).toBe('argv',);
            expect(plan?.extraEnv,).toMatchObject({
              usage_host: 'nginx.org',
              usage_count: '20',
            },);
            const text = generation.files.get('package/demo/tofu/BUILD',) ?? '';
            expect(text,).toContain('"usage_host=nginx.org"',);
            expect(text,).toContain('"usage_count=20"',);
          },
        },),
        it({
          name: 'runs tasks that invoke git in the workspace because a sandbox has no git metadata',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const text = generation.files.get('package/demo/ts/BUILD',) ?? '';
            for (const name of ['git.log', 'git.argv',]) {
              const block = text.split('adhoc_tool(',).find((part) => part.includes(`name="${name}"`,),) ?? '';
              expect(block,).toContain('environment="workspace"',);
              expect(block,).not.toContain('sandbox-setup.ts',);
            }
          },
        },),
        it({
          name: 'keeps an Oxlint plugin package own build outputs out of its workspace invalidation sources',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const text = generation.files.get('package/oxlint-plugin/shared/BUILD',) ?? '';
            const block = text.split('adhoc_tool(',).find((part) => part.includes('name="build"',),) ?? '';
            expect(block,).toContain('environment="workspace"',);
            expect(block,).toContain('workspace_invalidation_sources=',);
            expect(block,).not.toContain('"../**"',);
            expect(block,).toContain('"../*/src/**"',);
          },
        },),
        it({
          name: 'runs a run task in the workspace with session scope and no invalidation list',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const tsText = generation.files.get('package/demo/ts/BUILD',) ?? '';
            const runBlock = tsText.split('adhoc_tool(',)
              .find((part) => part.includes('name="run"',),) ?? '';
            expect(runBlock,).toContain('environment="workspace"',);
            expect(runBlock,).toContain('cache_scope="session"',);
            expect(runBlock,).not.toContain('sandbox-setup.ts',);
          },
        },),
        it({
          name: 'resolves extends against task templates before sibling tasks',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const plan = generation.packagePlans.get('package/demo/extends\0lint:types:check',);
            expect(plan?.kind,).toBe('node-inline',);
            expect(plan?.args,).toEqual(['--input-type=module-typescript', '-e', "console.log('typecheck')",],);
          },
        },),
        it({
          name: 'reads timeout overrides and refuses a non-positive one',
          fn: async () => {
            const fixture = await makeFixture();
            const config = readToml(join(fixture.root, 'package/demo/rust/mise.toml',),);
            const task = {
              name: 'slow',
              raw: { run: 'node slow.ts', timeout: 120, },
              merged: { run: 'node slow.ts', timeout: 120, },
              vars: {},
              packagePath: 'package/demo/rust',
            };
            const repo = {
              namesByPackage: new Map([['package/demo/rust', new Set(['slow',]),],],),
              packages: ['package/demo/rust',],
              rootConfig: {},
              rootVars: {},
              templates: {},
            };
            expect(planTask({ task, repo, },).timeout,).toBe(120,);
            expect(planTask({ task: { ...task, merged: { run: 'node slow.ts', timeout: 0, }, }, repo, },).kind,).toBe('unsupported',);
            config;
          },
        },),
      ],
    },),
    describe({
      name: 'generateRepository and check',
      children: [
        it({
          name: 'writes the same sandbox-deps.json when two checkouts link the same package to different store hashes',
          fn: async () => {
            const first = await makeFixture();
            const second = await makeFixture();
            await writeDependencyLockfile(first.root,);
            await writeDependencyLockfile(second.root,);
            const storeRoot = join(first.root, 'store',);
            await writeStoreSlot({ root: first.root, storeRoot, hash: 'firsthash', link: true, },);
            await writeStoreSlot({ root: second.root, storeRoot, hash: 'secondhash', link: true, },);
            const firstRun = runSandboxDepsWriter({ root: first.root, storeRoot, },);
            const secondRun = runSandboxDepsWriter({ root: second.root, storeRoot, },);
            expect(firstRun.status,).toBe(0,);
            expect(secondRun.status,).toBe(0,);
            const firstText = await readFile(join(first.root, 'sandbox-deps.json',), 'utf8',);
            const secondText = await readFile(join(second.root, 'sandbox-deps.json',), 'utf8',);
            expect(firstText,).toBe(secondText,);
            expect(JSON.parse(firstText,),).toEqual({
              packages: {
                '.': {
                  [FIXTURE_STORE_PACKAGE]: {
                    kind: 'store',
                    version: FIXTURE_STORE_VERSION,
                  },
                },
                'package/demo/ts': {
                  '@monochromatic-dev/config-typescript': {
                    kind: 'workspace',
                    path: 'package/config/typescript',
                  },
                },
              },
            },);
          },
        },),
        it({
          name: 'writes sandbox-deps.json from the lockfile when node_modules is absent',
          fn: async () => {
            const fixture = await makeFixture();
            await rm(join(fixture.root, 'node_modules',), { recursive: true, force: true, },);
            await writeDependencyLockfile(fixture.root,);
            expect(runCli(['--write', '--sandbox-deps-only', '--root', fixture.root,],),).toBe(0,);
            const manifest = JSON.parse(await readFile(join(fixture.root, 'sandbox-deps.json',), 'utf8',),) as {
              readonly packages?: Record<string, Record<string, unknown>>;
            };
            expect(manifest,).toEqual({
              packages: {
                '.': {
                  [FIXTURE_STORE_PACKAGE]: {
                    kind: 'store',
                    version: FIXTURE_STORE_VERSION,
                  },
                },
                'package/demo/ts': {
                  '@monochromatic-dev/config-typescript': {
                    kind: 'workspace',
                    path: 'package/config/typescript',
                  },
                },
              },
            },);
          },
        },),
        it({
          name: 'generates the same BUILD files with and without node_modules',
          fn: async () => {
            const installed = await makeFixture();
            const bare = await makeFixture();
            await rm(join(bare.root, 'node_modules',), { recursive: true, force: true, },);
            expect(
              [...generateRepository(bare.root,).files],
            ).toEqual(
              [...generateRepository(installed.root,).files],
            );
          },
        },),
        it({
          name: 'generates identical BUILD files for checkouts that differ only in ignored files',
          fn: async () => {
            const clean = await makeFixture();
            const withIgnored = await makeFixture();
            await Promise.all([clean, withIgnored,].map(async function prepare(fixture,) {
              await writeFixtureFile(
                fixture.root,
                '.gitignore',
                '.browserslistrc.resolved.local.json\n*.tsbuildinfo\nmutants.out/\nignored-source.ts\n.local.input\n',
              );
              await writeFixtureFile(
                fixture.root,
                'package/demo/ts/package.json',
                `${JSON.stringify({
                  name: '@demo/ts',
                  pants: { inputs: ['.local.input',], },
                },)}\n`,
              );
              await commitFixtureCheckout(fixture.root,);
            },),);
            await writeFixtureFile(withIgnored.root, '.browserslistrc.resolved.local.json', '[]\n',);
            await writeFixtureFile(withIgnored.root, '.local.input', 'local\n',);
            await writeFixtureFile(withIgnored.root, 'package/demo/ts/tsconfig.tsbuildinfo', '{}\n',);
            await writeFixtureFile(withIgnored.root, 'package/demo/ts/mutants.out/report.txt', 'ignored\n',);
            await writeFixtureFile(
              withIgnored.root,
              'package/demo/ts/ignored-source.ts',
              "execFileSync('ffmpeg', ['-version'])\n",
            );
            expect(
              [...generateRepository(withIgnored.root,).files],
            ).toEqual(
              [...generateRepository(clean.root,).files],
            );
          },
        },),
        it({
          name: 'writes build files that check as clean, and names each differing or missing file',
          fn: async () => {
            const fixture = await makeFixture();
            writeBuilds({ rootDir: fixture.root, },);
            const clean = checkBuilds({ rootDir: fixture.root, },);
            expect(clean.differences,).toEqual([],);
            await writeFile(join(fixture.root, 'package/demo/rust/BUILD',), 'drifted\n',);
            const drifted = checkBuilds({ rootDir: fixture.root, },);
            expect(drifted.differences,).toEqual(['differs: package/demo/rust/BUILD',],);
            expect(runCli(['--check', '--root', fixture.root,],),).toBe(1,);
          },
        },),
        it({
          name: 'names sandbox-deps.json when it differs from the lockfile',
          fn: async () => {
            const fixture = await makeFixture();
            writeBuilds({ rootDir: fixture.root, },);
            expect(checkBuilds({ rootDir: fixture.root, },).differences,).toEqual([],);
            await writeFile(
              join(fixture.root, 'sandbox-deps.json',),
              '{"packages":{}}\n',
            );
            expect(checkBuilds({ rootDir: fixture.root, },).differences,).toEqual([
              'differs: sandbox-deps.json',
            ],);
            expect(runCli(['--check', '--root', fixture.root,],),).toBe(1,);
            await rm(join(fixture.root, 'sandbox-deps.json',),);
            expect(checkBuilds({ rootDir: fixture.root, },).differences,).toEqual([
              'missing: sandbox-deps.json',
            ],);
          },
        },),
        it({
          name: 'writes only sandbox-deps.json for --write --sandbox-deps-only',
          fn: async () => {
            const fixture = await makeFixture();
            expect(runCli(['--write', '--sandbox-deps-only', '--root', fixture.root,],),).toBe(0,);
            expect(await readdir(fixture.root,),).not.toContain('BUILD',);
            const manifest = JSON.parse(await readFile(join(fixture.root, 'sandbox-deps.json',), 'utf8',),) as {
              readonly packages?: Record<string, unknown>;
            };
            expect(Object.hasOwn(manifest.packages ?? {}, '.',),).toBe(true,);
          },
        },),
        it({
          name: 'writes no sandbox-deps.json without a lockfile and refuses --sandbox-deps-only without --write',
          fn: async () => {
            const fixture = await makeFixture();
            await rm(join(fixture.root, 'pnpm-lock.yaml',),);
            expect(runCli(['--write', '--sandbox-deps-only', '--root', fixture.root,],),).toBe(0,);
            expect(await readdir(fixture.root,),).not.toContain('sandbox-deps.json',);
            expect(runCli(['--sandbox-deps-only', '--root', fixture.root,],),).toBe(2,);
          },
        },),
        it({
          name: 'checks that every generated target carries the root .gitignore input',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            for (const [path, text] of generation.files) {
              const blocks = text.split('adhoc_tool(',).slice(1,);
              for (const block of blocks) {
                expect(block.includes('"//:gitignore"',),).toBe(true,);
              }
            }
          },
        },),
        it({
          name: 'probes system binaries with their version argument',
          fn: async () => {
            const fixture = await makeFixture();
            const configPath = join(fixture.root, 'package/demo/ts/mise.toml',);
            const currentConfig = await readFile(configPath, 'utf8',);
            await writeFixtureFile(
              fixture.root,
              'package/demo/ts/mise.toml',
              `${currentConfig}\n[tasks.play]\nrun = "ffplay sample.mp3"\n`,
            );
            const generation = generateRepository(fixture.root,);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('system_binary(name="node", binary_name="node", fingerprint_args=["--version"])',);
            expect(rootBuild,).toContain('system_binary(name="ffplay", binary_name="ffplay", fingerprint_args=["-version"])',);
          },
        },),
        it({
          name: 'applies leading environment assignments to a single task invocation',
          fn: async () => {
            const fixture = await makeFixture();
            const configPath = join(fixture.root, 'package/demo/ts/mise.toml',);
            const currentConfig = await readFile(configPath, 'utf8',);
            await writeFixtureFile(
              fixture.root,
              'package/demo/ts/mise.toml',
              `${currentConfig}
[tasks."verify:live"]
shell = "node --input-type=module-typescript -e"
run = "console.log('live')"

[tasks."verify:installed"]
run = "CHECK_INSTALLED=1 mise run //package/demo/ts:verify:live"

[tasks."forward:with-env"]
run = "CHECK_ARGUMENTS=1 mise run //package/demo/ts:test:unit -- file.ts"
`,
            );
            const generation = generateRepository(fixture.root,);
            const installed = generation.packagePlans.get('package/demo/ts\0verify:installed',);
            expect(installed?.kind,).toBe('node-inline',);
            expect(installed?.extraEnv?.CHECK_INSTALLED,).toBe('1',);
            expect(installed?.extraEnv?.MISE_TASK_NAME,).toBe('//package/demo/ts:verify:live',);
            const forwarded = generation.packagePlans.get('package/demo/ts\0forward:with-env',);
            expect(forwarded?.kind,).toBe('argv',);
            expect(forwarded?.argv,).toContain('file.ts',);
            expect(forwarded?.extraEnv?.CHECK_ARGUMENTS,).toBe('1',);
          },
        },),
        it({
          name: 'probes ip with the version flag iproute2 accepts',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/network/package.json', JSON.stringify({
              name: '@demo/network',
              pants: {
                tasks: {
                  check: { binaries: ['ip', 'ip6tables',], },
                },
              },
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/network/mise.toml', `
[tasks.check]
run = "node check.ts"
`,);
            const generation = generateRepository(fixture.root,);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('system_binary(name="ip", binary_name="ip", fingerprint_args=["-Version"])',);
            expect(rootBuild,).toContain('system_binary(name="ip6tables", binary_name="ip6tables", fingerprint_args=["--version"])',);
          },
        },),
        it({
          name: 'gives watch targets a long default timeout unless the task sets its own',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'package/demo/watch/package.json', JSON.stringify({
              name: '@demo/watch',
            },),);
            await writeFixtureFile(fixture.root, 'package/demo/watch/mise.toml', `
[tasks."watch:build"]
run = "node watch.ts"

[tasks."watch:own"]
timeout = "1h"
run = "node watch-own.ts"

[tasks.build]
run = "node build.ts"
`,);
            const generation = generateRepository(fixture.root,);
            expect(generation.packagePlans.get('package/demo/watch\0watch:build',)?.timeout,).toBe(86_400,);
            expect(generation.packagePlans.get('package/demo/watch\0watch:own',)?.timeout,).toBe(3_600,);
            expect(generation.packagePlans.get('package/demo/watch\0build',)?.timeout,).toBe(900,);
            expect(generation.rootPlans.get('watch:build',)?.timeout,).toBe(86_400,);
            const text = generation.files.get('package/demo/watch/BUILD',) ?? '';
            const watchBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="watch.build"',),) ?? '';
            const ownBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="watch.own"',),) ?? '';
            const buildBlock = text.split('adhoc_tool(',).find((block) => block.includes('name="build"',),) ?? '';
            expect(watchBlock,).toContain('timeout=86400,',);
            expect(ownBlock,).toContain('timeout=3600,',);
            expect(buildBlock,).toContain('timeout=900,',);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('timeout=86400,',);
          },
        },),
        it({
          name: 'puts a 900 second timeout on every target',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            for (const [path, text] of generation.files) {
              const timeouts = [...text.matchAll(/timeout=(\d+),/gu)].map((match) => Number(match[1],),);
              expect(timeouts.length,).toBeGreaterThan(0,);
              for (const timeout of timeouts) {
                expect(timeout,).toBeGreaterThanOrEqual(900,);
              }
            }
          },
        },),
        it({
          name: 'resolves root fanout addresses whose task names contain colons',
          fn: async () => {
            const fixture = await makeFixture();
            const generation = generateRepository(fixture.root,);
            const rootBuild = generation.files.get('BUILD',) ?? '';
            expect(rootBuild,).toContain('//package/demo/ts:watch.build',);
            expect(rootBuild,).not.toContain('://',);
          },
        },),
        it({
          name: 'writes only the named package and root when a package is passed',
          fn: async () => {
            const fixture = await makeFixture();
            writeBuilds({ rootDir: fixture.root, packagePath: 'package/demo/ts', },);
            expect(await readFile(join(fixture.root, 'package/demo/ts/BUILD',), 'utf8',),).toContain('files(name="sources"',);
            expect(await readFile(join(fixture.root, 'BUILD',), 'utf8',),).toContain('files(name="gitignore"',);
          },
        },),
        it({
          name: 'writes only the root BUILD and sandbox-deps.json for --write --root-only',
          fn: async () => {
            const fixture = await makeFixture();
            expect(runCli(['--write', '--root-only', '--root', fixture.root,],),).toBe(0,);
            expect(await readFile(join(fixture.root, 'BUILD',), 'utf8',),).toContain('files(name="gitignore"',);
            expect(await readFile(join(fixture.root, 'sandbox-deps.json',), 'utf8',),).toContain('"packages"',);
            const packageEntries = await readdir(join(fixture.root, 'package/demo/ts',),);
            expect(packageEntries,).not.toContain('BUILD',);
          },
        },),
        it({
          name: 'writes only the root BUILD and leaves sandbox-deps.json alone for --write --root-build-only',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(fixture.root, 'sandbox-deps.json', 'sentinel\n',);
            expect(runCli(['--write', '--root-build-only', '--root', fixture.root,],),).toBe(0,);
            expect(await readFile(join(fixture.root, 'BUILD',), 'utf8',),).toContain('files(name="gitignore"',);
            expect(await readFile(join(fixture.root, 'sandbox-deps.json',), 'utf8',),).toBe('sentinel\n',);
            const packageEntries = await readdir(join(fixture.root, 'package/demo/ts',),);
            expect(packageEntries,).not.toContain('BUILD',);
          },
        },),
        it({
          name: 'refuses --root-only and --root-build-only outside --write or combined with each other or --sandbox-deps-only',
          fn: async () => {
            const fixture = await makeFixture();
            expect(runCli(['--check', '--root-only', '--root', fixture.root,],),).toBe(2,);
            expect(runCli(['--check', '--root-build-only', '--root', fixture.root,],),).toBe(2,);
            expect(runCli(['--write', '--root-only', '--root-build-only', '--root', fixture.root,],),).toBe(2,);
            expect(runCli(['--write', '--root-only', '--sandbox-deps-only', '--root', fixture.root,],),).toBe(2,);
          },
        },),
      ],
    },),
  ],
},);
