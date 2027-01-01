import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import {
  KNOWN_SESSION_RECORD_TYPES,
  parseTranscriptLine,
  type KnownSessionRecord,
} from '../dist/final/node/index.mjs';

/**
 Hand-written fixtures covering every known record kind and every key the probes show for it.
 No text is copied from a real session.
 */
const KNOWN_RECORD_FIXTURES: readonly KnownSessionRecord[] = [
  {
    type: 'assistant',
    parentUuid: 'parent-1',
    isSidechain: false,
    message: {
      role: 'assistant',
      content: [
        { type: 'thinking', thinking: 'thinking text', },
        { type: 'text', text: 'visible text', },
      ],
    },
    thinkingDurationMs: 12,
    thinkingDisplay: 'summary',
    apiBlockIndex: 0,
    requestId: 'request-1',
    requestRef: 'request-ref-1',
    requestedModel: 'model-fixture',
    promptCacheRequested: true,
    uuid: 'assistant-uuid-1',
    timestamp: '2026-01-01T00:00:00.000Z',
    advisorModel: 'advisor-fixture',
    effort: 'high',
    perTurnEffort: 'high',
    madeBy: 'model',
    userType: 'external',
    entrypoint: 'cli',
    cwd: '/fixture/project',
    sessionId: 'session-fixture',
    version: '2.1.353',
    gitBranch: 'fixture-branch',
    dataFlowOn: true,
    toolInputStreamMs: 4,
    wireToolInputs: true,
    attributionMcpServer: 'fixture-server',
    attributionMcpTool: 'fixture-tool',
  },
  {
    type: 'user',
    parentUuid: 'parent-2',
    isSidechain: false,
    promptId: 'prompt-1',
    message: { role: 'user', content: 'user text', },
    uuid: 'user-uuid-1',
    timestamp: '2026-01-01T00:00:01.000Z',
    permissionMode: 'default',
    promptSource: 'user',
    sentAtMs: 1_000,
    rowSource: 'fixture',
    turnOrigin: 'fixture',
    turnPromptId: 'turn-prompt-1',
    turnPosition: 1,
    userType: 'external',
    entrypoint: 'cli',
    cwd: '/fixture/project',
    sessionId: 'session-fixture',
    version: '2.1.353',
    gitBranch: 'fixture-branch',
    dataFlowOn: true,
    toolUseResult: { nested: true, },
    mcpCallNotReadOnly: false,
    sourceToolAssistantUUID: 'assistant-uuid-1',
    toolResultScreened: false,
    permissionDecision: 'allow',
    toolResultRemedy: 'none',
    isCompactSummary: false,
    isVisibleInTranscriptOnly: false,
    isMeta: false,
    slug: 'fixture-slug',
  },
  {
    type: 'attachment',
    parentUuid: 'parent-3',
    isSidechain: false,
    attachment: { type: 'instructions', files: [], },
    uuid: 'attachment-uuid-1',
    timestamp: '2026-01-01T00:00:02.000Z',
    userType: 'external',
    entrypoint: 'cli',
    cwd: '/fixture/project',
    sessionId: 'session-fixture',
    version: '2.1.353',
    gitBranch: 'fixture-branch',
    dataFlowOn: true,
    rendered: [{ text: 'fixture rendered', },],
    renderedRole: 'system',
    slug: 'fixture-slug',
  },
  {
    type: 'queue-operation',
    operation: 'enqueue',
    timestamp: '2026-01-01T00:00:03.000Z',
    sessionId: 'session-fixture',
    content: '/compact',
  },
  {
    type: 'session-owner',
    accountUuid: 'account-fixture',
    organizationUuid: 'organization-fixture',
    via: 'fixture',
    sessionId: 'session-fixture',
  },
  {
    type: 'api-request-route',
    provider: 'provider-fixture',
    credential: 'credential-fixture',
    sessionId: 'session-fixture',
  },
  {
    type: 'data-flow-records',
    v: 1,
    sessionId: 'session-fixture',
    records: [{ tool_name: 'FixtureTool', },],
  },
  {
    type: 'atis-latch',
    atis: 'latch-fixture',
    sessionId: 'session-fixture',
  },
  {
    type: 'api-request-shape',
    sessionId: 'session-fixture',
    shapeHash: 'shape-hash-fixture',
    timestamp: '2026-01-01T00:00:04.000Z',
    version: '2.1.353',
    shape: { system: 3, tools: 13, },
  },
  {
    type: 'api-request-blob',
    sessionId: 'session-fixture',
    hash: 'blob-hash-fixture',
    message: {
      role: 'system',
      content: [{ type: 'text', text: 'blob text', },],
      output_config: { effort: 'high', },
    },
  },
  {
    type: 'api-request',
    sessionId: 'session-fixture',
    id: 'request-record-1',
    timestamp: '2026-01-01T00:00:05.000Z',
    version: '2.1.353',
    querySource: 'fixture',
    shapeHash: 'shape-hash-fixture',
    params: { max_tokens: 1, },
    thread: 'thread-fixture',
    echoWireToolInputs: true,
    keep: 2,
    tail: ['blob-hash-fixture',],
    cacheControl: 'ephemeral',
    requestDigest: 'digest-fixture',
    base: 'request-record-0',
  },
  {
    type: 'last-prompt',
    lastPrompt: 'last prompt fixture',
    leafUuid: 'leaf-uuid-1',
    sessionId: 'session-fixture',
  },
  {
    type: 'call-started',
    sessionId: 'session-fixture',
    timestamp: '2026-01-01T00:00:06.000Z',
    toolUseId: 'toolu_fixture',
    name: 'REPL',
    input: { code: 'return 1;', },
    promptUuid: 'prompt-uuid-1',
    lastRowUuid: 'row-uuid-1',
  },
  {
    type: 'tools-used',
    tools: ['FixtureTool',],
    sessionId: 'session-fixture',
  },
  {
    type: 'cost-state',
    sessionId: 'session-fixture',
    totalCostUSD: 0.1,
    totalAPIDuration: 10,
    totalAPIDurationWithoutRetries: 9,
    totalToolDuration: 2,
    totalLinesAdded: 3,
    totalLinesRemoved: 1,
    totalDuration: 12,
    startTime: '2026-01-01T00:00:00.000Z',
    modelUsage: { 'model-fixture': { inputTokens: 1, }, },
    hasUnknownModelCost: false,
  },
  {
    type: 'system',
    parentUuid: 'parent-4',
    logicalParentUuid: 'logical-parent-4',
    isSidechain: false,
    subtype: 'compact_boundary',
    content: 'compact boundary fixture',
    isMeta: false,
    timestamp: '2026-01-01T00:00:07.000Z',
    uuid: 'system-uuid-1',
    level: 'info',
    compactMetadata: {
      trigger: 'manual',
      preTokens: 100,
      preCompactOrganizations: [],
      preCompactOrganizationsCoverStart: 'start-fixture',
      durationMs: 5,
      preservedSegment: 'segment-fixture',
      preservedMessages: [],
      postTokens: 20,
      cumulativeDroppedTokens: 80,
    },
    userType: 'external',
    entrypoint: 'cli',
    cwd: '/fixture/project',
    sessionId: 'session-fixture',
    version: '2.1.353',
    gitBranch: 'fixture-branch',
    slug: 'fixture-slug',
    dataFlowOn: true,
  },
  {
    type: 'derived-from',
    sessions: [{ type: 'claude_code_session', id: 'source-session-fixture', via: 'compact', },],
  },
  {
    type: 'mode',
    mode: 'default-fixture',
    sessionId: 'session-fixture',
  },
  {
    type: 'permission-mode',
    permissionMode: 'default-fixture',
    sessionId: 'session-fixture',
  },
  {
    type: 'repl-mode',
    replMode: true,
    sessionId: 'session-fixture',
  },
  {
    type: 'ai-title',
    aiTitle: 'fixture title',
    sessionId: 'session-fixture',
  },
  {
    type: 'file-history-snapshot',
    messageId: 'message-fixture',
    snapshot: {
      messageId: 'message-fixture',
      trackedFileBackups: {},
      timestamp: '2026-01-01T00:00:08.000Z',
    },
    isSnapshotUpdate: false,
  },
  {
    type: 'file-history-delta',
    messageId: 'message-fixture',
    snapshotMessageId: 'message-fixture',
    trackingPath: '/fixture/tracked-file',
    backup: {
      backupFileName: null,
      version: 1,
      backupTime: '2026-01-01T00:00:09.000Z',
      realParentDir: '/fixture',
    },
    timestamp: '2026-01-01T00:00:09.000Z',
  },
  {
    type: 'frame-link',
    artifactCount: 1,
    sessionId: 'session-fixture',
    timestamp: '2026-01-01T00:00:10.000Z',
  },
  {
    type: 'agent-name',
    agentName: 'agent-name-fixture',
    sessionId: 'session-fixture',
  },
  {
    type: 'worktree-state',
    worktreeSession: null,
    sessionId: 'session-fixture',
  },
  {
    type: 'relocated',
    relocatedCwd: '/fixture/relocated-project',
    sessionId: 'session-fixture',
  },
];

/**
 A hostile raw JSON line with escaped quotes, an escaped newline and `__proto__`
 keys at two levels; the text inside is synthetic.
 */
const HOSTILE_LINE = String.raw`{"type":"assistant","uuid":"hostile-uuid","message":{"content":[{"type":"text","text":"a quote \" here and a newline\nhere"}],"__proto__":{"polluted":true}},"__proto__":{"polluted":true}}`;

/**
 Builds a logger that records warnings in order and discards other levels.
 
 @returns recording logger and the warning list it appends to
 
 @example
 ```ts
 const { logger, warnings } = makeRecordingLogger();
 ```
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

await describe({
  name: '',
  children: [
    describe({
      name: 'known record kinds',
      children: [
        it({
          name: 'covers every kind in the known kinds list',
          fn: async () => {
            expect(KNOWN_RECORD_FIXTURES.map(function toType(record,) {
              return record.type;
            },).toSorted(),).toEqual([...KNOWN_SESSION_RECORD_TYPES,].toSorted(),);
          },
        },),
        ...KNOWN_RECORD_FIXTURES.map(function knownKindCase(record,) {
          return it({
            name: `classifies ${record.type} as a known record`,
            fn: async () => {
              /**
               JSONL line for the fixture record.
               */
              const line = JSON.stringify(record,);
              /**
               Classified entry of the fixture line.
               */
              const entry = parseTranscriptLine({ line, },);
              if (entry.kind !== 'known') throw new Error(`expected a known entry, got ${entry.kind}`,);
              expect(entry.record.type,).toBe(record.type,);
              expect(entry.record,).toEqual(record,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: parseTranscriptLine.name,
      children: [
        it({
          name: 'keeps an unknown record kind with its raw type string and parsed object',
          fn: async () => {
            /**
             Logger capturing the parser warning.
             */
            const { logger, warnings, } = makeRecordingLogger();
            /**
             Session line with a record kind outside the known set.
             */
            const line = JSON.stringify({
              type: 'mystery-kind',
              sessionId: 'session-fixture',
              extra: 1,
            },);
            /**
             Classified entry of the unknown-kind line.
             */
            const entry = parseTranscriptLine({
              line,
              logger,
            },);
            if (entry.kind !== 'unknown') throw new Error(`expected an unknown entry, got ${entry.kind}`,);
            expect(entry.type,).toBe('mystery-kind',);
            expect(entry.record,).toEqual({
              type: 'mystery-kind',
              sessionId: 'session-fixture',
              extra: 1,
            },);
            expect(warnings,).toHaveLength(1,);
            expect(warnings[0],).toContain('mystery-kind',);
          },
        },),
        it({
          name: 'classifies a non-object JSON line as unreadable and logs its reason',
          fn: async () => {
            /**
             Non-object JSON lines to classify.
             */
            const nonObjectLines = ['null', '42', '"text"', '[1,2]',];
            for (const line of nonObjectLines) {
              /**
               Logger capturing the parser warning.
               */
              const { logger, warnings, } = makeRecordingLogger();
              /**
               Classified entry of the non-object line.
               */
              const entry = parseTranscriptLine({
                line,
                logger,
              },);
              expect(entry.kind,).toBe('unreadable',);
              if (entry.kind !== 'unreadable') continue;
              expect(entry.reason,).toBe('not-a-json-object',);
              expect(entry.line,).toBe(line,);
              expect(warnings,).toHaveLength(1,);
            }
          },
        },),
        it({
          name: 'classifies malformed JSON as an unreadable invalid-json line',
          fn: async () => {
            /**
             Logger capturing the parser warning.
             */
            const { logger, warnings, } = makeRecordingLogger();
            /**
             Truncated JSON line.
             */
            const line = '{"type":"assistant"';
            /**
             Classified entry of the malformed line.
             */
            const entry = parseTranscriptLine({
              line,
              logger,
            },);
            if (entry.kind !== 'unreadable') throw new Error(`expected an unreadable entry, got ${entry.kind}`,);
            expect(entry.reason,).toBe('invalid-json',);
            expect(entry.line,).toBe(line,);
            expect(warnings,).toHaveLength(1,);
            expect(warnings[0],).toContain('unreadable transcript line',);
          },
        },),
        it({
          name: 'classifies an object without a string type as unreadable',
          fn: async () => {
            /**
             Logger capturing the parser warning.
             */
            const { logger, warnings, } = makeRecordingLogger();
            /**
             JSON object carrying no type field.
             */
            const line = JSON.stringify({ sessionId: 'session-fixture', },);
            /**
             Classified entry of the type-less object.
             */
            const entry = parseTranscriptLine({
              line,
              logger,
            },);
            if (entry.kind !== 'unreadable') throw new Error(`expected an unreadable entry, got ${entry.kind}`,);
            expect(entry.reason,).toBe('record-type-is-not-a-string',);
            expect(warnings,).toHaveLength(1,);
          },
        },),
        it({
          name: 'decodes hostile quotes, escaped newlines and __proto__ keys without prototype pollution',
          fn: async () => {
            /**
             Classified entry of the hostile line.
             */
            const entry = parseTranscriptLine({ line: HOSTILE_LINE, },);
            if (entry.kind !== 'known') throw new Error(`expected a known entry, got ${entry.kind}`,);
            if (entry.record.type !== 'assistant') throw new Error(`expected an assistant record, got ${entry.record.type}`,);
            /**
             Message body of the parsed assistant record.
             */
            const { message, } = entry.record;
            /**
             Content of the message body, which the fixture writes as blocks.
             */
            const content = message?.content;
            /**
             First content block when the content is an array.
             */
            const block = ((typeof content) === 'object') ? content[0] : undefined;
            expect(block?.text,).toBe('a quote " here and a newline\nhere',);
            expect(Object.hasOwn(entry.record, '__proto__',),).toBe(true,);
            expect(Object.hasOwn(Object.prototype, 'polluted',),).toBe(false,);
            expect(Object.hasOwn(message ?? {}, '__proto__',),).toBe(true,);
          },
        },),
        it({
          name: 'keeps a prototype-named unknown kind as a Map key in the reader summary',
          fn: async () => {
            /**
             Logger capturing the parser warning.
             */
            const { logger, } = makeRecordingLogger();
            /**
             Session line whose unknown type is the prototype key name.
             */
            const line = JSON.stringify({ type: '__proto__', value: 1, },);
            /**
             Classified entry of the prototype-named unknown kind.
             */
            const entry = parseTranscriptLine({
              line,
              logger,
            },);
            if (entry.kind !== 'unknown') throw new Error(`expected an unknown entry, got ${entry.kind}`,);
            expect(entry.type,).toBe('__proto__',);
            expect(Object.hasOwn(Object.prototype, 'value',),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
