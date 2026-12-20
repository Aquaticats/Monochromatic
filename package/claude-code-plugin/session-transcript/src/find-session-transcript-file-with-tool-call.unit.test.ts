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
  ToolCallTranscriptFileNotFoundError,
  findSessionTranscriptFileWithToolCall,
} from '../dist/final/node/index.mjs';

/**
 Scratch directory for this suite's search fixtures, removed when this module's scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'session-transcript-find-file-',),);

/**
 Fixture root this suite shares; the disposable scratch directory owns its removal.
 */
const SCRATCH = scratchDirectory.path;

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
 Writes a JSONL fixture under the scratch root, creating parent folders.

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
  /**
   Absolute path of the fixture file.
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
    `${records.map(function toLine(record,) {
      return JSON.stringify(record,);
    },).join('\n',)}\n`,
    'utf8',
  );
  return path;
}

await describe({
  name: findSessionTranscriptFileWithToolCall.name,
  children: [
    it({
      name: 'finds a root tool call and a subagent tool call in their own files',
      fn: async () => {
        /**
         Root session fixture holding its own call identifier.
         */
        const rootPath = await writeFixtureJsonl({
          relativePath: 'find-session.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'root-u-1',
              parentUuid: null,
              message: { role: 'user', content: 'root fixture prompt', },
            },
            {
              type: 'assistant',
              uuid: 'root-a-1',
              parentUuid: 'root-u-1',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_root_fixture',
                  name: 'mcp__fixture__probe',
                  input: {},
                },],
              },
            },
          ],
        },);
        /**
         Subagent file under the session's subagents folder holding another call identifier.
         */
        const subagentPath = await writeFixtureJsonl({
          relativePath: 'find-session/subagents/agent-fixture.jsonl',
          records: [
            {
              type: 'user',
              uuid: 'sub-u-1',
              parentUuid: null,
              message: { role: 'user', content: 'subagent fixture prompt', },
            },
            {
              type: 'assistant',
              uuid: 'sub-a-1',
              parentUuid: 'sub-u-1',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_subagent_fixture',
                  name: 'mcp__fixture__probe',
                  input: {},
                },],
              },
            },
          ],
        },);
        /**
         Recording logger capturing warnings.
         */
        const { logger, } = makeRecordingLogger();
        expect(await findSessionTranscriptFileWithToolCall({
          sessionTranscriptPath: rootPath,
          toolUseId: 'toolu_root_fixture',
          logger,
        },),).toBe(rootPath,);
        expect(await findSessionTranscriptFileWithToolCall({
          sessionTranscriptPath: rootPath,
          toolUseId: 'toolu_subagent_fixture',
          logger,
        },),).toBe(subagentPath,);
      },
    },),
    it({
      name: 'reports a tool call identifier no file of the session holds',
      fn: async () => {
        /**
         Session fixture with no subagents folder and no matching call.
         */
        const rootPath = await writeFixtureJsonl({
          relativePath: 'no-subagents.jsonl',
          records: [{
            type: 'user',
            uuid: 'u-1',
            parentUuid: null,
            message: { role: 'user', content: 'fixture prompt', },
          },],
        },);
        /**
         Recording logger capturing warnings.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Caught failure of the search.
         */
        let caught: unknown;
        try {
          await findSessionTranscriptFileWithToolCall({
            sessionTranscriptPath: rootPath,
            toolUseId: 'toolu_absent_fixture',
            logger,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(ToolCallTranscriptFileNotFoundError,);
        if (caught instanceof ToolCallTranscriptFileNotFoundError) {
          expect(caught.toolUseId,).toBe('toolu_absent_fixture',);
          expect(caught.sessionTranscriptPath,).toBe(rootPath,);
          expect(caught.message,).toContain('toolu_absent_fixture',);
        }
      },
    },),
    it({
      name: 'ignores a partial trailing line and non-assistant records holding the id',
      fn: async () => {
        /**
         Root file whose complete records mention the id only in a call-started record
         and whose trailing line holds an assistant record without its newline.
         */
        const rootPath = join(
          SCRATCH,
          'partial-trailing.jsonl',
        );
        await writeFile(
          rootPath,
          [
            JSON.stringify({
              type: 'call-started',
              toolUseId: 'toolu_partial_fixture',
              name: 'mcp__fixture__probe',
            },),
            JSON.stringify({
              type: 'assistant',
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_partial_fixture',
                  name: 'mcp__fixture__probe',
                  input: {},
                },],
              },
            },),
          ].join('\n',),
          'utf8',
        );
        /**
         Recording logger capturing warnings.
         */
        const { logger, } = makeRecordingLogger();
        /**
         Caught failure of the search.
         */
        let caught: unknown;
        try {
          await findSessionTranscriptFileWithToolCall({
            sessionTranscriptPath: rootPath,
            toolUseId: 'toolu_partial_fixture',
            logger,
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(ToolCallTranscriptFileNotFoundError,);
      },
    },),
    it({
      name: 'skips non-json folder entries and searches subagent files in name order',
      fn: async () => {
        /**
         Root session file with no matching call.
         */
        const rootPath = await writeFixtureJsonl({
          relativePath: 'ordered-session.jsonl',
          records: [{
            type: 'user',
            uuid: 'ordered-u-1',
            parentUuid: null,
            message: { role: 'user', content: 'ordered fixture prompt', },
          },],
        },);
        /**
         Folder holding the subagent files, created before its metadata file.
         */
        await mkdir(
          join(SCRATCH, 'ordered-session', 'subagents',),
          { recursive: true, },
        );
        /**
         Subagent metadata file the search must ignore.
         */
        await writeFile(
          join(SCRATCH, 'ordered-session', 'subagents', 'agent-fixture.meta.json',),
          '{}',
          'utf8',
        );
        /**
         First subagent file in name order holding the call.
         */
        const firstSubagentPath = await writeFixtureJsonl({
          relativePath: 'ordered-session/subagents/agent-a-fixture.jsonl',
          records: [{
            type: 'assistant',
            uuid: 'ordered-a-1',
            parentUuid: null,
            message: {
              content: [{
                type: 'tool_use',
                id: 'toolu_ordered_fixture',
                name: 'mcp__fixture__probe',
                input: {},
              },],
            },
          },],
        },);
        /**
         Second subagent file in name order that also holds the same id.
         */
        await writeFixtureJsonl({
          relativePath: 'ordered-session/subagents/agent-b-fixture.jsonl',
          records: [{
            type: 'assistant',
            uuid: 'ordered-b-1',
            parentUuid: null,
            message: {
              content: [{
                type: 'tool_use',
                id: 'toolu_ordered_fixture',
                name: 'mcp__fixture__probe',
                input: {},
              },],
            },
          },],
        },);
        /**
         Recording logger capturing warnings.
         */
        const { logger, } = makeRecordingLogger();
        expect(await findSessionTranscriptFileWithToolCall({
          sessionTranscriptPath: rootPath,
          toolUseId: 'toolu_ordered_fixture',
          logger,
        },),).toBe(firstSubagentPath,);
      },
    },),
    it({
      name: 'looks from the end of the file and stops before reading earlier records',
      fn: async () => {
        /**
         Fixture whose matching call sits on the last line after earlier records that would warn if read.
         */
        const rootPath = join(
          SCRATCH,
          'from-end-session.jsonl',
        );
        await writeFile(
          rootPath,
          `${[
            JSON.stringify({ type: 'find-early-unknown-kind', value: 1, },),
            'not json find early fixture',
            JSON.stringify({
              type: 'assistant',
              uuid: 'from-end-a-1',
              parentUuid: null,
              message: {
                content: [{
                  type: 'tool_use',
                  id: 'toolu_from_end_fixture',
                  name: 'mcp__fixture__probe',
                  input: {},
                },],
              },
            },),
          ].join('\n',)}\n`,
          'utf8',
        );
        /**
         Recording logger capturing warnings.
         */
        const { logger, warnings, } = makeRecordingLogger();
        expect(await findSessionTranscriptFileWithToolCall({
          sessionTranscriptPath: rootPath,
          toolUseId: 'toolu_from_end_fixture',
          logger,
        },),).toBe(rootPath,);
        expect(warnings,).toEqual([],);
      },
    },),
  ],
},);
