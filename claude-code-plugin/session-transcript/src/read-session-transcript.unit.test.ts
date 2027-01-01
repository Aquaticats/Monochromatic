import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import {
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  readSessionTranscript,
  type TranscriptEntry,
} from '../dist/final/node/index.mjs';

/**
 Scratch directory for this suite's transcript fixtures, removed when this module's scope unwinds.
 */
await using scratchDirectory = await mkdtempDisposable(join(scratchRoot(), 'session-transcript-read-',),);

/**
 Fixture root this suite shares; the disposable scratch directory owns its removal.
 */
const SCRATCH = scratchDirectory.path;

/**
 Tail window size for the cut-first-line integration fixture.
 */
const TAIL_WINDOW_BYTES = 128;

/**
 Writes one session fixture file under the scratch root.
 
 @param options - fixture directory, file name and file content
 
 @returns absolute path of the written fixture
 
 @example
 ```ts
 await writeFixture({ directory: SCRATCH, name: 'one.jsonl', content: '{}\n' });
 ```
 */
async function writeFixture({
  directory,
  name,
  content,
}: Readonly<{
  readonly directory: string;
  readonly name: string;
  readonly content: string;
}>): Promise<string> {
  /**
   Path of the fixture file.
   */
  const path = join(directory, name,);
  await writeFile(
    path,
    content,
    'utf8',
  );
  return path;
}

/**
 Builds a logger that records warnings in order and discards other levels.
 
 @returns recording logger and the warning list it appends to
 
 @example
 ```ts
 const { logger } = makeRecordingLogger();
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
  name: readSessionTranscript.name,
  children: [
    it({
      name: 'classifies known, unknown, unreadable and blank lines and reports counts',
      fn: async () => {
        /**
         Logger capturing unknown-kind and unreadable-line warnings.
         */
        const { logger, warnings, } = makeRecordingLogger();
        /**
         Known record line.
         */
        const knownLine = JSON.stringify({
          type: 'assistant',
          uuid: 'assistant-uuid-1',
          message: { content: [{ type: 'text', text: 'fixture text', },], },
        },);
        /**
         First unknown-kind line.
         */
        const unknownLineOne = JSON.stringify({ type: 'mystery-kind', value: 1, },);
        /**
         Second unknown-kind line of the same kind.
         */
        const unknownLineTwo = JSON.stringify({ type: 'mystery-kind', value: 2, },);
        /**
         Unknown-kind line whose type is the prototype key name.
         */
        const prototypeKindLine = JSON.stringify({ type: '__proto__', value: 3, },);
        /**
         Fixture file holding all line shapes and a blank line between them.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'mixed.jsonl',
          content: [
            '',
            knownLine,
            unknownLineOne,
            'not json at all',
            unknownLineTwo,
            'null',
            '',
            prototypeKindLine,
            '',
          ].join('\n',),
        },);
        /**
         Entries collected from the read.
         */
        const entries: TranscriptEntry[] = [];
        /**
         Summary of the read.
         */
        const summary = await readSessionTranscript({
          transcriptPath,
          logger,
          onEntry: function collect(entry,) {
            entries.push(entry,);
          },
        },);
        expect(entries.map(function kindOf(entry,) {
          return entry.kind;
        },),).toEqual([
          'known',
          'unknown',
          'unreadable',
          'unknown',
          'unreadable',
          'unknown',
        ],);
        expect(summary.unreadableLineCount,).toBe(2,);
        expect(summary.unknownKindCounts.get('mystery-kind',),).toBe(2,);
        expect(summary.unknownKindCounts.get('__proto__',),).toBe(1,);
        expect(summary.unknownKindCounts.size,).toBe(2,);
        expect(warnings,).toHaveLength(4,);
        const mysteryWarnings = warnings.filter(function namesMysteryKind(warning,) {
          return warning.includes('mystery-kind');
        },);
        expect(mysteryWarnings,).toHaveLength(1,);
        expect(mysteryWarnings[0],).toContain('2 records',);
        const prototypeWarnings = warnings.filter(function namesPrototypeKind(warning,) {
          return warning.includes('__proto__');
        },);
        expect(prototypeWarnings,).toHaveLength(1,);
        expect(prototypeWarnings[0],).toContain('1 record',);
        expect(Object.hasOwn(Object.prototype, 'value',),).toBe(false,);
      },
    },),
    it({
      name: 'does not classify an unterminated last line as a record or an unreadable line',
      fn: async () => {
        /**
         Logger capturing any warnings.
         */
        const { logger, warnings, } = makeRecordingLogger();
        /**
         Complete first record line.
         */
        const firstLine = JSON.stringify({
          type: 'user',
          uuid: 'user-uuid-1',
          message: { content: 'fixture user text', },
        },);
        /**
         Valid JSON record left without its final newline.
         */
        const partialLastLine = JSON.stringify({
          type: 'assistant',
          uuid: 'assistant-uuid-1',
          message: { content: [{ type: 'text', text: 'not written yet', },], },
        },);
        /**
         Fixture file ending in the unterminated line.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'partial-last.jsonl',
          content: `${firstLine}\n${partialLastLine}`,
        },);
        /**
         Entries collected from the read.
         */
        const entries: TranscriptEntry[] = [];
        /**
         Summary of the read.
         */
        const summary = await readSessionTranscript({
          transcriptPath,
          logger,
          onEntry: function collect(entry,) {
            entries.push(entry,);
          },
        },);
        expect(entries,).toHaveLength(1,);
        expect(entries[0]?.kind,).toBe('known',);
        expect(summary.unreadableLineCount,).toBe(0,);
        expect(summary.unknownKindCounts.size,).toBe(0,);
        expect(warnings,).toHaveLength(0,);
      },
    },),
    it({
      name: 'drops a first line cut by a tail window before classifying the rest',
      fn: async () => {
        /**
         Logger capturing any warnings.
         */
        const { logger, warnings, } = makeRecordingLogger();
        /**
         Large first record whose middle a tail window may cut.
         */
        const cutRecord = JSON.stringify({
          type: 'assistant',
          uuid: 'cut-uuid',
          message: {
            content: [{ type: 'text', text: 'y'.repeat(TAIL_WINDOW_BYTES * 2,), },],
          },
        },);
        /**
         Small record following the cut record.
         */
        const keptRecord = JSON.stringify({
          type: 'user',
          uuid: 'kept-uuid',
          message: { content: 'kept user text', },
        },);
        /**
         Fixture file whose tail window begins inside the large first record.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'tail-cut.jsonl',
          content: `${cutRecord}\n${keptRecord}\n`,
        },);
        /**
         Entries collected from the tail read.
         */
        const entries: TranscriptEntry[] = [];
        /**
         Summary of the tail read.
         */
        const summary = await readSessionTranscript({
          transcriptPath,
          tailBytes: TAIL_WINDOW_BYTES,
          logger,
          onEntry: function collect(entry,) {
            entries.push(entry,);
          },
        },);
        expect(entries,).toHaveLength(1,);
        expect(entries[0]?.kind,).toBe('known',);
        if ((entries[0]?.kind === 'known') && (entries[0].record.type === 'user')) {
          expect(entries[0].record.uuid,).toBe('kept-uuid',);
        }
        expect(summary.unreadableLineCount,).toBe(0,);
        expect(summary.unknownKindCounts.size,).toBe(0,);
        expect(warnings,).toHaveLength(0,);
      },
    },),
    it({
      name: 'reads a fixture holding the four older bookkeeping kinds with no warning',
      fn: async () => {
        /**
         Logger capturing any warnings.
         */
        const { logger, warnings, } = makeRecordingLogger();
        /**
         Record kinds older session files hold, one line each.
         */
        const olderBookkeepingKinds = ['frame-link', 'agent-name', 'worktree-state', 'relocated',] as const;
        /**
         Fixture file holding one record of each older bookkeeping kind.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'older-bookkeeping.jsonl',
          content: `${[
            JSON.stringify({
              type: 'frame-link',
              artifactCount: 1,
              sessionId: 'session-fixture',
              timestamp: '2026-01-01T00:00:10.000Z',
            },),
            JSON.stringify({
              type: 'agent-name',
              agentName: 'agent-name-fixture',
              sessionId: 'session-fixture',
            },),
            JSON.stringify({
              type: 'worktree-state',
              worktreeSession: null,
              sessionId: 'session-fixture',
            },),
            JSON.stringify({
              type: 'relocated',
              relocatedCwd: '/fixture/relocated-project',
              sessionId: 'session-fixture',
            },),
          ].join('\n',)}\n`,
        },);
        /**
         Entries collected from the read.
         */
        const entries: TranscriptEntry[] = [];
        /**
         Summary of the read.
         */
        const summary = await readSessionTranscript({
          transcriptPath,
          logger,
          onEntry: function collect(entry,) {
            entries.push(entry,);
          },
        },);
        expect(entries,).toHaveLength(olderBookkeepingKinds.length,);
        expect(entries.map(function kindOf(entry,) {
          return entry.kind;
        },),).toEqual(olderBookkeepingKinds.map(function known() {
          return 'known';
        },),);
        expect(entries.map(function recordTypeOf(entry,) {
          return entry.kind === 'known' ? entry.record.type : entry.kind;
        },),).toEqual([...olderBookkeepingKinds,],);
        expect(summary.unreadableLineCount,).toBe(0,);
        expect(summary.unknownKindCounts.size,).toBe(0,);
        expect(warnings,).toHaveLength(0,);
      },
    },),
    it({
      name: 'reads a hostile record line inside a session without failing the read',
      fn: async () => {
        /**
         Logger capturing any warnings.
         */
        const { logger, warnings, } = makeRecordingLogger();
        /**
         Hostile fixture line with escaped quotes, an escaped newline and __proto__ keys.
         */
        const hostileLine = String.raw`{"type":"user","uuid":"hostile-user-uuid","message":{"content":"quote \" and line\nbreak","__proto__":{"polluted":true}},"__proto__":{"polluted":true}}`;
        /**
         Fixture file holding the hostile line.
         */
        const transcriptPath = await writeFixture({
          directory: SCRATCH,
          name: 'hostile.jsonl',
          content: `${hostileLine}\n`,
        },);
        /**
         Entries collected from the read.
         */
        const entries: TranscriptEntry[] = [];
        /**
         Summary of the read.
         */
        const summary = await readSessionTranscript({
          transcriptPath,
          logger,
          onEntry: function collect(entry,) {
            entries.push(entry,);
          },
        },);
        expect(entries,).toHaveLength(1,);
        expect(entries[0]?.kind,).toBe('known',);
        expect(summary.unreadableLineCount,).toBe(0,);
        expect(summary.unknownKindCounts.size,).toBe(0,);
        expect(warnings,).toHaveLength(0,);
        expect(Object.hasOwn(Object.prototype, 'polluted',),).toBe(false,);
      },
    },),
  ],
},);
