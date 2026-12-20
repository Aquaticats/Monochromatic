import { execFile, } from 'node:child_process';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

import {
  EXIT_AGREEMENT,
  EXIT_DISAGREEMENT,
  EXIT_NOT_COMPARABLE,
  REQUEST_SELECTORS,
  compareSessionTranscriptAgainstRequestLog,
  parseRequestSelector,
  type ComparisonCountsReport,
  type RequestLogComparisonReport,
} from '../dist/final/node/index.mjs';

/**
 Scratch directory for this suite's session fixtures, removed when the module's scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'session-transcript-request-log-',),);

/**
 Root folder holding this suite's fixture files.
 */
const SCRATCH = scratchDirectory.path;

/**
 Path of the built command launcher tested through a real Node invocation.
 */
const CLI_PATH = fileURLToPath(new URL('../dist/final/node/cli.mjs', import.meta.url),);

/**
 Marker carried by every fixture text so output checks prove no session text leaks.
 */
const SECRET_MARKER = 'SESSION-SECRET';

/**
 Nonce on an event as a session record holds it.
 */
const RECORD_NONCE = 'recorded-delivery';

/**
 Nonce the same event carries in a request, which differs from the recorded one.
 */
const REQUEST_NONCE = 'request-delivery';

/**
 Time attribute shared by the recorded and the requested event.
 */
const EVENT_TIME = '2026-01-01T00:00:00.000Z';

/**
 Recording logger that captures warnings and discards other levels.
 
 @returns recording logger and its warning list
 */
function makeRecordingLogger(): Readonly<{
  readonly logger: Logger;
  readonly warnings: string[];
}> {
  /**
   Warnings appended by the logger.
   */
  const warnings: string[] = [];
  /**
   Logger whose warning method records messages.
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
 One line of a fixture session file.
 */
type FixtureRecord = Record<string, unknown>;

/**
 Builds one `api-request-blob` record.
 
 @param hash - blob hash
 
 @param message - request message the blob holds
 
 @returns blob record
 */
function blob(hash: string, message: Record<string, unknown>,): FixtureRecord {
  return {
    type: 'api-request-blob',
    hash,
    message,
  };
}

/**
 Builds one `api-request` record.
 
 @param keep - number of earlier messages kept
 
 @param tail - added message hashes
 
 @returns request record
 */
function request(keep: number, tail: readonly string[],): FixtureRecord {
  return {
    type: 'api-request',
    keep,
    tail: [...tail,],
  };
}

/**
 Options that change one piece of the agreement fixture.
 */
type AgreementFixtureOptions = Readonly<{
  readonly layerToolCallId?: string;
  readonly requestToolCallId?: string;
  readonly layerThinking?: string;
  readonly requestThinking?: string;
  readonly layerModelText?: string;
  readonly requestModelText?: string;
  readonly layerResultText?: string;
  readonly requestResultText?: string;
  readonly layerSystemText?: string;
  readonly requestSystemText?: string;
  readonly includeExtraLayerText?: boolean;
  readonly ownerOnFirstUser?: boolean;
  readonly ownerOnToolResultUser?: boolean;
}>;

/**
 Builds a conversation and one agreeing request, with optional single-piece changes.
 
 @param options - changes to make one piece disagree
 
 @returns fixture records in file order
 */
function agreementRecords(options: AgreementFixtureOptions = {},): FixtureRecord[] {
  /**
   Layer tool call identifier used when the caller does not override it.
   */
  const layerCall = options.layerToolCallId ?? 'toolu_fixture';
  /**
   Request tool call identifier used when the caller does not override it.
   */
  const requestCall = options.requestToolCallId ?? layerCall;
  /**
   Layer thinking text.
   */
  const layerThinking = options.layerThinking ?? `${SECRET_MARKER} thinking fixture`;
  /**
   Request thinking text.
   */
  const requestThinking = options.requestThinking ?? layerThinking;
  /**
   Layer model text.
   */
  const layerModelText = options.layerModelText ?? `${SECRET_MARKER} model reply`;
  /**
   Request model text.
   */
  const requestModelText = options.requestModelText ?? layerModelText;
  /**
   Layer tool result text.
   */
  const layerResultText = options.layerResultText ?? `${SECRET_MARKER} result fixture`;
  /**
   Request tool result text.
   */
  const requestResultText = options.requestResultText ?? layerResultText;
  /**
   Layer system attachment text.
   */
  const layerSystemText = options.layerSystemText ?? `${SECRET_MARKER} system fixture`;
  /**
   Request system text.
   */
  const requestSystemText = options.requestSystemText ?? layerSystemText;
  /**
   Conversation records before the request log records.
   */
  const conversation: FixtureRecord[] = [
    {
      type: 'user',
      uuid: 'u-1',
      parentUuid: null,
      message: {
        role: 'user',
        content: `${SECRET_MARKER} user fixture prompt`,
      },
      ...((options.ownerOnFirstUser ?? true) ? { origin: { kind: 'human', }, } : {}),
    },
    {
      type: 'assistant',
      uuid: 'a-1',
      parentUuid: 'u-1',
      madeBy: 'model',
      message: {
        role: 'assistant',
        content: [
          { type: 'thinking', thinking: layerThinking, },
          { type: 'text', text: layerModelText, },
          {
            type: 'tool_use',
            id: layerCall,
            name: 'Bash',
            input: {},
          },
        ],
      },
    },
    {
      type: 'user',
      uuid: 'u-2',
      parentUuid: 'a-1',
      message: {
        role: 'user',
        content: [{
          type: 'tool_result',
          tool_use_id: layerCall,
          content: layerResultText,
        },],
      },
      ...((options.ownerOnToolResultUser ?? false) ? { origin: { kind: 'human', }, } : {}),
    },
    {
      type: 'attachment',
      uuid: 'att-1',
      parentUuid: 'u-2',
      attachment: {
        type: 'queued_command',
        prompt: `${SECRET_MARKER} notice prompt`,
        origin: { kind: 'task-notification', },
      },
      rendered: [{ content: layerSystemText, },],
      renderedRole: 'system',
    },
  ];
  if (options.includeExtraLayerText === true) {
    conversation.push({
      type: 'attachment',
      uuid: 'att-extra',
      parentUuid: 'att-1',
      attachment: {
        type: 'queued_command',
        prompt: `${SECRET_MARKER} extra notice`,
        origin: { kind: 'peer', },
      },
      rendered: [{ content: `${SECRET_MARKER} extra returned text`, },],
      renderedRole: 'system',
    },);
  }
  return [
    ...conversation,
    blob('hash-user', {
      role: 'user',
      content: [{ type: 'text', text: `${SECRET_MARKER} user fixture prompt`, },],
    },),
    blob('hash-assistant', {
      role: 'assistant',
      content: [
        { type: 'thinking', thinking: requestThinking, },
        { type: 'text', text: requestModelText, },
        {
          type: 'tool_use',
          id: requestCall,
          name: 'Bash',
          input: {},
        },
      ],
    },),
    blob('hash-result', {
      role: 'user',
      content: [{
        type: 'tool_result',
        tool_use_id: requestCall,
        content: requestResultText,
      },],
    },),
    blob('hash-system', {
      role: 'system',
      content: [{ type: 'text', text: requestSystemText, },],
    },),
    request(0, ['hash-user', 'hash-assistant', 'hash-result', 'hash-system',],),
  ];
}

/**
 Writes fixture records as a session JSONL file under the suite's scratch root.
 
 @param name - fixture file name
 
 @param records - records in file order
 
 @returns absolute fixture path
 */
async function writeFixture({
  name,
  records,
}: {
  readonly name: string;
  readonly records: readonly FixtureRecord[];
},): Promise<string> {
  /**
   Absolute fixture path.
   */
  const path = join(SCRATCH, name,);
  await writeFile(
    path,
    `${records.map(function toLine(record,) {
      return JSON.stringify(record,);
    },).join('\n',)}\n`,
    'utf8',
  );
  return path;
}

/**
 Reads one fixture and returns its comparison report.
 
 @param transcriptPath - fixture file
 
 @param selector - selector to compare; latest by default
 
 @returns comparison report
 */
async function compareFixture({
  transcriptPath,
  selector = 'latest',
}: {
  readonly transcriptPath: string;
  readonly selector?: 'early' | 'first-after-latest-compaction' | 'latest';
},): Promise<RequestLogComparisonReport> {
  /**
   Recording logger capturing reader warnings.
   */
  const { logger, warnings, } = makeRecordingLogger();
  /**
   Report produced by the comparison.
   */
  const report = await compareSessionTranscriptAgainstRequestLog({
    transcriptPath,
    selector,
    logger,
  },);
  expect(warnings,).toEqual([],);
  return report;
}

/**
 Runs the built command with arguments and captures its exit status and streams.
 
 @param argv - command arguments
 
 @returns exit status, standard output and standard error
 */
async function runCommand({ argv, }: {
  readonly argv: readonly string[];
},): Promise<Readonly<{
  readonly exitCode: number;
  readonly stdout: string;
  readonly stderr: string;
}>> {
  /**
   Callback answer of the child command, carrying any spawn failure.
   */
  const answer = await new Promise<Readonly<{
    readonly error?: unknown;
    readonly stdout: string;
    readonly stderr: string;
  }>>(function start(resolve,) {
    execFile(
      process.execPath,
      [CLI_PATH, ...argv,],
      { encoding: 'utf8', },
      function onDone(error, stdout, stderr,) {
        resolve({
          ...(error === null ? {} : { error, }),
          stdout,
          stderr,
        },);
      },
    );
  },);
  /**
   Exec failure details carrying an exit status when the command failed.
   */
  const details = isRecord(answer.error,) ? answer.error : {};
  return {
    exitCode: (answer.error === undefined)
      ? EXIT_AGREEMENT
      : (((typeof details.code) === 'number') ? details.code : 1),
    stdout: answer.stdout,
    stderr: answer.stderr,
  };
}

/**
 Requires a report that holds comparison counts.
 
 @param report - report to narrow
 
 @returns the same report with its count fields available
 */
function countsReportOf({ report, }: {
  readonly report: RequestLogComparisonReport;
},): ComparisonCountsReport {
  if ((report.status === 'agreement') || (report.status === 'disagreement')) return report;
  throw new Error('expected a comparison with counts',);
}

/**
 Parses a report printed by the command.
 
 @param stdout - command standard output
 
 @returns parsed report object
 */
function parseOutput({ stdout, }: {
  readonly stdout: string;
},): RequestLogComparisonReport {
  /**
   Parsed JSON value of the command output.
   */
  const parsed: unknown = JSON.parse(stdout,);
  if (!isRecord(parsed,)) throw new Error('command output is not a JSON object',);
  return parsed as unknown as RequestLogComparisonReport;
}

await describe({
  name: 'check conversation against request log',
  children: [
    it({
      name: 'agrees on a hand-built fixture and keeps session text out of the report',
      fn: async () => {
        /**
         Agreeing fixture path.
         */
        const path = await writeFixture({
          name: 'agreement.jsonl',
          records: agreementRecords(),
        },);
        /**
         Comparison report of the agreeing fixture.
         */
        const report = await compareFixture({ transcriptPath: path, },);
        expect(report.status,).toBe('agreement',);
        if (report.status !== 'agreement') throw new Error('expected agreement',);
        expect(report.toolCalls,).toEqual({
          inRequest: 1,
          inParser: 1,
          inRequestMissingFromParser: 0,
          inParserNotInRequest: 0,
          parserCallsMadeByAScript: 0,
          sameOrder: true,
        },);
        expect(report.toolResults.equal,).toBe(1,);
        expect(report.toolResults.different,).toBe(0,);
        expect(report.thinking.exactInParser,).toBe(1,);
        expect(report.modelText.exactInParser,).toBe(1,);
        expect(report.texts.found,).toBe(2,);
        expect(report.extraTexts.total,).toBe(0,);
        expect(report.who,).toEqual({
          inContext: 1,
          named: 1,
        },);
        expect(JSON.stringify(report,),).not.toContain(SECRET_MARKER,);
      },
    },),
    it({
      name: 'counts request, thinking, model text, result and context-text disagreements',
      fn: async () => {
        /**
         Missing tool call fixture path.
         */
        const missingCallPath = await writeFixture({
          name: 'missing-call.jsonl',
          records: agreementRecords({
            requestToolCallId: 'toolu_other',
            layerToolCallId: 'toolu_fixture',
          },),
        },);
        /**
         Report of the missing tool call fixture.
         */
        const missingCall = await compareFixture({ transcriptPath: missingCallPath, },);
        expect(missingCall.status,).toBe('disagreement',);
        if (missingCall.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(missingCall.disagreementKinds,).toContain('tool-call-missing',);
        expect(missingCall.disagreementKinds,).toContain('tool-call-extra',);
        expect(missingCall.disagreementKinds,).toContain('tool-result-call-missing',);
        /**
         Different tool result fixture path.
         */
        const differentResultPath = await writeFixture({
          name: 'different-result.jsonl',
          records: agreementRecords({
            requestResultText: `${SECRET_MARKER} different result`,
          },),
        },);
        /**
         Report of the different result fixture.
         */
        const differentResult = await compareFixture({ transcriptPath: differentResultPath, },);
        expect(differentResult.status,).toBe('disagreement',);
        if (differentResult.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(differentResult.toolResults.different,).toBe(1,);
        expect(differentResult.disagreementKinds,).toContain('tool-result-different',);
        /**
         Different thinking fixture path.
         */
        const thinkingPath = await writeFixture({
          name: 'different-thinking.jsonl',
          records: agreementRecords({
            requestThinking: `${SECRET_MARKER} different thinking`,
          },),
        },);
        /**
         Report of the different thinking fixture.
         */
        const thinking = await compareFixture({ transcriptPath: thinkingPath, },);
        expect(thinking.status,).toBe('disagreement',);
        if (thinking.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(thinking.disagreementKinds,).toContain('thinking-mismatch',);
        /**
         Different model text fixture path.
         */
        const modelPath = await writeFixture({
          name: 'different-model.jsonl',
          records: agreementRecords({
            requestModelText: `${SECRET_MARKER} different model text`,
          },),
        },);
        /**
         Report of the different model text fixture.
         */
        const model = await compareFixture({ transcriptPath: modelPath, },);
        expect(model.status,).toBe('disagreement',);
        if (model.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(model.disagreementKinds,).toContain('model-text-mismatch',);
        /**
         Missing context text fixture path.
         */
        const contextPath = await writeFixture({
          name: 'missing-context.jsonl',
          records: agreementRecords({
            requestSystemText: `${SECRET_MARKER} missing system text`,
          },),
        },);
        /**
         Report of the missing context text fixture.
         */
        const context = await compareFixture({ transcriptPath: contextPath, },);
        expect(context.status,).toBe('disagreement',);
        if (context.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(context.texts.missing,).toBe(1,);
        expect(context.texts.missingByRole.system,).toBe(1,);
        expect(context.disagreementKinds,).toContain('context-text-missing',);
      },
    },),
    it({
      name: 'reports extra returned text and owner-label mismatches',
      fn: async () => {
        /**
         Extra returned text fixture path.
         */
        const extraPath = await writeFixture({
          name: 'extra-text.jsonl',
          records: agreementRecords({ includeExtraLayerText: true, },),
        },);
        /**
         Report of the extra text fixture.
         */
        const extra = await compareFixture({ transcriptPath: extraPath, },);
        expect(extra.status,).toBe('disagreement',);
        if (extra.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(extra.extraTexts.total,).toBe(1,);
        expect(extra.extraTexts.byKind['attachment/queued_command'],).toBe(1,);
        expect(extra.disagreementKinds,).toContain('extra-text',);
        /**
         Owner mismatch fixture path.
         */
        const ownerPath = await writeFixture({
          name: 'owner-mismatch.jsonl',
          records: agreementRecords({
            ownerOnFirstUser: false,
            ownerOnToolResultUser: true,
          },),
        },);
        /**
         Report of the owner mismatch fixture.
         */
        const owner = await compareFixture({ transcriptPath: ownerPath, },);
        expect(owner.status,).toBe('disagreement',);
        if (owner.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(owner.who,).toEqual({
          inContext: 1,
          named: 0,
        },);
        expect(owner.disagreementKinds,).toContain('owner-label-mismatch',);
      },
    },),
    it({
      name: 'reports tool-call order and script-made returned calls',
      fn: async () => {
        /**
         Fixture whose request lists two calls in the reverse of the layer order.
         */
        const orderPath = await writeFixture({
          name: 'order.jsonl',
          records: [
            {
              type: 'assistant',
              uuid: 'a-order',
              parentUuid: null,
              madeBy: 'model',
              message: {
                role: 'assistant',
                content: [
                  { type: 'tool_use', id: 'toolu_a', name: 'A', input: {}, },
                  { type: 'tool_use', id: 'toolu_b', name: 'B', input: {}, },
                ],
              },
            },
            blob('order-blob', {
              role: 'assistant',
              content: [
                { type: 'tool_use', id: 'toolu_b', name: 'B', input: {}, },
                { type: 'tool_use', id: 'toolu_a', name: 'A', input: {}, },
              ],
            },),
            request(0, ['order-blob',],),
          ],
        },);
        /**
         Report of the reversed call order fixture.
         */
        const order = await compareFixture({ transcriptPath: orderPath, },);
        expect(order.status,).toBe('disagreement',);
        if (order.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(order.toolCalls.sameOrder,).toBe(false,);
        expect(order.disagreementKinds,).toEqual(['tool-call-order',],);
        /**
         Fixture where the layer returns a call with a script call identifier.
         */
        const scriptPath = await writeFixture({
          name: 'script-call.jsonl',
          records: [
            {
              type: 'assistant',
              uuid: 'a-script',
              parentUuid: null,
              madeBy: 'model',
              message: {
                role: 'assistant',
                content: [{ type: 'tool_use', id: 'repl_fixture', name: 'Bash', input: {}, },],
              },
            },
            blob('script-blob', {
              role: 'assistant',
              content: [{ type: 'tool_use', id: 'repl_fixture', name: 'Bash', input: {}, },],
            },),
            request(0, ['script-blob',],),
          ],
        },);
        /**
         Report of the script-made call fixture.
         */
        const script = await compareFixture({ transcriptPath: scriptPath, },);
        expect(script.status,).toBe('disagreement',);
        if (script.status !== 'disagreement') throw new Error('expected disagreement',);
        expect(script.toolCalls.parserCallsMadeByAScript,).toBe(1,);
        expect(script.disagreementKinds,).toContain('tool-call-made-by-a-script',);
      },
    },),
    it({
      name: 'accepts poll event text held beside the result and a harness-added Poll call',
      fn: async () => {
        /**
         Event line long enough to be checked as substantive text.
         */
        const eventLine = `${SECRET_MARKER} event line long enough to be held beside the result`;
        /**
         Event as a session record holds it, framed with the nonce of the delivery that recorded it.
         */
        const recordedEvent = `<event nonce="${RECORD_NONCE}" kind="repl-eval" at="${EVENT_TIME}">\n<result>${eventLine}</result>\n</event>`;
        /**
         The same event as a request sends it, framed with another delivery's nonce under a generated system line.
         */
        const requestedEvent = `<system>event nonces for this delivery: ${REQUEST_NONCE}</system>\n<event nonce="${REQUEST_NONCE}" kind="repl-eval" at="${EVENT_TIME}">\n<result>${eventLine}</result>\n</event>`;
        /**
         A queued notice as a request sends it inside a Poll result, its first line sharing the event's opening tag.
         */
        const requestedNotice = `<system>event nonces for this delivery: ${REQUEST_NONCE}</system>\n<event nonce="${REQUEST_NONCE}" kind="task-notification" at="${EVENT_TIME}">${eventLine}\n</event>`;
        /**
         Poll fixture with events in an attachment whose parent is the result record.
         */
        const pollPath = await writeFixture({
          name: 'poll-held.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'poll-u',
              parentUuid: null,
              message: { role: 'user', content: `${SECRET_MARKER} poll prompt`, },
            },
            {
              type: 'assistant',
              uuid: 'poll-a',
              parentUuid: 'poll-u',
              madeBy: 'model',
              message: {
                role: 'assistant',
                content: [{ type: 'tool_use', id: 'toolu_poll', name: 'Poll', input: {}, },],
              },
            },
            {
              type: 'user',
              uuid: 'poll-result',
              parentUuid: 'poll-a',
              message: {
                role: 'user',
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'toolu_poll',
                  content: 'Poll result: no events',
                },],
              },
            },
            {
              type: 'attachment',
              uuid: 'poll-events',
              parentUuid: 'poll-result',
              attachment: {
                type: 'poll_events',
                envelopes: [recordedEvent,],
                kinds: ['repl-eval',],
                endsRequest: true,
              },
            },
            blob('poll-u-blob', {
              role: 'user',
              content: [{ type: 'text', text: `${SECRET_MARKER} poll prompt`, },],
            },),
            blob('poll-a-blob', {
              role: 'assistant',
              content: [{ type: 'tool_use', id: 'toolu_poll', name: 'Poll', input: {}, },],
            },),
            blob('poll-r-blob', {
              role: 'user',
              content: [{
                type: 'tool_result',
                tool_use_id: 'toolu_poll',
                content: requestedEvent,
              },],
            },),
            request(0, ['poll-u-blob', 'poll-a-blob', 'poll-r-blob',],),
          ],
        },);
        /**
         Report of the held poll events fixture.
         */
        const poll = await compareFixture({ transcriptPath: pollPath, },);
        expect(poll.status,).toBe('agreement',);
        if (poll.status !== 'agreement') throw new Error('expected agreement',);
        expect(poll.toolResults.heldBesideTheResult,).toBe(1,);
        expect(poll.toolResults.heldBesideKinds.eventsAndNotices,).toBe(1,);
        expect(poll.toolResults.different,).toBe(0,);
        /**
         Harness-added Poll fixture with no record for the call.
         */
        const harnessPath = await writeFixture({
          name: 'poll-harness.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'harness-u',
              parentUuid: null,
              message: { role: 'user', content: `${SECRET_MARKER} harness prompt`, },
            },
            {
              type: 'attachment',
              uuid: 'harness-note',
              parentUuid: 'harness-u',
              attachment: {
                type: 'queued_command',
                prompt: `${SECRET_MARKER} queued event`,
                origin: { kind: 'task-notification', },
              },
              rendered: [{ content: eventLine, },],
              renderedRole: 'system',
            },
            blob('harness-u-blob', {
              role: 'user',
              content: [{ type: 'text', text: `${SECRET_MARKER} harness prompt`, },],
            },),
            blob('harness-a-blob', {
              role: 'assistant',
              content: [{ type: 'tool_use', id: 'poll_harness', name: 'Poll', input: {}, },],
            },),
            blob('harness-r-blob', {
              role: 'user',
              content: [{
                type: 'tool_result',
                tool_use_id: 'poll_harness',
                content: requestedNotice,
              },],
            },),
            request(0, ['harness-u-blob', 'harness-a-blob', 'harness-r-blob',],),
          ],
        },);
        /**
         Report of the harness-added poll fixture.
         */
        const harness = await compareFixture({ transcriptPath: harnessPath, },);
        expect(harness.status,).toBe('agreement',);
        if (harness.status !== 'agreement') throw new Error('expected agreement',);
        expect(harness.harnessAdded,).toEqual({
          calls: 1,
          textHeldByTheParser: 1,
        },);
        expect(harness.toolCalls.inRequestMissingFromParser,).toBe(1,);
        expect(harness.toolCalls.sameOrder,).toBe(false,);
        expect(harness.toolResults.unexpectedCallMissing,).toBe(0,);
      },
    },),
    it({
      name: 'matches assembled system text and result text held inside the returned payload',
      fn: async () => {
        /**
         First system attachment piece.
         */
        const firstPiece = `${SECRET_MARKER} first returned system piece`;
        /**
         Second system attachment piece.
         */
        const secondPiece = `${SECRET_MARKER} second returned system piece`;
        /**
         Assembled system text fixture path.
         */
        const assembledPath = await writeFixture({
          name: 'assembled-text.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'u-asm',
              parentUuid: null,
              message: { role: 'user', content: `${SECRET_MARKER} prompt asm`, },
            },
            {
              type: 'attachment',
              uuid: 'asm-1',
              parentUuid: 'u-asm',
              attachment: { type: 'queued_command', prompt: 'one', },
              rendered: [{ content: firstPiece, },],
              renderedRole: 'system',
            },
            {
              type: 'attachment',
              uuid: 'asm-2',
              parentUuid: 'asm-1',
              attachment: { type: 'queued_command', prompt: 'two', },
              rendered: [{ content: secondPiece, },],
              renderedRole: 'system',
            },
            blob('asm-user-blob', {
              role: 'user',
              content: [{ type: 'text', text: `${SECRET_MARKER} prompt asm`, },],
            },),
            blob('asm-system-blob', {
              role: 'system',
              content: [{ type: 'text', text: `${firstPiece}\n${secondPiece}`, },],
            },),
            request(0, ['asm-user-blob', 'asm-system-blob',],),
          ],
        },);
        /**
         Report of the assembled text fixture.
         */
        const assembled = await compareFixture({ transcriptPath: assembledPath, },);
        expect(assembled.status,).toBe('agreement',);
        if (assembled.status !== 'agreement') throw new Error('expected agreement',);
        expect(assembled.texts.assembled,).toBe(1,);
        expect(assembled.texts.missing,).toBe(0,);
        /**
         Result text held inside a longer returned result fixture path.
         */
        const insidePath = await writeFixture({
          name: 'inside-result.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'u-inside',
              parentUuid: null,
              message: { role: 'user', content: `${SECRET_MARKER} prompt inside`, },
            },
            {
              type: 'assistant',
              uuid: 'a-inside',
              parentUuid: 'u-inside',
              madeBy: 'model',
              message: {
                role: 'assistant',
                content: [{ type: 'tool_use', id: 'toolu_inside', name: 'Bash', input: {}, },],
              },
            },
            {
              type: 'user',
              uuid: 'r-inside',
              parentUuid: 'a-inside',
              message: {
                role: 'user',
                content: [{
                  type: 'tool_result',
                  tool_use_id: 'toolu_inside',
                  content: 'prefix short result suffix',
                },],
              },
            },
            blob('inside-user-blob', {
              role: 'user',
              content: [{ type: 'text', text: `${SECRET_MARKER} prompt inside`, },],
            },),
            blob('inside-assistant-blob', {
              role: 'assistant',
              content: [{ type: 'tool_use', id: 'toolu_inside', name: 'Bash', input: {}, },],
            },),
            blob('inside-result-blob', {
              role: 'user',
              content: [{
                type: 'tool_result',
                tool_use_id: 'toolu_inside',
                content: 'short result',
              },],
            },),
            request(0, ['inside-user-blob', 'inside-assistant-blob', 'inside-result-blob',],),
          ],
        },);
        /**
         Report of the result-inside-payload fixture.
         */
        const inside = await compareFixture({ transcriptPath: insidePath, },);
        expect(inside.status,).toBe('agreement',);
        if (inside.status !== 'agreement') throw new Error('expected agreement',);
        expect(inside.toolResults.heldBesideKinds.insideResult,).toBe(1,);
        expect(inside.toolResults.different,).toBe(0,);
      },
    },),
    it({
      name: 'selects early, first-after-compaction and latest requests',
      fn: async () => {
        /**
         Agreement records extended with an incomplete middle request and a later complete one.
         */
        const multi = [
          ...agreementRecords(),
          request(0, ['missing-hash',],),
          request(0, ['hash-user',],),
        ];
        /**
         Multi-request fixture path.
         */
        const multiPath = await writeFixture({
          name: 'multi-request.jsonl',
          records: multi,
        },);
        /**
         Early selection report.
         */
        const early = countsReportOf({ report: await compareFixture({
          transcriptPath: multiPath,
          selector: 'early',
        },), },);
        expect(early.requestLine,).toBe(9,);
        /**
         Latest selection report.
         */
        const latest = countsReportOf({ report: await compareFixture({
          transcriptPath: multiPath,
          selector: 'latest',
        },), },);
        expect(latest.requestLine,).toBe(11,);
        expect(latest.requestMessageCount,).toBe(1,);
        /**
         Compaction boundary fixture with a complete request before and after it.
         */
        const compactionPath = await writeFixture({
          name: 'compaction.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'kept-user',
              parentUuid: null,
              origin: { kind: 'human', },
              message: { role: 'user', content: `${SECRET_MARKER} kept human text`, },
            },
            {
              type: 'user',
              uuid: 'dropped-user',
              parentUuid: 'kept-user',
              message: { role: 'user', content: `${SECRET_MARKER} dropped text`, },
            },
            blob('kept-blob', {
              role: 'user',
              content: [{ type: 'text', text: `${SECRET_MARKER} kept human text`, },],
            },),
            request(0, ['kept-blob',],),
            {
              type: 'system',
              subtype: 'compact_boundary',
              uuid: 'boundary-1',
              parentUuid: null,
              logicalParentUuid: 'dropped-user',
              compactMetadata: {
                preservedMessages: { uuids: ['kept-user',], },
              },
            },
            {
              type: 'user',
              uuid: 'summary-1',
              parentUuid: 'boundary-1',
              isCompactSummary: true,
              message: {
                role: 'user',
                content: `${SECRET_MARKER} summary fixture text`,
              },
            },
            blob('summary-blob', {
              role: 'user',
              content: [{ type: 'text', text: `${SECRET_MARKER} summary fixture text`, },],
            },),
            request(0, ['kept-blob', 'summary-blob',],),
          ],
        },);
        /**
         First-after-compaction selection report.
         */
        const afterCompaction = countsReportOf({ report: await compareFixture({
          transcriptPath: compactionPath,
          selector: 'first-after-latest-compaction',
        },), },);
        expect(afterCompaction.requestLine,).toBe(8,);
        expect(afterCompaction.compactionBoundaryLine,).toBe(5,);
        /**
         Default selector through the command parser.
         */
        const parsedDefault = parseRequestSelector({ value: 'latest', },);
        expect(parsedDefault,).toBe('latest',);
        expect(REQUEST_SELECTORS,).toEqual([
          'early',
          'first-after-latest-compaction',
          'latest',
        ],);
      },
    },),
    it({
      name: 'states plainly when no request can be compared or no request log exists',
      fn: async () => {
        /**
         Fixture whose only request names a hash with no blob.
         */
        const missingBlobPath = await writeFixture({
          name: 'no-comparable.jsonl',
          records: [
            { type: 'user', uuid: 'u-only', message: { content: `${SECRET_MARKER} lone`, }, },
            request(0, ['absent-hash',],),
          ],
        },);
        /**
         Report of the fixture with no comparable request.
         */
        const missingBlob = await compareFixture({ transcriptPath: missingBlobPath, },);
        expect(missingBlob.status,).toBe('no-comparable-request',);
        if (missingBlob.status !== 'no-comparable-request') throw new Error('expected no comparable request',);
        expect(missingBlob.message,).toContain('No request of the session file can be compared',);
        expect(missingBlob.apiRequestCount,).toBe(1,);
        expect(missingBlob.comparableRequestCount,).toBe(0,);
        /**
         Fixture with no api-request records at all.
         */
        const noLogPath = await writeFixture({
          name: 'no-log.jsonl',
          records: [
            { type: 'user', uuid: 'u-only', message: { content: `${SECRET_MARKER} lone`, }, },
          ],
        },);
        /**
         Report of the fixture with no request log.
         */
        const noLog = await compareFixture({ transcriptPath: noLogPath, },);
        expect(noLog.status,).toBe('no-request-log',);
        if (noLog.status !== 'no-request-log') throw new Error('expected no request log',);
        expect(noLog.message,).toContain('No request of the session file can be compared',);
        expect(noLog.message,).toContain('no api-request records',);
        expect(noLog.apiRequestCount,).toBe(0,);
      },
    },),
    it({
      name: 'command exits zero on agreement and non-zero on disagreement and no comparable request',
      fn: async () => {
        /**
         Agreement fixture path.
         */
        const agreementPath = await writeFixture({
          name: 'cli-agreement.jsonl',
          records: agreementRecords(),
        },);
        /**
         Agreement command run.
         */
        const agreementRun = await runCommand({ argv: [agreementPath,], },);
        expect(agreementRun.exitCode,).toBe(EXIT_AGREEMENT,);
        expect(agreementRun.stderr,).toBe('',);
        expect(parseOutput({ stdout: agreementRun.stdout, },).status,).toBe('agreement',);
        /**
         Disagreement fixture path, showing the check can fail.
         */
        const disagreementPath = await writeFixture({
          name: 'cli-disagreement.jsonl',
          records: agreementRecords({
            requestResultText: `${SECRET_MARKER} wrong result`,
          },),
        },);
        /**
         Disagreement command run.
         */
        const disagreementRun = await runCommand({
          argv: [disagreementPath, '--request', 'latest',],
        },);
        expect(disagreementRun.exitCode,).toBe(EXIT_DISAGREEMENT,);
        expect(parseOutput({ stdout: disagreementRun.stdout, },).status,).toBe('disagreement',);
        expect(disagreementRun.stdout,).not.toContain(SECRET_MARKER,);
        expect(disagreementRun.stderr,).not.toContain(SECRET_MARKER,);
        /**
         No comparable request fixture path.
         */
        const noComparablePath = await writeFixture({
          name: 'cli-no-comparable.jsonl',
          records: [request(0, ['absent-hash',],),],
        },);
        /**
         No comparable command run.
         */
        const noComparableRun = await runCommand({ argv: [noComparablePath,], },);
        expect(noComparableRun.exitCode,).toBe(EXIT_NOT_COMPARABLE,);
        /**
         Report parsed from the no comparable command run.
         */
        const noComparableReport = parseOutput({ stdout: noComparableRun.stdout, },);
        expect(noComparableReport.status,).toBe('no-comparable-request',);
        if (noComparableReport.status !== 'no-comparable-request') throw new Error('expected no comparable request',);
        expect(noComparableReport.message,).toContain('No request of the session file can be compared',);
        /**
         No request log fixture path.
         */
        const noLogPath = await writeFixture({
          name: 'cli-no-log.jsonl',
          records: [
            { type: 'user', uuid: 'u-only', message: { content: `${SECRET_MARKER} lone`, }, },
          ],
        },);
        /**
         No request log command run.
         */
        const noLogRun = await runCommand({ argv: ['--session-file', noLogPath,], },);
        expect(noLogRun.exitCode,).toBe(EXIT_NOT_COMPARABLE,);
        /**
         Report parsed from the no request log command run.
         */
        const noLogReport = parseOutput({ stdout: noLogRun.stdout, },);
        expect(noLogReport.status,).toBe('no-request-log',);
        expect(noLogRun.stdout,).not.toContain(SECRET_MARKER,);
      },
    },),
  ],
},);
