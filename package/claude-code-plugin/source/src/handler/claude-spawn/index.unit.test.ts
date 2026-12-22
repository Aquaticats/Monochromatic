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
  existsSync,
} from 'node:fs';
import {
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type {
  ClaudeChild,
  PidMapping,
} from './paths.ts';

/**
 Absolute path of the claude-spawn handler module under test.
 */
const HANDLER_PATH = fileURLToPath(new URL('index.ts', import.meta.url,),);

/**
 Directory whose `node_modules` resolves the handler's workspace dependencies.
 */
const SOURCE_ROOT = fileURLToPath(new URL('../../..', import.meta.url,),);

/**
 Committed built hook bundle in the sibling claude-spawn plugin package.
 */
const BUILT_HOOK_BUNDLE_PATH = fileURLToPath(new URL(
  '../../../../claude-spawn/bundle/node/index.mjs',
  import.meta.url,
),);

/**
 Spawn coordination directory relative to HOME.
 */
const SPAWN_RESULTS_SUBDIRECTORY = join(
  '.claude',
  'spawn-results',
);

/**
 Directory holding active and reported child records relative to HOME.
 */
const SPAWNS_SUBDIRECTORY = join(
  SPAWN_RESULTS_SUBDIRECTORY,
  'spawns',
);

/**
 Directory holding PID-to-session mappings relative to HOME.
 */
const BY_PID_SUBDIRECTORY = join(
  SPAWN_RESULTS_SUBDIRECTORY,
  '.by-pid',
);

/**
 Child record identifier used by the built bundle cases.
 */
const SPAWN_ID = 'built-hook-child';

/**
 Parent session identifier that owns the completed child record.
 */
const PARENT_SESSION_ID = 'built-hook-parent';

/**
 Child session identifier written by SessionStart and Stop events.
 */
const CHILD_SESSION_ID = 'built-hook-child-session';

/**
 Transcript path the child SessionStart event carries.
 */
const CHILD_TRANSCRIPT_PATH = '/fixtures/transcripts/built-hook-child.jsonl';

/**
 Final assistant message the child Stop event reports.
 */
const CHILD_MESSAGE = 'Child finished its work.';

/**
 Parent transcript path in hook events.
 */
const PARENT_TRANSCRIPT_PATH = '/fixtures/transcripts/built-hook-parent.jsonl';

/**
 Working directory in hook events.
 */
const EVENT_CWD = '/fixtures/project';

/**
 Child SessionStart event sent to the built hook.
 */
const CHILD_SESSION_START_EVENT = {
  hook_event_name: 'SessionStart',
  session_id: CHILD_SESSION_ID,
  transcript_path: CHILD_TRANSCRIPT_PATH,
  cwd: EVENT_CWD,
  permission_mode: 'default',
  source: 'startup',
} as const;

/**
 Child Stop event that completes the pending child result.
 */
const CHILD_STOP_EVENT = {
  hook_event_name: 'Stop',
  session_id: CHILD_SESSION_ID,
  transcript_path: CHILD_TRANSCRIPT_PATH,
  cwd: EVENT_CWD,
  permission_mode: 'default',
  stop_hook_active: false,
  last_assistant_message: CHILD_MESSAGE,
} as const;

/**
 Parent PreToolUse event that consumes completed children.
 */
const PARENT_PRE_TOOL_EVENT = {
  hook_event_name: 'PreToolUse',
  session_id: PARENT_SESSION_ID,
  transcript_path: PARENT_TRANSCRIPT_PATH,
  cwd: EVENT_CWD,
  permission_mode: 'default',
  tool_name: 'Bash',
  tool_input: { command: 'true', },
  tool_use_id: 'built-hook-tool-use',
} as const;

/**
 Parent Stop event that blocks with completed children.
 */
const PARENT_STOP_EVENT = {
  hook_event_name: 'Stop',
  session_id: PARENT_SESSION_ID,
  transcript_path: PARENT_TRANSCRIPT_PATH,
  cwd: EVENT_CWD,
  permission_mode: 'default',
  stop_hook_active: false,
} as const;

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
 Builds a Claude child record with defaults for the built bundle cases.

 @param options - spawn identifier and optional record fields

 @returns Claude child record in the shared schema
 */
function makeChildRecord({
  spawnId,
  sessionId = '',
  transcriptPath = '',
  status = 'running',
  lastMessage = '',
}: {
  readonly spawnId: string;
  readonly sessionId?: string;
  readonly transcriptPath?: string;
  readonly status?: ClaudeChild['status'];
  readonly lastMessage?: string;
},): ClaudeChild {
  return {
    spawnId,
    parentSessionId: PARENT_SESSION_ID,
    sessionId,
    status,
    lastMessage,
    transcriptPath,
  };
}

/**
 Writes one active child record into a disposable HOME.

 @param options - home, spawn identifier and record to serialize

 @returns absolute path of the active record
 */
async function writeSpawnRecord({
  home,
  spawnId,
  record,
}: {
  readonly home: string;
  readonly spawnId: string;
  readonly record: ClaudeChild;
},): Promise<string> {
  /**
   Spawns directory holding the active record.
   */
  const directory = join(
    home,
    SPAWNS_SUBDIRECTORY,
  );
  await mkdir(
    directory,
    { recursive: true, },
  );
  /**
   Active record path the hook reads and updates.
   */
  const active = join(
    directory,
    `${spawnId}.json`,
  );
  await writeFile(
    active,
    JSON.stringify(record,),
  );
  return active;
}

/**
 Runs the committed built hook bundle with one event on stdin.

 @param options - home, event, and extra environment values

 @returns captured status, stdout, and stderr
 */
function runBuiltHook({
  home,
  event,
  env = {},
}: {
  readonly home: string;
  readonly event: unknown;
  readonly env?: Readonly<Record<string, string>>;
},): {
  readonly status: number;
  readonly stderr: string;
  readonly stdout: string;
} {
  /**
   Child environment with a disposable HOME and no inherited spawn identifier.
   */
  const childEnvironment: NodeJS.ProcessEnv = {
    ...process.env,
    HOME: home,
    PATH: join(home, 'missing-bin',),
    MONOCHROMATIC_LOG_FILE: 'off',
    MONOCHROMATIC_VERBOSE: 'false',
  };
  delete childEnvironment.CLAUDE_SPAWN_ID;
  Object.assign(
    childEnvironment,
    env,
  );
  /**
   Built hook process run, bounded so a hung import cannot stall the suite.
   */
  const result = spawnSync(
    process.execPath,
    [BUILT_HOOK_BUNDLE_PATH,],
    {
      cwd: SOURCE_ROOT,
      encoding: 'utf8',
      env: childEnvironment,
      input: JSON.stringify(event,),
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
    it({
      name: 'built hook claims a pending child at runtime HOME and keeps its transcript path',
      fn: async function testBuiltBundleClaim(): Promise<void> {
        await using home = await makeTempHome();
        /**
         Unclaimed child record with an empty session identifier.
         */
        const initial = makeChildRecord({ spawnId: SPAWN_ID, },);
        /**
         Active record path the SessionStart hook claims.
         */
        const active = await writeSpawnRecord({
          home: home.path,
          spawnId: SPAWN_ID,
          record: initial,
        },);
        /**
         Built hook run executing the child's SessionStart event.
         */
        const run = runBuiltHook({
          home: home.path,
          event: CHILD_SESSION_START_EVENT,
          env: { CLAUDE_SPAWN_ID: SPAWN_ID, },
        },);
        expect(run.status,).toBe(0,);
        /**
         Claimed record read from disk.
         */
        const claimed = JSON.parse(await readFile(active, 'utf8',),) as ClaudeChild;
        expect(claimed,).toEqual({
          ...initial,
          sessionId: CHILD_SESSION_ID,
          transcriptPath: CHILD_TRANSCRIPT_PATH,
        },);
        /**
         PID mapping written by the child SessionStart hook.
         */
        const mapping = JSON.parse(await readFile(
          join(
            home.path,
            BY_PID_SUBDIRECTORY,
            String(process.pid,),
          ),
          'utf8',
        ),) as PidMapping;
        expect(mapping,).toEqual({
          sessionId: CHILD_SESSION_ID,
          transcriptPath: CHILD_TRANSCRIPT_PATH,
        },);
      },
    },),
    it({
      name: 'built hook completes a child and delivers its transcript once to a parent tool hook',
      fn: async function testBuiltBundleDelivery(): Promise<void> {
        await using home = await makeTempHome();
        /**
         Active record path the child Stop hook updates.
         */
        const active = await writeSpawnRecord({
          home: home.path,
          spawnId: SPAWN_ID,
          record: makeChildRecord({
            spawnId: SPAWN_ID,
            sessionId: CHILD_SESSION_ID,
            transcriptPath: CHILD_TRANSCRIPT_PATH,
          },),
        },);
        /**
         Built hook run executing the child's Stop event.
         */
        const stopRun = runBuiltHook({
          home: home.path,
          event: CHILD_STOP_EVENT,
          env: { CLAUDE_SPAWN_ID: SPAWN_ID, },
        },);
        expect(stopRun.status,).toBe(0,);
        expect(JSON.parse(stopRun.stdout,),).toEqual({},);
        /**
         Completed record read from disk.
         */
        const completed = JSON.parse(await readFile(active, 'utf8',),) as ClaudeChild;
        expect(completed.status,).toBe('stopped',);
        expect(completed.lastMessage,).toBe(CHILD_MESSAGE,);
        expect(completed.transcriptPath,).toBe(CHILD_TRANSCRIPT_PATH,);
        /**
         Built hook run delivering the completed child to the parent tool hook.
         */
        const deliveryRun = runBuiltHook({
          home: home.path,
          event: PARENT_PRE_TOOL_EVENT,
        },);
        expect(deliveryRun.status,).toBe(0,);
        /**
         Parsed PreToolUse output carrying the injected context.
         */
        const delivered = JSON.parse(deliveryRun.stdout,) as {
          readonly hookSpecificOutput?: {
            readonly hookEventName?: unknown;
            readonly additionalContext?: unknown;
          };
        };
        expect(delivered.hookSpecificOutput?.hookEventName,).toBe('PreToolUse',);
        expect(delivered.hookSpecificOutput?.additionalContext,).toBeTypeOf('string',);
        /**
         Context text the parent receives.
         */
        const context = String(delivered.hookSpecificOutput?.additionalContext,);
        expect(context,).toContain(`Spawned Claude session completed (spawnId: ${SPAWN_ID}):`,);
        expect(context,).toContain(`Session ID: ${CHILD_SESSION_ID}`,);
        expect(context,).toContain(`Transcript: ${CHILD_TRANSCRIPT_PATH}`,);
        expect(context,).toContain(`Last assistant message:\n${CHILD_MESSAGE}`,);
        expect(existsSync(active,),).toBe(false,);
        const reportedPath = join(
          home.path,
          SPAWNS_SUBDIRECTORY,
          `${SPAWN_ID}.reported`,
        );
        expect(existsSync(reportedPath,),).toBe(true,);
        /**
         Second parent hook run that must not deliver the consumed child again.
         */
        const repeatedRun = runBuiltHook({
          home: home.path,
          event: PARENT_PRE_TOOL_EVENT,
        },);
        expect(repeatedRun.status,).toBe(0,);
        expect(JSON.parse(repeatedRun.stdout,),).toEqual({},);
      },
    },),
    it({
      name: 'built hook blocks a parent Stop with the completed child reason and consumes it',
      fn: async function testBuiltBundleStopBlock(): Promise<void> {
        await using home = await makeTempHome();
        /**
         Stopped child record delivered to the parent Stop hook.
         */
        const active = await writeSpawnRecord({
          home: home.path,
          spawnId: SPAWN_ID,
          record: makeChildRecord({
            spawnId: SPAWN_ID,
            sessionId: CHILD_SESSION_ID,
            transcriptPath: CHILD_TRANSCRIPT_PATH,
            status: 'stopped',
            lastMessage: CHILD_MESSAGE,
          },),
        },);
        /**
         Built hook run executing the parent's Stop event.
         */
        const run = runBuiltHook({
          home: home.path,
          event: PARENT_STOP_EVENT,
        },);
        expect(run.status,).toBe(0,);
        /**
         Parsed Stop output carrying the block decision.
         */
        const output = JSON.parse(run.stdout,) as {
          readonly decision?: unknown;
          readonly reason?: unknown;
        };
        expect(output.decision,).toBe('block',);
        expect(output.reason,).toBeTypeOf('string',);
        /**
         Reason text the parent receives.
         */
        const reason = String(output.reason,);
        expect(reason,).toContain(`Transcript: ${CHILD_TRANSCRIPT_PATH}`,);
        expect(reason,).toContain(`Last assistant message:\n${CHILD_MESSAGE}`,);
        expect(existsSync(active,),).toBe(false,);
      },
    },),
  ],
},);
