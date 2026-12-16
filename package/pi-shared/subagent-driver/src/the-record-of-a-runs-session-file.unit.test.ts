/**
 A run whose unit was killed writes no summary, so the session file of its conversation is found from the record the run wrote as
 soon as Pi named it.

 The fixture is a run folder holding what a killed run leaves and no `summary.json`: the feed it wrote as it went, the standard error
 Pi printed, the inbox its messages arrive in, the launcher's own note of the refresh it owed the start, and the record of the
 session file. The state was met on 2026-12-08 at 13:39, when the out-of-memory daemon killed two rounds' units whole: at 13:43 and
 13:44 the session started each again with `sessionOf` naming the killed run, and both starts failed with
 `SessionFileUnreadableError` whose cause was `ENOENT ... summary.json`, so a conversation of more than two hours was lost.

 @module
 */

import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  PI_PLUGINS_REFRESH_FILE_NAME,
  SESSION_FILE_RECORD_NAME,
  SessionFileUnreadableError,
  sessionFileInTheRecordOf,
  sessionFileOfRun,
  writeTheRecordOfASessionFile,
  writeTheRecordOrNoteTheProblem,
} from '../dist/final/node/index.mjs';

/**
 A folder one test throws away.
 */
type ATestFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder of the test's own under the scratch root every test of this package uses.

 @returns the folder, and a disposer that removes it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<ATestFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'the-record-of-a-session-file-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes every entry a killed run leaves in its run folder but the record of its session file, and no summary.

 The entries are the ones this package's own code writes: the feed a run appends to as it goes (`feed.jsonl`), the standard error Pi
 printed (`stderr.log`), the inbox its messages arrive in (`inbox/`, made by `what-a-run-settles-before-it-starts-pi.ts`), and the
 note a launcher writes about the refresh it owed the start (`pi-plugins-refresh.txt`, `saying-what-the-refresh-owed-a-start.ts`).

 @param runFolder - the run folder to write into

 @example
 ```ts
 await writeWhatAKilledRunLeaves({ runFolder });
 ```
 */
async function writeWhatAKilledRunLeaves({ runFolder }: { readonly runFolder: string },): Promise<void> {
  await mkdir(
    join(
      runFolder,
      'inbox',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      runFolder,
      'feed.jsonl',
    ),
    `${JSON.stringify({
      t: 0,
      kind: 'state',
      model: 'a-stand-in-model',
      thinkingLevel: 'xhigh',
      sessionFile: '/nowhere/the-session-of-that-run.jsonl',
    },)}\n${JSON.stringify({
      t: 1_000,
      kind: 'turn_start',
    },)}\n`,
  );
  await writeFile(
    join(
      runFolder,
      'stderr.log',
    ),
    '',
  );
  await writeFile(
    join(
      runFolder,
      PI_PLUGINS_REFRESH_FILE_NAME,
    ),
    'the plugins of this checkout were already up to date\n',
  );
}

/**
 The session file a killed run's record names, which is written into the test's own folder.

 @param folder - the test's folder

 @returns the session file's path, with one message in it

 @example
 ```ts
 const session = await aSessionFileIn({ folder });
 ```
 */
async function aSessionFileIn({ folder }: { readonly folder: string },): Promise<string> {
  /**
   The session file, where Pi would keep one of its own.
   */
  const sessionFile = join(
    folder,
    'the-session-of-that-run.jsonl',
  );
  await writeFile(
    sessionFile,
    `${JSON.stringify({ type: 'session', version: 3, id: 'a-stand-in', timestamp: '2026-12-08T11:00:00.000Z', cwd: folder, },)}\n`
      + `${JSON.stringify({ type: 'message', id: 'a1', parentId: null, timestamp: '2026-12-08T11:00:01.000Z', message: { role: 'user', content: 'the first thing that run was told', }, },)}\n`,
  );
  return sessionFile;
}

await describe({
  name: '',
  children: [
    describe({
      name: sessionFileOfRun.name,
      children: [
        it({
          name: 'finds the session file a killed run recorded, in a run folder that holds what a killed run leaves and no summary',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The run folder of the run whose unit the out-of-memory daemon killed.
             */
            const runFolder = join(
              folder.path,
              'a-killed-round-1',
            );
            await mkdir(runFolder, { recursive: true, },);
            await writeWhatAKilledRunLeaves({ runFolder, },);
            /**
             The session file that run's Pi kept, which its record names.
             */
            const sessionFile = await aSessionFileIn({ folder: folder.path, },);
            await writeTheRecordOfASessionFile({
              runFolder,
              sessionFile,
            },);
            // No summary stands, which is the whole state: a run killed by the out-of-memory daemon never writes one.
            expect((await readdir(runFolder,)).includes('summary.json',),).toBe(false,);
            expect(await sessionFileOfRun({
              runsFolder: folder.path,
              runFolder: 'a-killed-round-1',
            },),).toBe(sessionFile,);
            // The record the run wrote, as a reader of the folder finds it: one small file beside the feed.
            expect(await sessionFileInTheRecordOf({ runFolder, },),).toEqual({ file: sessionFile, },);
          },
        },),
        it({
          name: 'refuses a killed run with no record in one sentence naming the run and both files it looked for',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A run folder holding what a killed run leaves, and no record of its session file.
             */
            const runFolder = join(
              folder.path,
              'a-killed-round-1',
            );
            await mkdir(runFolder, { recursive: true, },);
            await writeWhatAKilledRunLeaves({ runFolder, },);
            /**
             What the start answered.
             */
            let caught: unknown;
            try {
              await sessionFileOfRun({
                runsFolder: folder.path,
                runFolder: 'a-killed-round-1',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(SessionFileUnreadableError,);
            /**
             The one sentence, which names the run and both paths the start looked at.
             */
            const said = String(caught,);
            expect(said,).toContain('a-killed-round-1',);
            expect(said,).toContain(join(
              runFolder,
              'summary.json',
            ),);
            expect(said,).toContain(join(
              runFolder,
              SESSION_FILE_RECORD_NAME,
            ),);
            // The operating system's own words for a missing file are no sentence a reader acts on.
            expect(said,).not.toContain('ENOENT',);
            // And it says what the person reading it can do: a round started before this change left no record, so it is started
            // again without `--session-of`, and a run started now leaves one.
            expect(said,).toContain('start the round again without --session-of',);
            expect(said,).toContain('in a new conversation',);
            expect(said,).toContain('before its first prompt',);
            // One sentence: no second full stop, and no line feed, so a start's one line is one line.
            expect(said.split('. ',),).toHaveLength(1,);
            expect(said,).not.toContain('\n',);
          },
        },),
        it({
          name: 'prefers the summary of a run that ended, and reads the record of a run whose summary names no session file',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The session file the record names.
             */
            const recorded = await aSessionFileIn({ folder: folder.path, },);
            /**
             A session file of its own for the summary to name.
             */
            const namedByTheSummary = join(
              folder.path,
              'named-by-the-summary.jsonl',
            );
            await writeFile(namedByTheSummary, `${JSON.stringify({ type: 'session', version: 3, id: 'b', timestamp: '2026-12-08T11:00:00.000Z', cwd: folder.path, },)}\n`,);
            /**
             The run folder of a run that ended and wrote both.
             */
            const endedFolder = join(
              folder.path,
              'an-ended-round-1',
            );
            await mkdir(endedFolder, { recursive: true, },);
            await writeFile(
              join(endedFolder, 'summary.json',),
              JSON.stringify({ endReason: 'idle', sessionStats: { sessionFile: namedByTheSummary, }, },),
            );
            await writeTheRecordOfASessionFile({
              runFolder: endedFolder,
              sessionFile: recorded,
            },);
            expect(await sessionFileOfRun({
              runsFolder: folder.path,
              runFolder: 'an-ended-round-1',
            },),).toBe(namedByTheSummary,);
            /**
             The run folder of a run whose summary names no session file, which is what a run whose statistics ask Pi never
             answered leaves: the record it wrote before its prompt still names the conversation.
             */
            const statlessFolder = join(
              folder.path,
              'a-statless-round-1',
            );
            await mkdir(statlessFolder, { recursive: true, },);
            await writeFile(
              join(statlessFolder, 'summary.json',),
              JSON.stringify({ endReason: 'idle', sessionStats: 'the bound of the statistics ask passed', },),
            );
            await writeTheRecordOfASessionFile({
              runFolder: statlessFolder,
              sessionFile: recorded,
            },);
            expect(await sessionFileOfRun({
              runsFolder: folder.path,
              runFolder: 'a-statless-round-1',
            },),).toBe(recorded,);
          },
        },),
        it({
          name: 'refuses a recorded session file that is not there, naming the run and the file it looked for',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A run folder whose record names a session file that no longer stands.
             */
            const runFolder = join(
              folder.path,
              'a-killed-round-1',
            );
            await mkdir(runFolder, { recursive: true, },);
            /**
             The file that is gone, which the record still names.
             */
            const gone = join(
              folder.path,
              'gone.jsonl',
            );
            await writeTheRecordOfASessionFile({
              runFolder,
              sessionFile: gone,
            },);
            /**
             What the start answered.
             */
            let caught: unknown;
            try {
              await sessionFileOfRun({
                runsFolder: folder.path,
                runFolder: 'a-killed-round-1',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(SessionFileUnreadableError,);
            expect(String(caught,),).toContain('a-killed-round-1',);
            expect(String(caught,),).toContain(gone,);
          },
        },),
        it({
          name: 'refuses a summary that is no JSON in one sentence naming the file, where the parser\'s own error carries no stack',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A run folder whose summary is not JSON at all, which the driver never writes: it writes a summary whole by a link.
             */
            const runFolder = join(
              folder.path,
              'a-round-1',
            );
            await mkdir(runFolder, { recursive: true, },);
            /**
             The summary's path, which the sentence names.
             */
            const summaryFile = join(
              runFolder,
              'summary.json',
            );
            await writeFile(summaryFile, '{"endReason":"idle",',);
            /**
             What the start answered.
             */
            let caught: unknown;
            try {
              await sessionFileOfRun({
                runsFolder: folder.path,
                runFolder: 'a-round-1',
              },);
            }
            catch (error) {
              caught = error;
            }
            // What a start's one line carries is this package's own error, and never the `SyntaxError` the parser raised with a
            // stack above it: before this round the wrapping stood, and the split of the read out of the reading lost it.
            expect(caught,).toBeInstanceOf(SessionFileUnreadableError,);
            expect(String(caught,),).toContain(summaryFile,);
            expect(String(caught,),).toContain('a-round-1',);
            expect(String(caught,),).toContain('is not a summary this start can read',);
            expect(String(caught,),).not.toContain('\n',);
            expect(String(caught),).not.toContain('    at ',);
          },
        },),
        it({
          name: 'refuses a record that names no absolute path, rather than reading it against the folder the command runs in',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A run folder whose record names a path relative to nothing.
             */
            const runFolder = join(
              folder.path,
              'a-killed-round-1',
            );
            await mkdir(runFolder, { recursive: true, },);
            await writeFile(
              join(runFolder, SESSION_FILE_RECORD_NAME,),
              `${JSON.stringify({ sessionFile: 'the-session.jsonl', },)}\n`,
            );
            expect(await sessionFileInTheRecordOf({ runFolder, },),).toHaveProperty('problem',);
            /**
             What the start answered.
             */
            let caught: unknown;
            try {
              await sessionFileOfRun({
                runsFolder: folder.path,
                runFolder: 'a-killed-round-1',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(SessionFileUnreadableError,);
            expect(String(caught,),).toContain('a-killed-round-1',);
            expect(String(caught,),).toContain(join(
              runFolder,
              SESSION_FILE_RECORD_NAME,
            ),);
          },
        },),
      ],
    },),
    describe({
      name: writeTheRecordOfASessionFile.name,
      children: [
        it({
          name: 'writes the record whole, replaces the record of an earlier start of the same run, and leaves no file of its own',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The run folder the record is written into, which a run makes before its first Pi.
             */
            const runFolder = join(
              folder.path,
              'a-round-1',
            );
            await mkdir(runFolder, { recursive: true, },);
            /**
             The session file of the run's first start.
             */
            const firstStart = join(
              folder.path,
              'a-first-start.jsonl',
            );
            /**
             The session file of the run's second start, which the same run made after its first Pi left before the prompt.
             */
            const secondStart = join(
              folder.path,
              'a-second-start.jsonl',
            );
            await writeTheRecordOfASessionFile({
              runFolder,
              sessionFile: firstStart,
            },);
            expect(await sessionFileInTheRecordOf({ runFolder, },),).toEqual({ file: firstStart, },);
            // One run folder holds one run, and that run's second Pi start makes a session file of its own: the record follows it,
            // because otherwise a start after a kill would continue the empty session of a start that never took a prompt.
            await writeTheRecordOfASessionFile({
              runFolder,
              sessionFile: secondStart,
            },);
            expect(await sessionFileInTheRecordOf({ runFolder, },),).toEqual({ file: secondStart, },);
            // Nothing of the write's own stands in the folder: the record is the only entry.
            expect(await readdir(runFolder,),).toEqual([SESSION_FILE_RECORD_NAME,],);
            // The record is a small JSON object, which a reader can also read as text.
            const written = await readFile(
              join(
                runFolder,
                SESSION_FILE_RECORD_NAME,
              ),
              'utf8',
            );
            expect(JSON.parse(written,),).toEqual({ sessionFile: secondStart, },);
          },
        },),
        it({
          name: 'answers one problem line and writes nothing when the folder is not there, so a run whose record cannot be written still goes on',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             Every line the run's feed would take.
             */
            const lines: { readonly kind?: unknown; readonly problem?: unknown }[] = [];
            await writeTheRecordOrNoteTheProblem({
              runFolder: join(
                folder.path,
                'no-such-folder',
              ),
              sessionFile: join(
                folder.path,
                'a-session.jsonl',
              ),
              note: function note(line: { readonly kind?: unknown },) {
                lines.push(line,);
              },
            },);
            // One line, which is the problem, and no throw: the run goes on past a record it could not write.
            expect(lines,).toHaveLength(1,);
            expect(lines[0]?.kind,).toBe('problem',);
            expect(String(lines[0]?.problem,),).toContain('could not be recorded',);
            expect(await readdir(folder.path,),).toEqual([],);
          },
        },),
        it({
          name: 'leaves no unfinished file behind when the record cannot be written',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A run folder that is not there, so the record cannot be written into it.
             */
            const missing = join(
              folder.path,
              'no-such-folder',
            );
            /**
             What the write failed with, when it failed.
             */
            let failed: unknown;
            try {
              await writeTheRecordOfASessionFile({
                runFolder: missing,
                sessionFile: join(
                  folder.path,
                  'a-session.jsonl',
                ),
              },);
            }
            catch (error) {
              failed = error;
            }
            expect(failed,).toBeInstanceOf(Error,);
            expect(await readdir(folder.path,),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
