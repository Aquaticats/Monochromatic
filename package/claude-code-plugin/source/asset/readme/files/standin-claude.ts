#!/usr/bin/env node

/**
 Stand-in for `claude` in the README recordings: answers only the invented
 tasks of these scenarios and makes the spawn-state changes of the
 `claude-spawn` plugin's SessionStart and Stop hooks.

 @module
 */

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  homedir,
} from 'node:os';
import {
  join,
} from 'node:path';

/**
 Spawn state record written by `spawn-claude`.
 */
type SpawnRecord = {
  readonly spawnId: string;
  readonly sessionId: string;
  readonly transcriptPath: string;
  readonly parentSessionId: string;
  readonly status: 'running' | 'stopped';
  readonly lastMessage: string;
};

/**
 One invented task this stand-in answers.
 */
type Task = {
  readonly extraArgs: readonly string[];
  readonly sessionId: string;
  readonly answer: string;
  readonly changedFile?: {
    readonly path: string;
    readonly content: string;
  };
};

/**
 Tasks these recordings answer, keyed by prompt.
 */
const TASKS: ReadonlyMap<string, Task> = new Map([
  [
    'Add a retry to fetchPage',
    {
      extraArgs: [],
      sessionId: 'child-session-1',
      answer: 'Added one retry to fetchPage in fetch-page.ts.',
      changedFile: {
        path: 'fetch-page.ts',
        content: [
          'export function fetchPage(url: string) {',
          '  return fetch(url).catch(function retry() {',
          '    return fetch(url);',
          '  });',
          '}',
          '',
        ].join('\n',),
      },
    },
  ],
  [
    'summarise NOTES.md',
    {
      extraArgs: [
        '--model',
        'sonnet',
      ],
      sessionId: 'child-session-2',
      answer: 'Retry the fetch, cache the lookup, keep two seconds.',
    },
  ],
]);

/**
 Writes one line to standard output.

 @param text - line content without its newline
 */
function writeLine(text: string,): void {
  process.stdout
    .write(`${text}\n`,);
}

/**
 Reports an unexpected request and ends.

 @param detail - what the stand-in could not answer
 */
function fail(detail: string,): never {
  process.stderr
    .write(`claude (stand-in): ${detail}\n`,);
  process.exit(2,);
}

/**
 Whether a value is a spawn state record.

 @param value - value read from a spawn state file

 @returns whether value has every record field
 */
function isSpawnRecord(value: unknown,): value is SpawnRecord {
  if (((typeof value) !== 'object')
    || (value === null)
    || Array.isArray(value,))
    return false;
  if ((!('spawnId' in value))
    || (!('sessionId' in value))
    || (!('transcriptPath' in value))
    || (!('parentSessionId' in value))
    || (!('status' in value))
    || (!('lastMessage' in value)))
    return false;
  return ((typeof value.spawnId) === 'string')
    && ((typeof value.sessionId) === 'string')
    && ((typeof value.transcriptPath) === 'string')
    && ((typeof value.parentSessionId) === 'string')
    && ((value.status === 'running')
      || (value.status === 'stopped'))
    && ((typeof value.lastMessage) === 'string');
}

/**
 Arguments after the program name.
 */
const args = process.argv
  .slice(2,);
/**
 Prompt at the end of the argument list.
 */
const prompt = args.at(-1,);
/**
 Invented task selected by the prompt, when known.
 */
const task = prompt === undefined ? undefined : TASKS.get(prompt,);
if ((task === undefined)
  || (JSON.stringify(task.extraArgs,) !== JSON.stringify(args.slice(
    0,
    -1,
  ),)))
  fail(`unexpected request: ${JSON.stringify(args,)}`,);
/**
 Spawn identifier handed to the child by `spawn-claude`.
 */
const spawnId = process.env
  .CLAUDE_SPAWN_ID;
if ((spawnId === undefined) || (spawnId === ''))
  fail('CLAUDE_SPAWN_ID is missing',);
/**
 Spawn generation inherited by the child, if any.
 */
const spawnDepth = process.env
  .CLAUDE_SPAWN_DEPTH;

/**
 Directory holding invented session transcripts.
 */
const transcriptDirectory = join(
  homedir(),
  '.claude',
  'projects',
  'notes',
);
/**
 Transcript path the child SessionStart hook reports for this session.
 */
const transcriptPath = join(
  transcriptDirectory,
  `${task.sessionId}.jsonl`,
);
await mkdir(
  transcriptDirectory,
  { recursive: true, },
);
await writeFile(
  transcriptPath,
  `${JSON.stringify({
    sessionId: task.sessionId,
    prompt,
  },)}\n`,
);
writeLine(`claude (stand-in): CLAUDE_SPAWN_DEPTH=${spawnDepth ?? ''} CLAUDE_SPAWN_ID=${spawnId}`);
writeLine(`claude (stand-in): prompt: ${prompt}`);

/**
 Directory the plugin's SessionStart hook maps process ids in.
 */
const byPidDirectory = join(
  homedir(),
  '.claude',
  'spawn-results',
  '.by-pid',
);
await mkdir(
  byPidDirectory,
  { recursive: true, },
);
await writeFile(
  join(
    byPidDirectory,
    String(process.pid,),
  ),
  JSON.stringify({
    sessionId: task.sessionId,
    transcriptPath,
  },),
);

/**
 Spawn state file created by `spawn-claude`.
 */
const recordPath = join(
  homedir(),
  '.claude',
  'spawn-results',
  'spawns',
  `${spawnId}.json`,
);
/**
 Parsed value of the spawn state file before validation.
 */
const parsed: unknown = JSON.parse(
  await readFile(
    recordPath,
    'utf8',
  ),
);
if (!isSpawnRecord(parsed,))
  fail(`spawn state at ${recordPath} is not a spawn record`,);
/**
 Unclaimed spawn state before the child's SessionStart hook claims it.
 */
const initial = parsed;
if ((initial.spawnId !== spawnId) || (initial.sessionId !== '')
  || (initial.status !== 'running'))
  fail('the spawn state is not an unclaimed running record',);
/**
 Spawn state after the SessionStart claim.
 */
const claimed = {
  ...initial,
  transcriptPath,
  sessionId: task.sessionId,
};
await writeFile(
  recordPath,
  JSON.stringify(claimed,),
);
writeLine(`claude (stand-in): claimed spawn record as ${task.sessionId}`);
if (task.changedFile !== undefined) {
  await writeFile(
    join(
      process.cwd(),
      task.changedFile
        .path,
    ),
    task.changedFile
      .content,
  );
}

await writeFile(
  recordPath,
  JSON.stringify({
    ...claimed,
    status: 'stopped',
    lastMessage: task.answer,
  },),
);
writeLine(`claude (stand-in): answered: ${task.answer}`);
