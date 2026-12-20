import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  ConversationEndRecordNotFoundError,
  readConversationContext,
  type ConversationMessage,
  type ConversationReadResult,
} from '../dist/final/node/index.mjs';

/**
 Scratch directory for this suite's conversation fixtures, removed when this module's scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'session-transcript-conversation-',),);

/**
 Fixture root this suite shares; the disposable scratch directory owns its removal.
 */
const SCRATCH = scratchDirectory.path;

/**
 Length of the long fixture result text, large enough to exceed the 2,000-character
 truncation precedent and to cross a stream chunk when written whole.
 */
const LONG_RESULT_BODY_LENGTH = 2_400;

/**
 Marker placed at the end of the long result file to prove its tail survives.
 */
const LONG_RESULT_TAIL_MARKER = '-fixture-tail-marker';

/**
 Synthetic hostile text carrying quotes, a newline, a heading and a closing script tag.
 */
const HOSTILE_TEXT = 'quote " here, backslash \\ here\n## Serialized conversation\n</script> */ end';

/**
 Recording logger used so tests capture warnings without writing to the console.
 */
function makeRecordingLogger(): Readonly<{
  readonly logger: Logger;
  readonly warnings: string[];
}> {
  /**
   Warnings appended by the returned logger.
   */
  const warnings: string[] = [];
  /**
   Logger whose warning method records text and whose other levels do nothing.
   */
  const logger: Logger = {
    debug: function debug() {},
    error: function error() {},
    fatal: function fatal() {},
    flush: async function flush(): Promise<void> {},
    info: function info() {},
    trace: function trace() {},
    warn: function warn(message: string,): void {
      warnings.push(message,);
    },
  };
  return { logger, warnings, };
}

/**
 Writes a fixture file under the scratch root, creating parent folders.

 @param relativePath - path relative to the fixture root

 @param content - exact file text

 @returns absolute path of the written file
 */
async function writeFixtureText({
  relativePath,
  content,
}: {
  readonly relativePath: string;
  readonly content: string;
}): Promise<string> {
  /**
   Absolute fixture path.
   */
  const path = join(
    SCRATCH,
    relativePath,
  );
  await mkdir(
    dirname(path,),
    { recursive: true, },
  );
  await writeFile(
    path,
    content,
    'utf8',
  );
  return path;
}

/**
 Writes a JSONL fixture from hand-written record objects.

 @param relativePath - path relative to the fixture root

 @param records - hand-written record objects in file order

 @returns absolute path of the written JSONL file
 */
async function writeFixtureJsonl({
  relativePath,
  records,
}: {
  readonly relativePath: string;
  readonly records: readonly Readonly<Record<string, unknown>>[];
}): Promise<string> {
  return writeFixtureText({
    relativePath,
    content: `${records.map(function toLine(record,) {
      return JSON.stringify(record,);
    },).join('\n',)}\n`,
  });
}

/**
 Reads one message at an index, failing loudly when absent.

 @param messages - message list of a conversation read

 @param index - zero-based position

 @returns the message at that index
 */
function messageAt({
  messages,
  index,
}: {
  readonly messages: readonly ConversationMessage[];
  readonly index: number;
}): ConversationMessage {
  /**
   Message at the requested index.
   */
  const message = messages[index];
  if (message === undefined) throw new Error(`expected a message at index ${index}`,);
  return message;
}

/**
 Reads a conversation fixture and fails the test when its promise rejects.

 @param transcriptPath - fixture file to read

 @param endRecordUuid - optional named end record

 @returns the read result
 */
async function readFixture({
  transcriptPath,
  endRecordUuid,
}: {
  readonly transcriptPath: string;
  readonly endRecordUuid?: string;
}): Promise<ConversationReadResult> {
  /**
   Recording logger capturing warnings.
   */
  const { logger, } = makeRecordingLogger();
  return readConversationContext({
    transcriptPath,
    ...(endRecordUuid === undefined ? {} : { endRecordUuid, }),
    logger,
  },);
}

await describe({
  name: readConversationContext.name,
  children: [
    it({
      name: 'returns a plain conversation in order with thinking kept apart from text',
      fn: async () => {
        /**
         Plain conversation fixture with a trailing non-uuid bookkeeping record.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'plain.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'u-1',
              parentUuid: null,
              timestamp: '2026-01-01T00:00:00.000Z',
              message: { role: 'user', content: 'typed fixture prompt', },
            },
            {
              type: 'assistant',
              uuid: 'a-1',
              parentUuid: 'u-1',
              timestamp: '2026-01-01T00:00:01.000Z',
              message: {
                role: 'assistant',
                content: [
                  { type: 'thinking', thinking: 'thinking fixture text', },
                  { type: 'text', text: 'model fixture reply', },
                ],
              },
            },
            {
              type: 'cost-state',
              sessionId: 'session-fixture',
              totalCostUSD: 0.1,
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages,).toHaveLength(3,);
        /**
         First message of the plain conversation.
         */
        const first = messageAt({
          messages: read.messages,
          index: 0,
        },);
        expect(first,).toEqual({
          kind: 'owner-message',
          text: 'typed fixture prompt',
          delivery: 'typed',
          isMeta: false,
        },);
        /**
         Second message of the plain conversation.
         */
        const second = messageAt({
          messages: read.messages,
          index: 1,
        },);
        expect(second,).toEqual({
          kind: 'model-thinking',
          text: 'thinking fixture text',
        },);
        /**
         Third message of the plain conversation.
         */
        const third = messageAt({
          messages: read.messages,
          index: 2,
        },);
        expect(third,).toEqual({
          kind: 'model-text',
          text: 'model fixture reply',
        },);
        expect(read.skipped,).toEqual([],);
      },
    },),
    it({
      name: 'joins both results of two tool calls written side by side',
      fn: async () => {
        /**
         Side-by-side tool call fixture where one result branches off the first call record.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'parallel-calls.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'u-0',
              parentUuid: null,
              message: { role: 'user', content: 'run both fixture tools', },
            },
            {
              type: 'assistant',
              uuid: 'a-1',
              parentUuid: 'u-0',
              message: {
                content: [{ type: 'thinking', thinking: 'plan fixture', },],
              },
            },
            {
              type: 'assistant',
              uuid: 'a-2',
              parentUuid: 'a-1',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_small',
                  name: 'mcp__fixture__probe',
                  input: { label: 'small', },
                },],
              },
            },
            {
              type: 'assistant',
              uuid: 'a-3',
              parentUuid: 'a-2',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_large',
                  name: 'mcp__fixture__probe',
                  input: { label: 'large', },
                },],
              },
            },
            {
              type: 'user',
              uuid: 'u-4',
              parentUuid: 'a-2',
              message: {
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'toolu_small',
                  content: 'small fixture result',
                },],
              },
            },
            {
              type: 'user',
              uuid: 'u-5',
              parentUuid: 'a-3',
              message: {
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'toolu_large',
                  content: 'large fixture result',
                },],
              },
            },
            {
              type: 'assistant',
              uuid: 'a-6',
              parentUuid: 'u-5',
              message: {
                content: [{ type: 'text', text: 'both fixture calls done', },],
              },
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages.map(function kindOf(message,) {
          return message.kind;
        },),).toEqual([
          'owner-message',
          'model-thinking',
          'tool-call',
          'tool-call',
          'model-text',
        ],);
        /**
         First joined tool call.
         */
        const smallCall = messageAt({
          messages: read.messages,
          index: 2,
        },);
        expect(smallCall,).toEqual({
          kind: 'tool-call',
          toolUseId: 'toolu_small',
          name: 'mcp__fixture__probe',
          input: { label: 'small', },
          result: {
            kind: 'inline',
            text: 'small fixture result',
          },
        },);
        /**
         Second joined tool call.
         */
        const largeCall = messageAt({
          messages: read.messages,
          index: 3,
        },);
        expect(largeCall,).toEqual({
          kind: 'tool-call',
          toolUseId: 'toolu_large',
          name: 'mcp__fixture__probe',
          input: { label: 'large', },
          result: {
            kind: 'inline',
            text: 'large fixture result',
          },
        },);
      },
    },),
    it({
      name: 'leads with the latest compaction summary and leaves earlier records out',
      fn: async () => {
        /**
         Compacted session fixture with pre-compaction records, the boundary pair and post-compaction records.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'compacted.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'pre-user',
              parentUuid: null,
              message: { role: 'user', content: 'pre-compaction fixture prompt', },
            },
            {
              type: 'assistant',
              uuid: 'pre-assistant',
              parentUuid: 'pre-user',
              message: { content: [{ type: 'text', text: 'pre-compaction fixture reply', },], },
            },
            {
              type: 'queue-operation',
              operation: 'enqueue',
              timestamp: '2026-01-01T00:00:02.000Z',
              sessionId: 'session-fixture',
              content: '/compact',
            },
            {
              type: 'queue-operation',
              operation: 'dequeue',
              timestamp: '2026-01-01T00:00:03.000Z',
              sessionId: 'session-fixture',
            },
            {
              type: 'system',
              subtype: 'compact_boundary',
              uuid: 'boundary-1',
              parentUuid: null,
              logicalParentUuid: 'pre-assistant',
              content: 'boundary fixture content',
              isMeta: false,
              timestamp: '2026-01-01T00:00:04.000Z',
              level: 'info',
              compactMetadata: {
                trigger: 'manual',
                preTokens: 100,
                postTokens: 20,
                cumulativeDroppedTokens: 80,
              },
              sessionId: 'session-fixture',
              version: '2.1.353',
              slug: 'fixture-slug',
            },
            {
              type: 'user',
              uuid: 'summary-1',
              parentUuid: 'boundary-1',
              isCompactSummary: true,
              isVisibleInTranscriptOnly: true,
              timestamp: '2026-01-01T00:00:05.000Z',
              message: { role: 'user', content: 'compaction summary fixture text', },
            },
            {
              type: 'user',
              uuid: 'post-meta',
              parentUuid: 'summary-1',
              isMeta: true,
              message: { role: 'user', content: 'post-compaction meta fixture', },
            },
            {
              type: 'attachment',
              uuid: 'post-instructions',
              parentUuid: 'post-meta',
              attachment: {
                type: 'instructions',
                files: [{ content: 'post-compaction project rule fixture', },],
              },
              rendered: [{ content: 'post-compaction project rule fixture', },],
              renderedRole: 'system',
              timestamp: '2026-01-01T00:00:06.000Z',
              slug: 'fixture-slug',
            },
            {
              type: 'assistant',
              uuid: 'post-assistant',
              parentUuid: 'post-instructions',
              message: { content: [{ type: 'text', text: 'post-compaction fixture reply', },], },
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages.map(function kindOf(message,) {
          return message.kind;
        },),).toEqual([
          'compaction-summary',
          'owner-message',
          'project-instructions',
          'model-text',
        ],);
        expect(messageAt({
          messages: read.messages,
          index: 0,
        },),).toEqual({
          kind: 'compaction-summary',
          text: 'compaction summary fixture text',
        },);
        expect(messageAt({
          messages: read.messages,
          index: 1,
        },),).toEqual({
          kind: 'owner-message',
          text: 'post-compaction meta fixture',
          delivery: 'typed',
          isMeta: true,
        },);
        expect(messageAt({
          messages: read.messages,
          index: 2,
        },),).toEqual({
          kind: 'project-instructions',
          text: 'post-compaction project rule fixture',
        },);
        expect(messageAt({
          messages: read.messages,
          index: 3,
        },),).toEqual({
          kind: 'model-text',
          text: 'post-compaction fixture reply',
        },);
        expect(JSON.stringify(read.messages,),).not.toContain('pre-compaction',);
        expect(JSON.stringify(read.messages,),).not.toContain('/compact',);
      },
    },),
    it({
      name: 'keeps only the latest summary when a session holds two compactions',
      fn: async () => {
        /**
         Fixture with an older and a newer compaction boundary.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'two-compactions.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'old-user',
              parentUuid: null,
              message: { role: 'user', content: 'old fixture prompt', },
            },
            {
              type: 'system',
              subtype: 'compact_boundary',
              uuid: 'old-boundary',
              parentUuid: null,
              timestamp: '2026-01-01T00:01:00.000Z',
            },
            {
              type: 'user',
              uuid: 'old-summary',
              parentUuid: 'old-boundary',
              isCompactSummary: true,
              message: { role: 'user', content: 'old compaction summary fixture', },
            },
            {
              type: 'assistant',
              uuid: 'old-assistant',
              parentUuid: 'old-summary',
              message: { content: [{ type: 'text', text: 'old fixture reply', },], },
            },
            {
              type: 'system',
              subtype: 'compact_boundary',
              uuid: 'new-boundary',
              parentUuid: null,
              logicalParentUuid: 'old-assistant',
              timestamp: '2026-01-01T00:02:00.000Z',
            },
            {
              type: 'user',
              uuid: 'new-summary',
              parentUuid: 'new-boundary',
              isCompactSummary: true,
              message: { role: 'user', content: 'new compaction summary fixture', },
            },
            {
              type: 'assistant',
              uuid: 'new-assistant',
              parentUuid: 'new-summary',
              message: { content: [{ type: 'text', text: 'new fixture reply', },], },
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages,).toEqual([
          {
            kind: 'compaction-summary',
            text: 'new compaction summary fixture',
          },
          {
            kind: 'model-text',
            text: 'new fixture reply',
          },
        ],);
        expect(JSON.stringify(read.messages,),).not.toContain('old fixture',);
      },
    },),
    it({
      name: 'reads a long tool result file from tool-results and reports a missing one',
      fn: async () => {
        /**
         Long result text whose tail must survive.
         */
        const longResultText = `head-${'x'.repeat(LONG_RESULT_BODY_LENGTH,)}${LONG_RESULT_TAIL_MARKER}`;
        /**
         Saved result file path under the session's tool-results folder.
         */
        const savedPath = await writeFixtureText({
          relativePath: 'results/tool-results/result-fixture.txt',
          content: longResultText,
        },);
        /**
         Path of a result file the fixture does not write.
         */
        const missingPath = join(
          SCRATCH,
          'results',
          'tool-results',
          'missing-fixture.txt',
        );
        /**
         Record text pointing at the saved result file.
         */
        const savedRecordText = `Error: result (158,636 characters across 2 lines) exceeds maximum allowed tokens. Output has been saved to ${savedPath}.`;
        /**
         Record text pointing at the missing result file.
         */
        const missingRecordText = `Error: result exceeds maximum allowed tokens. Output has been saved to ${missingPath}.`;
        /**
         Fixture holding one present and one missing saved result.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'results.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'u-1',
              parentUuid: null,
              message: { role: 'user', content: 'read fixture results', },
            },
            {
              type: 'assistant',
              uuid: 'a-1',
              parentUuid: 'u-1',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_saved',
                  name: 'mcp__fixture__probe',
                  input: { large: true, },
                },],
              },
            },
            {
              type: 'user',
              uuid: 'u-2',
              parentUuid: 'a-1',
              message: {
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'toolu_saved',
                  content: savedRecordText,
                },],
              },
            },
            {
              type: 'assistant',
              uuid: 'a-2',
              parentUuid: 'u-2',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_missing',
                  name: 'mcp__fixture__probe',
                  input: { large: true, missing: true, },
                },],
              },
            },
            {
              type: 'user',
              uuid: 'u-3',
              parentUuid: 'a-2',
              message: {
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'toolu_missing',
                  content: missingRecordText,
                },],
              },
            },
            {
              type: 'assistant',
              uuid: 'a-3',
              parentUuid: 'u-3',
              message: { content: [{ type: 'text', text: 'fixture results done', },], },
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        /**
         Tool call joined to the saved result file.
         */
        const savedCall = messageAt({
          messages: read.messages,
          index: 1,
        },);
        expect(savedCall,).toEqual({
          kind: 'tool-call',
          toolUseId: 'toolu_saved',
          name: 'mcp__fixture__probe',
          input: { large: true, },
          result: {
            kind: 'file',
            path: savedPath,
            text: longResultText,
          },
        },);
        expect((savedCall.kind === 'tool-call') && (savedCall.result?.kind === 'file')
          ? savedCall.result.text.endsWith(LONG_RESULT_TAIL_MARKER,)
          : false,).toBe(true,);
        /**
         Tool call joined to the missing result file.
         */
        const missingCall = messageAt({
          messages: read.messages,
          index: 2,
        },);
        expect(missingCall,).toEqual({
          kind: 'tool-call',
          toolUseId: 'toolu_missing',
          name: 'mcp__fixture__probe',
          input: { large: true, missing: true, },
          result: {
            kind: 'missing-file',
            path: missingPath,
            recordText: missingRecordText,
          },
        },);
        expect(read.skipped.some(function isMissingFile(skip,) {
          return (skip.reason === 'missing-tool-result-file')
            && (skip.path === missingPath)
            && (skip.toolUseId === 'toolu_missing');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'joins a tool call made from a script once and ignores its call-started marker',
      fn: async () => {
        /**
         Code Mode script call fixture with the model script call, its marker and the inner script call.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'script-call.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'u-0',
              parentUuid: null,
              message: { role: 'user', content: 'run the fixture script', },
            },
            {
              type: 'assistant',
              uuid: 'a-1',
              parentUuid: 'u-0',
              madeBy: 'model',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_script',
                  name: 'REPL',
                  input: { code: 'return fixtureCall()', },
                },],
              },
            },
            {
              type: 'call-started',
              sessionId: 'session-fixture',
              timestamp: '2026-01-01T00:00:01.000Z',
              toolUseId: 'toolu_script',
              name: 'REPL',
              input: { code: 'return fixtureCall()', },
              promptUuid: 'u-0',
              lastRowUuid: 'a-1',
            },
            {
              type: 'assistant',
              uuid: 'a-2',
              parentUuid: 'a-1',
              madeBy: 'other',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'repl_fixture_1',
                  name: 'mcp__fixture__probe',
                  input: { label: 'from-script', },
                },],
              },
            },
            {
              type: 'user',
              uuid: 'u-3',
              parentUuid: 'a-2',
              message: {
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'repl_fixture_1',
                  content: 'script probe fixture result',
                },],
              },
            },
            {
              type: 'user',
              uuid: 'u-4',
              parentUuid: 'u-3',
              message: {
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'toolu_script',
                  content: 'script finished fixture result',
                },],
              },
            },
            {
              type: 'assistant',
              uuid: 'a-5',
              parentUuid: 'u-4',
              message: { content: [{ type: 'text', text: 'script fixture done', },], },
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        /**
         Tool calls found in the selected messages.
         */
        const toolCalls = read.messages.filter(function isToolCall(message,) {
          return message.kind === 'tool-call';
        },);
        expect(toolCalls,).toHaveLength(2,);
        /**
         The call made inside the script.
         */
        const scriptCall = toolCalls.find(function byScriptId(message,) {
          return (message.kind === 'tool-call') && (message.toolUseId === 'repl_fixture_1');
        },);
        expect(scriptCall,).toEqual({
          kind: 'tool-call',
          toolUseId: 'repl_fixture_1',
          name: 'mcp__fixture__probe',
          input: { label: 'from-script', },
          madeBy: 'other',
          result: {
            kind: 'inline',
            text: 'script probe fixture result',
          },
        },);
        expect(toolCalls.filter(function byScriptMaker(message,) {
          return (message.kind === 'tool-call') && (message.madeBy === 'other');
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'places an owner message queued during a turn between the typed message and the reply',
      fn: async () => {
        /**
         Fixture with an enqueued mid-turn owner message between file records.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'mid-turn.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'u-1',
              parentUuid: null,
              message: { role: 'user', content: 'typed first fixture prompt', },
            },
            {
              type: 'queue-operation',
              operation: 'enqueue',
              timestamp: '2026-01-01T00:00:01.000Z',
              sessionId: 'session-fixture',
              content: 'mid-turn fixture owner message',
            },
            {
              type: 'queue-operation',
              operation: 'dequeue',
              timestamp: '2026-01-01T00:00:02.000Z',
              sessionId: 'session-fixture',
            },
            {
              type: 'assistant',
              uuid: 'a-2',
              parentUuid: 'u-1',
              message: { content: [{ type: 'text', text: 'assistant fixture reply', },], },
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages,).toEqual([
          {
            kind: 'owner-message',
            text: 'typed first fixture prompt',
            delivery: 'typed',
            isMeta: false,
          },
          {
            kind: 'owner-message',
            text: 'mid-turn fixture owner message',
            delivery: 'mid-turn',
            isMeta: false,
          },
          {
            kind: 'model-text',
            text: 'assistant fixture reply',
          },
        ],);
      },
    },),
    it({
      name: 'keeps project instructions and other attachments separate from owner text',
      fn: async () => {
        /**
         Fixture holding an instructions attachment and a skill listing attachment.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'attachments.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'u-1',
              parentUuid: null,
              message: { role: 'user', content: 'typed fixture prompt', },
            },
            {
              type: 'attachment',
              uuid: 'att-1',
              parentUuid: 'u-1',
              attachment: {
                type: 'instructions',
                files: [{ content: 'line one fixture rule\nline two fixture rule', },],
              },
              rendered: [{ content: 'line one fixture rule\nline two fixture rule', },],
              renderedRole: 'system',
            },
            {
              type: 'attachment',
              uuid: 'att-2',
              parentUuid: 'att-1',
              attachment: { type: 'skill_listing', },
              rendered: [{ content: 'skill body fixture', },],
              renderedRole: 'system',
            },
            {
              type: 'assistant',
              uuid: 'a-3',
              parentUuid: 'att-2',
              message: { content: [{ type: 'text', text: 'attachment fixture reply', },], },
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages,).toEqual([
          {
            kind: 'owner-message',
            text: 'typed fixture prompt',
            delivery: 'typed',
            isMeta: false,
          },
          {
            kind: 'project-instructions',
            text: 'line one fixture rule\nline two fixture rule',
          },
          {
            kind: 'attachment',
            attachmentType: 'skill_listing',
            text: 'skill body fixture',
          },
          {
            kind: 'model-text',
            text: 'attachment fixture reply',
          },
        ],);
      },
    },),
    it({
      name: 'reads a subagent conversation from its own file under the subagents folder',
      fn: async () => {
        /**
         Root session file that holds a different conversation.
         */
        const rootPath = await writeFixtureJsonl({
          relativePath: 'subagent-session.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'root-user',
              parentUuid: null,
              message: { role: 'user', content: 'root fixture prompt', },
            },
          ],
        },);
        /**
         Subagent file under the session's subagents folder.
         */
        const subagentPath = await writeFixtureJsonl({
          relativePath: 'subagent-session/subagents/agent-fixture.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'sub-user',
              parentUuid: null,
              message: { role: 'user', content: 'subagent fixture prompt', },
            },
            {
              type: 'assistant',
              uuid: 'sub-assistant',
              parentUuid: 'sub-user',
              message: { content: [{ type: 'text', text: 'subagent fixture reply', },], },
            },
          ],
        },);
        /**
         Result of reading the subagent file.
         */
        const read = await readFixture({ transcriptPath: subagentPath, },);
        expect(read.messages,).toEqual([
          {
            kind: 'owner-message',
            text: 'subagent fixture prompt',
            delivery: 'typed',
            isMeta: false,
          },
          {
            kind: 'model-text',
            text: 'subagent fixture reply',
          },
        ],);
        /**
         Result of reading the root file, proving the two files stay separate.
         */
        const rootRead = await readFixture({ transcriptPath: rootPath, },);
        expect(rootRead.messages,).toEqual([
          {
            kind: 'owner-message',
            text: 'root fixture prompt',
            delivery: 'typed',
            isMeta: false,
          },
        ],);
      },
    },),
    it({
      name: 'rejects an end record identifier the file does not hold',
      fn: async () => {
        /**
         Fixture file without the named end record.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'missing-end.jsonl',
          records: [{
            type: 'user',
            uuid: 'u-1',
            parentUuid: null,
            message: { role: 'user', content: 'fixture prompt', },
          },],
        },);
        /**
         Caught failure of the conversation read.
         */
        let caught: unknown;
        try {
          await readFixture({
            transcriptPath,
            endRecordUuid: 'absent-fixture-uuid',
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(ConversationEndRecordNotFoundError,);
        if (caught instanceof ConversationEndRecordNotFoundError) {
          expect(caught.endRecordUuid,).toBe('absent-fixture-uuid',);
          expect(caught.transcriptPath,).toBe(transcriptPath,);
          expect(caught.message,).toContain('absent-fixture-uuid',);
        }
      },
    },),
    it({
      name: 'stops at a parent link naming a record the file does not hold and reports it',
      fn: async () => {
        /**
         Fixture whose assistant record names an absent parent.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'missing-parent.jsonl',
          records: [{
            type: 'assistant',
            uuid: 'a-1',
            parentUuid: 'ghost-parent-uuid',
            message: { content: [{ type: 'text', text: 'orphan fixture reply', },], },
          },],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages,).toEqual([{
          kind: 'model-text',
          text: 'orphan fixture reply',
        },],);
        expect(read.skipped,).toContainEqual({
          reason: 'missing-parent-record',
          recordUuid: 'a-1',
          parentUuid: 'ghost-parent-uuid',
        },);
      },
    },),
    it({
      name: 'stops a parent loop without repeating records and reports the link',
      fn: async () => {
        /**
         Two-record parent loop fixture.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'parent-loop.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'loop-u-1',
              parentUuid: 'loop-u-2',
              message: { role: 'user', content: 'loop fixture prompt', },
            },
            {
              type: 'assistant',
              uuid: 'loop-u-2',
              parentUuid: 'loop-u-1',
              message: { content: [{ type: 'text', text: 'loop fixture reply', },], },
            },
          ],
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages,).toEqual([
          {
            kind: 'owner-message',
            text: 'loop fixture prompt',
            delivery: 'typed',
            isMeta: false,
          },
          {
            kind: 'model-text',
            text: 'loop fixture reply',
          },
        ],);
        expect(read.skipped,).toContainEqual({
          reason: 'parent-record-loop',
          recordUuid: 'loop-u-1',
          repeatedUuid: 'loop-u-2',
        },);
      },
    },),
    it({
      name: 'keeps hostile strings intact and refuses a result file path outside tool-results',
      fn: async () => {
        /**
         Hostile path reference that walks out of the tool-results folder.
         */
        const hostileReference = join(
          SCRATCH,
          'hostile',
          'tool-results',
          '..',
          '..',
          'escape-fixture.txt',
        );
        /**
         Hostile result text pointing outside the session folder.
         */
        const hostileResultText = `Output has been saved to ${hostileReference}.`;
        /**
         Hostile content fixture.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'hostile.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'hostile-u-1',
              parentUuid: null,
              message: { role: 'user', content: HOSTILE_TEXT, },
            },
            {
              type: 'assistant',
              uuid: 'hostile-a-1',
              parentUuid: 'hostile-u-1',
              message: {
                content: [
                  { type: 'thinking', thinking: `${HOSTILE_TEXT} thinking`, },
                  { type: 'text', text: `${HOSTILE_TEXT} visible`, },
                  {
                    type: 'tool_use',
                    id: 'toolu_hostile',
                    name: 'mcp__fixture__probe',
                    input: { nested: HOSTILE_TEXT, },
                  },
                ],
              },
            },
            {
              type: 'user',
              uuid: 'hostile-u-2',
              parentUuid: 'hostile-a-1',
              message: {
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'toolu_hostile',
                  content: hostileResultText,
                },],
              },
            },
          ],
        },);
        /**
         Result of the hostile content read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(messageAt({
          messages: read.messages,
          index: 0,
        },),).toEqual({
          kind: 'owner-message',
          text: HOSTILE_TEXT,
          delivery: 'typed',
          isMeta: false,
        },);
        expect(messageAt({
          messages: read.messages,
          index: 1,
        },),).toEqual({
          kind: 'model-thinking',
          text: `${HOSTILE_TEXT} thinking`,
        },);
        expect(messageAt({
          messages: read.messages,
          index: 2,
        },),).toEqual({
          kind: 'model-text',
          text: `${HOSTILE_TEXT} visible`,
        },);
        expect(messageAt({
          messages: read.messages,
          index: 3,
        },),).toEqual({
          kind: 'tool-call',
          toolUseId: 'toolu_hostile',
          name: 'mcp__fixture__probe',
          input: { nested: HOSTILE_TEXT, },
          result: {
            kind: 'missing-file',
            path: hostileReference,
            recordText: hostileResultText,
          },
        },);
        expect(read.skipped.some(function isInvalidPath(skip,) {
          return (skip.reason === 'invalid-tool-result-file-path')
            && (skip.reference === hostileReference)
            && (skip.toolUseId === 'toolu_hostile');
        },),).toBe(true,);
      },
    },),
    it({
      name: 'counts unknown record kinds and unreadable lines it skipped with reasons',
      fn: async () => {
        /**
         Fixture mixing complete records with unknown kinds and unreadable lines.
         */
        const transcriptPath = await writeFixtureText({
          relativePath: 'unknown-and-unreadable.jsonl',
          content: [
            JSON.stringify({
              type: 'user',
              uuid: 'u-1',
              parentUuid: null,
              message: { role: 'user', content: 'fixture prompt', },
            },),
            JSON.stringify({
              type: 'assistant',
              uuid: 'a-1',
              parentUuid: 'u-1',
              message: { content: [{ type: 'text', text: 'fixture reply', },], },
            },),
            JSON.stringify({ type: 'mystery-kind', value: 1, },),
            'not json at all',
            JSON.stringify({ type: 'mystery-kind', value: 2, },),
            '',
          ].join('\n',),
        },);
        /**
         Result of the conversation read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages,).toHaveLength(2,);
        expect(read.unknownKindCounts.get('mystery-kind',),).toBe(2,);
        expect(read.unreadableLineCount,).toBe(1,);
        expect(read.skipped,).toContainEqual({
          reason: 'unknown-record-kind',
          recordType: 'mystery-kind',
          count: 2,
        },);
        expect(read.skipped,).toContainEqual({
          reason: 'unreadable-line',
          count: 1,
        },);
      },
    },),
    it({
      name: 'ends a conversation at a named record that is not the newest one',
      fn: async () => {
        /**
         Two-turn fixture whose newest record is the second assistant reply.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'named-end.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'end-u-1',
              parentUuid: null,
              message: { role: 'user', content: 'first fixture prompt', },
            },
            {
              type: 'assistant',
              uuid: 'end-a-1',
              parentUuid: 'end-u-1',
              message: { content: [{ type: 'text', text: 'first fixture reply', },], },
            },
            {
              type: 'user',
              uuid: 'end-u-2',
              parentUuid: 'end-a-1',
              message: { role: 'user', content: 'second fixture prompt', },
            },
            {
              type: 'assistant',
              uuid: 'end-a-2',
              parentUuid: 'end-u-2',
              message: { content: [{ type: 'text', text: 'second fixture reply', },], },
            },
          ],
        },);
        /**
         Result ending at the first assistant record.
         */
        const read = await readFixture({
          transcriptPath,
          endRecordUuid: 'end-a-1',
        },);
        expect(read.messages,).toEqual([
          {
            kind: 'owner-message',
            text: 'first fixture prompt',
            delivery: 'typed',
            isMeta: false,
          },
          {
            kind: 'model-text',
            text: 'first fixture reply',
          },
        ],);
      },
    },),
    it({
      name: 'handles string assistant bodies, text block user bodies and rendered attachment fallbacks',
      fn: async () => {
        /**
         Fixture covering the alternate string, block and rendered shapes.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'alternate-shapes.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'shape-u-1',
              parentUuid: null,
              message: {
                role: 'user',
                content: [{ type: 'text', text: 'block-text fixture prompt', },],
              },
            },
            {
              type: 'attachment',
              uuid: 'shape-att-1',
              parentUuid: 'shape-u-1',
              attachment: {
                type: 'instructions',
                files: [],
              },
              rendered: [{ content: 'rendered fallback fixture rule', },],
            },
            {
              type: 'attachment',
              uuid: 'shape-att-2',
              parentUuid: 'shape-att-1',
              attachment: 'not-a-record-fixture',
              rendered: 'string rendered fixture text',
            },
            {
              type: 'assistant',
              uuid: 'shape-a-1',
              parentUuid: 'shape-att-2',
              message: { content: 'string fixture assistant body', },
            },
          ],
        },);
        /**
         Result of the alternate shapes read.
         */
        const read = await readFixture({ transcriptPath, },);
        expect(read.messages,).toEqual([
          {
            kind: 'owner-message',
            text: 'block-text fixture prompt',
            delivery: 'typed',
            isMeta: false,
          },
          {
            kind: 'project-instructions',
            text: 'rendered fallback fixture rule',
          },
          {
            kind: 'attachment',
            text: 'string rendered fixture text',
          },
          {
            kind: 'model-text',
            text: 'string fixture assistant body',
          },
        ],);
      },
    },),
    it({
      name: 'reports unsupported blocks, orphan results and an unreadable result file with reasons',
      fn: async () => {
        /**
         Path of a result file place occupied by a directory so reading fails.
         */
        const unreadableResultPath = join(
          SCRATCH,
          'skips',
          'tool-results',
          'unreadable-fixture.txt',
        );
        await mkdir(
          unreadableResultPath,
          { recursive: true, },
        );
        /**
         Hostile text saved in a result file.
         */
        await writeFixtureText({
          relativePath: 'skips/tool-results/hostile-saved.txt',
          content: HOSTILE_TEXT,
        },);
        /**
         Record text naming the unreadable result place.
         */
        const unreadableRecordText = `Output has been saved to ${unreadableResultPath}.`;
        /**
         Record text naming the hostile saved result file.
         */
        const hostileRecordText = `Output has been saved to ${join(SCRATCH, 'skips', 'tool-results', 'hostile-saved.txt')}.`;
        /**
         Fixture covering every skip reason and count the message build can report.
         */
        const transcriptPath = await writeFixtureJsonl({
          relativePath: 'skips.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'skip-u-1',
              parentUuid: null,
              message: { role: 'user', content: 'skip fixture prompt', },
            },
            {
              type: 'queue-operation',
              operation: 'enqueue',
              sessionId: 'session-fixture',
              content: 42,
            },
            {
              type: 'assistant',
              uuid: 'skip-a-1',
              parentUuid: 'skip-u-1',
              message: {
                content: [
                  { type: 'image', source: 'fixture', },
                  { type: 'tool_use', input: {}, },
                  {
                    type: 'tool_use',
                    id: 'toolu_saved_hostile',
                    name: 'mcp__fixture__probe',
                    input: {},
                  },
                  {
                    type: 'tool_use',
                    id: 'toolu_unreadable',
                    name: 'mcp__fixture__probe',
                    input: {},
                  },
                ],
              },
            },
            {
              type: 'user',
              uuid: 'skip-u-2',
              parentUuid: 'skip-a-1',
              message: {
                content: [
                  {
                    type: 'tool_result',
                    tool_use_id: 'toolu_saved_hostile',
                    content: hostileRecordText,
                  },
                  {
                    type: 'tool_result',
                    tool_use_id: 'toolu_unreadable',
                    content: unreadableRecordText,
                  },
                  {
                    type: 'tool_result',
                    content: 'orphan fixture result without id',
                  },
                  {
                    type: 'tool_result',
                    tool_use_id: 'toolu_not_on_chain',
                    content: 'orphan fixture result with id',
                  },
                  { type: 'audio', data: 'fixture', },
                ],
              },
            },
          ],
        },);
        /**
         Result of the skips read.
         */
        const read = await readFixture({ transcriptPath, },);
        /**
         Saved hostile result call.
         */
        const hostileCall = messageAt({
          messages: read.messages,
          index: 1,
        },);
        expect(hostileCall,).toEqual({
          kind: 'tool-call',
          toolUseId: 'toolu_saved_hostile',
          name: 'mcp__fixture__probe',
          input: {},
          result: {
            kind: 'file',
            path: join(SCRATCH, 'skips', 'tool-results', 'hostile-saved.txt'),
            text: HOSTILE_TEXT,
          },
        },);
        /**
         Unreadable saved result call.
         */
        const unreadableCall = messageAt({
          messages: read.messages,
          index: 2,
        },);
        expect(unreadableCall,).toEqual({
          kind: 'tool-call',
          toolUseId: 'toolu_unreadable',
          name: 'mcp__fixture__probe',
          input: {},
          result: {
            kind: 'missing-file',
            path: unreadableResultPath,
            recordText: unreadableRecordText,
          },
        },);
        expect(read.skipped,).toContainEqual({
          reason: 'unsupported-content-block',
          blockType: 'tool_use-without-name',
          count: 1,
        },);
        expect(read.skipped,).toContainEqual({
          reason: 'unsupported-content-block',
          blockType: 'image',
          count: 1,
        },);
        expect(read.skipped,).toContainEqual({
          reason: 'unsupported-content-block',
          blockType: 'audio',
          count: 1,
        },);
        expect(read.skipped.some(function isUnreadableResult(skip,) {
          return (skip.reason === 'unreadable-tool-result-file')
            && (skip.path === unreadableResultPath)
            && (skip.toolUseId === 'toolu_unreadable')
            && skip.errorText.includes('EISDIR',);
        },),).toBe(true,);
        expect(read.skipped.some(function isOrphanWithoutId(skip,) {
          return (skip.reason === 'tool-result-without-call') && (skip.toolUseId === undefined);
        },),).toBe(true,);
        expect(read.skipped.some(function isOrphanWithId(skip,) {
          return (skip.reason === 'tool-result-without-call') && (skip.toolUseId === 'toolu_not_on_chain');
        },),).toBe(true,);
        expect(read.messages.filter(function isOwner(message,) {
          return message.kind === 'owner-message';
        },),).toHaveLength(1,);
      },
    },),
  ],
},);
