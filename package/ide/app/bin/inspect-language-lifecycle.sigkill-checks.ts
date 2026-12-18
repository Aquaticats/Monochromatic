/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// sigkill checks for inspect-language-lifecycle.
import {
  isJsonObject,
  parseJsonAs
} from './json-boundary.ts';
import { join } from 'node:path';
import { writeFile } from 'node:fs/promises';
import { spawn } from 'node:child_process';
import { setTimeout as wait } from 'node:timers/promises';
import {
  results,
  binary,
  VALUE_30,
  MILLISECONDS_PER_SECOND,
  VALUE_2_000,
  VALUE_5
} from './inspect-language-lifecycle.disposable-projects.ts';
import {
  descendants,
  marked,
  surviving
} from './inspect-language-lifecycle.observation-helpers.ts';
import {
  cases,
  environment,
  record
} from './inspect-language-lifecycle.cases-and-records.ts';

/**
 Assert a parsed SIGKILL event object.

 @param value - The parsed JSON value.

 @returns Whether the value matches the shape.

 @internal
 */
function assertSigkillEvent(value: unknown): value is {
  readonly step?: unknown;
  readonly result: { readonly matched?: boolean }
} {
  return isJsonObject(value) && isJsonObject(value.result);
}
// region part 2: SIGKILL of the application process while a server is ready and has answered.
for (const item of cases) {
  /**
   The marker value.
   */
  const marker = `killed-${  item.name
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
    // The application process is ended from outside during this step.
      {
        label: 'idle',
        do: 'sleep',
        milliseconds: 600_000
      },
    ]
  };
  /**
   The plan path value.
   */
  const planPath = join(
    results,
    `${item.name  }.killed.plan.json`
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
   The child value.
   */
  const child = spawn(
    binary,
    [planPath],
    {
      env: environment,
      stdio: [
        'ignore',
        'pipe',
        'pipe'
      ]
    }
  );
  /**
   The output value.
   */
  let output = '';
  /**
   The log value.
   */
  let log = '';
  child.stdout
    .on(
    'data',
    function chunkCallback(chunk) { output += chunk; }
    );
  child.stderr
    .on(
    'data',
    function chunkCallback(chunk) { log += chunk; }
    );
  /**
   The ended value.
   */
  const ended = new Promise<{
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
    readonly code: number | null;
// oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- Mirrors node:child_process spawnSync returns, where status/code and signal are number | null and error is Error | undefined.
    readonly signal: NodeJS.Signals | null
  }>(function doneCallback(_resolve) { child.on(
    'exit',
    function codeCallback(
      code,
      signal
    ) {  _resolve({
      code,
      signal
    }); }
  ); });
  /**
   The answered function.
  
   @returns The answered result.
   */
  function answered(): boolean {
    return output.split('\n')
      .filter(Boolean)
      .some(function someLine(line) {
        try {
        /**
         The parsed event record of this line.
         */
          const event = parseJsonAs(
            line,
            assertSigkillEvent
          );
          return (event.step === 2) && (event.result
            .matched
            === true);
        }
        catch (error) {
          return false;
        }
      });
  }
  /**
   The deadline value.
   */
  const deadline = Date.now() + (((item.warm * 2)
    + VALUE_30)
    * MILLISECONDS_PER_SECOND);
  while ((!answered()) && (child.exitCode === null)
    && (Date.now() < deadline)) await wait(100);
  /**
   The hover answered value.
   */
  const hoverAnswered = answered();
  // Let background work that follows the first answer (cargo check, project loading) get under way.
  await wait(VALUE_2_000);
  /**
   The before value.
   */
  const before = (await descendants(child.pid));
  /**
   The marked before value.
   */
  const markedBefore = (await marked(marker));
  child.kill('SIGKILL');
  /**
   The outcome value.
   */
  const outcome = await ended;
  /**
   The ticks value.
   */
  const ticks: {
    readonly second: number;
    readonly descendants: readonly string[];
    readonly marked: readonly string[]
  }[] = [];
  /**
   The started value.
   */
  const started = Date.now();
  for (const second of [
    0,
    1,
    VALUE_5,
    10
  ]) {
    await wait(Math.max(
      0,
      (second * MILLISECONDS_PER_SECOND)
        - (Date.now() - started)
    ));
    ticks.push({
      second,
      descendants: (await surviving(before))
        .map(function mapEntry(entry) { return `${entry.pid  } ${  entry.name}`; }),
      marked: (await marked(marker))
    });
  }
  (await writeFile(
    join(
      results,
      `${item.name  }.killed.events.jsonl`
    ),
    output
  ));
  (await writeFile(
    join(
      results,
      `${item.name  }.killed.log.txt`
    ),
    log
  ));
  /**
   The last value.
   */
  const last = ticks.at(-1);
  if (last === undefined) throw new Error('No tick was recorded after the application was ended');
  /**
   The first empty value.
   */
  const firstEmpty = ticks.find(function findTick(tick) {
    return (tick.descendants
      .length
      === 0) && (tick.marked
        .length
        === 0);
  })
    ?.second;
  (await record({
    name: `${item.name  } SIGKILL of the application`,
    checks: [
      [
        'the server answered a hover before the application was ended',
        hoverAnswered
      ],
      [
        'the application was ended by SIGKILL',
        outcome.signal === 'SIGKILL'
      ],
      [
        'a bubblewrap process and a server process were running',
        before.some(function someEntry(entry) { return entry.name === 'bwrap'; }) && (before.length >= 2)
          && (markedBefore.length > 0)
      ],
      [
        'no descendant of the application is left after 10 s',
        last.descendants
          .length
          === 0
      ],
      [
        'no process with the session marker or inside the fixture is left after 10 s',
        last.marked
          .length
          === 0
      ],
    ],
    extra: {
      before: before.map(function mapEntry(entry) { return `${entry.pid  } ${
       entry.name
       } parent ${
       entry.parent}`; }),
      markedBefore,
      ticks,
      firstEmptySecond: firstEmpty
    }
  }));
  console.log(`     processes before: ${
     before.map(function mapEntry(entry) { return entry.name; })
       .join(', ')
     }; first empty tick: ${
     firstEmpty ?? 'none'
     } s`);
}
// endregion
