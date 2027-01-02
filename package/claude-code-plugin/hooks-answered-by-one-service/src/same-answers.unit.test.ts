/**
 The service and the two command hook programs answer the same events with the same bytes.
 
 @module
 */

import type {
  PostToolUseInput,
  PreToolUseInput,
} from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  commonEventFields,
  makeHookFixture,
  runAsTheManifestDoes,
  type HookFixture,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import {
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  askService,
  runHookOnRawInput,
  startServiceForFixture,
} from './service-test-fixture.ts';

/**
 Guardrail plugin folder, whose committed bundle the manifest runs.
 */
const GUARDRAIL_ROOT = resolve(
  import.meta.dirname,
  '..',
  '..',
  'guardrail',
);

/**
 Bash output filter plugin folder, whose committed bundle the manifest runs.
 */
const FILTER_ROOT = resolve(
  import.meta.dirname,
  '..',
  '..',
  'bash-output-filter',
);

/**
 One event put to a hook program and to the service at the same endpoint.
 */
type AnswerCase = {
  readonly name: string;
  readonly endpoint: '/guardrail' | '/bash-output-filter';
  readonly pluginRoot: string;
  readonly makeEvent: (fixture: HookFixture,) => PreToolUseInput | PostToolUseInput;
  readonly prepare?: (fixture: HookFixture,) => Promise<void>;
};

/**
 Writes the empty transcript and a file an Edit event changes, so both sides read the same disk state.
 
 @param fixture - fixture to prepare
 */
async function prepareCommon(fixture: HookFixture,): Promise<void> {
  const common = commonEventFields(fixture,);
  await writeFile(
    common.transcript_path,
    '',
  );
  await writeFile(
    join(
      fixture.workFolder,
      'notes.md',
    ),
    'hello\n',
  );
}

/**
 Builds a PreToolUse Bash event.
 
 @param fixture - fixture whose work folder and transcript the event names
 
 @param command - command the call would run
 
 @param toolUseId - id of the call
 
 @returns the event
 */
function bashEvent(
  fixture: HookFixture,
  command: string,
  toolUseId = 'toolu_fixture',
): PreToolUseInput {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'PreToolUse',
    tool_name: 'Bash',
    tool_input: { command, },
    tool_use_id: toolUseId,
  };
}

/**
 Builds a PostToolUse Bash event with one stdout text.
 
 @param fixture - fixture whose work folder and transcript the event names
 
 @param command - command that ran
 
 @param stdout - text the command printed
 
 @returns the event
 */
function bashFinishedEvent(
  fixture: HookFixture,
  command: string,
  stdout: string,
): PostToolUseInput {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'PostToolUse',
    tool_name: 'Bash',
    tool_input: { command, },
    tool_response: {
      stdout,
      stderr: '',
      interrupted: false,
      isImage: false,
    },
    tool_use_id: 'toolu_fixture',
  };
}

/**
 Puts one event to the command hook and to the service and compares their answer bytes.
 
 @param answerCase - endpoint, event builder and optional fixture preparation
 
 @returns nothing; assertions fail on any difference
 */
async function expectSameAnswer(answerCase: AnswerCase,): Promise<void> {
  await using fixture = await makeHookFixture();
  await prepareCommon(fixture,);
  if (answerCase.prepare !== undefined)
    await answerCase.prepare(fixture,);
  const event = answerCase.makeEvent(fixture,);
  const programRun = await runAsTheManifestDoes({
    fixture,
    pluginRoot: answerCase.pluginRoot,
    event,
    extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
  },);
  await using service = await startServiceForFixture({ fixture, });
  const answer = await askService({
    port: service.port,
    endpoint: answerCase.endpoint,
    body: JSON.stringify(event,),
  },);
  expect(answer.status,).toBe(200,);
  expect(answer.body,).toBe(programRun.answerText,);
}

await describe({
  name: 'the service answers what the hook programs answer',
  concurrency: 1,
  children: [
    ...([
      {
        name: 'a harmless Bash call',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function harmless(fixture,) {
          return bashEvent(fixture, 'ls -la',);
        },
      },
      {
        name: 'a bun test refusal',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function bunTest(fixture,) {
          return bashEvent(fixture, 'bun test',);
        },
      },
      {
        name: 'an unread shell syntax refusal',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function unreadSyntax(fixture,) {
          return bashEvent(fixture, `printf %s \${value;text}`,);
        },
      },
      {
        name: 'a process-name wait refusal',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function processWait(fixture,) {
          return bashEvent(fixture, 'until ! pgrep -f build; do sleep 1; done',);
        },
      },
      {
        name: 'a mutating real-Git path refusal',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function realGit(fixture,) {
          return bashEvent(fixture, '/usr/bin/git commit -m x',);
        },
      },
      {
        name: 'a computed deletion path refusal',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function literalRm(fixture,) {
          return bashEvent(fixture, 'rm -rf "$d"',);
        },
      },
      {
        name: 'a here-document refusal',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function hereDocument(fixture,) {
          return bashEvent(fixture, "cat > cases.txt <<'EOF'\ntext\nEOF",);
        },
      },
      {
        name: 'an Agent resume refusal',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function agentResume(fixture,) {
          return {
            ...commonEventFields(fixture,),
            hook_event_name: 'PreToolUse',
            tool_name: 'Agent',
            tool_input: {
              subagent_type: 'Explore',
              resume: 'agent-id-123',
            },
            tool_use_id: 'toolu_fixture',
          };
        },
      },
      {
        name: 'a Write that adds a computed deletion',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function writeRefusal(fixture,) {
          return {
            ...commonEventFields(fixture,),
            hook_event_name: 'PreToolUse',
            tool_name: 'Write',
            tool_input: {
              file_path: join(
                fixture.workFolder,
                'clean.sh',
              ),
              content: '#!/bin/sh\nrm -rf "$d"\n',
            },
            tool_use_id: 'toolu_fixture',
          };
        },
      },
      {
        name: 'an Edit that adds no violation',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function editAllowed(fixture,) {
          return {
            ...commonEventFields(fixture,),
            hook_event_name: 'PreToolUse',
            tool_name: 'Edit',
            tool_input: {
              file_path: join(
                fixture.workFolder,
                'notes.md',
              ),
              old_string: 'hello',
              new_string: 'world',
            },
            tool_use_id: 'toolu_fixture',
          };
        },
      },
      {
        name: 'a Read call of another tool',
        endpoint: '/guardrail',
        pluginRoot: GUARDRAIL_ROOT,
        makeEvent: function readAllowed(fixture,) {
          return {
            ...commonEventFields(fixture,),
            hook_event_name: 'PreToolUse',
            tool_name: 'Read',
            tool_input: { file_path: '/repo/Cargo.toml', },
            tool_use_id: 'toolu_fixture',
          };
        },
      },
      {
        name: 'a finished shell command whose output the filter shortens',
        endpoint: '/bash-output-filter',
        pluginRoot: FILTER_ROOT,
        makeEvent: function filterShortened(fixture,) {
          return bashFinishedEvent(fixture, 'printf x', 'same\nsame\nsame\nsame\n',);
        },
      },
      {
        name: 'a finished shell command whose output the filter leaves alone',
        endpoint: '/bash-output-filter',
        pluginRoot: FILTER_ROOT,
        makeEvent: function filterUntouched(fixture,) {
          return bashFinishedEvent(fixture, 'printf x', 'a\nb\n',);
        },
      },
      {
        name: 'a foreground shell command the filter times',
        endpoint: '/bash-output-filter',
        pluginRoot: FILTER_ROOT,
        makeEvent: function filterTimes(fixture,) {
          return bashEvent(fixture, 'printf x',);
        },
      },
    ] satisfies readonly AnswerCase[]).map(function answerCaseCase(answerCase,) {
      return it({
        name: answerCase.name,
        fn: async function testSameAnswer(): Promise<void> {
          await expectSameAnswer(answerCase,);
        },
      },);
    },),
    it({
      name: 'a repeated call is refused as a poll on both sides',
      fn: async function testPollSameAnswer(): Promise<void> {
        await using programFixture = await makeHookFixture();
        await prepareCommon(programFixture,);
        const programFirst = await runAsTheManifestDoes({
          fixture: programFixture,
          pluginRoot: GUARDRAIL_ROOT,
          event: bashEvent(programFixture, 'git status', 'toolu_first',),
          extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
        },);
        const programSecond = await runAsTheManifestDoes({
          fixture: programFixture,
          pluginRoot: GUARDRAIL_ROOT,
          event: bashEvent(programFixture, 'git status', 'toolu_second',),
          extraEnvironment: { MONOCHROMATIC_LOG_FILE: 'off', },
        },);
        await using serviceFixture = await makeHookFixture();
        await prepareCommon(serviceFixture,);
        await using service = await startServiceForFixture({ fixture: serviceFixture, });
        const first = await askService({
          port: service.port,
          endpoint: '/guardrail',
          body: JSON.stringify(bashEvent(serviceFixture, 'git status', 'toolu_first',),),
        },);
        const second = await askService({
          port: service.port,
          endpoint: '/guardrail',
          body: JSON.stringify(bashEvent(serviceFixture, 'git status', 'toolu_second',),),
        },);
        expect(first.body,).toBe(programFirst.answerText,);
        expect(second.body,).toBe(programSecond.answerText,);
        expect(second.body,).toContain('poll blocked',);
      },
    },),
    it({
      name: 'an event the parser cannot read writes nothing on both sides',
      fn: async function testUnreadableEvent(): Promise<void> {
        await using fixture = await makeHookFixture();
        await prepareCommon(fixture,);
        const raw = '{"hook_event_name":';
        const programRun = await runHookOnRawInput({
          fixture,
          pluginRoot: GUARDRAIL_ROOT,
          rawInput: raw,
        },);
        await using service = await startServiceForFixture({ fixture, });
        const answer = await askService({
          port: service.port,
          endpoint: '/guardrail',
          body: raw,
        },);
        expect(answer.status,).toBe(200,);
        expect(answer.body,).toBe(programRun.stdout,);
        expect(programRun.stdout,).toBe('',);
      },
    },),
  ],
},);
