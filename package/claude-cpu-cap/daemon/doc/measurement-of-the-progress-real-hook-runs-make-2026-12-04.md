# The progress real hook runs make, measured on 2026-12-04

**Unapproved and non-final.**
This page is the measurement behind the watcher's test for a hook run
(`package/claude-cpu-cap/daemon/README.md`,
"What a hook run is,
and what a pass does when it cannot tell"),
and behind the proposal the coordinating session decides from.
It ends and signals no process.

## Why it was measured

The owner's answers of 2026-12-04 make the watcher the thing that ends a hook run which makes no progress
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Three answers of the owner,
recorded at 2026-12-04T05:48:50-05:00"),
and they name no window and no number of bytes:
"a window and a byte number,
measured on real hook runs before they ship".
So the figures below are what a no-progress test would have done to the hook runs this workstation really ran.

## How it ran

One run of the script printed at the end of this page,
started at 2026-12-04T13:03:01.216Z and lasting 1,200,040 ms,
with a scope of its own (`systemd-run --user --scope --slice=agent-work.slice`,
`MemoryMax=1G`,
`CPUQuota=25%`,
`TasksMax=64`,
`IOWeight=1`,
`RuntimeMaxSec=1450`):

```sh
# from a folder of the run's own, with the plant in another scope of its own
env --unset=OVH_ENDPOINT --unset=OVH_APPLICATION_KEY --unset=OVH_APPLICATION_SECRET \
  --unset=OVH_CONSUMER_KEY --unset=MVM_OVH_PROJECT_ID \
  node measure-hook-run-progress-2026-12-04.ts measure --duration-ms 1200000 --interval-ms 20 \
    --out-dir keep/measurement --planted-session <process id of the stand-in session>
node measure-hook-run-progress-2026-12-04.ts report --out-dir keep/measurement
```

What it reads,
every 20 ms,
for every direct child of every process whose kernel name is `claude`:
one `stat` line (program name,
parent,
POSIX session,
controlling terminal,
processor time,
start time),
its `cgroup` line,
and `rchar` plus `wchar` of `/proc/<pid>/io`.
It reads a child's `/proc/<pid>/cmdline` only to compare its own program and arguments with the hook commands this
repository's plugin manifests and project settings register,
and keeps only whether it matched and which registration's name.
It reads no environment,
and writes no command line,
working folder or argument text anywhere.
It starts nothing and signals nothing:
no hook run and no session of this host was touched.

The plant:
a stand-in session (a copy of `bash` named `claude`,
so the kernel reports the name the watcher looks for)
with one child started through `setsid` that sleeps.
That child leads a session of its own with no controlling terminal,
the shape Claude Code gives a command hook,
and it moves no byte and burns no processor time,
so it is a hook run that makes no progress and is no load.
It ended on its own argument,
not by a signal.

## What the hook-run test judged

The test is the watcher's own (README,
"What a hook run is,
and what a pass does when it cannot tell"):
a direct child of a session that leads a POSIX session of its own,
has no controlling terminal,
and is outside the `claude-code-bash` cgroup.
What it saw:

## What the script printed

Everything below is that run's own output,
unedited,
from the two tables it wrote:
what the hook-run test judged,
what the runs did,
and what each pair of a window and a byte number would have ended.

```text
# measurement started 2026-12-04T13:03:01.216Z duration_ms 1200040
# poll_interval_ms 20 polls 54366 sessions 154694,2028283,2033084,2045012,627123 planted_session 627123
# tool_cgroup_leaf claude-code-bash clock_ticks_per_second 100

distinct direct children of sessions: 1135
judged hook runs: 1012 (real 1011, planted 1)
judged something else: 123

registered hook commands their own program and arguments matched, real runs:
   437  plugin:guardrail
   290  no registration of this repository matched
   128  project-settings:ccgr
    84  plugin:bash-output-filter
    44  plugin:correction-reminder
    13  project-settings:cccr
    10  plugin:stop-reminders
     5  project-settings:ccsr

program of each real run (kernel name / executable link):
   686  node-MainThread/node
   150  node/node
   103  ccgr/bash
    50  sh/bash
    10  cccr/bash
     4  claude/2.1.335
     3  ccsr/bash
     2  claude/2.1.336
     1  claude/bash
     1  node-MainThread/
     1  ccgr/node

registered hook commands the structural test did not judge a hook run: 0
judged runs whose POSIX session is not their own or whose terminal is not 0: 0

real hook run lifetime observed, ms: n=1011 min=0 p50=22 p90=85 max=2876
real hook run rchar+wchar at its last sight, bytes: n=1011 min=16790 p50=336810 p90=387707 max=4157658
real hook run processor ticks at its last sight: n=1011 min=0 p50=2 p90=12 max=89
real hook runs seen once only: 226 of 1011
real hook runs that used no processor time at all: 95
  their lifetimes, ms: n=95 min=0 p50=0 p90=0 max=21
  their bytes: n=95 min=16790 p50=53819 p90=53959 max=336851
planted stand-in hook 627124: lifetime 1199998 ms, bytes 8766, processor ticks 0, samples 54366

| window | byte number | permitted rate | real runs ended | planted run ended | real runs whose life the window fits |
| --- | --- | --- | --- | --- | --- |
| 2 s | 65536 | 32768 B/s | 1 | true | 1 |
| 2 s | 262144 | 131072 B/s | 1 | true | 1 |
| 2 s | 1048576 | 524288 B/s | 1 | true | 1 |
| 2 s | 4194304 | 2097152 B/s | 1 | true | 1 |
| 2 s | 16777216 | 8388608 B/s | 1 | true | 1 |
| 2 s | 67108864 | 33554432 B/s | 1 | true | 1 |
| 3 s | 65536 | 21845 B/s | 0 | true | 0 |
| 3 s | 262144 | 87381 B/s | 0 | true | 0 |
| 3 s | 1048576 | 349525 B/s | 0 | true | 0 |
| 3 s | 4194304 | 1398101 B/s | 0 | true | 0 |
| 3 s | 16777216 | 5592405 B/s | 0 | true | 0 |
| 3 s | 67108864 | 22369621 B/s | 0 | true | 0 |
| 4 s | 65536 | 16384 B/s | 0 | true | 0 |
| 4 s | 262144 | 65536 B/s | 0 | true | 0 |
| 4 s | 1048576 | 262144 B/s | 0 | true | 0 |
| 4 s | 4194304 | 1048576 B/s | 0 | true | 0 |
| 4 s | 16777216 | 4194304 B/s | 0 | true | 0 |
| 4 s | 67108864 | 16777216 B/s | 0 | true | 0 |
| 5 s | 65536 | 13107 B/s | 0 | true | 0 |
| 5 s | 262144 | 52429 B/s | 0 | true | 0 |
| 5 s | 1048576 | 209715 B/s | 0 | true | 0 |
| 5 s | 4194304 | 838861 B/s | 0 | true | 0 |
| 5 s | 16777216 | 3355443 B/s | 0 | true | 0 |
| 5 s | 67108864 | 13421773 B/s | 0 | true | 0 |
| 10 s | 65536 | 6554 B/s | 0 | true | 0 |
| 10 s | 262144 | 26214 B/s | 0 | true | 0 |
| 10 s | 1048576 | 104858 B/s | 0 | true | 0 |
| 10 s | 4194304 | 419430 B/s | 0 | true | 0 |
| 10 s | 16777216 | 1677722 B/s | 0 | true | 0 |
| 10 s | 67108864 | 6710886 B/s | 0 | true | 0 |
| 20 s | 65536 | 3277 B/s | 0 | true | 0 |
| 20 s | 262144 | 13107 B/s | 0 | true | 0 |
| 20 s | 1048576 | 52429 B/s | 0 | true | 0 |
| 20 s | 4194304 | 209715 B/s | 0 | true | 0 |
| 20 s | 16777216 | 838861 B/s | 0 | true | 0 |
| 20 s | 67108864 | 3355443 B/s | 0 | true | 0 |
| 30 s | 65536 | 2185 B/s | 0 | true | 0 |
| 30 s | 262144 | 8738 B/s | 0 | true | 0 |
| 30 s | 1048576 | 34953 B/s | 0 | true | 0 |
| 30 s | 4194304 | 139810 B/s | 0 | true | 0 |
| 30 s | 16777216 | 559241 B/s | 0 | true | 0 |
| 30 s | 67108864 | 2236962 B/s | 0 | true | 0 |
| 60 s | 65536 | 1092 B/s | 0 | true | 0 |
| 60 s | 262144 | 4369 B/s | 0 | true | 0 |
| 60 s | 1048576 | 17476 B/s | 0 | true | 0 |
| 60 s | 4194304 | 69905 B/s | 0 | true | 0 |
| 60 s | 16777216 | 279620 B/s | 0 | true | 0 |
| 60 s | 67108864 | 1118481 B/s | 0 | true | 0 |

the longest stretch of no progress one real run held, by byte number, ms:
  65536 bytes: n=1011 min=0 p50=0 p90=0 max=2579
  262144 bytes: n=1011 min=0 p50=0 p90=0 max=2579
  1048576 bytes: n=1011 min=0 p50=0 p90=0 max=2579
  4194304 bytes: n=1011 min=0 p50=0 p90=0 max=2579
  16777216 bytes: n=1011 min=0 p50=0 p90=0 max=2579
  67108864 bytes: n=1011 min=0 p50=0 p90=0 max=2579
real runs holding a stretch of no progress longer than half a second, by byte number:
  65536 bytes: 4
  262144 bytes: 4
  1048576 bytes: 4
  4194304 bytes: 4
  16777216 bytes: 4
  67108864 bytes: 4

pairs that end no real run and end the planted one: 42 of 48
the largest byte number each window may use and still end none of the real runs:
  3 s: 67108864 bytes
  4 s: 67108864 bytes
  5 s: 67108864 bytes
  10 s: 67108864 bytes
  20 s: 67108864 bytes
  30 s: 67108864 bytes
  60 s: 67108864 bytes

the most bytes any real run moved in one window while using no processor time, by window:
  2 s: n=28 min=0 p50=0 p90=2587 max=9918
  3 s: none
  4 s: none
  5 s: none
  10 s: none
  20 s: none
  30 s: none
  60 s: none
```

The pair table's columns read:
the window,
the byte number,
the bytes a second a run may trickle at and still be ended,
how many real runs the pair would have ended,
whether it ends the planted stand-in hook,
and how many real runs lived long enough for the window to judge them at all.

## What these figures do not say

- The pile of 2026-12-02 is not in this table.
  Its 164 runs are gone,
  and whether any of them was ever frozen is not established
  (`doc/troubleshooting/claude-code-cost-dismissal-hook-read-its-whole-log-and-filled-host-memory.md`,
  "What is not established").
  A run that keeps reading a huge log moves bytes the whole time.
- The poll is one every 20 ms,
  so a run's observed life,
  and the bytes attributed to a window,
  are bounded by that:
  226 of the 1,011 runs were seen once and their life reads 0 ms.
- The bytes are `rchar` plus `wchar`,
  which count what a process asked the kernel to read and write,
  page cache included:
  a program that starts reads its own image,
  which is why even the sleeping stand-in shows 8,766 bytes.
- Four runs held,
  for longer than half a second,
  a stretch in which they moved fewer than 64 KiB and no processor time,
  and three of them held a stretch in which nothing moved at all,
  in 20 minutes of ordinary work on one machine with four or five open sessions.
  A quieter or a busier machine would give other counts.
- No pair here was tried against a real hook frozen for minutes:
  none was seen in the measurement.

## The script this page's figures come from

It is printed here rather than kept as a `.ts` file beside the page,
because the package's lint judges a file under `doc/` with the rules it applies to shipped code,
and this instrument is not shipped code:
it reads a live host's `/proc` and prints figures.
Run it with `node <file> measure ...` and then `node <file> report ...`,
as the command block above does.
It was read by a person once and no test covers it.

````ts
/**
 Measures the progress real hook runs make on this machine, read-only, and reports what a candidate no-progress pair (a window
 and a number of bytes) would have done to them.

 `measure` polls every direct child of every process whose kernel name is `claude`, and writes two tables:

 - `runs.tsv`: one row per distinct child, with the fields a decision uses: the POSIX session and controlling terminal of its
   `stat` line (which is how a hook run is told from every other child), its cgroup, its lifetime as the sampling saw it, and
   the base name of its executable link and the name of the hook registration its own program and arguments matched;
 - `samples.tsv`: every sample of every child the hook-run test judged, as elapsed milliseconds, `rchar` plus `wchar` of
   `/proc/<pid>/io`, and `utime` plus `stime` of its `stat` line, so a window of any length inside a run's life can be read.

 Neither table holds a command line, a working folder or an argument: a child is compared with a registered hook command and
 only whether it matched, and which registration's name, is kept.

 `report` reads those two tables and prints the pair table: for every candidate window and byte number, how many real hook runs
 the pair would have ended, and whether it ends the planted stand-in hook that makes no progress. It prints every figure the
 measurement page quotes.

 The plant: a stand-in session (a copy of `bash` named `claude`) with one child started through `setsid` that sleeps, so it
 leads a session of its own with no terminal and moves no bytes and burns no processor time. Its session's process id is passed
 as `--planted-session` and its rows are marked.

 Usage:

 ```sh
 # measure for half an hour, with the plant, into a folder of the run's own
 node measure-hook-run-progress-2026-12-04.ts measure --duration-ms 1800000 --interval-ms 20 \
   --out-dir /path/to/folder --planted-session <pid of the stand-in session>
 # print the pair table and every figure the page quotes
 node measure-hook-run-progress-2026-12-04.ts report --out-dir /path/to/folder
 ```
 */

import { readFile, readdir, readlink, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

//region The constants a run of this script is given

/**
 Leaf of the tool cgroup, where Claude Code runs a session's tool commands: `claude-code-bash` on this host.
 */
const TOOL_CGROUP_LEAF = 'claude-code-bash';

/**
 Milliseconds in one second, the unit clock ticks and elapsed milliseconds are converted through.
 */
const MS_PER_SECOND = 1_000;

/**
 Clock ticks in one second: the kernel's `USER_HZ`, read with `getconf CLK_TCK` as 100 on this host.
 */
const CLOCK_TICKS_PER_SECOND = 100;

/**
 Command files the project settings files register, by the file name each ends with: `ccssh`, `cccr`, `ccgr` and `ccsr` in the
 settings of this checkout, and `cccd` in the settings of worktrees that register the cost-dismissal hook too.
 */
const PROJECT_SETTINGS_COMMAND = /\/node_modules\/\.bin\/(cc(?:ssh|cr|gr|sr|cd))$/;

/**
 Path every plugin manifest's command ends with, `${CLAUDE_PLUGIN_ROOT}` resolved.
 */
const PLUGIN_COMMAND_SUFFIX = '/bundle/node/index.mjs';

/**
 Windows a candidate pair may use, in seconds: two watcher passes, one watcher pass, and what a person would tolerate a stalled
 hook holding its memory for.
 */
const WINDOWS_SECONDS: readonly number[] = [ 2, 5, 10, 20, 30, 60, ];

/**
 Byte numbers a candidate pair may use, from the few kilobytes the loader of a sleeping program reads to a size no run measured
 here approached within a window.
 */
const BYTE_NUMBERS: readonly number[] = [ 64 * 1_024, 256 * 1_024, 1_048_576, 4 * 1_048_576, 16 * 1_048_576, 64 * 1_048_576, ];

//endregion The constants a run of this script is given

//region Reading a command line the script is given

/**
 Reads the value of one `--name value` argument.

 @param name - the flag to read

 @param fallback - the value when the flag is absent

 @returns the value the command line gives, or the fallback
 */
function argumentOf(name: string, fallback: string): string {
  /**
   Position of the flag on the command line.
   */
  const index = process.argv.indexOf(name,);
  return index === -1 ? fallback : (process.argv[index + 1] ?? fallback);
}

//endregion Reading a command line the script is given

//region The two modes

/**
 What `main` was told to do: measure, or report on a measurement.
 */
const MODE = process.argv[2] ?? 'measure';

if (MODE === 'measure') await measure();
else if (MODE === 'report') await report();
else throw new Error(`unknown mode ${MODE}: use measure or report`,);

//endregion The two modes

//region Measuring

/**
 Ripper of one `stat` line: its program name, and the fields after it.
 */
type StatLine = Readonly<{
  comm: string;
  fields: readonly string[];
}>;

/**
 Splits one `stat` line into its program name and the fields after it, the name sitting between the first `(` and the last `)`.

 @param text - contents of `<proc>/<pid>/stat`

 @returns the name and the fields after it
 */
function statOf(text: string): StatLine {
  /**
   Position of the name's closing parenthesis.
   */
  const close = text.lastIndexOf(')',);
  /**
   Position of its opening parenthesis.
   */
  const open = text.indexOf('(',);
  return {
    comm: text.slice(open + 1, close,),
    fields: text.slice(close + 1,)
      .trim()
      .split(' ',),
  };
}

/**
 Lists the process ids whose kernel name is `claude`, which is how a pass finds this host's sessions.

 @returns the session process ids
 */
async function sessionPids(): Promise<number[]> {
  /**
   Every entry of the proc root.
   */
  const names = await readdir('/proc',);
  /**
   The process ids among them that are sessions.
   */
  const pids: number[] = [];
  for (const name of names) {
    if (!/^\d+$/.test(name,)) continue;
    try {
      if (statOf(await readFile(`/proc/${name}/stat`, 'utf8',),).comm === 'claude') pids.push(Number(name,),);
    } catch {
      // a process that ended is not a session any more
    }
  }
  return pids;
}

/**
 Reads one session's direct children.

 @param pid - the session

 @returns the child process ids, empty when the session ended
 */
async function childrenOf(pid: number): Promise<number[]> {
  try {
    /**
     The children file the kernel writes for a process, space separated.
     */
    const text = (await readFile(`/proc/${pid}/task/${pid}/children`, 'utf8',)).trim();
    return text === '' ? [] : text.split(' ',)
      .map(Number,);
  } catch {
    return [];
  }
}

/**
 Reads the base name of one process's executable link.

 @param pid - the process

 @returns the base name, empty when the link cannot be read
 */
async function executableBaseOf(pid: number): Promise<string> {
  try {
    return (await readlink(`/proc/${pid}/exe`,)).split('/',)
      .pop()
      ?? '';
  } catch {
    return '';
  }
}

/**
 Compares one child's own program and arguments with the hook commands this repository's plugin manifests and project settings
 register.

 The comparison is over every element, and only a registration's name is returned; nothing of the command line is kept. A
 plugin's name is read from the installed plugin manifest beside the path, which is where the plugin's command reaches the
 kernel from.

 @param pid - the child to compare

 @returns the registration's name, or an empty string when none matches
 */
async function registrationOf(pid: number): Promise<string> {
  /**
   The child's own program and arguments, read only to compare them.
   */
  let argv: string[];
  try {
    argv = (await readFile(`/proc/${pid}/cmdline`,)).toString('utf8',)
      .split('\0',)
      .filter(function nonEmpty(element,): boolean {
        return element !== '';
      },);
  } catch {
    return '';
  }
  for (const element of argv) {
    if (!element.startsWith('/',)) continue;
    /**
     The project settings' registration this element is, if it is one.
     */
    const project = PROJECT_SETTINGS_COMMAND.exec(element,);
    if (project !== null) return `project-settings:${project[1] ?? ''}`;
    if (!element.endsWith(PLUGIN_COMMAND_SUFFIX,)) continue;
    /**
     The plugin's own root, the path before the bundled entry point.
     */
    const root = element.slice(0, -PLUGIN_COMMAND_SUFFIX.length,);
    try {
      /**
       The manifest the plugin is installed with.
       */
      const manifest = JSON.parse(await readFile(`${root}/.claude-plugin/plugin.json`, 'utf8',),) as { name?: string };
      return `plugin:${manifest.name ?? 'unnamed'}`;
    } catch {
      return 'plugin:manifest-unreadable';
    }
  }
  return '';
}

/**
 One distinct direct child of a session, as the measurement saw it.
 */
type RunRow = {
  pid: number;
  sessionPid: number;
  comm: string;
  executableBase: string;
  ownSession: boolean;
  controllingTerminal: number;
  outsideToolCgroup: boolean | 'unreadable';
  hookShaped: boolean;
  registration: string;
  firstMs: number;
  lastMs: number;
  samples: number;
  bytes: number;
  cpuTicks: number;
  planted: boolean;
};

/**
 Measures this machine's open sessions for the duration the command line gives, and writes the two tables.

 @throws Error when the folder the tables are written to cannot be written
 */
async function measure(): Promise<void> {
  /**
   Milliseconds the measurement runs.
   */
  const durationMs = Number(argumentOf('--duration-ms', '1800000',),);
  /**
   Milliseconds between two polls.
   */
  const intervalMs = Number(argumentOf('--interval-ms', '20',),);
  /**
   Folder the two tables are written to.
   */
  const outDir = argumentOf('--out-dir', '.',);
  /**
   Process id of the stand-in session whose children the plant is, 0 when no plant runs.
   */
  const plantedSession = Number(argumentOf('--planted-session', '0',),);
  /**
   Runs seen so far, by process id.
   */
  const runs = new Map<number, RunRow>();
  /**
   The series of every judged run: one line per sample, as `<pid>\t<ms>\t<bytes>\t<ticks>`.
   */
  const series: string[] = [];
  /**
   When the measurement started.
   */
  const startedMs = Date.now();
  /**
   The sessions seen at the last refresh.
   */
  let sessions: number[] = [];
  /**
   When the sessions were last listed.
   */
  let listedAtMs = -Infinity;
  /**
   How many polls the measurement made.
   */
  let polls = 0;
  while (Date.now() - startedMs < durationMs) {
    /**
     Milliseconds since the measurement started.
     */
    const nowMs = Date.now() - startedMs;
    if (nowMs - listedAtMs > MS_PER_SECOND * 2) {
      sessions = await sessionPids();
      listedAtMs = nowMs;
    }
    polls += 1;
    for (const session of sessions) {
      for (const child of await childrenOf(session,)) {
        /**
         The child's `stat` line, absent when it ended between the listing and the read.
         */
        let stat: string;
        try {
          stat = await readFile(`/proc/${child}/stat`, 'utf8',);
        } catch {
          continue;
        }
        /**
         The child's name and fields.
         */
        const { comm, fields, } = statOf(stat,);
        /**
         Whether the child leads a POSIX session of its own, which a command hook does.
         */
        const ownSession = Number(fields[3],) === child;
        /**
         The terminal the child controls, 0 when it has none.
         */
        const controllingTerminal = Number(fields[4],);
        /**
         The child's processor time, in clock ticks.
         */
        const cpuTicks = Number(fields[11],) + Number(fields[12],);
        /**
         Whether the child is outside the tool cgroup, or whether that cannot be read.
         */
        let outsideToolCgroup: boolean | 'unreadable' = 'unreadable';
        try {
          /**
           The `0::` line of the child's cgroup file, which names its cgroup path.
           */
          const path = (await readFile(`/proc/${child}/cgroup`, 'utf8',)).split('\n',)
            .find(function zeroLine(line,): boolean {
              return line.startsWith('0::',);
            },)
            ?.slice(3,)
            ?? '';
          outsideToolCgroup = path === '' ? 'unreadable' : !path.split('/',)
            .includes(TOOL_CGROUP_LEAF,);
        } catch {
          outsideToolCgroup = 'unreadable';
        }
        /**
         The bytes the child moved, `rchar` plus `wchar`.
         */
        let bytes = 0;
        try {
          for (const line of (await readFile(`/proc/${child}/io`, 'utf8',)).split('\n',)) {
            if (line.startsWith('rchar:',)) bytes += Number(line.slice(6,)
              .trim(),);
            if (line.startsWith('wchar:',)) bytes += Number(line.slice(6,)
              .trim(),);
          }
        } catch {
          // a process that ended has no io file
        }
        /**
         The row this child already has, if it was seen before.
         */
        const seen = runs.get(child,);
        if (seen === undefined) {
          runs.set(child, {
            pid: child,
            sessionPid: session,
            comm,
            executableBase: await executableBaseOf(child,),
            ownSession,
            controllingTerminal,
            outsideToolCgroup,
            hookShaped: (outsideToolCgroup === true) && ownSession && (controllingTerminal === 0),
            registration: await registrationOf(child,),
            firstMs: nowMs,
            lastMs: nowMs,
            samples: 1,
            bytes,
            cpuTicks,
            planted: plantedSession !== 0 && session === plantedSession,
          },);
        } else {
          seen.lastMs = nowMs;
          seen.samples += 1;
          seen.bytes = Math.max(seen.bytes, bytes,);
          seen.cpuTicks = Math.max(seen.cpuTicks, cpuTicks,);
        }
        /**
         The row this sample belongs to, which the branch above just set or updated.
         */
        const row = runs.get(child,);
        if ((row !== undefined) && row.hookShaped) series.push(`${String(child,)}\t${String(nowMs,)}\t${String(bytes,)}\t${String(cpuTicks,)}`,);
      }
    }
    await new Promise(function wait(resolve,): void {
      setTimeout(resolve, intervalMs,);
    },);
  }
  /**
   The `runs.tsv` header, with the configuration of the run above it.
   */
  const header = [
    `# measurement started ${new Date(startedMs,).toISOString()} duration_ms ${String(Date.now() - startedMs)}`,
    `# poll_interval_ms ${String(intervalMs)} polls ${String(polls)} sessions ${sessions.join(',')} planted_session ${String(plantedSession)}`,
    `# tool_cgroup_leaf ${TOOL_CGROUP_LEAF} clock_ticks_per_second ${String(CLOCK_TICKS_PER_SECOND)}`,
    'pid\tsession_pid\tcomm\texe_base\town_session\ttty_nr\toutside_tool_cgroup\thook_shaped\tregistration\tfirst_ms\tlast_ms\tsamples\trchar_plus_wchar\tcpu_ticks\tplanted',
  ].join('\n',);
  /**
   One `runs.tsv` line per distinct child.
   */
  const lines = [...runs.values(),].map(function toLine(row: RunRow,): string {
    return [
      row.pid,
      row.sessionPid,
      row.comm,
      row.executableBase,
      String(row.ownSession,),
      String(row.controllingTerminal,),
      String(row.outsideToolCgroup,),
      String(row.hookShaped,),
      row.registration === '' ? '-' : row.registration,
      row.firstMs,
      row.lastMs,
      row.samples,
      row.bytes,
      row.cpuTicks,
      String(row.planted,),
    ].join('\t',);
  },);
  await writeFile(join(outDir, 'runs.tsv',), `${header}\n${lines.join('\n',)}\n`,);
  await writeFile(join(outDir, 'samples.tsv',), `# pid\tms\trchar_plus_wchar\tcpu_ticks\n${series.join('\n',)}\n`,);
  console.log(`wrote ${String(runs.size)} runs and ${String(series.length)} samples to ${outDir} after ${String(polls)} polls at ${String(intervalMs)} ms`,);
}

//endregion Measuring

//region Reporting

/**
 One row of `runs.tsv`.
 */
type Run = Readonly<{
  pid: number;
  comm: string;
  executableBase: string;
  ownSession: boolean;
  controllingTerminal: number;
  outsideToolCgroup: boolean | 'unreadable';
  hookShaped: boolean;
  registration: string;
  firstMs: number;
  lastMs: number;
  samples: number;
  bytes: number;
  cpuTicks: number;
  planted: boolean;
}>;

/**
 One sample of one run: when it was taken, and the two counters at that moment.
 */
type Sample = Readonly<{
  ms: number;
  bytes: number;
  ticks: number;
}>;

/**
 Formats a sorted list's length, extremes and two quantiles, so a table cell carries the distribution and not a lone figure.

 @param values - the numbers to describe

 @returns the description, or `none` for an empty list
 */
function describe(values: readonly number[],): string {
  if (values.length === 0) return 'none';
  /**
   The numbers, lowest first.
   */
  const sorted = [...values,].sort(function ascending(left, right,): number {
    return left - right;
  },);
  /**
   The value at one quantile of the sorted list.
   */
  const at = function quantile(fraction: number,): number {
    /**
     Position of that quantile in the sorted list.
     */
    const index = Math.min(sorted.length - 1, Math.floor(fraction * sorted.length,),);
    return sorted[index] ?? 0;
  };
  return `n=${String(sorted.length)} min=${String(sorted[0])} p50=${String(at(0.5,))} p90=${String(at(0.9,))} max=${
    String(sorted[sorted.length - 1])
  }`;
}

/**
 Counts rows by one property and prints them, largest group first.

 @param title - the heading of the block

 @param rows - the rows to count

 @param keyOf - the property to group by

 @returns the block, as text
 */
function countsBy(
  title: string,
  rows: readonly Run[],
  keyOf: (row: Run,) => string,
): string {
  /**
   How many rows each property value holds.
   */
  const counts = new Map<string, number>();
  for (const row of rows) {
    /**
     The property value this row is counted under.
     */
    const key = keyOf(row,);
    counts.set(key, (counts.get(key,) ?? 0) + 1,);
  }
  /**
   The property values and their counts, largest first.
   */
  const ordered = [...counts.entries(),].sort(function byCount(left, right,): number {
    return right[1] - left[1];
  },);
  return `\n${title}\n${ordered.map(function fmt(entry,): string {
    return `  ${String(entry[1],).padStart(4)}  ${entry[0]}`;
  },)
    .join('\n',)}`;
}

/**
 Reads the two tables of a measurement and prints every figure the measurement page quotes.

 @throws Error when a table is not there or holds no header
 */
async function report(): Promise<void> {
  /**
   Folder the two tables were written to.
   */
  const outDir = argumentOf('--out-dir', '.',);
  /**
   The `runs.tsv` text.
   */
  const runsText = await readFile(join(outDir, 'runs.tsv',), 'utf8',);
  /**
   The lines of that table.
   */
  const lines = runsText.split('\n',);
  /**
   The configuration lines the measurement wrote above the header.
   */
  const comments = lines.filter(function isComment(line,): boolean {
    return line.startsWith('# ',);
  },);
  /**
   The header line, whose column names the rows are read by.
   */
  const columns = (lines.find(function isHeader(line,): boolean {
    return line.startsWith('pid\t',);
  },)
    ?? '').split('\t',);
  /**
   Every distinct child the measurement saw.
   */
  const runs: Run[] = lines.filter(function isRow(line,): boolean {
    return /^\d/.test(line,);
  },)
    .map(function toRun(line,): Run {
      /**
       That row's fields.
       */
      const fields = line.split('\t',);
      /**
       One column of that row, by the name the header gives it.
       */
      const at = function column(name: string,): string {
        /**
         Position of that column in the header.
         */
        const index = columns.indexOf(name,);
        return fields[index] ?? '';
      };
      return {
        pid: Number(at('pid',),),
        comm: at('comm',),
        executableBase: at('exe_base',),
        ownSession: at('own_session',) === 'true',
        controllingTerminal: Number(at('tty_nr',),),
        outsideToolCgroup: at('outside_tool_cgroup',) === 'unreadable'
          ? 'unreadable'
          : at('outside_tool_cgroup',) === 'true',
        hookShaped: at('hook_shaped',) === 'true',
        registration: at('registration',),
        firstMs: Number(at('first_ms',),),
        lastMs: Number(at('last_ms',),),
        samples: Number(at('samples',),),
        bytes: Number(at('rchar_plus_wchar',),),
        cpuTicks: Number(at('cpu_ticks',),),
        planted: at('planted',) === 'true',
      };
    },);
  /**
   Every sample of every judged run, by process id.
   */
  const samplesOf = new Map<number, Sample[]>();
  for (const line of (await readFile(join(outDir, 'samples.tsv',), 'utf8',)).split('\n',)) {
    if (!/^\d/.test(line,)) continue;
    /**
     That sample's fields: process id, elapsed milliseconds, bytes, ticks.
     */
    const [pidText, msText, bytesText, ticksText,] = line.split('\t',);
    /**
     The process id the sample belongs to.
     */
    const pid = Number(pidText,);
    /**
     The samples already collected for that process.
     */
    const collected = samplesOf.get(pid,);
    /**
     The sample itself.
     */
    const sample: Sample = {
      ms: Number(msText,),
      bytes: Number(bytesText,),
      ticks: Number(ticksText,),
    };
    if (collected === undefined) samplesOf.set(pid, [sample,],);
    else collected.push(sample,);
  }

  /**
   The runs the structural test judged hook runs.
   */
  const judged = runs.filter(function shaped(run,): boolean {
    return run.hookShaped;
  },);
  /**
   The real hook runs, the planted stand-in kept apart.
   */
  const real = judged.filter(function notPlanted(run,): boolean {
    return !run.planted;
  },);
  /**
   The planted stand-in runs.
   */
  const planted = judged.filter(function isPlanted(run,): boolean {
    return run.planted;
  },);

  console.log(`tables ${outDir}`);
  for (const comment of comments) console.log(comment,);
  console.log(`\ndistinct direct children of sessions: ${String(runs.length)}`);
  console.log(`judged hook runs: ${String(judged.length)} (real ${String(real.length)}, planted ${String(planted.length)})`);
  console.log(`judged something else: ${String(runs.length - judged.length)}`);
  console.log(countsBy('registered hook commands their own program and arguments matched, real runs:', real, function key(row,): string {
    return row.registration === '-' ? 'no registration of this repository matched' : row.registration;
  },),);
  console.log(countsBy('program of each real run (kernel name / executable link):', real, function key(row,): string {
    return `${row.comm}/${row.executableBase}`;
  },),);
  /**
   Children whose own program and arguments matched a registered hook command and that the structural test did not judge a hook
   run: a miss of the test.
   */
  const missed = runs.filter(function registeredButNotJudged(run,): boolean {
    return run.registration !== '-' && !run.hookShaped;
  },);
  console.log(`\nregistered hook commands the structural test did not judge a hook run: ${String(missed.length)}`);
  console.log(`judged runs whose POSIX session is not their own or whose terminal is not 0: ${
    String(judged.filter(function wrongShape(run,): boolean {
      return !run.ownSession || run.controllingTerminal !== 0;
    },).length)
  }`);
  console.log(`\nreal hook run lifetime observed, ms: ${describe(real.map(function life(run,): number {
    return run.lastMs - run.firstMs;
  },),)}`);
  console.log(`real hook run rchar+wchar at its last sight, bytes: ${describe(real.map(function bytes(run,): number {
    return run.bytes;
  },),)}`);
  console.log(`real hook run processor ticks at its last sight: ${describe(real.map(function ticks(run,): number {
    return run.cpuTicks;
  },),)}`);
  console.log(`real hook runs seen once only: ${String(real.filter(function once(run,): boolean {
    return run.samples === 1;
  },).length)} of ${String(real.length)}`);
  console.log(`real hook runs that used no processor time at all: ${String(real.filter(function noCpu(run,): boolean {
    return run.cpuTicks === 0;
  },).length)}`);
  console.log(`  their lifetimes, ms: ${describe(real.filter(function noCpu(run,): boolean {
    return run.cpuTicks === 0;
  },)
    .map(function life(run,): number {
      return run.lastMs - run.firstMs;
    },),)}`);
  console.log(`  their bytes: ${describe(real.filter(function noCpu(run,): boolean {
    return run.cpuTicks === 0;
  },)
    .map(function bytes(run,): number {
      return run.bytes;
    },),)}`);
  for (const run of planted) {
    console.log(`planted stand-in hook ${String(run.pid,)}: lifetime ${String(run.lastMs - run.firstMs)} ms, bytes ${String(run.bytes)}, `
      + `processor ticks ${String(run.cpuTicks)}, samples ${String(run.samples)}`);
  }

  /**
   The steps one run's windows saw: for each sample that has another sample at least the window later, the bytes and processor
   ticks between them. A run never seen twice, or never twice far enough apart, has no window and cannot be judged.
   */
  const stepsOf = function stepsOf(
    run: Run,
    windowSeconds: number,
  ): readonly { bytes: number; ticks: number }[] {
    /**
     The run's samples, in the order they were taken.
     */
    const samples = samplesOf.get(run.pid,)
      ?? [];
    /**
     The window a pair of samples must span, in milliseconds.
     */
    const windowMs = windowSeconds * MS_PER_SECOND;
    /**
     The steps each such window saw.
     */
    const steps: { bytes: number; ticks: number }[] = [];
    for (let start = 0; start < samples.length; start += 1) {
      /**
       The first sample of the window.
       */
      const first = samples[start];
      if (first === undefined) continue;
      /**
       Where the first sample at least the window later sits.
       */
      let end = start;
      while ((end < samples.length) && (((samples[end]?.ms ?? 0) - first.ms) < windowMs)) end += 1;
      /**
       The last sample of the window.
       */
      const last = samples[end];
      if (last === undefined) break;
      steps.push({
        bytes: last.bytes - first.bytes,
        ticks: last.ticks - first.ticks,
      },);
    }
    return steps;
  };

  /**
   Whether one window of this run moved fewer than the byte number and used no processor time, anywhere in its observed life.
   */
  const wouldEnd = function wouldEnd(
    run: Run,
    windowSeconds: number,
    byteNumber: number,
  ): boolean {
    return stepsOf(run, windowSeconds,)
      .some(function noProgress(step,): boolean {
        return step.bytes < byteNumber && step.ticks === 0;
      },);
  };

  console.log('\n| window | byte number | permitted rate | real runs ended | planted run ended | real runs whose life the window fits |');
  console.log('| --- | --- | --- | --- | --- | --- |');
  for (const windowSeconds of WINDOWS_SECONDS) {
    /**
     How many real runs the window fits inside at all, whatever the byte number.
     */
    const fits = real.filter(function long(reference,): boolean {
      return (reference.lastMs - reference.firstMs) >= (windowSeconds * MS_PER_SECOND);
    },).length;
    for (const byteNumber of BYTE_NUMBERS) {
      /**
       How many real runs this pair would have ended.
       */
      const ended = real.filter(function ends(run,): boolean {
        return wouldEnd(run, windowSeconds, byteNumber,);
      },).length;
      /**
       Whether this pair ends the planted stand-in hook, which it must to be worth offering.
       */
      const endsPlanted = planted.some(function ends(run,): boolean {
        return wouldEnd(run, windowSeconds, byteNumber,);
      },);
      /**
       Bytes per second a hook may trickle at and still be ended by this pair.
       */
      const permittedRate = Math.round(byteNumber / windowSeconds,);
      console.log(
        `| ${String(windowSeconds)} s | ${String(byteNumber)} | ${String(permittedRate)} B/s | ${String(ended)} | ${String(endsPlanted)} | ${String(fits)} |`,
      );
    }
  }

  /**
   The pair of the smallest window and byte number that ends no real run and ends the planted one.
   */
  const safePairs: { window: number; bytes: number }[] = [];
  for (const windowSeconds of WINDOWS_SECONDS) {
    for (const byteNumber of BYTE_NUMBERS) {
      if (real.some(function ends(run,): boolean {
        return wouldEnd(run, windowSeconds, byteNumber,);
      },)) continue;
      if (!planted.some(function ends(run,): boolean {
        return wouldEnd(run, windowSeconds, byteNumber,);
      },)) continue;
      safePairs.push({
        window: windowSeconds,
        bytes: byteNumber,
      },);
    }
  }
  console.log(`\npairs that end no real run and end the planted one: ${String(safePairs.length)} of ${String(WINDOWS_SECONDS.length * BYTE_NUMBERS.length)}`);
  /**
   The largest byte number each window may use and still end no real run.
   */
  const widest = new Map<number, number>();
  for (const pair of safePairs) widest.set(pair.window, Math.max(widest.get(pair.window,) ?? 0, pair.bytes,),);
  console.log('the largest byte number each window may use and still end none of the real runs:');
  for (const [windowSeconds, byteNumber,] of [...widest.entries(),].sort(function byWindow(left, right,): number {
    return left[0] - right[0];
  },)) {
    console.log(`  ${String(windowSeconds)} s: ${String(byteNumber)} bytes`);
  }

  /**
   The largest step of bytes any window of any real run saw that used no processor time, per window: the bound a byte number has
   to stay under to end none of them.
   */
  console.log('\nthe most bytes any real run moved in one window while using no processor time, by window:');
  for (const windowSeconds of WINDOWS_SECONDS) {
    /**
     Every such step of every real run at this window.
     */
    const steps = real.flatMap(function stepsOfRun(run,): readonly { bytes: number; ticks: number }[] {
      return stepsOf(run, windowSeconds,);
    },)
      .filter(function noCpu(step,): boolean {
        return step.ticks === 0;
      },);
    console.log(`  ${String(windowSeconds)} s: ${describe(steps.map(function bytes(step,): number {
      return step.bytes;
    },),)}`);
  }
}

//endregion Reporting
````
