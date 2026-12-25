/**
 Starts the committed bundle of guardrail the way its manifest does, and reads whether it lets a call through.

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
  writeFile,
} from 'node:fs/promises';
import { resolve, } from 'node:path';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 Most this hook's fastest answer may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average near 90 on 30 threads): 2.11 to 2.87
 over twelve runs of five turns each:
 eight of this file alone, three beside the other seven plugins' files and one through the eight Pants tasks at once.
 */
const MOST_TIMES_DOING_NOTHING = 4.5;

/**
 Program loaded before the hook that answers its load probe with a stand-in computer.
 */
const STAND_IN_COMPUTER = import.meta.resolve(
  '@monochromatic-dev/pi-plugin-guardrail/ts/fixture.stand-in-load-of-a-computer.ts',
);

/**
 Memory in use on a loaded and on an idle stand-in computer, in percent.
 */
const LOADED_MEMORY = 90;
const IDLE_MEMORY = 10;

/**
 Runs the committed hook for one call on a stand-in computer, in a work folder that is a checkout.

 @param memory - memory in use on that computer, in percent

 @param toolName - tool of the call

 @param toolInput - its input

 @returns what the hook answered

 @example
 ```ts
 await answerOnComputer({ memory: 90, toolName: 'Bash', toolInput: { command: 'cargo test', }, });
 ```
 */
async function answerOnComputer(
  {
    memory,
    toolName,
    toolInput,
  }: {
    readonly memory: number;
    readonly toolName: string;
    readonly toolInput: Readonly<Record<string, string>>;
  },
) {
  await using fixture = await makeHookFixture();
  await mkdir(resolve(
    fixture.workFolder,
    '.git',
  ),);
  /**
   Event of a Bash call, whose tool and input this case replaces.
   */
  const event = await bashCall({
    fixture,
    command: 'true',
    callNumber: 1,
  },);
  return answerOf(await runAsTheManifestDoes({
    fixture,
    pluginRoot: PLUGIN_ROOT,
    event: {
      ...event,
      tool_name: toolName,
      tool_input: toolInput,
    },
    extraEnvironment: {
      NODE_OPTIONS: `--import=${STAND_IN_COMPUTER}`,
      STAND_IN_MEMORY_USED_PERCENT: String(memory,),
    },
  },),);
}

/**
 A stand-in PreToolUse event of a Bash call, after writing the empty transcript its thread has.

 @param fixture - fixture whose work folder the event names

 @param command - command the call would run

 @param callNumber - tells one call of the thread from another

 @returns the event

 @example
 ```ts
 await bashCall({ fixture, command: 'ls', callNumber: 1, });
 ```
 */
async function bashCall(
  {
    fixture,
    command,
    callNumber,
  }: {
    readonly fixture: HookFixture;
    readonly command: string;
    readonly callNumber: number;
  },
) {
  /**
   Fields every hook input carries.
   */
  const common = commonEventFields(fixture,);
  await writeFile(
    common.transcript_path,
    '',
  );
  return {
    ...common,
    hook_event_name: 'PreToolUse',
    tool_name: 'Bash',
    tool_input: { command, },
    tool_use_id: `toolu_fixture_${String(callNumber,)}`,
  } as const;
}

await describe({
  name: 'committed guardrail bundle',
  concurrency: 1,
  children: [
    it({
      name: 'refuses a bun test call and says why',
      fn: async function testRefuses(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: await bashCall({
            fixture,
            command: 'bun test src/thing.unit.test.ts',
            callNumber: 1,
          },),
        },);
        const answer = answerOf(run,);
        expect(answer.hookSpecificOutput?.permissionDecision,).toBe('deny',);
        expect(answer.hookSpecificOutput?.permissionDecisionReason,).toContain('bun test',);
      },
    },),
    it({
      name: 'lets an ordinary command through without a decision',
      fn: async function testAllows(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: await bashCall({
            fixture,
            command: 'ls -la',
            callNumber: 1,
          },),
        },);
        expect(answerOf(run,),).toStrictEqual({},);
      },
    },),
    it({
      name: 'refuses the same call asked twice with nothing written between, remembering the first across processes',
      fn: async function testPoll(): Promise<void> {
        await using fixture = await makeHookFixture();
        const first = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: await bashCall({
            fixture,
            command: 'git status',
            callNumber: 1,
          },),
        },);
        expect(answerOf(first,),).toStrictEqual({},);
        const second = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: await bashCall({
            fixture,
            command: 'git status',
            callNumber: 2,
          },),
        },);
        expect(answerOf(second,).hookSpecificOutput?.permissionDecision,).toBe('deny',);
        expect(answerOf(second,).hookSpecificOutput?.permissionDecisionReason,).toContain('poll blocked',);
      },
    },),
    it({
      name: 'lets heavy work on a loaded computer run and tells the agent where else it can run',
      fn: async function testNotesHeavyWork(): Promise<void> {
        const answer = await answerOnComputer({
          memory: LOADED_MEMORY,
          toolName: 'Bash',
          toolInput: { command: 'cargo test', },
        },);
        expect(answer.hookSpecificOutput?.permissionDecision,).toBeUndefined();
        expect(answer.hookSpecificOutput?.additionalContext,)
          .toContain(`memory ${String(LOADED_MEMORY,)}% used`,);
        expect(answer.hookSpecificOutput?.additionalContext,)
          .toContain(`mvm --backend beam run-commit -- 'cargo test'`,);
      },
    },),
    it({
      name: 'says nothing of the same work on an idle computer',
      fn: async function testIdle(): Promise<void> {
        expect(await answerOnComputer({
          memory: IDLE_MEMORY,
          toolName: 'Bash',
          toolInput: { command: 'cargo test', },
        },),).toStrictEqual({},);
      },
    },),
    it({
      name: 'keeps refusing a refused call that also starts heavy work on a loaded computer, with no note',
      fn: async function testRefusalStays(): Promise<void> {
        const answer = await answerOnComputer({
          memory: LOADED_MEMORY,
          toolName: 'Bash',
          toolInput: { command: 'cargo build && bun test', },
        },);
        expect(answer.hookSpecificOutput?.permissionDecision,).toBe('deny',);
        expect(answer.hookSpecificOutput?.additionalContext,).toBeUndefined();
      },
    },),
    ...([
      ['Bash', { command: 'git commit --message x -- a.md', },],
      ['Agent', {
        description: 'build',
        prompt: 'run cargo test',
        subagent_type: 'general-purpose',
      },],
      ['Read', { file_path: '/repo/Cargo.toml', },],
    ] as const).map(function noNoteCase([toolName, toolInput,],) {
      return it({
        name: `says nothing on a loaded computer of a ${toolName} call that starts no heavy work`,
        fn: async function testNoNote(): Promise<void> {
          expect(await answerOnComputer({
            memory: LOADED_MEMORY,
            toolName,
            toolInput,
          },),).toStrictEqual({},);
        },
      },);
    },),
    it({
      name: `lets a command through within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        /**
         Calls timed so far; each names its own command, so none is taken for a poll of the one before.
         */
        const calls = { made: 0, };
        await expectAnswerWithinTimesOfDoingNothing({
          fixture,
          event: await bashCall({
            fixture,
            command: 'ls -la',
            callNumber: 0,
          },),
          timeHook: async function timeHook() {
            calls.made += 1;
            return await runAsTheManifestDoes({
              fixture,
              pluginRoot: PLUGIN_ROOT,
              event: await bashCall({
                fixture,
                command: `ls -la folder-${String(calls.made,)}`,
                callNumber: calls.made,
              },),
            },);
          },
          mostTimes: MOST_TIMES_DOING_NOTHING,
        },);
      },
    },),
  ],
},);
