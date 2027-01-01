/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// quiet shutdown checks for inspect-language-lifecycle.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import { join } from 'node:path';
import {
  readdir,
  writeFile
} from 'node:fs/promises';
import { setTimeout as wait } from 'node:timers/promises';
import { spawnProcess } from './async-child-process.ts';
import {
  isBareShutdownError,
  levelOf
} from './language-log-records.ts';
import { pathExists } from './async-file-system.ts';
import {
  results,
  binary,
  VALUE_64,
  BYTES_PER_KIBIBYTE,
  base,
  VALUE_300
} from './inspect-language-lifecycle.disposable-projects.ts';
import {
  logRecords,
  bareLevels,
  helixShapes,
  marked
} from './inspect-language-lifecycle.observation-helpers.ts';
import {
  cases,
  environment,
  record
} from './inspect-language-lifecycle.cases-and-records.ts';

/**
 Assert a parsed event is LifecycleEvent.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
function assertLifecycleEvent(value: unknown): value is LifecycleEvent {
  return isJsonObject(value);
}
/**
 How long the server and sandbox processes of a quiet shutdown may take to end after the application exited.
 */
const SHUTDOWN_GRACE_MILLISECONDS = 10_000;
/**
 How often the wait looks for them again.
 */
const SHUTDOWN_POLL_MILLISECONDS = 100;
/**
 region part 1: open, one request, close, and the worker's own shutdown.
 The records of the inspection binary's event stream, one JSON object per line; only the fields read here are named.
 */
type LifecycleEvent = {
  readonly step?: unknown;
  readonly result?: { matched?: boolean };
  readonly reply?: { outcome: { text?: string } };
};
for (const item of cases) {
  /**
   The marker value.
   */
  const marker = `quiet-${  item.name
     }-${
     process.pid}`;
  /**
   The plan value.
   */
  const plan = {
    project: item.project,
    extra_languages: item.definition(marker),
    steps: [
      {
        label: 'open',
        do: 'open',
        file: item.file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: item.warm
      },
      {
        label: 'hover',
        do: 'request',
        kind: 'hover',
        at: item.at,
        until: 'hover',
        seconds: item.warm
      },
      {
        label: 'close',
        do: 'close'
      },
    ]
  };
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${item.name  }.quiet.plan.json`
  );
  (await writeFile(
    planPath,
    JSON.stringify(
      plan,
      null,
      2
    )
  ));
  /**
   The run value.
   */
  const run = (await spawnProcess({
    program: binary,
    args: [planPath],
    options: {
      encoding: 'utf8',
      env: environment,
      maxBuffer: VALUE_64 * BYTES_PER_KIBIBYTE
        * BYTES_PER_KIBIBYTE
    }
  }));
  (await writeFile(
    join(
      results,
      `${item.name  }.quiet.events.jsonl`
    ),
    run.stdout ?? ''
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.quiet.log.txt`
    ),
    run.stderr ?? ''
  ));
  if (run.error) throw run.error;
  /**
   The events value.
   */
  const events = (run.stdout ?? '').split('\n')
    .filter(Boolean)
    .map(function mapLine(line): LifecycleEvent { return parseJsonAs({
      text: line,
      guard: assertLifecycleEvent
    }); });
  /**
   The steps value.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The hover text value.
   */
  const hoverText = events.flatMap(function flatMapEvent(event) {
    return (event.reply ? [event.reply
      .outcome
      .text
      ?? ''] : []);
  })
    .join('\n');
  /**
   The lines value.
   */
  const lines = logRecords(run.stderr ?? '');
  /**
   The errors value.
   */
  const errors = lines.filter(function filterLine(line) {
    return levelOf(line) === 'ERROR'; 
  });
  /**
   The bare value.
   */
  const bare = lines.filter(function filterLine(line) {
    return isBareShutdownError(line) && bareLevels.has(levelOf(line)); 
  });
/**
   Each re-labelled record with its level; one at WARN or ERROR fails, as any ERROR record does.
   */
  const relabelled = lines.flatMap(function flatMapLine(line) {
    return helixShapes.filter(function filterValue([, matches]) {
      return matches(line); 
    })
      .map(function mapShape([shape]): {
        readonly shape: string;
        readonly level: ReturnType<typeof levelOf>;
        readonly line: string
      } { return ({
        shape,
        level: levelOf(line),
        line
      }); });
  });
  /**
   The loud value.
   */
  const loud = relabelled.filter(function filterEntry(entry) {
    return ((typeof entry.level) === 'symbol') || (![
      'INFO',
      'DEBUG'
    ].includes(entry.level));
  });
  /**
   The shapes value.
   */
  const shapes = Object.fromEntries(helixShapes.map(function mapShape([shape]) {
    return [
      shape,
      relabelled.filter(function filterEntry(entry) { return entry.shape === shape; })
        .map(function mapEntry(entry) { return entry.level; })
    ];
  }));
  /**
   The state value.
   */
  const state = join(
    base,
    'app-cache',
    'monochromatic-ide',
    'language'
  );
  /**
   The confined value.
   */
  const confined = (await pathExists(state))
    && (await readdir(
      state,
      {
        recursive: true,
        encoding: 'utf8'
      }
    ))
      .some(function somePath(path) { return path.endsWith(item.server); });
  /**
   The left value; the processes may still be ending just after the application exited.
   */
  let left = (await marked(marker));
  /**
   When the wait for them to end stops.
   */
  const leftDeadline = Date.now() + SHUTDOWN_GRACE_MILLISECONDS;
  while ((left.length > 0) && (Date.now() < leftDeadline)) {
    await wait(SHUTDOWN_POLL_MILLISECONDS);
    left = (await marked(marker));
  }
  (await record({
    name: `${item.name  } quiet shutdown`,
    checks: [
      [
        'the application process exited with status 0',
        run.status === 0
      ],
      [
        'every step was recorded',
        steps.length
          === plan.steps
            .length
      ],
      [
        'hover names the called function',
        (steps[2]
          ?.result
          ?.matched
          === true) && hoverText.includes(item.hover)
      ],
      [
        'the server ran with private sandbox state',
        confined
      ],
      [
        `the log has no ERROR-level record (${  errors.length
           } found)`,
        errors.length === 0
      ],
      [
        `the log has no bare shutdown error (${  bare.length
           } found)`,
        bare.length === 0
      ],
      [
        `helix-lsp's healthy-server records are in the log below WARN (${  relabelled.length
           } found, ${
           loud.length
           } at WARN or above)`,
        (relabelled.length > 0) && (loud.length === 0)
      ],
      [
        'no server or sandbox process is left',
        left.length === 0
      ],
    ],
    extra: {
      errors,
      bare,
      warnings: lines.filter(function filterLine(line) { return levelOf(line) === 'WARN'; }),
      left,
      records: lines.length,
      shapes,
      relabelled: relabelled.map(function mapEntry(entry) { return entry.line
        .slice(
        0,
        VALUE_300
        ); })
    }
  }));
  for (const line of new Set([
    ...errors,
    ...bare,
    ...loud.map(function mapEntry(entry) { return entry.line; })
  ])) console.log(`     ${  line.slice(
    0,
    VALUE_300
  )}`);
  console.log(`     helix-lsp healthy-server records by shape, with their levels: ${  JSON.stringify(shapes)}`);
}
// endregion
