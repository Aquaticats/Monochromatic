// The command that answers "anything so far?".
//
// One run prints, for this boot: when the boot began, when the watcher started, every counter now beside
// its value at boot, every counter that rose, every finding since the boot began with its tier, every line
// that only looked like a sign, and the sources this machine does not let the watcher read. "Nothing was
// seen" is then a sentence a reader can check, because what was looked at is on the same page.
//
// Exit status: 0 when nothing was recorded since the boot began, 1 when at least one finding was. A reader
// who pipes it into a script gets the answer without reading the text.

import {
  bootStartIso,
  readBootClock,
} from './clock.ts';
import { readCounters, } from './counters.ts';
import { commandPath, } from './commands.ts';
import {
  MAX_SHOWN_LINE_CHARS,
  MILLISECONDS_PER_SECOND,
  SCREEN_COUNTED,
} from './constants.ts';
import {
  NOT_FOUND,
  pairsOf,
  type Found,
} from './found.ts';
import { resolvePaths, } from './paths.ts';
import type { JournalReader, } from './journal-reader.ts';
import {
  liveTree,
  type TreeReader,
} from './read-tree.ts';
import { screenOf, } from './screen.ts';
import { withoutSupersededResets, } from './superseded-reset-findings.ts';
import {
  machineCheckFolders,
  NO_OPTIONAL_READS,
  SOURCE_STATE_ORDER,
  sourcesWithState,
  surveySources,
} from './sources/index.ts';
import {
  readJson,
  readJsonLines,
} from './state-files.ts';
import type {
  CounterSnapshot,
  Finding,
  Paths,
  SourceReport,
  WatchState,
} from './types.ts';

/**
 The interrupt rows the answer prints, in the order a reader reads them.
 */
const SHOWN_ROWS = [
  'MCE',
  'MCP',
  'THR',
  'DFR',
] as const;

/**
 What the since-boot command prints, and what it found.
 */
export type SinceBootReport = {
  /**
   Every line, in the order a reader should read them.
   */
  readonly lines: readonly string[];
  /**
   The findings recorded since this boot began.
   */
  readonly findings: readonly Finding[];
};

/**
 Says, on standard error, that a state file was there and could not be read, so a reader does not mistake an
 empty answer for a clean one.
 
 @param error - the caught value
 
 @example
 ```ts
 reportUnreadable(new Error('Unexpected end of JSON input',),);
 ```
 */
function reportUnreadable(error: unknown,): void {
  process.stderr
    .write(`hardware-error-watch: a state file could not be read, so this answer rests on what is readable: ${String(error,)}\n`,);
}

/**
 Names every counter, with its value at the boot baseline beside its value now.
 
 Every counter is printed, not only the ones that moved: an unchanged line is what makes a zero a fact the
 reader can see rather than a silence, and on this machine that is over two hundred machine-check block
 counters.
 
 @param boot - the baseline
 
 @param now - the reading now
 
 @returns one line per interrupt row, one heading per group of counters, and one line per counter

 @example
 ```ts
 counterLines({ boot, now, },); // ['MCE 0 -> 0 (unchanged)', 'THR 0 -> 3', ...]
 ```
 */
export function counterLines({
  boot,
  now,
}: Readonly<{
  boot: CounterSnapshot;
  now: CounterSnapshot;
}>): readonly string[] {
  /**
   The lines gathered so far.
   */
  const lines: string[] = [];
  for (const row of SHOWN_ROWS) {
    /**
     The row's value at the baseline.
     */
    const from = boot.interrupts[row];
    /**
     The row's value now.
     */
    const to = now.interrupts[row];
    lines.push(`${row} ${String(from,)} -> ${String(to,)}${to === from ? ' (unchanged)' : ''}${row === 'MCP' ? ' (the polling timer, not errors)' : ''}`,);
  }
  /**
   One heading and its counters, appended in turn.
   */
  const groups: readonly Readonly<{
    heading: string;
    counters: Readonly<Record<string, number>>;
    baseline: Readonly<Record<string, number>>;
  }>[] = [
    {
      heading: `machine-check block counters (${String(Object.keys(now.blockCounters,)
        .length,)}):`,
      counters: now.blockCounters,
      baseline: boot.blockCounters,
    },
    {
      heading: `pcie corrected-error counters (${String(Object.keys(now.aerCounters,)
        .length,)}):`,
      counters: now.aerCounters,
      baseline: boot.aerCounters,
    },
    {
      heading: `pcie uncorrectable-error counters (${String(Object.keys(now.aerUncorrectableCounters,)
        .length,)}):`,
      counters: now.aerUncorrectableCounters,
      baseline: boot.aerUncorrectableCounters,
    },
  ];
  for (const group of groups) {
    if (Object.keys(group.counters,)
      .length
      === 0) continue;
    lines.push(group.heading,);
    for (const [name, to,] of pairsOf(group.counters,)) {
      /**
       The counter's value at the baseline, which a tree that changed size may not hold.
       */
      const from = group.baseline[name] ?? 0;
      lines.push(`  ${name} ${String(from,)} -> ${String(to,)}${to === from ? ' (unchanged)' : ''}`,);
    }
  }
  return lines;
}

/**
 Groups findings by tier, kind and what each did with the screen, so a reader sees the shape before the
 detail and the count of what was never shown is a line of its own rather than a silence.
 
 @param findings - the findings since the boot began
 
 @returns one `count verdict kind` line per group, largest first, the counted ones marked

 @example
 ```ts
 findingCounts([finding,],); // ['1 attested machine-check', '3 observed fatal-signal (counted, not shown)']
 ```
 */
export function findingCounts(findings: readonly Finding[],): readonly string[] {
  /**
   One running count per tier, kind and screen.
   */
  const counts = new Map<string, number>();
  for (const finding of findings) {
    /**
     The tier, kind and screen this finding counts under: a counted finding is marked, because a person
     reading the counts has to learn that the machine saw it and the screen did not.
     */
    const key = `${finding.verdict} ${finding.kind}${screenOf(finding,) === SCREEN_COUNTED ? ` (${SCREEN_COUNTED}, not shown)` : ''}`;
    counts.set(
      key,
      (counts.get(key,) ?? 0) + 1,
    );
  }
  /**
   The counts, largest first, with the kind breaking a tie.
   */
  const ordered = [...counts.entries(),]
    .toSorted(function byCount(
      left: readonly [
        string,
        number
      ],
      right: readonly [
        string,
        number
      ],
    ) {
      return (right[1] - left[1]) || (left[0] < right[0] ? -1 : 1);
    },);
  /**
   One line per kind.
   */
  const lines: string[] = [];
  for (const [key, count,] of ordered) lines.push(`${String(count,)} ${key}`,);
  return lines;
}

/**
 The sentence each state of a source is named under, keyed by the state so a state added to the report cannot
 be left unread.
 */
const SOURCE_STATE_SENTENCES = {
  read: 'sources read',
  failed: 'sources whose command failed',
  'not-given': 'sources not given to the watcher',
  absent: 'sources absent on this machine',
  'not-permitted': 'sources this account may not read',
  'not-configured': 'sources with nothing to read yet',
} as const satisfies Readonly<Record<SourceReport['state'], string>>;

/**
 Prints one line per state of a source, then the reason beside every source that was not read, so "nothing was
 seen" is a claim the reader can check against the detectors this machine has and those it was not given.
 
 @param reports - the inventory the start recorded, or this command's own survey
 
 @returns the lines, in the order a reader reads them

 @example
 ```ts
 sourceLines(reports,);
 ```
 */
function sourceLines(reports: readonly SourceReport[],): readonly string[] {
  /**
   The lines gathered so far.
   */
  const lines: string[] = [];
  for (const state of SOURCE_STATE_ORDER) {
    /**
     The ids of the sources in this state.
     */
    const ids = sourcesWithState({
      reports,
      state,
    },);
    lines.push(`${SOURCE_STATE_SENTENCES[state]}: ${ids.length === 0 ? '(none)' : ids.join(',')}`,);
  }
  for (const report of reports) {
    if (report.state === 'read') continue;
    lines.push(`  ${report.id} (${report.state}): ${report.detail}`,);
  }
  return lines;
}

/**
 Looks a command up by name, as the survey takes it.
 
 @param name - the command's file name
 
 @returns where the command is, or the absence when the account has none

 @example
 ```ts
 await lookUpCommand('journalctl',);
 ```
 */
async function lookUpCommand(name: string,): Promise<Found<string>> {
  return await commandPath({ name, },);
}

/**
 Builds the whole answer.
 
 @param tree - the host being read
 
 @param paths - every location
 
 @param lookUp - looks a command up on the account's path
 
 @returns every line and the findings since boot

 @example
 ```ts
 await sinceBoot({ tree: liveTree(), paths, },);
 ```
 */
export async function sinceBoot({
  tree,
  paths,
  lookUp = lookUpCommand,
  journal,
}: Readonly<{
  tree: TreeReader;
  paths: Paths;
  lookUp?: (name: string) => Promise<Found<string>>;
  journal?: JournalReader;
}>): Promise<SinceBootReport> {
  /**
   This boot's clock.
   */
  const clock = await readBootClock({
    tree,
    files: {
      bootId: paths.bootId,
      stat: paths.stat,
      uptime: paths.uptime,
    },
  },);
  /**
   The state the watcher left, when it has run.
   */
  const saved = await readJson<WatchState>({
    path: paths.stateFile,
    onUnreadable: reportUnreadable,
  },);
  /**
   The state that belongs to this boot, when the file describes this boot.
   */
  const state = saved.found && (saved.value
    .bootId
    === clock.bootId) ? saved.value : undefined;
  /**
   Every counter, read now.
   */
  const now = await readCounters({
    tree,
    paths,
  },);
  /**
   The baseline the counters are compared with: this boot's start, or now when there is none.
   */
  const bootCounters = state === undefined ? now : state.bootCounters;
  /**
   Every recorded finding, before the ones from earlier boots are dropped.
   */
  const recordings = await readJsonLines<Finding>({
    path: paths.matchesLog,
    onUnreadable: reportUnreadable,
    onTornLine: reportUnreadable,
  },);
  /**
   The findings recorded since this boot began.
   */
  const recordedFindings: Finding[] = [];
  for (const recording of recordings) {
    if ((clock.bootTimeSeconds !== 0)
      && (Date.parse(recording.at,) < (clock.bootTimeSeconds
        * MILLISECONDS_PER_SECOND))) continue;
    recordedFindings.push(recording,);
  }
  /**
   The findings this answer counts, and how many recorded reset lines the clean ending superseded.
   */
  const {
    findings,
    supersededResets,
  } = await withoutSupersededResets({
    findings: recordedFindings,
    ...(journal === undefined ? {} : { journal, }),
    paths,
  },);
  /**
   The machine-check CPU count, when this kernel publishes the tree.
   */
  const cpus = (await tree.exists(paths.machineCheckRoot,))
    ? machineCheckFolders(await tree.list(paths.machineCheckRoot,),)
    : undefined;
  /**
   The inventory this start takes, when the saved state does not carry one.
   */
  const reports = state === undefined
    ? await surveySources({
      tree,
      paths,
      commandPath: lookUp,
      machineCheckCpus: cpus === undefined
        ? { found: false, }
        : {
          found: true,
          value: cpus.length,
        },
      bootTailLines: NOT_FOUND,
      optional: NO_OPTIONAL_READS,
    },)
    : state.sources;
  /**
   How many findings are hard evidence.
   */
  const attested = findings.filter(function isAttested(finding,) {
    return finding.verdict === 'attested';
  },)
    .length;
  /**
   How many findings are symptoms the screen's rule sent to the desktop.
   */
  const shown = findings.filter(function isShown(finding,) {
    return (finding.verdict === 'observed') && (screenOf(finding,) !== SCREEN_COUNTED);
  },)
    .length;
  /**
   How many findings are symptoms the screen did not show, which the log and this answer count instead.
   */
  const counted = findings.filter(function isCounted(finding,) {
    return screenOf(finding,) === SCREEN_COUNTED;
  },)
    .length;
  /**
   Every line this answer prints, in order.
   */
  const lines: string[] = [
    `boot ${clock.bootId} began ${bootStartIso(clock.bootTimeSeconds,) || 'at an unknown time'}; uptime ${String(Math.round(clock.uptimeSeconds,),)} s`,
    state === undefined
      ? 'the watcher has not written a state file for this boot, so it has not run in it; the counters below are read now and there is no baseline to compare them with'
      : `the watcher started ${state.startedAt}; reset verdict at that start: ${state.resetVerdict}: ${state.resetDetail}`,
    ...(supersededResets === 0 ? [] : [`the previous boot's journal now ends with systemd's shutdown writer, so ${String(supersededResets,)} recorded reset line${supersededResets === 1 ? '' : 's'} ${supersededResets === 1 ? 'is' : 'are'} no longer counted`,]),
    '',
    'counters, at boot -> now',
    ...counterLines({
      boot: bootCounters,
      now,
    },),
    `machine-check switches: check_interval=${String(now.machineCheck
      .checkIntervalSeconds,)} s ignore_ce=${now.machineCheck
        .ignoreCorrected ? '1' : '0'} dont_log_ce=${now.machineCheck
          .dontLogCorrected ? '1' : '0'} print_all=${now.machineCheck
            .printAll ? '1' : '0'} cpus=${String(now.machineCheck
              .cpus,)} banks-fully-disabled=${String(now.machineCheck
                .banksFullyDisabled
                .length,)}`,
    '',
    `findings since the boot began: ${String(findings.length,)}`,
    ...findingCounts(findings,),
  ];
  for (const finding of findings) lines.push(findingLine(finding,),);
  lines.push(
    '',
    'lines that only looked like signs, counted at the last pass',
  );
  for (const [key, count,] of Object.entries(state === undefined ? {} : state.lookalikes,)) {
    lines.push(`  ${String(count,)} ${key}`,);
  }
  lines.push(
    '',
    ...sourceLines(reports,),
    '',
    findings.length === 0
      ? 'nothing was seen since the boot began: no machine check, no hardware-error record, no checksum failure, and no counter rose'
      : `something was seen: ${String(attested,)} lines of hard evidence, ${String(shown,)} symptoms sent to the desktop, and ${String(counted,)} symptoms counted and not shown${counted === 0 ? '' : `; each counted one is in ${paths.matchesLog} and listed above with its line`}`,
  );
  return {
    findings,
    lines,
  };
}

/**
 Turns a finding into the one line the answer shows for it.
 
 @param finding - the finding
 
 @returns its time, tier, kind and what the screen did with it, and the cut line

 @example
 ```ts
 findingLine(finding,);
 ```
 */
export function findingLine(finding: Finding,): string {
  /**
   The finding's own words, cut to what a reader scans.
   */
  const message = finding.message
    .slice(
    0,
    MAX_SHOWN_LINE_CHARS,
    );
  /**
   What the screen did with this finding, which the line names so a reader of the list sees it per record.
   */
  const screen = screenOf(finding,) === SCREEN_COUNTED ? ` (${SCREEN_COUNTED}, not shown)` : '';
  return `${finding.at} ${finding.verdict} ${finding.kind}${screen}: ${message}${finding.unit === undefined ? '' : ` [${finding.unit}]`}`;
}
