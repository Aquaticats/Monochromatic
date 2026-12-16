/**
 Behavior of the SessionStart hook that reaches the user and the installed CLI:
 a PATH warning travels as `systemMessage`, a home symlink counts as already on
 PATH, the auto-symlink points at the committed CLI bundle, and that bundle runs
 outside the workspace.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  readlink,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Absolute path of the handler module under test.
 */
const HANDLER_PATH = fileURLToPath(new URL('hook-session-start.ts', import.meta.url,),);

/**
 Directory whose `node_modules` resolves the handler's workspace dependencies.
 */
const SOURCE_ROOT = fileURLToPath(new URL('../../..', import.meta.url,),);

/**
 Committed CLI bundle in the sibling claude-spawn plugin package.
 */
const CLI_BUNDLE_PATH = fileURLToPath(new URL('../../../../claude-spawn/bundle/node/cli.mjs', import.meta.url,),);

/**
 Directory of the plugin root's hook bundle, which the hook walks up from.
 */
const HOOK_DIRECTORY = join('bundle', 'node');

/**
 CLI target the symlink must name inside a plugin root.
 */
const BUNDLE_CLI_TARGET = join('bundle', 'node', 'cli.mjs',);

/**
 Child script: runs the real handler and prints its JSON-encoded result.
 */
const HANDLER_SCRIPT = [
  `const { handleSessionStart, } = await import(${JSON.stringify(HANDLER_PATH,)});`,
  'const result = await handleSessionStart({',
  "  sessionId: 'session-start-test',",
  "  transcriptPath: '/tmp/session-start-transcript.jsonl',",
  '  hookDir: process.env.CLAUDE_SPAWN_TEST_HOOK_DIR,',
  '});',
  'process.stdout.write(JSON.stringify(result));',
].join('\n',);

/**
 Disposable plugin root and home for one handler run.
 */
type HandlerFixture = {
  readonly home: string;
  readonly pluginRoot: string;
  readonly hookDir: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable home and plugin root carrying both possible CLI targets.
 
 @returns fixture that removes itself when its scope ends
 */
async function makeHandlerFixture(): Promise<HandlerFixture> {
  /**
   Root holding the fixture directories.
   */
  const root = await mkdtemp(join(scratchRoot(), 'claude-spawn-session-start-',),);
  /**
   Disposable home the hook writes its coordination files under.
   */
  const home = join(root, 'home',);
  /**
   Plugin root holding the source shim and the committed bundle layout.
   */
  const pluginRoot = join(root, 'plugin',);
  await mkdir(home, { recursive: true, },);
  await mkdir(join(pluginRoot, 'src',), { recursive: true, },);
  await mkdir(join(pluginRoot, HOOK_DIRECTORY,), { recursive: true, },);
  await writeFile(join(pluginRoot, 'src', 'cli.ts',), '',);
  await writeFile(join(pluginRoot, BUNDLE_CLI_TARGET,), '',);
  return {
    home,
    pluginRoot,
    hookDir: join(pluginRoot, HOOK_DIRECTORY,),
    [Symbol.asyncDispose]: async function removeFixture(): Promise<void> {
      await rm(root, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the real hook handler in a child process with a controlled environment.
 
 @param options - home, PATH, and plugin hook directory handed to the child
 
 @returns captured status, stdout, and stderr
 */
function runHandler({
  home,
  path,
  hookDir,
}: {
  readonly home: string;
  readonly path: string;
  readonly hookDir: string;
}): {
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
} {
  /**
   Child run, bounded so a hung import cannot stall the suite.
   */
  const result = spawnSync(
    process.execPath,
    [
      '--input-type=module-typescript',
      '-e',
      HANDLER_SCRIPT,
    ],
    {
      cwd: SOURCE_ROOT,
      encoding: 'utf8',
      env: {
        ...process.env,
        HOME: home,
        PATH: path,
        CLAUDE_SPAWN_TEST_HOOK_DIR: hookDir,
        MONOCHROMATIC_LOG_FILE: 'off',
        MONOCHROMATIC_VERBOSE: 'false',
      },
      input: '',
      timeout: 30_000,
    },
  );
  if (result.error !== undefined)
    throw result.error;
  return {
    status: result.status ?? (-1),
    stderr: result.stderr,
    stdout: result.stdout,
  };
}

/**
 Companion fixture home for the standalone CLI run.
 */
type CliRunFixture = {
  readonly directory: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Copies the committed CLI bundle into an empty directory.
 
 @returns disposable directory holding only the copied bundle
 */
async function makeStandaloneCliFixture(): Promise<CliRunFixture> {
  /**
   Directory outside the workspace's node_modules resolution path.
   */
  const directory = await mkdtemp(join(scratchRoot(), 'claude-spawn-cli-bundle-',),);
  await copyFile(
    CLI_BUNDLE_PATH,
    join(directory, 'cli.mjs',),
  );
  return {
    directory,
    [Symbol.asyncDispose]: async function removeDirectory(): Promise<void> {
      await rm(directory, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: 'claude-spawn SessionStart output',
  concurrency: 1,
  children: [
    it({
      name: 'reports the PATH warning as a systemMessage object',
      fn: async function testWarningObject(): Promise<void> {
        await using fixture = await makeHandlerFixture();
        /**
         PATH that names no directory holding the CLI.
         */
        const pathValue = join(fixture.home, 'missing-bin',);
        const run = runHandler({
          home: fixture.home,
          path: pathValue,
          hookDir: fixture.hookDir,
        },);
        expect(run.status,).toBe(0,);
        /**
         Parsed handler result, which must be an output object, not raw text.
         */
        const result: unknown = JSON.parse(run.stdout,);
        expect(result,).toBeTypeOf('object',);
        expect(result,).not.toBeNull();
        expect(result,).toHaveProperty('systemMessage',);
        /**
         Warning text the user must act on.
         */
        const warning = (result as { readonly systemMessage?: unknown }).systemMessage;
        expect(warning,).toBeTypeOf('string',);
        expect(String(warning,),).toContain('not on PATH',);
      },
    },),
    it({
      name: 'returns an empty JSON object when spawn-claude is already on PATH',
      fn: async function testAlreadyOnPath(): Promise<void> {
        await using fixture = await makeHandlerFixture();
        /**
         Directory holding an executable spawn-claude on PATH.
         */
        const binDirectory = join(fixture.home, 'bin',);
        await mkdir(binDirectory, { recursive: true, },);
        await writeFile(join(binDirectory, 'spawn-claude',), '',);
        await chmod(join(binDirectory, 'spawn-claude',), 0o755,);
        const run = runHandler({
          home: fixture.home,
          path: binDirectory,
          hookDir: fixture.hookDir,
        },);
        expect(run.status,).toBe(0,);
        expect(JSON.parse(run.stdout,),).toEqual({},);
      },
    },),
    it({
      name: 'symlinks the committed CLI bundle rather than raw source',
      fn: async function testSymlinkTarget(): Promise<void> {
        await using fixture = await makeHandlerFixture();
        runHandler({
          home: fixture.home,
          path: join(fixture.home, 'missing-bin',),
          hookDir: fixture.hookDir,
        },);
        /**
         Target the hook wrote into the user's local bin directory.
         */
        const target = await readlink(join(
          fixture.home,
          '.local',
          'bin',
          'spawn-claude',
        ),);
        expect(target,).toBe(resolve(fixture.pluginRoot, BUNDLE_CLI_TARGET,),);
      },
    },),
    it({
      name: 'accepts a PATH spelling that resolves to the local bin through a home symlink',
      fn: async function testHomeSymlinkDuality(): Promise<void> {
        await using fixture = await makeHandlerFixture();
        /**
         Real home directory behind the symlink the environment names.
         */
        const realHome = join(fixture.home, 'real-home',);
        /**
         Home spelling handed to the hook through HOME.
         */
        const aliasHome = join(fixture.home, 'alias-home',);
        await mkdir(realHome, { recursive: true, },);
        await symlink(realHome, aliasHome,);
        /**
         PATH entry naming the real spelling of the local bin directory.
         */
        const realLocalBin = join(realHome, '.local', 'bin',);
        const run = runHandler({
          home: aliasHome,
          path: realLocalBin,
          hookDir: fixture.hookDir,
        },);
        expect(run.status,).toBe(0,);
        expect(JSON.parse(run.stdout,),).toEqual({},);
      },
    },),
    it({
      name: 'ships a self-contained CLI bundle that runs outside the workspace',
      fn: async function testStandaloneCliBundle(): Promise<void> {
        await using fixture = await makeStandaloneCliFixture();
        /**
         Standalone CLI run asking for its usage text.
         */
        const run = spawnSync(
          process.execPath,
          [join(fixture.directory, 'cli.mjs',), '--help',],
          {
            cwd: fixture.directory,
            encoding: 'utf8',
            env: {
              ...process.env,
              HOME: fixture.directory,
              MONOCHROMATIC_LOG_FILE: 'off',
            },
            input: '',
            timeout: 30_000,
          },
        );
        expect(run.status,).toBe(0,);
        expect(`${run.stdout}${run.stderr}`,).toContain('spawn-claude',);
      },
    },),
  ],
},);
