/**
 Starts the committed bundle of claude-spawn the way its manifest does, as a child session and as its parent.

 The record a launch writes first is a stand-in, written here with the fields `spawn-claude` writes before it opens
 the child (`initialState` in `package/claude-code-plugin/source/src/cli/spawn-claude.ts`);
 the hooks of both sessions then do the rest themselves.

 @module
 */

import {
  answerOf,
  commonEventFields,
  type HookFixture,
  makeHookFixture,
  runAsTheManifestDoes,
  expectAnswerWithinTimesOfDoingNothing,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 Session that launches the child.
 */
const PARENT_SESSION = 'fixture-parent';

/**
 Spawn identifier the launch gives the child.
 */
const SPAWN_ID = 'fixture-spawn';

/**
 Most this hook's fastest answer may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average near 90 on 30 threads): 1.40 to 2.24
 over twelve runs of five turns each:
 eight of this file alone, three beside the other seven plugins' files and one through the eight Pants tasks at once.
 */
const MOST_TIMES_DOING_NOTHING = 3.5;

/**
 A stand-in Stop event of one session.

 @param fixture - fixture whose work folder the event names

 @param session - session that stops

 @param lastMessage - its last reply

 @returns the event

 @example
 ```ts
 stopOf({ fixture, session: 'fixture-parent', lastMessage: 'Done.', });
 ```
 */
function stopOf(
  {
    fixture,
    session,
    lastMessage,
  }: {
    readonly fixture: HookFixture;
    readonly session: string;
    readonly lastMessage: string;
  },
) {
  return {
    ...commonEventFields(fixture,),
    session_id: session,
    hook_event_name: 'Stop',
    stop_hook_active: false,
    last_assistant_message: lastMessage,
  } as const;
}

/**
 A stand-in PreToolUse event of the parent session.

 @param fixture - fixture whose work folder the event names

 @returns the event

 @example
 ```ts
 parentToolCall(fixture,);
 ```
 */
function parentToolCall(fixture: HookFixture,) {
  return {
    ...commonEventFields(fixture,),
    session_id: PARENT_SESSION,
    hook_event_name: 'PreToolUse',
    tool_name: 'Read',
    tool_input: { file_path: '/nowhere', },
    tool_use_id: 'toolu_fixture',
  } as const;
}

await describe({
  name: 'committed claude-spawn bundle',
  concurrency: 1,
  children: [
    it({
      name: 'maps a started session to its process and says when spawn-claude is not on PATH',
      fn: async function testSessionStart(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: {
            ...commonEventFields(fixture,),
            hook_event_name: 'SessionStart',
            source: 'startup',
          },
        },);
        expect(answerOf(run,).systemMessage,).toContain('spawn-claude was not found on PATH',);
        /**
         Process mappings the session start wrote.
         */
        const mappings = await readdir(join(
          fixture.home,
          '.claude',
          'spawn-results',
          '.by-pid',
        ),);
        expect(mappings,).toHaveLength(1,);
      },
    },),
    it({
      name: 'hands a child session\'s last reply to its parent once',
      fn: async function testForwards(): Promise<void> {
        await using fixture = await makeHookFixture();
        /**
         Where a launch writes the child's record.
         */
        const spawns = join(
          fixture.home,
          '.claude',
          'spawn-results',
          'spawns',
        );
        await mkdir(
          spawns,
          { recursive: true, },
        );
        await writeFile(
          join(
            spawns,
            `${SPAWN_ID}.json`,
          ),
          JSON.stringify({
            spawnId: SPAWN_ID,
            sessionId: '',
            transcriptPath: '',
            parentSessionId: PARENT_SESSION,
            status: 'running',
            lastMessage: '',
          },),
        );
        /**
         Variable the launch gives the child's terminal.
         */
        const childEnvironment = { CLAUDE_SPAWN_ID: SPAWN_ID, };
        await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: {
            ...commonEventFields(fixture,),
            session_id: 'fixture-child',
            hook_event_name: 'SessionStart',
            source: 'startup',
          },
          extraEnvironment: childEnvironment,
        },);
        await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: stopOf({
            fixture,
            session: 'fixture-child',
            lastMessage: 'The retry is added.',
          },),
          extraEnvironment: childEnvironment,
        },);
        /**
         The parent stopping after the child stopped.
         */
        const parentStop = stopOf({
          fixture,
          session: PARENT_SESSION,
          lastMessage: 'Waiting.',
        },);
        const told = answerOf(await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: parentStop,
        },),);
        expect(told.decision,).toBe('block',);
        expect(told.reason,).toContain('The retry is added.',);
        const again = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: parentStop,
        },);
        expect(answerOf(again,),).toStrictEqual({},);
      },
    },),
    it({
      name: 'leaves a tool call of a session with no child alone',
      fn: async function testLeavesAlone(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: parentToolCall(fixture,),
        },);
        expect(answerOf(run,),).toStrictEqual({},);
      },
    },),
    it({
      name: `lets a tool call through within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        const event = parentToolCall(fixture,);
        await expectAnswerWithinTimesOfDoingNothing({
          fixture,
          event,
          timeHook: async function timeHook() {
            return await runAsTheManifestDoes({
              fixture,
              pluginRoot: PLUGIN_ROOT,
              event,
            },);
          },
          mostTimes: MOST_TIMES_DOING_NOTHING,
        },);
      },
    },),
  ],
},);
