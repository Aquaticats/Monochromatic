// Probe for doc/troubleshooting/systemd-broadcast-activation-stamp-of-a-unit-that-ends-at-once.md.
//
// Two modes, because the record needs both a start it can re-run and a reading of records someone else kept:
//
//   node the-broadcast-activation-stamp-of-a-unit-that-ends-at-once-probe.ts arms <folder> [short] [live] [limit]
//       Starts scopes of three shapes on this account's user bus, each under `agent-work.slice` with a name, a process
//       limit and a memory limit of its own, and stops each one afterwards. A `busctl --user monitor` records the
//       manager's `PropertiesChanged` signals for the whole run, so each unit's activation instant is the manager's own
//       word for it. The harness holds its own `CLOCK_MONOTONIC` reading before and after each start, which is the
//       bracket the record compares each stamp with. Writes `the-starts.jsonl`, `the-monitor-lines.jsonl`,
//       `the-units.tsv`, `the-counts.json` and `the-counts.txt` into the folder.
//
//   node the-broadcast-activation-stamp-of-a-unit-that-ends-at-once-probe.ts records <file.jsonl> [more.jsonl ...]
//       Reads one or more files of `busctl monitor --json=short` messages as another round kept them, and prints one
//       line per unit object path: the states announced, how many distinct non-zero activation stamps it carried, and
//       the smallest and largest of them. It changes nothing.
//
// The three arms:
//   short - `/usr/bin/true`, so the unit has run and ended before `systemd-run` returns.
//   live  - `/bin/sleep 0.30` started without waiting, so the manager can be asked while the unit exists, and stopped
//           while its program still runs.
//   limit - `/bin/sleep 5` with `RuntimeMaxSec=1us`, so the manager ends the unit a moment after it became active.
//
// Nothing here writes outside the folder it is given, and no unit outside its own name pattern is touched.
import { spawn, spawnSync } from 'node:child_process';
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

// What: `SLICE` is the slice every unit of this probe is made in, and `TAG` the word every unit's name starts with.
// Why:  a unit of another name is never listed, stopped or judged, and the slice is the one agent work on this machine
//       is counted in.
const SLICE = 'agent-work.slice';
const TAG = 'stamp';

// What: `monotonicMicroseconds` is `CLOCK_MONOTONIC` in microseconds, the clock every `...TimestampMonotonic` property
//       of the manager is on. `process.hrtime.bigint()` counts nanoseconds of that clock.
// Why:  a bracket and a stamp can only be subtracted when both are readings of the same clock.
const monotonicMicroseconds = (): number => {
  return Number(process.hrtime.bigint() / 1000n);
};

// What: `wait` answers after the given number of milliseconds.
// Why:  the manager needs a moment to handle each request, and a unit's records arrive after the state change.
const wait = async (milliseconds: number): Promise<void> => {
  await new Promise((resolve) => {
    setTimeout(resolve, milliseconds);
  });
};

// What: `unitObjectPath` is the manager's own escaping of a unit name into a D-Bus object path: every character outside
//       `A-Z a-z 0-9` becomes `_` and two hex digits.
// Why:  a record is attributed to a unit by the path it carries, which is the attribution the record recommends.
const unitObjectPath = (name: string): string => {
  const escaped = name.replaceAll(/[^a-zA-Z0-9]/g, (character) => {
    const codePoint = character.codePointAt(0) ?? 0;
    return `_${codePoint.toString(16).padStart(2, '0')}`;
  });
  return `/org/freedesktop/systemd1/unit/${escaped}`;
};

// What: `fields` reads the `Name=value` lines of a `systemctl show` answer into an object.
// Why:  the live answer is the text a person reads, and every property is one line of it.
const fields = (text: string): Record<string, string> => {
  const found: Record<string, string> = {};
  for (const line of text.split('\n')) {
    const split = line.indexOf('=');
    if (split > 0) {
      found[line.slice(0, split)] = line.slice(split + 1);
    }
  }
  return found;
};

// What: `readRecords` reads one JSON object per line, skipping a line the writer left incomplete.
// Why:  a monitor's file is appended to while it runs, so its last line can be a fragment.
const readRecords = (path: string): Record<string, unknown>[] => {
  let text = '';
  try {
    text = readFileSync(path, 'utf8');
  } catch {
    return [];
  }
  const records: Record<string, unknown>[] = [];
  for (const line of text.split('\n')) {
    if (line.trim() === '') {
      continue;
    }
    try {
      records.push(JSON.parse(line) as Record<string, unknown>);
    } catch {
      continue;
    }
  }
  return records;
};

// What: `stat` summarises a list of numbers as its count, smallest, median, ninetieth percentile and largest.
// Why:  every number the record states is one of those five, each read off the list rather than rounded by hand.
const stat = (values: readonly number[]): Record<string, number> => {
  const sorted = [...values].sort((left, right) => {
    return left - right;
  });
  if (sorted.length === 0) {
    return { n: 0 };
  }
  const at = (fraction: number): number => {
    return sorted[Math.min(sorted.length - 1, Math.floor(fraction * sorted.length))];
  };
  return {
    n: sorted.length,
    min: sorted[0],
    median: at(0.5),
    p90: at(0.9),
    max: sorted[sorted.length - 1],
  };
};

// What: `Properties` is one recorded payload: each property name mapped to the type and data `busctl` printed for it.
// Why:  the record's fields are exactly the properties the manager sent, and a property it did not send stays absent.
type Properties = Record<string, { type: string; data: unknown }>;

// What: `numberOf` reads one property of one recorded payload, or `undefined` when the manager did not send it.
// Why:  a property that was not sent must never be counted as a zero.
const numberOf = (properties: Properties, name: string): number | undefined => {
  const found = properties[name]?.data;
  return typeof found === 'number' ? found : undefined;
};

// What: `recordedPayload` reads the payload's property dictionary out of a `busctl monitor --json=short` message.
// Why:  a `PropertiesChanged` carries the interface name first and the property dictionary second.
const recordedPayload = (message: Record<string, unknown>): Properties | undefined => {
  const payload = message.payload as { data?: unknown[] } | undefined;
  const dictionary = payload?.data?.[1];
  if (dictionary === null || typeof dictionary !== 'object') {
    return undefined;
  }
  return dictionary as Properties;
};

// What: `arms` starts the three arms and writes everything the record reads into the folder it is given.
// Why:  the whole measurement is one command, so a reader can repeat it and compare the numbers.
const arms = async (folder: string, counts: { short: number; live: number; limit: number }): Promise<number> => {
  mkdirSync(folder, { recursive: true });
  const monitorFile = join(folder, 'the-monitor-lines.jsonl');
  const startsFile = join(folder, 'the-starts.jsonl');
  writeFileSync(monitorFile, '');
  writeFileSync(startsFile, '');

  const monitor = spawn('busctl', ['--user', 'monitor', '--json=short', '--match=type=\'signal\',interface=\'org.freedesktop.DBus.Properties\',member=\'PropertiesChanged\''], { stdio: ['ignore', 'pipe', 'pipe'] });
  monitor.stdout.setEncoding('utf8');
  let carry = '';
  monitor.stdout.on('data', (chunk: string) => {
    carry += chunk;
    const lines = carry.split('\n');
    carry = lines.pop() ?? '';
    for (const line of lines) {
      if (line.trim() === '') {
        continue;
      }
      // What: each record is kept with the harness's own `CLOCK_MONOTONIC` reading of the moment it was read.
      // Why:  the arrival of a record is measured on the clock the stamps are on, so no wall clock is part of it.
      appendFileSync(monitorFile, `${JSON.stringify({ received: monotonicMicroseconds(), message: JSON.parse(line) })}\n`);
    }
  });
  monitor.stderr.setEncoding('utf8');
  monitor.stderr.on('data', (chunk: string) => {
    process.stderr.write(`monitor stderr: ${chunk}`);
  });
  await wait(500);

  // What: `startArguments` is the whole command that makes one unit, and each flag is one this machine's rules require:
  //       `--user` keeps it on this account's manager, `--slice` puts it where agent work is counted, and the limits
  //       keep it small.
  // Why:  every unit of this probe is made the same way, so the arms differ only in the program and the runtime limit.
  const startArguments = (name: string, extra: readonly string[]): string[] => {
    return ['--user', '--scope', '--quiet', '--collect', '--property=Delegate=yes', `--unit=${name}`, `--slice=${SLICE}`, '--property=TasksMax=16', '--property=MemoryMax=64M', ...extra];
  };

  // What: `ask` is the manager's live record of one unit, with the clock read before the question and after the answer.
  // Why:  it is the same field the records carry, read while the unit exists.
  const ask = (name: string): Record<string, unknown> => {
    const askedAt = monotonicMicroseconds();
    const answer = spawnSync('systemctl', ['--user', '--no-ask-password', 'show', name, '--property=Id', '--property=LoadState', '--property=ActiveState', '--property=ActiveEnterTimestampMonotonic', '--property=InactiveEnterTimestampMonotonic'], { encoding: 'utf8' });
    return { status: answer.status, stdout: answer.stdout, stderr: answer.stderr, askedAt, answeredAt: monotonicMicroseconds() };
  };

  // What: `record` appends one start's row to the file the analysis reads.
  // Why:  the rows are the raw evidence of the bracket around each start.
  const record = (row: unknown): void => {
    appendFileSync(startsFile, `${JSON.stringify(row)}\n`);
  };

  for (let index = 0; index < counts.short; index += 1) {
    const name = `scope-${TAG}-short-${index}.scope`;
    const before = monotonicMicroseconds();
    const started = spawnSync('systemd-run', [...startArguments(name, []), '--', '/usr/bin/true'], { encoding: 'utf8' });
    const after = monotonicMicroseconds();
    const live = ask(name);
    const stop = spawnSync('systemctl', ['--user', '--no-ask-password', 'stop', name], { encoding: 'utf8' });
    const gone = ask(name);
    record({ arm: 'short', index, name, path: unitObjectPath(name), before, after, startStatus: started.status, startStderr: started.stderr, live, stopStatus: stop.status, stopStderr: stop.stderr, gone });
    await wait(60);
  }

  for (let index = 0; index < counts.live; index += 1) {
    const name = `scope-${TAG}-live-${index}.scope`;
    const before = monotonicMicroseconds();
    const started = spawn('systemd-run', [...startArguments(name, []), '--', '/bin/sleep', '0.30'], { stdio: ['ignore', 'pipe', 'pipe'] });
    let startStderr = '';
    started.stderr?.setEncoding('utf8');
    started.stderr?.on('data', (chunk: string) => {
      startStderr += chunk;
    });
    await wait(150);
    const live = ask(name);
    const stop = spawnSync('systemctl', ['--user', '--no-ask-password', 'stop', name], { encoding: 'utf8' });
    await new Promise((resolve) => {
      started.on('close', resolve);
    });
    const after = monotonicMicroseconds();
    const gone = ask(name);
    record({ arm: 'live', index, name, path: unitObjectPath(name), before, after, startStatus: started.exitCode, startStderr, live, stopStatus: stop.status, stopStderr: stop.stderr, gone });
    await wait(60);
  }

  for (let index = 0; index < counts.limit; index += 1) {
    const name = `scope-${TAG}-limit-${index}.scope`;
    const before = monotonicMicroseconds();
    const started = spawnSync('systemd-run', [...startArguments(name, ['--property=RuntimeMaxSec=1us']), '--', '/bin/sleep', '5'], { encoding: 'utf8' });
    const after = monotonicMicroseconds();
    const live = ask(name);
    const stop = spawnSync('systemctl', ['--user', '--no-ask-password', 'stop', name], { encoding: 'utf8' });
    const gone = ask(name);
    record({ arm: 'limit', index, name, path: unitObjectPath(name), before, after, startStatus: started.status, startStderr: started.stderr, live, stopStatus: stop.status, stopStderr: stop.stderr, gone });
    await wait(60);
  }

  await wait(600);
  monitor.kill('SIGTERM');
  await wait(400);
  const leftover = spawnSync('systemctl', ['--user', '--no-ask-password', 'list-units', '--all', `scope-${TAG}-*`], { encoding: 'utf8' });
  writeFileSync(join(folder, 'the-leftover.txt'), String(leftover.stdout ?? ''));
  return analyse(folder, counts);
};

// What: `analyse` reads a folder `arms` wrote and prints, and keeps, the counts the record states, plus one row per unit.
// Why:  the record's numbers come from one script rather than from a person adding them up.
const analyse = (folder: string, counts: { short: number; live: number; limit: number }): number => {
  const starts = readRecords(join(folder, 'the-starts.jsonl'));
  const messages = readRecords(join(folder, 'the-monitor-lines.jsonl'));

  const recordsByPath = new Map<string, { received: number; properties: Properties }[]>();
  for (const kept of messages) {
    // What: a record this probe wrote carries the harness's own reading of when it arrived; a record another program
    // kept carries none, and then its own bus timestamp is the arrival.
    // Why:  the `records` mode reads files this probe did not write, and the analysis needs one shape for both.
    const carried = kept.message as Record<string, unknown> | undefined;
    const message = carried ?? kept;
    const received = carried === undefined ? Number(kept['timestamp-realtime']) : Number(kept.received);
    const path = message.path;
    if (typeof path !== 'string' || !path.includes(`_2d${TAG}_2d`)) {
      continue;
    }
    const properties = recordedPayload(message);
    if (properties === undefined) {
      continue;
    }
    const list = recordsByPath.get(path) ?? [];
    list.push({ received, properties });
    recordsByPath.set(path, list);
  }

  const perArm: Record<string, unknown> = {};
  const unitRows: string[] = ['arm\tunit\tpath\trequestMicros\tanswerMicros\tstampMicros\tstampMinusRequestMicros\tconditionMicros\tactiveExitMicros\tactiveWindowMicros\trecordArrivalAfterEnterMicros\tdistinctStamps\trecords\tliveLoadState\tliveStampMicros\tstopStatus\tgoneLoadState\tgoneStampMicros'];
  let announced = 0;
  let oneStamp = 0;

  for (const arm of ['short', 'live', 'limit']) {
    const units = starts.filter((start) => {
      return start.arm === arm;
    });
    const tally = {
      units: units.length,
      announcedByBroadcast: 0,
      announcedActive: 0,
      noRecordAtAll: 0,
      twoDifferentStamps: 0,
      stampInsideBracket: 0,
      stampBeforeRequest: 0,
      stampBeforeItsOwnConditionCheck: 0,
      stampAfterBracket: 0,
      recordsInTotal: 0,
      liveRecordLoaded: 0,
      liveStampEqualBroadcast: 0,
      liveStampZero: 0,
      stopAnsweredZero: 0,
      stopAnsweredNotLoaded: 0,
      goneNotLoaded: 0,
      windowsUnderOneMillisecond: 0,
    };
    const distances: number[] = [];
    const windows: number[] = [];
    const arrivals: number[] = [];

    for (const start of units) {
      const records = recordsByPath.get(String(start.path)) ?? [];
      tally.recordsInTotal += records.length;
      if (records.length === 0) {
        tally.noRecordAtAll += 1;
      } else {
        tally.announcedByBroadcast += 1;
      }
      const stamps = new Set<number>();
      let sawActive = false;
      let condition: number | undefined;
      let exit: number | undefined;
      let firstActiveArrival: number | undefined;
      for (const record of records) {
        const stamp = numberOf(record.properties, 'ActiveEnterTimestampMonotonic');
        if (record.properties.ActiveState?.data === 'active') {
          sawActive = true;
          firstActiveArrival ??= record.received;
        }
        if (typeof stamp === 'number' && stamp > 0) {
          stamps.add(stamp);
        }
        condition ??= numberOf(record.properties, 'ConditionTimestampMonotonic');
        const candidateExit = numberOf(record.properties, 'ActiveExitTimestampMonotonic');
        if (candidateExit !== undefined && candidateExit > 0) {
          exit = candidateExit;
        }
      }
      if (sawActive) {
        tally.announcedActive += 1;
      }
      const before = Number(start.before);
      const after = Number(start.after);
      let stamp: number | undefined;
      if (stamps.size === 1) {
        stamp = [...stamps][0];
        if (stamp >= before && stamp <= after) {
          tally.stampInsideBracket += 1;
        }
        if (stamp < before) {
          tally.stampBeforeRequest += 1;
        }
        if (stamp > after) {
          tally.stampAfterBracket += 1;
        }
        if (condition !== undefined && stamp < condition) {
          tally.stampBeforeItsOwnConditionCheck += 1;
        }
        distances.push(stamp - before);
        if (exit !== undefined) {
          windows.push(exit - stamp);
          if (exit - stamp < 1000) {
            tally.windowsUnderOneMillisecond += 1;
          }
        }
        if (firstActiveArrival !== undefined) {
          arrivals.push(firstActiveArrival - stamp);
        }
      }
      if (stamps.size > 1) {
        tally.twoDifferentStamps += 1;
      }
      const live = fields(String((start.live as { stdout?: string }).stdout ?? ''));
      if (live.LoadState === 'loaded') {
        tally.liveRecordLoaded += 1;
        const liveStamp = Number(live.ActiveEnterTimestampMonotonic ?? '-1');
        if (liveStamp === 0) {
          tally.liveStampZero += 1;
        }
        if (stamp !== undefined && liveStamp === stamp) {
          tally.liveStampEqualBroadcast += 1;
        }
      }
      if (Number(start.stopStatus) === 0) {
        tally.stopAnsweredZero += 1;
      } else {
        tally.stopAnsweredNotLoaded += 1;
      }
      const gone = fields(String((start.gone as { stdout?: string }).stdout ?? ''));
      if (gone.LoadState === 'not-found') {
        tally.goneNotLoaded += 1;
      }
      unitRows.push([
        arm, String(start.name), String(start.path), String(before), String(after),
        stamp === undefined ? '' : String(stamp),
        stamp === undefined ? '' : String(stamp - before),
        condition === undefined ? '' : String(condition),
        exit === undefined ? '' : String(exit),
        stamp === undefined || exit === undefined ? '' : String(exit - stamp),
        firstActiveArrival === undefined || stamp === undefined ? '' : String(firstActiveArrival - stamp),
        String(stamps.size), String(records.length), live.LoadState ?? '', live.ActiveEnterTimestampMonotonic ?? '', String(start.stopStatus),
        gone.LoadState ?? '', gone.ActiveEnterTimestampMonotonic ?? '',
      ].join('\t'));
      announced += records.length === 0 ? 0 : 1;
      oneStamp += stamps.size === 1 ? 1 : 0;
    }

    perArm[arm] = {
      ...tally,
      stampMinusRequestMicros: stat(distances),
      activeWindowMicros: stat(windows),
      recordArrivalAfterEnterMicros: stat(arrivals),
    };
  }

  const startToStart: Record<string, unknown> = {};
  for (const arm of ['short', 'live', 'limit']) {
    const units = starts.filter((start) => {
      return start.arm === arm;
    });
    const gaps: number[] = [];
    for (let index = 1; index < units.length; index += 1) {
      gaps.push(Number(units[index].before) - Number(units[index - 1].before));
    }
    startToStart[arm] = stat(gaps);
  }

  // What: `byPosition` pairs each start's request with the stamp of the start `shift` places earlier in the same series.
  // Why:  it is the control of the reading: the same records attributed by position must show the shape a wrong
  //       attribution makes, or the reading could not tell a right pairing from a wrong one.
  const limitUnits = starts.filter((start) => {
    return start.arm === 'limit';
  });
  const stampsInOrder = limitUnits.map((start) => {
    const records = recordsByPath.get(String(start.path)) ?? [];
    const found = records.map((record) => {
      return numberOf(record.properties, 'ActiveEnterTimestampMonotonic');
    }).filter((value) => {
      return typeof value === 'number' && value > 0;
    });
    return found.length === 0 ? undefined : found[0];
  });
  const byPosition: Record<string, unknown> = {};
  for (const shift of [1, 10]) {
    const earlier: number[] = [];
    let beforeRequest = 0;
    for (let index = shift; index < limitUnits.length; index += 1) {
      const stamp = stampsInOrder[index - shift];
      if (stamp === undefined) {
        continue;
      }
      const difference = stamp - Number(limitUnits[index].before);
      earlier.push(difference);
      if (difference < 0) {
        beforeRequest += 1;
      }
    }
    byPosition[`aRecordOfTheStart${shift}Earlier`] = { ...stat(earlier), earlierThanTheRequest: beforeRequest };
  }

  const countsFile = {
    folder,
    declaredCounts: counts,
    units: starts.length,
    announced,
    oneStampPerUnit: oneStamp,
    perArm,
    startToStartMicros: startToStart,
    theSameRecordsPairedByPosition: byPosition,
  };
  const text = `${JSON.stringify(countsFile, null, 2)}\n`;
  writeFileSync(join(folder, 'the-counts.json'), text);
  writeFileSync(join(folder, 'the-units.tsv'), `${unitRows.join('\n')}\n`);
  writeFileSync(join(folder, 'the-counts.txt'), text);
  process.stdout.write(text);
  return 0;
};

// What: `records` prints one line per unit path of records another round kept, and changes nothing.
// Why:  the record's claim about that round's files is a count of distinct stamps per unit, and this is that count.
const records = (paths: readonly string[]): number => {
  const stampsByPath = new Map<string, Set<number>>();
  const statesByPath = new Map<string, string[]>();
  const linesByPath = new Map<string, number>();
  for (const path of paths) {
    for (const kept of readRecords(path)) {
      const carried = kept.message as Record<string, unknown> | undefined;
      const message = carried ?? kept;
      const unitPath = message.path;
      if (typeof unitPath !== 'string' || !unitPath.startsWith('/org/freedesktop/systemd1/unit/')) {
        continue;
      }
      const properties = recordedPayload(message);
      if (properties === undefined) {
        continue;
      }
      linesByPath.set(unitPath, (linesByPath.get(unitPath) ?? 0) + 1);
      const stamps = stampsByPath.get(unitPath) ?? new Set<number>();
      const stamp = numberOf(properties, 'ActiveEnterTimestampMonotonic');
      if (stamp !== undefined && stamp > 0) {
        stamps.add(stamp);
      }
      stampsByPath.set(unitPath, stamps);
      // What: the states a unit announced, each named once and in the order it first appeared.
      // Why:  the count of records per state is not what the record reads, and a list of every record's state does not fit
      //       in one row.
      const states = statesByPath.get(unitPath) ?? [];
      const state = properties.ActiveState?.data;
      if (typeof state === 'string' && !states.includes(state)) {
        states.push(state);
      }
      statesByPath.set(unitPath, states);
    }
  }
  const rows = ['unitPath\trecords\tdistinctStamps\tstates'];
  for (const unitPath of [...stampsByPath.keys()].sort()) {
    const stamps = stampsByPath.get(unitPath) ?? new Set<number>();
    const states = statesByPath.get(unitPath) ?? [];
    rows.push([unitPath, String(linesByPath.get(unitPath) ?? 0), String(stamps.size), states.join(',')].join('\t'));
  }
  process.stdout.write(`${rows.join('\n')}\n`);
  return 0;
};

const mode = process.argv[2];
const where = process.argv[3];
// What: `counts` reads a folder `arms` already wrote and prints the same analysis again, without starting anything.
// Why:  a reader can re-derive every number from a folder of raw records, and this run could re-derive its own after a
//       column was added, with no new scope started.
if (mode === 'counts' && where !== undefined) {
  const declared = { short: 0, live: 0, limit: 0 };
  for (const start of readRecords(join(where, 'the-starts.jsonl'))) {
    const arm = String(start.arm);
    if (arm === 'short' || arm === 'live' || arm === 'limit') {
      declared[arm] += 1;
    }
  }
  process.exitCode = analyse(where, declared);
} else if (mode === 'arms' && where !== undefined) {
  // The counts are the argument a reader may change; every default is the run the record describes.
  const counts = { short: Number(process.argv[4] ?? '120'), live: Number(process.argv[5] ?? '40'), limit: Number(process.argv[6] ?? '40') };
  process.exitCode = await arms(where, counts);
} else if (mode === 'records') {
  process.exitCode = records(process.argv.slice(3));
} else {
  process.stderr.write('usage: <this file> arms <folder> [short] [live] [limit]\n       <this file> records <file.jsonl> [more.jsonl ...]\n');
  process.exitCode = 2;
}
