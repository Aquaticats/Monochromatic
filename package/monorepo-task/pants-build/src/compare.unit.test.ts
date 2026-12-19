/**
 Comparison of each generated task through task-run and Pants in fresh copies,
 including path-only, timestamp-only and real file differences, unsupported
 tasks, root tasks, status mismatches and deadlines.
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */

import { spawn as spawnProcess, } from 'node:child_process';
import { once, } from 'node:events';
import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  readlink,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  classifyTextDifference,
  compareRunners,
  createFreshCopy,
  formatCompareReport,
  parseCompareCli,
  removeFreshCopy,
  runCompareCli,
  selectCompareTasks,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Write a file under a fixture root, creating parent folders.

 @param root - fixture root

 @param relativePath - file path relative to the root

 @param text - file contents
 */
async function writeFixtureFile(root: string, relativePath: string, text: string,): Promise<void> {
  const absolute = join(root, relativePath,);
  await mkdir(join(absolute, '..',), { recursive: true, },);
  await writeFile(absolute, text,);
}

/**
 Fixture repository with fake runners in a separate folder.

 @returns fixture and runner paths
 */
async function makeFixture(): Promise<{
  readonly root: string;
  readonly taskRunCommand: string;
  readonly pantsCommand: string;
  readonly workDir: string;
  readonly orphanMarker: string;
  readonly publishOutput: string;
}> {
  const fixture = await mkdtempDisposable(join(scratchRoot(), 'pants-compare-fixture-',),);
  const runner = await mkdtempDisposable(join(scratchRoot(), 'pants-compare-runner-',),);
  const work = await mkdtempDisposable(join(scratchRoot(), 'pants-compare-work-',),);
  const root = fixture.path;
  await writeFixtureFile(root, 'pants.toml', '[GLOBAL]\npants_version = "2.33.2"\n',);
  await writeFixtureFile(root, 'BUILD', 'system_binary(\n    name="git_system_binary",\n    binary_name="git",\n)\n\nsystem_binary(name="ffmpeg", binary_name="ffmpeg", fingerprint_args=["-version"])\n',);
  await mkdir(join(root, 'node_modules',), { recursive: true, },);
  await writeFixtureFile(root, 'pnpm-lock.yaml', "lockfileVersion: '9.0'\nimporters:\n  .:\n",);
  await writeFixtureFile(root, 'package/monorepo-task/pants-build/src/sandbox-setup.ts', '// fixture setup\n',);
  await writeFixtureFile(root, 'mise.toml', `
[tasks.same]
run = "node same.js"

[tasks.rootsame]
run = "node same.js"

[tasks.rootpath]
run = "node path.js"

[tasks.rootstamp]
run = "node stamp.js"

[tasks.rootreal]
run = "node real.js"

[tasks.rootunsupported]
run = "FOO=1 node x.js"
`,);
  await writeFixtureFile(root, 'package/demo/ts/package.json', `${JSON.stringify({
    name: '@demo/ts',
    dependencies: {
      '@demo/dep': 'workspace:*',
    },
    pants: {
      tasks: {
        'publish:match': { env: ['TASK_DEFINED_ONLY'], },
        'publish:differ': { env: ['TASK_DEFINED_ONLY'], },
        'probe:path': { env: ['TASK_DEFINED_ONLY'], },
        'probe:ambient': { env: ['TASK_DEFINED_ONLY'], },
        'probe:own': { env: ['TASK_DEFINED_ONLY'], },
        'probe:wrapped': { env: ['TASK_DEFINED_ONLY'], },
        'probe:nodeinline': { env: ['TASK_DEFINED_ONLY'], },
        'probe:sequence': { env: ['TASK_DEFINED_ONLY'], binaries: ['ffmpeg'], },
        'probe:bash': { env: ['TASK_DEFINED_ONLY'], },
        'probe:group': { env: ['TASK_DEFINED_ONLY'], binaries: ['git'], },
      },
    },
  },)}\n`,);
  await writeFixtureFile(root, 'package/demo/ts/mise.toml', `
[tasks.same]
run = "node same.js"

[tasks.pathonly]
run = "node path.js"

[tasks.stamponly]
run = "node stamp.js"

[tasks.stampfilename]
run = "node stampfilename.js"

[tasks.both]
run = "node both.js"

[tasks.realdiff]
run = "node real.js"

[tasks.statusdiff]
run = "node status.js"

[tasks.onlyone]
run = "node only.js"

[tasks.fresh]
run = "node fresh.js"

[tasks.targetdiff]
run = "node target.js"

[tasks.readsdist]
run = "node readsdist.js"

[tasks.cachediff]
run = "node cache.js"

[tasks.hang]
timeout = 1
run = "node hang.js"

[tasks.unsupported]
run = "FOO=1 node x.js"

[tasks.distcopied]
run = "node dist.js"

[tasks.orphan]
run = "node orphan.js"

[tasks.wrappedstatus]
run = "node wrapped.js"

[tasks.pantsengineerror]
run = "node engine.js"

[tasks.targetcopied]
run = "node target.js"

[tasks.depcopied]
run = "node dep.js"

[tasks.unrelatedabsent]
run = "node unrelated.js"

[tasks.crossdep]
depends = ["//package/demo/tool:build"]

[tasks.cacheonly]
run = "node cache.js"

[tasks.release]
run = "node release.js"

[tasks."publish:match"]
run = "node publish.js"

[tasks."publish:differ"]
env = { PROBE_DIFFERENCE = "same" }
run = "node publish.js"

[tasks.masked]
run = "node masked.js"

[tasks.maskedreal]
run = "node masked.js"

[tasks.commitwrite]
run = "node commitwrite.js"

[tasks.seesold]
run = "node seesold.js"

[tasks."probe:path"]
run = "node publish.js"

[tasks."probe:ambient"]
run = "node publish.js"

[tasks."probe:defined-missing"]
run = "node publish.js"

[tasks."probe:own"]
run = "node publish.js"

[tasks."probe:wrapped"]
run = "node publish.js --target site"

[tasks."probe:nodeinline"]
run = "node --input-type=module-typescript -e 'const x = 1'"

[tasks."probe:sequence"]
depends = ["probe:nodeinline"]

[tasks."probe:bash"]
run = "node publish.js"

[tasks."probe:group"]
run = [{ tasks = ["probe:group-child"] }]

[tasks."probe:group-child"]
run = "node publish.js"
`,);
  await writeFixtureFile(root, 'package/demo/dep/package.json', '{"name":"@demo/dep"}\n',);
  await writeFixtureFile(root, 'package/demo/dep/mise.toml', '[tasks.build]\nrun = "node dep.js"\n',);
  await writeFixtureFile(root, 'package/demo/tool/package.json', '{"name":"@demo/tool"}\n',);
  await writeFixtureFile(root, 'package/demo/tool/mise.toml', '[tasks.build]\nrun = "node tool.js"\n',);
  await writeFixtureFile(root, 'package/unrelated/other/package.json', '{"name":"@demo/unrelated"}\n',);
  await writeFixtureFile(root, 'package/unrelated/other/mise.toml', '[tasks.build]\nrun = "node other.js"\n',);
  await writeFixtureFile(root, '.config/mise/conf.d/20-env.toml', `
[env]
TASK_DEFINED_ONLY = "from-repository-mise-config"
_.path = [".cache/example-bin"]
`,);
  const orphanMarker = join(runner.path, 'orphan-pid.txt',);
  const publishOutput = join(runner.path, 'published.txt',);
  const publishScript = join(runner.path, 'publish-run.js',);
  await writeFixtureFile(
    root,
    'package/demo/ts/publish.js',
    `const { writeFileSync } = require('node:fs'); writeFileSync(${JSON.stringify(publishOutput)}, 'published\\n');\n`,
  );
  await writeFile(publishScript, "const { writeFileSync } = require('node:fs'); writeFileSync(process.env.PUBLISH_OUTPUT, 'published\\n');\n",);
  function runnerSourceOf(arm: string,): string {
    return `#!${process.execPath}
import { spawnSync } from 'node:child_process'
import { existsSync, mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
const ARM = ${JSON.stringify(arm,)}
const SOURCE_ROOT = ${JSON.stringify(root,)}
const GIT_PROGRAM = ${JSON.stringify(standingGitProgram,)}
const GIT_ENV = ${JSON.stringify(fixtureGitEnvironment(),)}
const spec = process.argv.at(-1) ?? ''
if (ARM === 'task-run' && spec.startsWith('//:')) {
  console.error('root task-run spec must be a bare task name')
  process.exit(8)
}
const task = spec.startsWith('//') ? spec.slice(spec.indexOf(':') + 1).replaceAll('.', ':') : spec
const cwd = process.cwd()
if (existsSync(join(cwd, 'fresh-marker.txt'))) {
  console.error('copy was not fresh')
  process.exit(9)
}
writeFileSync(join(cwd, 'fresh-marker.txt'), 'seen\\n')
if (task === 'distcopied' && !existsSync(join(cwd, 'package/demo/ts/dist/built.txt'))) {
  process.exit(10)
}
if (process.env.PANTS_BUILD_COMPARE_PROBE_CAPTURE) {
  if (task === 'probe:path') {
    const childEnv = { ...process.env, PATH: join(cwd, 'copy-bin') + ':' + (process.env.PATH ?? '') }
    if (ARM === 'task-run') {
      childEnv.AMBIENT_PATH_CASE = 'host-machine-value'
    }
    spawnSync('node', [${JSON.stringify(publishScript)}, '--path'], { cwd, env: childEnv, stdio: 'inherit' })
    process.exit(0)
  }
  if (task === 'probe:ambient') {
    const childEnv = { ...process.env }
    if (ARM === 'task-run') {
      childEnv.AMBIENT_ONLY_VARIABLE = 'host-machine-value'
    }
    spawnSync('node', [${JSON.stringify(publishScript)}, '--ambient'], { cwd, env: childEnv, stdio: 'inherit' })
    process.exit(0)
  }
  if (task === 'probe:defined-missing') {
    spawnSync('node', [${JSON.stringify(publishScript)}, '--defined-missing'], { cwd, env: process.env, stdio: 'inherit' })
    process.exit(0)
  }
  if (task === 'probe:own') {
    const packageDir = join(cwd, 'package/demo/ts')
    spawnSync('node', ['publish.js'], { cwd: packageDir, env: process.env, stdio: 'inherit' })
    spawnSync('node', ['dependency-' + ARM + '.js'], { cwd: packageDir, env: process.env, stdio: 'inherit' })
    process.exit(0)
  }
  if (task === 'probe:wrapped') {
    if (ARM === 'task-run') {
      spawnSync('bash', ['-c', 'node publish.js --target site', 'task-run'], { cwd, env: process.env, stdio: 'inherit' })
    }
    else {
      spawnSync('node', ['publish.js', '--target', 'site'], { cwd, env: process.env, stdio: 'inherit' })
    }
    process.exit(0)
  }
  if (task === 'probe:nodeinline') {
    if (ARM === 'task-run') {
      const script = ['', "const { execFileSync, spawn } = await import('node:child_process')", '{', 'const x = 1', '', '}', ''].join(String.fromCharCode(10))
      spawnSync('node', ['--input-type=module-typescript', '-e', script], { cwd, env: process.env, stdio: 'inherit' })
    }
    else {
      spawnSync('node', ['--input-type=module-typescript', '-e', 'const x = 1'], { cwd, env: process.env, stdio: 'inherit' })
    }
    process.exit(0)
  }
  if (task === 'probe:sequence') {
    if (ARM === 'pants') {
      spawnSync('sh', ['-c', 'true'], { cwd, env: process.env, stdio: 'inherit' })
      spawnSync('ffmpeg', ['-version'], { cwd, env: process.env, stdio: 'inherit' })
    }
    spawnSync('node', ['publish.js', '--target', 'site'], { cwd, env: process.env, stdio: 'inherit' })
    process.exit(0)
  }
  if (task === 'probe:bash') {
    const packageDir = join(cwd, 'package/demo/ts')
    if (ARM === 'task-run') {
      spawnSync('bash', ['-c', 'node publish.js', 'task-run'], { cwd: packageDir, env: process.env, stdio: 'inherit' })
    }
    else {
      spawnSync('node', ['publish.js'], { cwd: packageDir, env: process.env, stdio: 'inherit' })
    }
    process.exit(0)
  }
  if (task === 'probe:group') {
    const packageDir = join(cwd, 'package/demo/ts')
    if (ARM === 'pants') {
      spawnSync('git', ['config', '-lz', '--show-origin', '--no-includes', '--show-scope', '--name-only'], { cwd: packageDir, env: process.env, stdio: 'inherit' })
    }
    spawnSync('node', ['publish.js'], { cwd: packageDir, env: process.env, stdio: 'inherit' })
    process.exit(0)
  }
  if (task === 'publish:match' || task === 'publish:differ') {
    const region = task === 'publish:differ' && ARM === 'pants' ? 'eu' : 'us'
    const childEnv = { ...process.env, PUBLISH_OUTPUT: ${JSON.stringify(publishOutput)}, UNDECLARED_HOST_VARIABLE: ARM }
    if (task === 'publish:differ') {
      childEnv.PROBE_DIFFERENCE = ARM
    }
    spawnSync('node', [${JSON.stringify(publishScript)}, '--target', 'site', '--region', region], { cwd, env: childEnv, stdio: 'inherit' })
    process.exit(0)
  }
}
if (task === 'commitwrite') {
  if (ARM === 'task-run') {
    writeFileSync(join(SOURCE_ROOT, 'source-change.txt'), 'new\\n')
    const added = spawnSync(GIT_PROGRAM, ['-C', SOURCE_ROOT, 'add', '--', 'source-change.txt'], { cwd: SOURCE_ROOT, env: GIT_ENV, stdio: 'ignore' })
    const committed = spawnSync(GIT_PROGRAM, ['-C', SOURCE_ROOT, '-c', 'user.name=Fixture', '-c', 'user.email=fixture@example.invalid', 'commit', '--quiet', '-m', 'source change', '--', 'source-change.txt'], { cwd: SOURCE_ROOT, env: GIT_ENV, stdio: 'ignore' })
    if (added.status !== 0 || committed.status !== 0) {
      process.exit(11)
    }
  }
} else if (task === 'seesold') {
  if (existsSync(join(cwd, 'source-change.txt'))) {
    process.exit(12)
  }
} else if (task === 'orphan') {
  if (ARM === 'pants') {
    const { spawn } = await import('node:child_process')
    const source = 'const fs = require(\\'node:fs\\'); fs.writeFileSync(' + JSON.stringify(${JSON.stringify(orphanMarker)})
      + ', String(process.pid)); fs.mkdirSync(\\'orphan-churn\\', { recursive: true });'
      + ' fs.writeFileSync(\\'orphan-churn/x\\', \\'x\\'); setInterval(() => {}, 1000)'
    const child = spawn(process.execPath, ['-e', source], { cwd, detached: true, stdio: 'ignore' })
    child.unref()
    await new Promise((resolveWait) => setTimeout(resolveWait, 400))
  }
  await new Promise((resolveWait) => setTimeout(resolveWait, 10000))
} else if (task === 'same' || task === 'rootsame') {
  writeFileSync(join(cwd, 'shared.txt'), 'same\\n')
} else if (task === 'pathonly' || task === 'rootpath') {
  writeFileSync(join(cwd, 'path.txt'), 'root=' + cwd + '\\n')
} else if (task === 'stamponly' || task === 'rootstamp') {
  writeFileSync(join(cwd, 'stamp.txt'), 'generatedAt=' + (ARM === 'task-run' ? '2026-12-17T10:00:00Z' : '2026-12-17T11:22:33Z') + '\\n')
} else if (task === 'stampfilename') {
  const stamp = ARM === 'task-run' ? '2026-12-17T10-00-00Z' : '2026-12-17T11-22-33Z'
  mkdirSync(join(cwd, 'package/demo/ts/dist'), { recursive: true })
  writeFileSync(join(cwd, 'package/demo/ts/dist/deps-' + stamp + '.html'), 'same report\\n')
} else if (task === 'both') {
  writeFileSync(join(cwd, 'both.txt'), 'root=' + cwd + '\\ngeneratedAt=' + (ARM === 'task-run' ? '2026-12-17T10:00:00Z' : '2026-12-17T11:22:33Z') + '\\n')
} else if (task === 'realdiff' || task === 'rootreal') {
  writeFileSync(join(cwd, 'real.txt'), ARM === 'task-run' ? 'left\\n' : 'right\\n')
} else if (task === 'statusdiff') {
  process.exit(ARM === 'task-run' ? 0 : 3)
} else if (task === 'onlyone') {
  if (ARM === 'task-run') {
    writeFileSync(join(cwd, 'only.txt'), 'only\\n')
  }
} else if (task === 'fresh') {
  writeFileSync(join(cwd, 'fresh.txt'), 'fresh\\n')
} else if (task === 'targetdiff') {
  mkdirSync(join(cwd, 'target'), { recursive: true })
  writeFileSync(join(cwd, 'target', 'artifact.txt'), ARM === 'task-run' ? 'left\\n' : 'right\\n')
} else if (task === 'wrappedstatus') {
  if (ARM === 'task-run') {
    process.exit(101)
  }
  console.error("ProcessExecutionFailure: Process 'the adhoc_tool at package/demo/ts:wrappedstatus' failed with exit code 101.")
  process.exit(1)
} else if (task === 'pantsengineerror') {
  if (ARM === 'task-run') {
    process.exit(0)
  }
  console.error('Engine error: no such target')
  process.exit(1)
} else if (task === 'targetcopied') {
  if (!existsSync(join(cwd, 'package/demo/ts/target/prebuilt.txt'))) {
    process.exit(7)
  }
  writeFileSync(join(cwd, 'target-seen.txt'), 'yes\\n')
} else if (task === 'depcopied') {
  if (!existsSync(join(cwd, 'package/demo/dep/target/prebuilt.txt')) || !existsSync(join(cwd, 'package/demo/dep/dist/built.txt'))) {
    process.exit(13)
  }
} else if (task === 'unrelatedabsent') {
  if (existsSync(join(cwd, 'package/unrelated/other/target/prebuilt.txt')) || existsSync(join(cwd, 'package/unrelated/other/dist/built.txt'))) {
    process.exit(14)
  }
} else if (task === 'crossdep') {
  if (!existsSync(join(cwd, 'package/demo/tool/dist/built.txt'))) {
    process.exit(15)
  }
} else if (task === 'cacheonly') {
  mkdirSync(join(cwd, '.cache/tool'), { recursive: true })
  writeFileSync(join(cwd, '.cache/tool/state'), ARM === 'task-run' ? '1\\n' : '2\\n')
} else if (task === 'readsdist') {
  if (!existsSync(join(cwd, 'package/demo/ts/dist/built.txt'))) {
    console.error('dist output was not copied into the fresh copy')
    process.exit(10)
  }
} else if (task === 'cachediff') {
  if (ARM === 'task-run') {
    mkdirSync(join(cwd, '.cache', 'typescript'), { recursive: true })
    writeFileSync(join(cwd, '.cache', 'typescript', 'tsconfig.tsbuildinfo'), 'cache')
  }
} else if (task === 'release') {
  writeFileSync(join(cwd, 'released.txt'), 'released\\n')
} else if (task === 'publish:match' || task === 'publish:differ') {
  writeFileSync(join(cwd, 'published.txt'), ARM + '\\n')
} else if (task === 'masked' || task === 'maskedreal') {
  const dist = join(cwd, 'package/demo/ts/dist')
  mkdirSync(join(dist, 'pagefind'), { recursive: true })
  writeFileSync(join(dist, 'masked.json'), JSON.stringify({
    generatedAt: ARM === 'task-run' ? '2026-12-17T10:00:00Z' : '2026-12-17T11:22:33Z',
    id: ARM === 'task-run' ? 'request-aaa' : 'request-bbb',
    stable: task === 'maskedreal' ? ARM : 'same',
  }))
  writeFileSync(join(dist, 'listing.txt'), ARM === 'task-run' ? 'beta\\nalpha\\n' : 'alpha\\nbeta\\n')
  writeFileSync(
    join(dist, 'pagefind', ARM === 'task-run' ? 'pagefind.ca_1111111111.pf_meta' : 'pagefind.ca_2222222222.pf_meta'),
    ARM,
  )
} else if (task === 'hang') {
  await new Promise((resolveWait) => setTimeout(resolveWait, 10000))
}
`;
  }
  const taskRunCommand = join(runner.path, 'fake-task-run.mjs',);
  const pantsCommand = join(runner.path, 'fake-pants.mjs',);
  await writeFile(taskRunCommand, runnerSourceOf('task-run',),);
  await writeFile(pantsCommand, runnerSourceOf('pants',),);
  await chmod(taskRunCommand, 0o755,);
  await chmod(pantsCommand, 0o755,);
  async function runGit(args: readonly string[],): Promise<void> {
    const { spawn } = await import('node:child_process');
    const child = spawn(standingGitProgram, [...args,], {
      cwd: root,
      env: fixtureGitEnvironment(),
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },);
    const stderrChunks: string[] = [];
    child.stderr?.on('data', function collect(chunk: Buffer,): void {
      stderrChunks.push(chunk.toString('utf8',),);
    },);
    const status = await new Promise<number | null>(function wait(resolve,) {
      child.once('error', function onError(): void {
        resolve(null,);
      },);
      child.once('close', function onClose(code: number | null,): void {
        resolve(code,);
      },);
    },);
    if (status !== 0) {
      throw new Error(`git ${args.join(' ',)} failed: ${stderrChunks.join('',)}`,);
    }
  }
  await writeFixtureFile(root, 'package/demo/ts/dist/built.txt', 'built\n',);
  await runGit(['init', '--quiet',],);
  await runGit(['add', '--',
    'pants.toml',
    'BUILD',
    'pnpm-lock.yaml',
    'mise.toml',
    'package/monorepo-task/pants-build/src/sandbox-setup.ts',
    '.config/mise/conf.d/20-env.toml',
    'package/demo/dep/package.json',
    'package/demo/dep/mise.toml',
    'package/demo/ts/package.json',
    'package/demo/ts/mise.toml',
    'package/demo/ts/publish.js',
    'package/demo/tool/package.json',
    'package/demo/tool/mise.toml',
    'package/unrelated/other/package.json',
    'package/unrelated/other/mise.toml',
  ],);
  await runGit([
    '-c',
    'user.name=Fixture',
    '-c',
    'user.email=fixture@example.invalid',
    'commit',
    '--quiet',
    '-m',
    'fixture',
    '--',
    'pants.toml',
    'BUILD',
    'pnpm-lock.yaml',
    'mise.toml',
    'package/monorepo-task/pants-build/src/sandbox-setup.ts',
    '.config/mise/conf.d/20-env.toml',
    'package/demo/dep/package.json',
    'package/demo/dep/mise.toml',
    'package/demo/ts/package.json',
    'package/demo/ts/mise.toml',
    'package/demo/ts/publish.js',
    'package/demo/tool/package.json',
    'package/demo/tool/mise.toml',
    'package/unrelated/other/package.json',
    'package/unrelated/other/mise.toml',
  ],);
  await writeFixtureFile(
    root,
    'package/demo/ts/pants-compare.json',
    `${JSON.stringify({
      maskFields: [
        {
          paths: ['package/demo/ts/dist/masked.json'],
          fields: ['generatedAt'],
          kind: 'timestamp',
        },
        {
          paths: ['package/demo/ts/dist/masked.json'],
          fields: ['id'],
          kind: 'generated-id',
        },
        {
          paths: ['package/demo/ts/dist/listing.txt'],
          fields: ['*'],
          kind: 'listing-order',
        },
      ],
      maskPaths: ['package/demo/ts/dist/pagefind/**'],
    }, undefined, 2)}\n`,
  );
  await writeFixtureFile(
    root,
    'package/config/oxlint/dist/final/node/index.mjs',
    'prebuilt\n',
  );
  await writeFixtureFile(root, 'package/demo/ts/dist/built.txt', 'built\n',);
  await writeFixtureFile(root, 'package/demo/ts/target/prebuilt.txt', 'prebuilt\n',);
  await writeFixtureFile(root, 'package/demo/dep/dist/built.txt', 'dependency build\n',);
  await writeFixtureFile(root, 'package/demo/dep/target/prebuilt.txt', 'dependency target\n',);
  await writeFixtureFile(root, 'package/demo/tool/dist/built.txt', 'tool build\n',);
  await writeFixtureFile(root, 'package/unrelated/other/dist/built.txt', 'unrelated build\n',);
  await writeFixtureFile(root, 'package/unrelated/other/target/prebuilt.txt', 'unrelated target\n',);
  return {
    root,
    taskRunCommand,
    pantsCommand,
    workDir: work.path,
    orphanMarker,
    publishOutput,
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: classifyTextDifference.name,
      children: [
        it({
          name: 'separates an absolute path difference from a real one',
          fn: async () => {
            const fixture = await makeFixture();
            expect(
              classifyTextDifference({
                leftText: `root=${fixture.root}/left/file\n`,
                rightText: `root=${fixture.root}/right/file\n`,
                leftRoot: `${fixture.root}/left`,
                rightRoot: `${fixture.root}/right`,
              },),
            ).toBe('absolute-path-only',);
            expect(
              classifyTextDifference({
                leftText: 'data=left\n',
                rightText: 'data=right\n',
                leftRoot: '/left',
                rightRoot: '/right',
              },),
            ).toBe('real',);
          },
        },),
        it({
          name: 'separates timestamp and combined differences',
          fn: async () => {
            expect(
              classifyTextDifference({
                leftText: 'generatedAt=2026-12-17T10:00:00Z\n',
                rightText: 'generatedAt=2026-12-17T11:22:33Z\n',
                leftRoot: '/left',
                rightRoot: '/right',
              },),
            ).toBe('timestamp-only',);
            expect(
              classifyTextDifference({
                leftText: 'root=/left/file\n{"mtime": 1765965600}\n',
                rightText: 'root=/right/file\n{"mtime": 1765970000}\n',
                leftRoot: '/left',
                rightRoot: '/right',
              },),
            ).toBe('absolute-path-and-timestamp-only',);
          },
        },),
      ],
    },),
    describe({
      name: compareRunners.name,
      children: [
        it({
          name: 'reports matching exits, benign path and timestamp differences and unsupported reasons',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['same', 'pathonly', 'stamponly', 'both', 'fresh', 'unsupported',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            const byName = new Map(result.tasks.map((task) => [task.taskName, task,],),);
            for (const name of ['same', 'pathonly', 'stamponly', 'both', 'fresh',]) {
              const task = byName.get(name,);
              expect(task?.status,).toBe('compared',);
              expect(task?.taskRunExit,).toBe(0,);
              expect(task?.pantsExit,).toBe(0,);
            }
            expect(byName.get('same',)?.differences,).toEqual([],);
            expect(byName.get('fresh',)?.differences,).toEqual([],);
            expect(byName.get('pathonly',)?.differences,).toEqual([{
              path: 'path.txt',
              taskRun: 'added',
              pants: 'added',
              classification: 'absolute-path-only',
            },],);
            expect(byName.get('stamponly',)?.differences,).toEqual([{
              path: 'stamp.txt',
              taskRun: 'added',
              pants: 'added',
              classification: 'timestamp-only',
            },],);
            expect(byName.get('both',)?.differences,).toEqual([{
              path: 'both.txt',
              taskRun: 'added',
              pants: 'added',
              classification: 'absolute-path-and-timestamp-only',
            },],);
            const unsupported = byName.get('unsupported',);
            expect(unsupported?.status,).toBe('unsupported',);
            expect(unsupported?.unsupportedReason,).toContain('environment assignment',);
            const report = formatCompareReport(result,);
            expect(report,).toContain('unsupported //package/demo/ts:unsupported:',);
            expect(report,).toContain('path.txt: task-run added, pants added, absolute-path-only',);
          },
        },),
        it({
          name: 'treats a generated timestamp in a file name as a timestamp-only difference',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['stampfilename',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.differences,).toEqual([{
              path: 'package/demo/ts/dist/deps-<TIMESTAMP>.html',
              taskRun: 'added',
              pants: 'added',
              classification: 'timestamp-only',
            },],);
          },
        },),
        it({
          name: 'copies the source checkout build output folders into both arms',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['distcopied',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.taskRunExit,).toBe(0,);
            expect(result.tasks[0]?.pantsExit,).toBe(0,);
          },
        },),
        it({
          name: 'copies the source checkout target folders into both arms',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['targetcopied',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.taskRunExit,).toBe(0,);
            expect(result.tasks[0]?.pantsExit,).toBe(0,);
          },
        },),
        it({
          name: 'copies build outputs only for the compared package and packages its tasks depend on',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['depcopied', 'crossdep', 'unrelatedabsent',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            const byName = new Map(result.tasks.map((task) => [task.taskName, task,],),);
            for (const name of ['depcopied', 'crossdep', 'unrelatedabsent',]) {
              const task = byName.get(name,);
              expect(task?.status,).toBe('compared',);
              expect(task?.taskRunExit,).toBe(0,);
              expect(task?.pantsExit,).toBe(0,);
            }
          },
        },),
        it({
          name: 'ignores tool cache files under .cache',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['cacheonly',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.taskRunExit,).toBe(0,);
            expect(result.tasks[0]?.pantsExit,).toBe(0,);
          },
        },),
        it({
          name: 'marks a real file difference, a status difference and a one-sided file as mismatched',
          fn: async () => {
            const fixture = await makeFixture();
            const real = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['realdiff',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(real.mismatched,).toBe(true,);
            expect(real.tasks[0]?.differences,).toEqual([{
              path: 'real.txt',
              taskRun: 'added',
              pants: 'added',
              classification: 'real',
            },],);
            const status = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['statusdiff',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(status.mismatched,).toBe(true,);
            expect(status.tasks[0]?.taskRunExit,).toBe(0,);
            expect(status.tasks[0]?.pantsExit,).toBe(3,);
            const only = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['onlyone',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(only.mismatched,).toBe(true,);
            expect(only.tasks[0]?.differences,).toEqual([{
              path: 'only.txt',
              taskRun: 'added',
              pants: 'unchanged',
              classification: 'real',
            },],);
          },
        },),
        it({
          name: 'reads the failed process exit code Pants wraps in exit 1',
          fn: async () => {
            const fixture = await makeFixture();
            const wrapped = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['wrappedstatus',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(wrapped.mismatched,).toBe(false,);
            expect(wrapped.tasks[0]?.taskRunExit,).toBe(101,);
            expect(wrapped.tasks[0]?.pantsExit,).toBe(101,);
            const engine = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['pantsengineerror',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(engine.mismatched,).toBe(true,);
            expect(engine.tasks[0]?.taskRunExit,).toBe(0,);
            expect(engine.tasks[0]?.pantsExit,).toBe(1,);
          },
        },),
        it({
          name: 'copies package build outputs into both fresh copies before the arm runs',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['readsdist',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.taskRunExit,).toBe(0,);
            expect(result.tasks[0]?.pantsExit,).toBe(0,);
            expect(result.tasks[0]?.differences,).toEqual([],);
          },
        },),
        it({
          name: 'ignores Cargo target artifacts whose fingerprints and paths differ between copies',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['targetdiff',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.differences,).toEqual([],);
          },
        },),
        it({
          name: 'ignores TypeScript incremental cache files written only by the task-run arm',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['cachediff',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.differences,).toEqual([],);
          },
        },),
        it({
          name: 'leaves the logger log folder and its debris out of the node_modules copy',
          fn: async () => {
            const fixture = await makeFixture();
            await writeFixtureFile(
              fixture.root,
              'node_modules/.monochromatic/2026-12-17/root.log.jsonl',
              'log\n',
            );
            await chmod(
              join(fixture.root, 'node_modules/.monochromatic/2026-12-17/root.log.jsonl',),
              0o000,
            );
            await writeFixtureFile(
              fixture.root,
              'node_modules/.monochromatic/.logger-retention-sweep',
              'stamp\n',
            );
            await writeFixtureFile(
              fixture.root,
              'node_modules/.monochromatic/2026-12-17T00-00-00.000Z.probe.tmp',
              'probe\n',
            );
            await writeFixtureFile(
              fixture.root,
              'node_modules/.monochromatic/search-fetch/keep.txt',
              'kept\n',
            );
            const destRoot = join(fixture.workDir, 'logger-copy',);
            await createFreshCopy({
              sourceRoot: fixture.root,
              destRoot,
            },);
            const dayPath = join(
              destRoot,
              'node_modules/.monochromatic/2026-12-17',
            );
            const stampPath = join(
              destRoot,
              'node_modules/.monochromatic/.logger-retention-sweep',
            );
            const probePath = join(
              destRoot,
              'node_modules/.monochromatic/2026-12-17T00-00-00.000Z.probe.tmp',
            );
            expect(existsSync(dayPath,),).toBe(false,);
            expect(existsSync(stampPath,),).toBe(false,);
            expect(existsSync(probePath,),).toBe(false,);
            const kept = await readFile(
              join(destRoot, 'node_modules/.monochromatic/search-fetch/keep.txt',),
              'utf8',
            );
            expect(kept,).toBe('kept\n',);
            await removeFreshCopy({ destRoot, },);
          },
        },),
        it({
          name: 'keeps a symlink whose target is its own folder working in the copy',
          fn: async () => {
            const fixture = await makeFixture();
            const linkFolder = join(
              fixture.root,
              'package/demo/ts/node_modules',
            );
            await mkdir(linkFolder, { recursive: true, },);
            await symlink(
              linkFolder,
              join(linkFolder, 'node_modules',),
            );
            const destRoot = join(fixture.workDir, 'self-link-copy',);
            await createFreshCopy({
              sourceRoot: fixture.root,
              destRoot,
            },);
            const copiedLink = join(
              destRoot,
              'package/demo/ts/node_modules/node_modules',
            );
            expect(await readlink(copiedLink,),).toBe('.',);
            await removeFreshCopy({ destRoot, },);
          },
        },),
        it({
          name: 'copies the source checkout prebuilt oxlint configuration into a fresh copy',
          fn: async () => {
            const fixture = await makeFixture();
            const destRoot = join(fixture.workDir, 'prebuilt-copy',);
            await createFreshCopy({
              sourceRoot: fixture.root,
              destRoot,
              packagePaths: ['package/config/oxlint',],
            },);
            const copied = await readFile(
              join(destRoot, 'package/config/oxlint/dist/final/node/index.mjs',),
              'utf8',
            );
            await removeFreshCopy({ destRoot, },);
            expect(copied,).toBe('prebuilt\n',);
          },
        },),
        it({
          name: 'stops a process left working inside a fresh copy before removing it',
          fn: async () => {
            const fixture = await makeFixture();
            const destRoot = join(fixture.workDir, 'lingering-copy',);
            await mkdir(destRoot, { recursive: true, },);
            const child = spawnProcess(
              process.execPath,
              ['-e', 'setInterval(function keepAlive() {}, 1000);',],
              {
                cwd: destRoot,
                stdio: 'ignore',
              },
            );
            await once(child, 'spawn',);
            await removeFreshCopy({ destRoot, },);
            await Promise.race([
              once(child, 'exit',),
              new Promise(function deadline(resolve) {
                setTimeout(resolve, 500,);
              },),
            ]);
            const stopped = (child.exitCode !== null)
              || (child.signalCode !== null);
            if (!stopped) {
              child.kill('SIGKILL',);
              await once(child, 'exit',);
            }
            expect(stopped,).toBe(true,);
          },
        },),
        it({
          name: 'compares root tasks and ends an over-deadline task with both statuses reported',
          fn: async () => {
            const fixture = await makeFixture();
            const rootResult = await compareRunners({
              rootDir: fixture.root,
              packagePath: null,
              only: ['rootsame', 'rootpath', 'rootstamp', 'rootreal', 'rootunsupported',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(rootResult.scope,).toBe('root',);
            expect(rootResult.mismatched,).toBe(true,);
            const names = rootResult.tasks.map((task) => task.taskName,);
            expect(names,).toEqual(['rootsame', 'rootpath', 'rootstamp', 'rootreal', 'rootunsupported',],);
            expect(rootResult.tasks[0]?.spec,).toBe('//:rootsame',);
            expect(rootResult.tasks[1]?.differences[0]?.classification,).toBe('absolute-path-only',);
            expect(rootResult.tasks[2]?.differences[0]?.classification,).toBe('timestamp-only',);
            expect(rootResult.tasks[4]?.status,).toBe('unsupported',);
            const hang = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['hang',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 0.2,
            },);
            expect(hang.tasks[0]?.taskRunTimedOut,).toBe(true,);
            expect(hang.tasks[0]?.pantsTimedOut,).toBe(true,);
            expect(hang.tasks[0]?.taskRunExit,).toBe(124,);
            expect(hang.tasks[0]?.pantsExit,).toBe(124,);
            expect(hang.mismatched,).toBe(false,);
          },
        },),
        it({
          name: 'kills leftover descendants when an arm runs past its deadline',
          fn: async () => {
            const fixture = await makeFixture();
            let pid = 0;
            using _cleanup = {
              [Symbol.dispose](): void {
                if (pid <= 0) {
                  return;
                }
                try {
                  process.kill(pid, 'SIGKILL',);
                }
                catch (error) {
                  if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
                    throw error;
                  }
                }
              },
            };
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['orphan',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 1,
            },);
            expect(result.tasks[0]?.pantsTimedOut,).toBe(true,);
            pid = Number(await readFile(fixture.orphanMarker, 'utf8',),);
            expect(pid,).toBeGreaterThan(0,);
            let alive = true;
            for (let attempt = 0; (attempt < 50) && alive; attempt += 1) {
              try {
                process.kill(pid, 0,);
              }
              catch (error) {
                if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
                  throw error;
                }
                alive = false;
              }
              if (alive) {
                // oxlint-disable-next-line eslint/no-await-in-loop -- polls for the process to leave the table
                await delay(20,);
              }
            }
            expect(alive,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: 'probe mode, manual skips and masked comparison',
      children: [
        it({
          name: 'skips manual-tagged tasks and names every skip in the report',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['release',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.status,).toBe('skipped',);
            const report = formatCompareReport(result,);
            expect(report,).toContain('skipped //package/demo/ts:release:',);
            expect(report,).toContain('manual',);
          },
        },),
        it({
          name: 'masks package-named fields, listing orders and paths without hiding other differences',
          fn: async () => {
            const fixture = await makeFixture();
            const masked = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['masked',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(masked.mismatched,).toBe(false,);
            expect(masked.tasks[0]?.differences.length,).toBeGreaterThan(0,);
            expect(masked.tasks[0]?.differences.every(function isMasked(difference) {
              return difference.classification === 'masked';
            },),).toBe(true,);
            const report = formatCompareReport(masked,);
            expect(report,).toContain('masked',);
            const real = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['maskedreal',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(real.mismatched,).toBe(true,);
            expect(real.tasks[0]?.differences.some(function isRealMaskedJson(difference) {
              return difference.path.endsWith('masked.json',)
                && (difference.classification === 'real');
            },),).toBe(true,);
          },
        },),
        it({
          name: 'probes commands and environments without running them, and reports probe differences',
          fn: async () => {
            const fixture = await makeFixture();
            const matched = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['publish:match',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(matched.mismatched,).toBe(false,);
            expect(matched.tasks[0]?.status,).toBe('probed',);
            expect(matched.tasks[0]?.probeDifferences,).toEqual([],);
            expect(existsSync(fixture.publishOutput,),).toBe(false,);
            const matchedReport = formatCompareReport(matched,);
            expect(matchedReport,).toContain('probed //package/demo/ts:publish:match:',);
            const differed = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['publish:differ',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(differed.mismatched,).toBe(true,);
            expect(differed.tasks[0]?.status,).toBe('probed',);
            const probeDifferences = differed.tasks[0]?.probeDifferences ?? [];
            expect(probeDifferences.some(function namesRegion(line) {
              return line.includes('--region',);
            },),).toBe(true,);
            expect(probeDifferences.some(function namesDefinedVariable(line) {
              return line.includes('PROBE_DIFFERENCE',);
            },),).toBe(true,);
            expect(differed.tasks[0]?.probeAmbientDifferences?.some(function namesAmbientVariable(line) {
              return line.includes('UNDECLARED_HOST_VARIABLE',);
            },),).toBe(true,);
            expect(existsSync(fixture.publishOutput,),).toBe(false,);
            const differedReport = formatCompareReport(differed,);
            expect(differedReport,).toContain('probe difference:',);
          },
        },),
        it({
          name: 'treats PATH entries that differ only by the copy root as equal and reports ambient variables apart',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:path',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.probeDifferences,).toEqual([],);
            const ambientDifferences = result.tasks[0]?.probeAmbientDifferences ?? [];
            expect(ambientDifferences.length,).toBe(1,);
            expect(ambientDifferences[0],).toContain('AMBIENT_PATH_CASE',);
            expect(ambientDifferences[0],).not.toContain('host-machine-value',);
            expect(ambientDifferences[0],).not.toContain('(PATH',);
            const report = formatCompareReport(result,);
            expect(report,).toContain('ambient-only environment (AMBIENT_PATH_CASE)',);
            expect(report,).not.toContain('probe difference:',);
          },
        },),
        it({
          name: 'reports an ambient-only variable on its own line without counting it as a mismatch',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:ambient',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.probeDifferences,).toEqual([],);
            expect(result.tasks[0]?.probeAmbientDifferences?.length,).toBe(1,);
            const ambient = result.tasks[0]?.probeAmbientDifferences?.[0] ?? '';
            expect(ambient,).toContain('AMBIENT_ONLY_VARIABLE',);
            expect(ambient,).not.toContain('host-machine-value',);
            const report = formatCompareReport(result,);
            expect(report,).toContain('ambient-only environment (AMBIENT_ONLY_VARIABLE)',);
            expect(report,).not.toContain('probe difference:',);
          },
        },),
        it({
          name: 'compares only the selected task own command and ignores a dependency command difference',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:own',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.probeDifferences,).toEqual([],);
          },
        },),
        it({
          name: 'compares the shell and Node wrapper commands task-run adds as the work they start',
          fn: async () => {
            const fixture = await makeFixture();
            const wrapped = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:wrapped',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(wrapped.mismatched,).toBe(false,);
            expect(wrapped.tasks[0]?.probeDifferences,).toEqual([],);
            const nodeInline = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:nodeinline',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(nodeInline.mismatched,).toBe(false,);
            expect(nodeInline.tasks[0]?.probeDifferences,).toEqual([],);
          },
        },),
        it({
          name: 'ignores the sh and ffmpeg fingerprint probes Pants runs beside a sequence task command',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:sequence',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.probeDifferences,).toEqual([],);
          },
        },),
        it({
          name: 'probes a fixture task run through bash without running its publish command',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:bash',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.probeDifferences,).toEqual([],);
            expect(existsSync(fixture.publishOutput,),).toBe(false,);
          },
        },),
        it({
          name: 'ignores the Git config query Pants runs itself during a probed task without its own command',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:group',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(result.mismatched,).toBe(false,);
            expect(result.tasks[0]?.probeDifferences,).toEqual([],);
          },
        },),
        it({
          name: 'counts a variable the task-run side defines that Pants does not pass',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['probe:defined-missing',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              probe: true,
            },);
            expect(result.mismatched,).toBe(true,);
            const probeDifferences = result.tasks[0]?.probeDifferences ?? [];
            expect(probeDifferences.some(function namesVariable(line) {
              return line.includes('TASK_DEFINED_ONLY',);
            },),).toBe(true,);
            expect(result.tasks[0]?.probeAmbientDifferences ?? [],).toEqual([],);
            const report = formatCompareReport(result,);
            expect(report,).toContain('probe difference: environment differs (TASK_DEFINED_ONLY)',);
            expect(report,).not.toContain('from-repository-mise-config',);
          },
        },),
      ],
    },),
    describe({
      name: parseCompareCli.name,
      children: [
        it({
          name: 'parses package, root, filters and overrides, and refuses a missing or conflicting scope',
          fn: async () => {
            const parsed = parseCompareCli([
              '--package',
              'package/demo/ts/',
              '--only',
              'build',
              '--only',
              'watch:*',
              '--root',
              '/work/repo',
              '--timeout',
              '30',
              '--watch-timeout',
              '5',
              '--work-dir',
              '/work/scratch',
              '--log-dir',
              '/work/logs',
              '--task-run-command',
              '/bin/true',
              '--pants-command',
              '/bin/false',
              '--probe',
            ],);
            expect('error' in parsed,).toBe(false,);
            if ('error' in parsed) {
              return;
            }
            expect(parsed.options.packagePath,).toBe('package/demo/ts',);
            expect(parsed.options.rootDir,).toBe('/work/repo',);
            expect(parsed.options.only,).toEqual(['build', 'watch:*',],);
            expect(parsed.options.timeoutSeconds,).toBe(30,);
            expect(parsed.options.watchTimeoutSeconds,).toBe(5,);
            expect(parsed.options.taskRunCommand,).toBe('/bin/true',);
            expect(parsed.options.pantsCommand,).toBe('/bin/false',);
            expect(parsed.options.probe,).toBe(true,);
            expect('error' in parseCompareCli(['--root-tasks','--package','package/demo/ts',],),).toBe(true,);
            expect('error' in parseCompareCli([],),).toBe(true,);
            expect('error' in parseCompareCli(['--package','x','--timeout','0',],),).toBe(true,);
          },
        },),
        it({
          name: 'runs the compare command line with fake runners and reports exit status',
          fn: async () => {
            const fixture = await makeFixture();
            const tasks = selectCompareTasks({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['same',],
            },);
            expect(tasks.map((task) => task.address,),).toEqual(['//package/demo/ts:same',],);
            const status = await runCompareCli([
              '--package',
              'package/demo/ts',
              '--only',
              'same',
              '--root',
              fixture.root,
              '--work-dir',
              fixture.workDir,
              '--task-run-command',
              fixture.taskRunCommand,
              '--pants-command',
              fixture.pantsCommand,
            ],);
            expect(status,).toBe(0,);
          },
        },),
        it({
          name: 'compares every task against one source snapshot when another commit lands meanwhile',
          fn: async () => {
            const fixture = await makeFixture();
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['commitwrite', 'seesold',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
            },);
            expect(result.mismatched,).toBe(false,);
            const byName = new Map(result.tasks.map((task) => [task.taskName, task,],),);
            expect(byName.get('commitwrite',)?.taskRunExit,).toBe(0,);
            expect(byName.get('commitwrite',)?.pantsExit,).toBe(0,);
            expect(byName.get('seesold',)?.taskRunExit,).toBe(0,);
            expect(byName.get('seesold',)?.pantsExit,).toBe(0,);
          },
        },),
        it({
          name: 'reports one progress line when each task starts and ends before the final report',
          fn: async () => {
            const fixture = await makeFixture();
            const progress: string[] = [];
            const result = await compareRunners({
              rootDir: fixture.root,
              packagePath: 'package/demo/ts',
              only: ['same', 'stamponly',],
              workDir: fixture.workDir,
              taskRunCommand: fixture.taskRunCommand,
              pantsCommand: fixture.pantsCommand,
              timeoutSeconds: 10,
              reportProgress: function collect(line: string,): void {
                progress.push(line,);
              },
            },);
            expect(result.mismatched,).toBe(false,);
            expect(progress,).toEqual([
              'progress package/demo/ts: starting //package/demo/ts:same',
              'progress package/demo/ts: task //package/demo/ts:same: task-run exit 0, pants exit 0, 0 differing files',
              'progress package/demo/ts: starting //package/demo/ts:stamponly',
              'progress package/demo/ts: task //package/demo/ts:stamponly: task-run exit 0, pants exit 0, 1 differing files',
            ],);
          },
        },),
      ],
    },),
  ],
},);
