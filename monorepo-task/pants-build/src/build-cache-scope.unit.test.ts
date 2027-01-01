/**
 Guards that a target writing the checkout never replays another checkout's
 cached result, and that a stand-in package's two checkouts both get their
 built files.
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  existsSync,
  readFileSync,
} from 'node:fs';
import {
  link,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Fixtures

/**
 One parsed target inside a BUILD file.

 */
type ParsedTarget = {
  readonly file: string;
  readonly task: string;
  readonly name: string;
  readonly cacheScope?: string;
  readonly reason?: string;
};

/**
 Find the repository root from a starting directory.

 @param start - directory inside the repository

 @returns absolute repository root
 */
function findMonorepoRoot(start: string,): string {
  /**
   Current directory while walking to the root.
   */
  let current = start;
  while (!existsSync(join(current, 'pants.toml',),)) {
    /**
     Parent directory, equal to current at the filesystem root.
     */
    const parent = dirname(current,);
    if (parent === current) {
      return start;
    }
    current = parent;
  }
  return current;
}

/**
 Whether a line starts a target declaration.

 @param line - line without its line ending

 @returns true for a lowercase identifier followed by `(`
 */
function isTargetDeclaration(line: string,): boolean {
  if (!line.endsWith('(',)) {
    return false;
  }
  /**
   Identifier before the opening parenthesis.
   */
  const name = line.slice(0, -1,);
  if (name === '') {
    return false;
  }
  for (const character of name) {
    if (!(((character >= 'a') && (character <= 'z')) || (character === '_'))) {
      return false;
    }
  }
  return true;
}

/**
 Read one quoted string field from a target block.

 @param blockLines - lines inside the target declaration

 @param field - field name to read

 @returns one-item list holding the quoted field value, or empty when absent
 */
function fieldOf(blockLines: readonly string[], field: string,): readonly string[] {
  /**
   Prefix a field assignment line starts with.
   */
  const prefix = `${field}="`;
  for (const rawLine of blockLines) {
    /**
     Line without leading indentation.
     */
    const line = rawLine.trimStart();
    if (!line.startsWith(prefix,)) {
      continue;
    }
    /**
     Text after the opening quote.
     */
    const rest = line.slice(prefix.length,);
    /**
     Closing quote position.
     */
    const end = rest.indexOf('"',);
    if (end !== (-1)) {
      return [rest.slice(0, end,),];
    }
  }
  return [];
}

/**
 Parse every target of one BUILD file.

 @param file - repository-relative BUILD path

 @param text - BUILD file contents

 @returns parsed targets in file order
 */
function parseBuildTargets(file: string, text: string,): ParsedTarget[] {
  /**
   Lines of the BUILD file.
   */
  const lines = text.split('\n',);
  /**
   Collected targets.
   */
  const targets: ParsedTarget[] = [];
  /**
   Current task address from the latest `# task` comment.
   */
  let task = '';
  for (let index = 0; index < lines.length; index += 1) {
    /**
     Current line.
     */
    const line = lines[index] ?? '';
    if (line.startsWith('# task ',)) {
      task = line.slice('# task '.length,)
        .trim();
      continue;
    }
    if (line.startsWith('# Workspace: ',)) {
      continue;
    }
    if (!isTargetDeclaration(line,)) {
      continue;
    }
    /**
     Target declaration lines without their opening and closing lines.
     */
    const blockLines: string[] = [];
    index += 1;
    while ((index < lines.length) && (lines[index] !== ')')) {
      blockLines.push(lines[index] ?? '',);
      index += 1;
    }
    /**
     Target name.
     */
    const [nameValue,] = fieldOf(blockLines, 'name',);
    /**
     Target name with fallback for a declaration without one.
     */
    const name = nameValue ?? '';
    /**
     Target cache scope when present.
     */
    const [cacheScope,] = fieldOf(blockLines, 'cache_scope',);
    /**
     Workspace reason comment immediately before this target, when present.
     */
    const previousLine = lines[index - blockLines.length - 2] ?? '';
    /**
     Workspace reason of this target, when its own comment is present.
     */
    const reason = previousLine.startsWith('# Workspace: ',)
      ? previousLine.slice('# Workspace: '.length,)
        .trim()
      : undefined;
    targets.push({
      file,
      task,
      name,
      ...(cacheScope === undefined ? {} : { cacheScope, }),
      ...(reason === undefined ? {} : { reason, }),
    },);
  }
  return targets;
}

/**
 Extract the task name after the address's first colon.

 @param task - full `# task` address

 @returns task name without the package address
 */
function taskNameOf(task: string,): string {
  if (task.startsWith('//',)) {
    /**
     Colon separating address and task name.
     */
    const colon = task.indexOf(':', 2,);
    if (colon !== (-1)) {
      return task.slice(colon + 1,);
    }
  }
  return task;
}

/**
 Whether a name starts with the build word followed by an end or separator.

 @param name - task or target name

 @returns true for a build-producing name
 */
function startsWithBuildWord(name: string,): boolean {
  return (name === 'build')
    || name.startsWith('build:',)
    || name.startsWith('build.',)
    || name.startsWith('build-',);
}

/**
 Whether a target belongs to a build or watch-build task.

 @param taskName - task name after the package address

 @param targetName - target name

 @returns true for build-producing tasks
 */
function isBuildTask(taskName: string, targetName: string,): boolean {
  /**
   Whether the task name itself is a build or watch-build task.
   */
  const taskIsBuild = startsWithBuildWord(taskName,)
    || (taskName === 'watch:build')
    || taskName.startsWith('watch:build:',);
  /**
   Whether the Pants target name is a build or watch-build target.
   */
  const targetIsBuild = startsWithBuildWord(targetName,)
    || targetName.startsWith('watch.build',);
  return (taskIsBuild) || targetIsBuild;
}

/**
 Reasons whose whole task block writes checkout state that later tasks read.

 */
const BLOCK_WRITE_REASONS = [
  'writes build outputs into the checkout',
  'Cargo reads and writes its target folder',
  'formats or generates files in the checkout',
  'OpenTofu reads and writes',
] as const;

/**
 Reasons on a chain step that must not replay without its build dependency.

 */
const CHAIN_REASONS = [
  'runs after a build task whose outputs it reads',
  'runs after another package build task whose outputs stay',
] as const;

/**
 Whether text starts with one of a set of reason prefixes.

 @param text - workspace reason

 @param prefixes - reason prefixes

 @returns true when a prefix matches
 */
function startsWithAny(text: string, prefixes: readonly string[],): boolean {
  return prefixes.some(function matchesPrefix(prefix: string,) {
    return text.startsWith(prefix,);
  },);
}

/**
 Find every committed workspace target that writes checkout files but still
 names a cross-invocation success cache.

 @param repoRoot - repository root

 @returns violating targets
 */
function checkoutWritingSuccessTargets(repoRoot: string,): ParsedTarget[] {
  /**
   Tracked BUILD files.
   */
  const listed = spawnSync(
    'git',
    // The index still lists the games that CI leaves out of the working tree.
    ['ls-files', '--', '**/BUILD', 'BUILD', ':(top,exclude)package/game/',],
    {
      cwd: repoRoot,
      encoding: 'utf8',
    },
  );
  if (listed.status !== 0) {
    throw new Error(`git ls-files failed: ${listed.stderr}`,);
  }
  /**
   Unique tracked BUILD paths.
   */
  const files = [...new Set(listed.stdout.split('\n',)
    .filter(function hasPath(path: string,) {
      return path !== '';
    },),),];
  /**
   Violating targets across all BUILD files.
   */
  const violations: ParsedTarget[] = [];
  for (const file of files) {
    /**
     BUILD file text.
     */
    const text = readFileSync(join(repoRoot, file,), 'utf8',);
    /**
     Parsed targets of this file.
     */
    const targets = parseBuildTargets(file, text,);
    /**
     Task names with a block-level write reason.
     */
    const blockWriteTasks = new Set<string>();
    for (const target of targets) {
      /**
       Explicit workspace reason of this target.
       */
      const { reason, } = target;
      if ((reason !== undefined) && startsWithAny(reason, BLOCK_WRITE_REASONS,)) {
        blockWriteTasks.add(`${target.task}\0${target.file}`,);
      }
    }
    for (const target of targets) {
      /**
       Task name after the package address.
       */
      const taskName = taskNameOf(target.task,);
      /**
       Whether the whole task block writes checkout files.
       */
      const blockWrites = blockWriteTasks.has(`${target.task}\0${target.file}`,);
      /**
       Explicit reason of this target, when it has one.
       */
      const { reason, } = target;
      /**
       Whether a target-level reason is a build chain.
       */
      const chainReason = (reason !== undefined)
        && startsWithAny(reason, CHAIN_REASONS,);
      /**
       Whether this target writes checkout files or replays in a build chain.
       */
      const writes = (blockWrites)
        || isBuildTask(taskName, target.name,)
        || (chainReason);
      if ((writes) && (target.cacheScope === 'success')) {
        violations.push(target,);
      }
    }
  }
  return violations;
}

/**
 Write a file under a fixture root, creating parent folders.

 @param root - fixture root

 @param relativePath - file path relative to root

 @param text - file contents
 */
async function writeFixtureFile(root: string, relativePath: string, text: string,): Promise<void> {
  /**
   Absolute fixture file path.
   */
  const absolute = join(root, relativePath,);
  await mkdir(dirname(absolute,), { recursive: true, },);
  await writeFile(absolute, text,);
}

/**
 Run a Pants export-codegen build in one fixture checkout.

 @param checkout - checkout directory

 @param store - shared local store folder

 @returns spawned process result
 */
function runFixtureBuild(checkout: string, store: string,) {
  return spawnSync(
    'pants',
    [
      '--no-pantsd',
      `--local-store-dir=${store}`,
      `--pants-workdir=${join(checkout, '.pants.d',)}`,
      'export-codegen',
      '//package/demo:build',
    ],
    {
      cwd: checkout,
      encoding: 'utf8',
    },
  );
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'checkout-writing build targets',
      children: [
        it({
          name: 'never name a cross-checkout success cache',
          fn: async () => {
            /**
             Repository root from the test's working directory.
             */
            const repoRoot = findMonorepoRoot(process.cwd(),);
            /**
             Violating targets.
             */
            const violations = checkoutWritingSuccessTargets(repoRoot,);
            if (violations.length > 0) {
              /**
               Short sample of violations for the failure message.
               */
              const sample = violations.slice(0, 12,)
                .map(function describeViolation(target: ParsedTarget,) {
                  return `${target.file} ${target.task} ${target.name}`;
                },)
                .join('; ',);
              throw new Error(
                `${violations.length} checkout-writing targets still cache success: ${sample}`,
              );
            }
            expect(violations,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'two checkouts of one stand-in package',
      children: [
        it({
          name: 'the second build writes its built files',
          fn: async () => {
            /**
             Repository root from the test's working directory.
             */
            const repoRoot = findMonorepoRoot(process.cwd(),);
            /**
             Committed BUILD text of a real package with a build target.
             */
            const realBuild = await readFile(
              join(repoRoot, 'package/async-time/core/BUILD',),
              'utf8',
            );
            /**
             Real build target's committed cache scope.
             */
            const realBuildTarget = parseBuildTargets('package/async-time/core/BUILD', realBuild,)
              .find(function isRealBuild(target: ParsedTarget,) {
                return (target.task === '//package/async-time/core:build')
                  && (target.name === 'build');
              },);
            /**
             Cache scope the stand-in target copies from the committed BUILD.
             */
            const scope = realBuildTarget?.cacheScope ?? 'from_environment';
            /**
             Pants version from the repository's own config.
             */
            const pantsConfig = await readFile(join(repoRoot, 'pants.toml',), 'utf8',);
            /**
             Line holding the locked Pants version.
             */
            const versionLine = pantsConfig.split('\n',)
              .find(function isVersionLine(line: string,) {
                return line.startsWith('pants_version = "',);
              },);
            if (versionLine === undefined) {
              throw new Error('pants.toml has no pants_version',);
            }
            /**
             Of the version assignment line, the opening quote position.
             */
            const versionStart = 'pants_version = "'.length;
            /**
             Closing quote position on the version line.
             */
            const versionEnd = versionLine.indexOf('"', versionStart,);
            if ((versionEnd === (-1)) || (versionEnd === versionStart)) {
              throw new Error('pants.toml has an empty pants_version',);
            }
            /**
             Locked Pants version string.
             */
            const version = versionLine.slice(versionStart, versionEnd,);
            await using directory = await mkdtempDisposable(join(scratchRoot(), 'pants-build-cache-scope-',),);
            /**
             Shared fixture root.
             */
            const root = directory.path;
            /**
             Shared Pants local store.
             */
            const store = join(root, 'lmdb_store',);
            /**
             Build target declaration copied from the committed setting.
             */
            const targetText = `files(name="sources", sources=["src/input.txt"])

adhoc_tool(
    name="build",
    runnable="//:node",
    args=["--input-type=module-typescript", "-e", "import {mkdirSync, readFileSync, writeFileSync} from 'node:fs'; const text = readFileSync('src/input.txt','utf8'); mkdirSync('dist', {recursive:true}); writeFileSync('dist/out.txt', \`built:\${text}\`);"],
    execution_dependencies=[":sources"],
    workdir=".",
    environment="workspace",
    cache_scope="${scope}",
    outputs_match_mode="allow_empty",
    workspace_invalidation_sources=["src/input.txt"],
)
`;
            /**
             The two checkout roots.
             */
            const checkouts = [join(root, 'first',), join(root, 'second',),] as const;
            await Promise.all(checkouts.map(async function writeCheckout(checkout: string,) {
              await writeFixtureFile(
                checkout,
                'pants.toml',
                `[GLOBAL]
pants_version = "${version}"
backend_packages = ["pants.backend.experimental.adhoc"]
local_cache = true
pants_ignore_use_gitignore = false
pants_ignore = [".pants.d/", "node_modules/", "target/", ".git/"]

[environments-preview.names]
workspace = "//:workspace"
`,
              );
              await writeFixtureFile(
                checkout,
                'BUILD',
                'experimental_workspace_environment(name="workspace")\n\nsystem_binary(name="node", binary_name="node", fingerprint_args=["--version"])\n',
              );
              await writeFixtureFile(checkout, 'package/demo/BUILD', targetText,);
            },),);
            /**
             First checkout's source file, written first so both can share it.
             */
            const sourcePath = join(checkouts[0], 'package/demo/src/input.txt',);
            await writeFixtureFile(checkouts[0], 'package/demo/src/input.txt', 'hello\n',);
            await mkdir(join(checkouts[1], 'package/demo/src',), { recursive: true, },);
            await link(sourcePath, join(checkouts[1], 'package/demo/src/input.txt',),);
            /**
             First checkout's build result.
             */
            const first = runFixtureBuild(checkouts[0], store,);
            expect(first.status,).toBe(0,);
            /**
             First checkout's built output path.
             */
            const firstOutput = join(checkouts[0], 'package/demo/dist/out.txt',);
            expect(existsSync(firstOutput,),).toBe(true,);
            /**
             Second checkout's build result.
             */
            const second = runFixtureBuild(checkouts[1], store,);
            expect(second.status,).toBe(0,);
            /**
             Second checkout's built output path.
             */
            const secondOutput = join(checkouts[1], 'package/demo/dist/out.txt',);
            expect(existsSync(secondOutput,),).toBe(true,);
            expect(await readFile(secondOutput, 'utf8',),).toBe('built:hello\n',);
          },
          timeout: 180_000,
        },),
      ],
    },),
  ],
},);
