/**
 The claude-spawn hook writer emits JSON for every event, so a SessionStart
 warning reaches the user through `systemMessage` instead of raw stdout text
 that Claude Code adds to Claude's context.

 @module
 */

import {
  spawnSync,
} from 'node:child_process';
import {
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Absolute path of the claude-spawn handler module under test.
 */
const HANDLER_PATH = fileURLToPath(new URL('index.ts', import.meta.url,),);

/**
 Directory whose `node_modules` resolves the handler's workspace dependencies.
 */
const SOURCE_ROOT = fileURLToPath(new URL('../../..', import.meta.url,),);

/**
 Child script: dispatches one SessionStart event and writes the writer output.
 */
const HANDLER_SCRIPT = [
  `const { claudeSpawnHandler, claudeSpawnWriter, } = await import(${JSON.stringify(HANDLER_PATH,)});`,
  'const event = {',
  "  hook_event_name: 'SessionStart',",
  "  session_id: 'session-start-test',",
  "  transcript_path: '/tmp/session-start-transcript.jsonl',",
  "  cwd: '/tmp',",
  "  permission_mode: 'default',",
  "  source: 'startup',",
  '};',
  'const output = await claudeSpawnHandler(event,);',
  'process.stdout.write(claudeSpawnWriter(output,),);',
].join('\n',);

/**
 Disposable home that removes itself when its `await using` scope ends.
 */
type TempHome = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates a disposable home holding the hook's coordination files.

 @returns disposable home handle
 */
async function makeTempHome(): Promise<TempHome> {
  /**
   Disposable directory.
   */
  const path = await mkdtemp(join(scratchRoot(), 'claude-spawn-handler-',),);
  return {
    path,
    [Symbol.asyncDispose]: async function removeHome(): Promise<void> {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the handler in a child process with a disposable HOME and an unresolvable CLI.
 
 @param home - disposable home whose path the child receives as HOME
 
 @returns captured status, stdout, and stderr
 */
function runSessionStartHandler(home: string,): {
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
        PATH: join(home, 'missing-bin',),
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

await describe({
  name: 'claude-spawn SessionStart writer output',
  children: [
    it({
      name: 'writes the missing-command warning as JSON carrying systemMessage',
      fn: async function testJsonWarning(): Promise<void> {
        await using home = await makeTempHome();
        const run = runSessionStartHandler(home.path,);
        expect(run.status,).toBe(0,);
        /**
         Parsed stdout payload, which must be the JSON output object.
         */
        const output: unknown = JSON.parse(run.stdout,);
        expect(output,).toBeTypeOf('object',);
        expect(output,).toHaveProperty('systemMessage',);
        /**
         Warning text shown to the user.
         */
        const message = (output as { readonly systemMessage?: unknown }).systemMessage;
        expect(message,).toBeTypeOf('string',);
        expect(String(message,),).toContain('[claude-spawn]',);
        expect(String(message,),).toContain('node_modules/.bin',);
      },
    },),
  ],
},);
