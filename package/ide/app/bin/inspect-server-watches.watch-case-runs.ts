/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// watch case runs for inspect-server-watches.
import { waitForChildExit } from './child-process-events.ts';
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { setTimeout as wait } from 'node:timers/promises';
import {
  readyFromEvents,
  stepEvent,
  stepOutcome,
  type ServerEvent
} from './server-watch-steps.ts';
import {
  sampleSeconds,
  MILLISECONDS_PER_SECOND,
  beforeSeconds,
  results,
  binary,
  VALUE_500
} from './inspect-server-watches.disposable-projects.ts';
import { descendants } from './inspect-server-watches.process-watch-rows.ts';
import {
  cases,
  type PlanStepWithAction,
  env,
  watchedInodes,
  inodes,
  summary
} from './inspect-server-watches.cases-and-watched-inodes.ts';

/**
 What one labelled step returned.

 @param label - The step label.

 @param events - The event stream.

 @param steps - The recorded steps.

 @returns The step result.

 @internal
 */
function outcome({
  label,
  events,
  steps
}: {
  readonly label: string;
  readonly events: readonly ServerEvent[];
  readonly steps: readonly PlanStepWithAction[]
}): ServerEvent['result'] {
  return stepOutcome({
    events,
    steps,
    label
  });
}

/**
 Assert a parsed event is ServerEvent.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
function assertServerEvent(value: unknown): value is ServerEvent {
  return isJsonObject(value);
}

for (const item of cases) {
  // The changed file starts each case with its original content, outside any watch the case can see.
  if (item.change) (await writeFile(
    join(
      item.project,
      item.change
        .file
    ),
    item.change
      .original
  ));
  /**
   The steps value.
   */
  const steps: PlanStepWithAction[] = item.change
    ? [
      {
        label: 'open',
        do: 'open',
        file: item.file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: 120
      },
      // A server registers its watchers once it has loaded the project; the IDE then scans and watches.
      ...(item.forward === true ? [{
        label: 'folders',
        do: 'folders',
        minimum: 1,
        seconds: 150
      }] : []),
      {
        label: 'baseline',
        do: 'diagnostics',
        minimum: 0,
        maximum: 0,
        seconds: 120
      },
      {
        label: 'load',
        do: 'sleep',
        milliseconds: sampleSeconds * MILLISECONDS_PER_SECOND
      },
      {
        label: 'change',
        do: 'write',
        file: item.change
          .file,
        text: item.change
          .changed
      },
      {
        label: 'updated',
        do: 'diagnostics',
        minimum: 1,
        maximum: 100,
        seconds: 60
      },
      {
        label: 'close',
        do: 'close'
      },
    ]
    : [
      {
        label: 'open',
        do: 'open',
        file: item.file
      },
      {
        label: 'ready',
        do: 'ready',
        seconds: 120
      },
      {
        label: 'load',
        do: 'sleep',
        milliseconds: beforeSeconds * MILLISECONDS_PER_SECOND
      },
      {
        label: 'close',
        do: 'close'
      },
    ];
  /**
   The plan value.
   */
  const plan = {
    project: item.project,
    ...(((item.extra_languages !== undefined) && (item.extra_languages !== '')) ? { extra_languages: item.extra_languages } : {}),
    ...(item.change ? { forward_file_changes: item.forward } : {}),
    steps
  };
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${item.name  }.plan.json`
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
  const run = spawn(
    item.binary ?? binary,
    [planPath],
    {
      env,
      stdio: [
        'ignore',
        'pipe',
        'pipe'
      ]
    }
  );
  /**
   The stdout value.
   */
  let stdout = '';
  /**
   The stderr value.
   */
  let stderr = '';
  run.stdout
    .on(
    'data',
    function chunkCallback(chunk) { stdout += chunk; }
    );
  run.stderr
    .on(
    'data',
    function chunkCallback(chunk) { stderr += chunk; }
    );
  /**
   The done value.
   */
  const done = waitForChildExit(run);
  /**
   The peaks value.
   */
  const peaks = new Map<string, {
    readonly comm: string;
    readonly instances: number;
    readonly watches: number
  }>();
  /**
   The sample start value.
   */
  const sampleStart = performance.now();
  /**
   The first watch seconds value.
   */
  let firstWatchSeconds: number | null = null;
  /**
   The kinds value.
   */
  const kinds: Record<string, Record<string, number>> = {};
  // The session's own process is the loop condition: its exit is what ends the sampling.
  while ((run.exitCode === null) && (run.signalCode === null)) {
    for (const row of (await descendants(run.pid))) {
      /**
       The key value.
       */
      const key = row.comm;
      /**
       The previous value.
       */
      const previous = peaks.get(key) ?? {
        comm: row.comm,
        instances: 0,
        watches: 0
      };
      peaks.set(
        key,
        {
          comm: row.comm,
          instances: Math.max(
            previous.instances,
            row.instances
          ),
          watches: Math.max(
            previous.watches,
            row.watches
          )
        }
      );
      if ((row.watches > 0) && (firstWatchSeconds === null)) firstWatchSeconds = Math.round((performance.now() - sampleStart) / MILLISECONDS_PER_SECOND);
      if ((row.watches > 0) && (row.watches >= previous.watches)) {
        /**
         The counted value.
         */
        const counted: Record<string, number> = {};
        for (const inode of (await watchedInodes(row.pid))) {
          /**
           The kind value.
           */
          const kind = inodes.get(item.project)
            ?.get(inode)
            ?? 'outside the project';
          counted[kind] = (counted[kind] ?? 0) + 1;
        }
        kinds[row.comm] = counted;
      }
    }
    await wait(VALUE_500);
  }
  /**
   The anonymous value.
   */
  const { code: status } = await done;
  (await writeFile(
    join(
      results,
      `${item.name  }.events.jsonl`
    ),
    stdout
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.stderr.txt`
    ),
    stderr
  ));
  /**
   The events value.
   */
  const events = stdout.split('\n')
    .filter(Boolean)
    .map(function mapLine(line): ServerEvent { return parseJsonAs({
      text: line,
      guard: assertServerEvent
    }); });
  /**
   The ready value.
   */
  const ready = readyFromEvents({
    events,
    steps
  });

/**
   The change step records when the file was written; the updated step records when the wait ended.
   */
  const updated = stepEvent({
    events,
    steps,
    label: 'updated'
  });
  /**
   The changed value.
   */
  const changed = stepEvent({
    events,
    steps,
    label: 'change'
  });
  /**
   The updated after value.
   */
  const updatedAfter = (updated?.result
    ?.within
    === true)
    && (changed !== undefined) ? updated.ms - changed.ms : null;
  /**
   The processes value.
   */
  const processes = [...peaks.values()].toSorted(function sortLeft(
    left,
    right
  ) { return right.watches - left.watches; });
  /**
   The total watches value.
   */
  const totalWatches = processes.reduce(
    function reduceSum(
      sum,
      row
    ) { return sum + row.watches; },
    0
  );
  /**
   The record value.
   */
  const record = {
    name: item.name,
    exit: status,
    ready,
    total_watches: totalWatches,
    processes,
    watched_kinds: kinds,
    first_watch_seconds: firstWatchSeconds,
    folders: outcome({
      label: 'folders',
      events,
      steps
    }),
    baseline: outcome({
      label: 'baseline',
      events,
      steps
    }),
    updated: outcome({
      label: 'updated',
      events,
      steps
    }),
    updated_after_ms: updatedAfter
  };
  summary.cases
    .push(record);
  console.log(JSON.stringify({
    name: record.name,
    exit: status,
    ready,
    total_watches: totalWatches,
    processes: processes.filter(function filterRow(row) { return row.instances > 0; })
      .map(function mapRow(row) { return `${row.comm  }=${  row.watches  } watches/${  row.instances  } instances`; })
      .join(', '),
    watched_kinds: kinds,
    folders: record.folders,
    baseline_within: record.baseline
      ?.within
      ?? null,
    updated_within: record.updated
      ?.within
      ?? null,
    updated_after_ms: updatedAfter
  }));
}
