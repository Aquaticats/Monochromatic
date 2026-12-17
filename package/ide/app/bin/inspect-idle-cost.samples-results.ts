/* oxlint-disable eslint/no-await-in-loop -- The script drives one browser, IDE or compositor session, and each step reads the state the previous step produced. */
// samples results for inspect-idle-cost.
import {
  readFile,
  rm,
  stat,
  writeFile
} from 'node:fs/promises';
import { setTimeout as wait } from 'node:timers/promises';
import { withoutColourSequences } from './language-log-records.ts';
import { listedDirectoryPath } from './directory-snapshot-path.ts';
import { median } from './median.ts';
import { join } from 'node:path';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import {
  isPrintedDecimal,
  isPrintedWholeNumber,
  reportedColumns
} from './strace-summary.ts';
import {
  MILLISECONDS_PER_SECOND,
  artifact,
  profile,
  runs,
  seconds,
  variants,
  folderCounts,
  VALUE_3,
  VALUE_5
} from './inspect-idle-cost.setup.ts';
import {
  cpuTicks,
  io,
  pressure,
  stampOf,
  differences,
  inotifyWatches,
  round,
  ticksPerSecond
} from './inspect-idle-cost.fixtures-and-probes.ts';
import {
  live,
  session
} from './inspect-idle-cost.session-and-wait.ts';
/**
 One sample of the idle IDE over the interval. `rejected` names why the interval cannot be used:
 the IDE logs every safety reread, so a silence longer than one sweep plus a second means the IDE or
 the whole host stood still for part of the interval, and its counts would understate the cost.
 */
type IdleSample = {
  readonly inotify_watches: number;
  readonly cpu_ms_per_s: number;
  readonly read_calls_per_s: number;
  readonly read_bytes_per_s: number;
  readonly listings_per_s: number;
  readonly directories_listed: number;
  readonly sweeps_started: number;
  readonly sweep_gap_median_s?: number;
  readonly longest_silence_s: number;
  readonly log_lines_per_s: number;
  readonly log_bytes_per_s: number;
  readonly host_load: number;
  readonly pressure_before: Record<string, number>;
  readonly pressure_after: Record<string, number>;
  rejected?: string;
};
/**
 The sample function.

 @param sweep - The sweep argument.

 @returns The sample result.
 */
function sample(sweep: number) {
  return async function pidCallback(
    pid: string,
    logPath: string
  ): Promise<IdleSample> {
  /**
   The before value.
   */
    const before = {
      ticks: (await cpuTicks(pid)),
      io: (await io(pid)),
      log: (await stat(logPath))
        .size,
      at: performance.now(),
      wall: Date.now(),
      load: (await readFile(
        '/proc/loadavg',
        'utf8'
      ))
        .split(' ')[0],
      pressure: await pressure()
    };
    await wait(seconds * MILLISECONDS_PER_SECOND);
  /**
   The elapsed value.
   */
    const elapsed = (performance.now() - before.at) / MILLISECONDS_PER_SECOND;
  /**
   The after value.
   */
    const after = {
      ticks: (await cpuTicks(pid)),
      io: (await io(pid)),
      wall: Date.now(),
      pressure: await pressure()
    };
  /**
   The appended value.
   */
    const appended = withoutColourSequences((await readFile(
      logPath,
      'utf8'
    ))
      .slice(before.log));
  /**
   The lines value.
   */
    const lines = appended.split('\n')
      .filter(Boolean);
  /**
   The own value.
   */
    const own = lines.filter(function filterLine(line) {
      return line.includes('ide_app::') || line.includes('monochromatic_ide::'); 
    });
  /**
   The stamps value.
   */
    const stamps = [
      before.wall,
      ...own.map(function mapStamp(line) { return stampOf(line); })
        .filter(function checkFinite(value) { return Number.isFinite(value); }),
      after.wall
    ];
  /**
   The silence value.
   */
    const silence = Math.max(...differences(stamps)) / MILLISECONDS_PER_SECOND;
  /**
   The sweeps value.
   */
    const sweeps = own.filter(function filterLine(line) {
      return line.includes('started the safety reread'); 
    })
      .map(function mapStamp(line) { return stampOf(line); });
  /**
   The gaps value.
   */
    const gaps = differences(sweeps)
      .toSorted(function sortLeft(
        left,
        right
      ) { return left - right; });
  /**
   The listed value.
   */
    const listed = own.filter(function filterLine(line) {
      return line.includes('read directory snapshot'); 
    });
    return {
      inotify_watches: (await inotifyWatches(pid)),
      cpu_ms_per_s: round({
        value: (((after.ticks - before.ticks) * MILLISECONDS_PER_SECOND)
          / ticksPerSecond) / elapsed,
        digits: 2
      }),
      read_calls_per_s: round({
        value: (after.io
          .syscr
          - before.io
            .syscr) / elapsed,
        digits: 1
      }),
      read_bytes_per_s: Math.round((after.io
        .rchar
        - before.io
          .rchar) / elapsed),
      listings_per_s: round({
        value: listed.length / elapsed,
        digits: 2
      }),
      directories_listed: new Set(listed.map(function directoryPath(entry) { return listedDirectoryPath(entry); })).size,
      sweeps_started: sweeps.length,
      ...(gaps.length === 0 ? {} : { sweep_gap_median_s: round({
        value: (median(gaps) ?? 0) / MILLISECONDS_PER_SECOND,
        digits: 2
      }) }),
      longest_silence_s: round({
        value: silence,
        digits: 2
      }),
      log_lines_per_s: round({
        value: lines.length / elapsed,
        digits: 1
      }),
      log_bytes_per_s: Math.round(Buffer.byteLength(appended) / elapsed),
      host_load: Number(before.load),
      pressure_before: before.pressure,
      pressure_after: after.pressure,
      ...(silence > (sweep
        + 1) ? { rejected: `the IDE logged nothing for ${  round({
        value: silence,
        digits: 1
      })
         } s, longer than one ${
         sweep
         } s sweep plus 1 s` } : {}),
    };
  };
}

/**
 The `ATTEMPTS` constant.
 */
const ATTEMPTS = 4;
/**
 One measured row of the results file: a sample, or the system call counts of the strace run.
 */
type IdleRow = {
  readonly sweep_s: number;
  readonly folders: number;
  readonly run: number | string;
  readonly attempt?: number;
  readonly forced_close?: boolean;
  readonly calls_per_s?: Record<string, number>;
  readonly inotify_watches?: number;
  readonly cpu_ms_per_s?: number;
  readonly read_calls_per_s?: number;
  readonly read_bytes_per_s?: number;
  readonly listings_per_s?: number;
  readonly directories_listed?: number;
  readonly sweeps_started?: number;
  readonly sweep_gap_median_s?: number;
  readonly longest_silence_s?: number;
  readonly log_lines_per_s?: number;
  readonly log_bytes_per_s?: number;
  readonly host_load?: number;
  readonly pressure_before?: Record<string, number>;
  readonly pressure_after?: Record<string, number>;
  readonly rejected?: string;
};
/**
 The results value.
 */
export const results: IdleRow[] = [];
/**
 The save function.

 */
async function save(): Promise<void> {
  (await writeFile(
    join(
      artifact,
      'results.json'
    ),
    JSON.stringify(
      {
        profile,
        seconds,
        runs,
        variants: variants.map(function mapItem(item) { return item.sweep; }),
        results
      },
      null,
      2
    )
  ));
}
{
  /**
   The  finally cleanup value.
   */
  await using _finallyCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {

      (await rm(
        live,
        {
          recursive: true,
          force: true
        }
      ));

    }
  };

  for (const count of folderCounts) {
    // Builds alternate within each run, so slow drift of the host load affects both alike.
    for (let run = 1; run <= runs; run++) {
      for (const variant of variants) {
        for (let attempt = 1; attempt <= ATTEMPTS; attempt++) {
          /**
           The tag value.
           */
          const tag = `${variant.sweep  }s-${
             count
             }-run${
             run
             }${attempt === 1 ? '' : `-try${  attempt}`}`;
          /**
           The anonymous value.
           */
          const {
            value,
            forced_close
          } = await session({
            variant,
            count,
            tag,
            measure: sample(variant.sweep)
          });
          /**
           The row value.
           */
          const row: IdleRow = {
            sweep_s: variant.sweep,
            folders: count,
            run,
            attempt,
            ...value,
            forced_close
          };
          if (forced_close && ((row.rejected === undefined) || (row.rejected === ''))) row.rejected = 'the IDE did not close when asked, so it had stalled';
          results.push(row);
          (await save());
          console.log(JSON.stringify(row));
          if ((row.rejected === undefined) || (row.rejected === '')) break;
        }
      }
    }
    for (const variant of variants) {
/**
       One further run under strace counts every system call; its CPU time is not comparable and not recorded.
       */
      const tag = `${variant.sweep  }s-${
         count
         }-strace`;
      /**
       The summary path value.
       */
      const summaryPath = join(
        artifact,
        `strace-${  tag
           }.txt`
      );
      /**
       The anonymous value.
       */
      const { value: calls } = await session({
        variant,
        count,
        tag,
        measure: async function measurePid(pid) {
          /**
           The tracer value.
           */
          const tracer = spawn(
            'strace',
            [
              '--follow-forks',
              '--summary-only',
              `--attach=${  pid}`,
              `--output=${  summaryPath}`
            ],
            { stdio: 'ignore' }
          );
          /**
           The done value.
           */
          const done = once(
            tracer,
            'exit'
          );
          /**
           The started value.
           */
          const started = performance.now();
          await wait(seconds * MILLISECONDS_PER_SECOND);
          /**
           The elapsed value.
           */
          const elapsed = (performance.now() - started) / MILLISECONDS_PER_SECOND;
          tracer.kill('SIGINT');
          await done;
          /**
           The counted value.
           */
          const counted: Record<string, number> = {};
          for (const line of (await readFile(
            summaryPath,
            'utf8'
          ))
            .split('\n')) {
            /**
             The row value.
             */
            const row = reportedColumns(line);
            /**
             The seconds value.
             */
            const printedSeconds = row[0] ?? '';
            /**
             The calls value.
             */
            const printedCalls = row[VALUE_3] ?? '';
            /**
             The name value.
             */
            const name = row.at(-1) ?? '';
            if ((row.length >= VALUE_5) && isPrintedDecimal(printedSeconds)
              && isPrintedWholeNumber(printedCalls)) counted[name] = round({
                value: Number(printedCalls) / elapsed,
                digits: 1
              });
          }
          return counted;
        }
      });
      results.push({
        sweep_s: variant.sweep,
        folders: count,
        run: 'strace',
        calls_per_s: calls
      });
      (await save());
      /**
       The shown value.
       */
      const shown = [
        'openat',
        'getdents64',
        'read',
        'statx',
        'newfstatat',
        'readlink',
        'close',
        'write',
        'futex',
        'total'
      ].map(function mapName(name) { return `${name  }=${  calls[name] ?? 0}`; })
        .join(' ');
      console.log(`${JSON.stringify({
        sweep_s: variant.sweep,
        folders: count,
        run: 'strace'
      })  } ${
         shown}`);
    }
  }

}
