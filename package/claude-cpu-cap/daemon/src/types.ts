import type { NotificationChannel, } from '@monochromatic-dev/desktop-notification-core/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import type { HookRunMember, } from './hook-run-counters.ts';
import type { ProcessEntry, } from './process-table.ts';

/**
 Metrics the watcher raises alerts for; each is bad at or above its limit.
 */
export type Metric =
  | 'cpu-pressure-some-avg10'
    | 'memory-pressure-some-avg10'
    | 'cpu-thermal-throttle-mhz'
    | 'scheduler-lag-ms';

/**
 Limits per metric, in the unit of the metric.
 */
export type Limits = Readonly<Record<Metric, number>>;

/**
 Locations the watcher reads and writes; every one can be pointed at a fixture directory.
 */
export type Paths = Readonly<{
  /**
   File holding the wanted thread count.
   */
  capFile: string;
  /**
   The `cpu.max` file of the `claude-code-bash` cgroup.
   */
  cgroupFile: string;
  /**
   The `io.weight` file of the `claude-code-bash` cgroup, read by the iocost controller.
   Its directory is the cgroup directory.
   */
  ioWeightFile: string;
  /**
   The `io.bfq.weight` file of the `claude-code-bash` cgroup, read for disks that use the BFQ scheduler.
   */
  ioBfqWeightFile: string;
  /**
   Directory of the hwmon class (`/sys/class/hwmon`).
   */
  hwmonRoot: string;
  /**
   Directory of the proc filesystem (`/proc`).
   */
  procRoot: string;
  /**
   Directory of the daily sample CSV files.
   */
  sampleDir: string;
  /**
   Folder the deciding hook runs write their claims to.
   */
  hookClaimsDir: string;
}>;

/**
 Sensor files and directories found at start; an empty string ({@link ABSENT}) marks a sensor this host lacks.
 */
export type Sensors = Readonly<{
  /**
   The `k10temp` Tctl input file.
   */
  temperatureFile: string;
  /**
   The `zenergy` socket energy counter file.
   */
  socketEnergyFile: string;
  /**
   The 16 per-core energy counter files, indexed by core, or an empty array.
   */
  coreEnergyFiles: readonly string[];
  /**
   The `gigabyte_wmi` directory.
   */
  boardDir: string;
  /**
   The `nct6687` directory, the motherboard fan headers and board temperatures.
   */
  superIoDir: string;
  /**
   The `acpitz` directory.
   */
  acpiDir: string;
  /**
   The `nvme` directory.
   */
  nvmeDir: string;
  /**
   The discrete `amdgpu` directory (the one with a fan input).
   */
  gpuDir: string;
  /**
   The integrated `amdgpu` directory (no fan input).
   */
  igpuDir: string;
}>;

/**
 Raw energy counters and the time they were read, kept between passes to derive watts.
 */
export type EnergyReading = Readonly<{
  /**
   Socket energy counter in microjoules.
   */
  socketMicrojoules: number;
  /**
   Per-core energy counters in microjoules.
   */
  coreMicrojoules: readonly number[];
  /**
   `performance.now()` at the read, in milliseconds.
   */
  at: number;
}>;

/**
 One pass of power and clock measurements; {@link NOT_MEASURED} marks what could not be derived.
 */
export type PowerSample = Readonly<{
  /**
   Counters to compare against on the next pass.
   */
  reading: EnergyReading;
  /**
   Package watts since the previous pass.
   */
  watts: number;
  /**
   Watts of the first chiplet (cores 0 to 7).
   */
  chiplet1Watts: number;
  /**
   Watts of the second chiplet (cores 8 to 15).
   */
  chiplet2Watts: number;
  /**
   Average clock over all threads in MHz.
   */
  mhz: number;
}>;

/**
 Everything a pass needs that does not change between passes.
 */
export type PassInputs = Readonly<{
  /**
   Paths the watcher reads and writes.
   */
  paths: Paths;
  /**
   Discovered sensor locations.
   */
  sensors: Sensors;
  /**
   Alert limits.
   */
  limits: Limits;
  /**
   Tctl in degrees Celsius at which the chip regulates clocks.
   */
  thermalTargetCelsius: number;
  /**
   Clock in MHz with boost off, the reference for the throttle shortfall.
   */
  boostOffMhz: number;
  /**
   Package watts step between passes that starts burst mode.
   */
  burstStepWatts: number;
  /**
   Hardware thread count.
   */
  totalThreads: number;
  /**
   Limits of the session watch and of the host's memory.
   */
  sessionLimits: SessionLimits;
  /**
   The signal boundary and the mode the hook-run watch runs in, which a test hands a recording one instead of.
   */
  ending: HookRunEnding;
  /**
   Channel the desktop is told through when a session or the host's memory passes a limit; a pass never waits for it.
   */
  notify: NotifyDesktop;
  /**
   Parent logger.
   */
  l: Logger;
}>;

/**
 Consecutive bad and good sample counts of one metric and whether it is alerting.
 */
export type Streak = Readonly<{
  /**
   Consecutive samples at or above the limit.
   */
  bad: number;
  /**
   Consecutive samples below the limit.
   */
  good: number;
  /**
   Whether an alert is currently raised.
   */
  alerting: boolean;
}>;

/**
 What a sample did to a streak: raised an alert, cleared one, or nothing.
 */
export type StreakEvent = 'alert' | 'clear' | 'none';

/**
 State carried from one watcher pass to the next.
 */
export type WatchState = Readonly<{
  /**
   Streak per metric.
   */
  streaks: Readonly<Record<Metric, Streak>>;
  /**
   Energy counters from the previous pass.
   */
  reading: EnergyReading;
  /**
   `performance.now()` of the previous tick.
   */
  previousTickAt: number;
  /**
   Number of passes run.
   */
  iteration: number;
  /**
   `performance.now()` until which every pass is sampled (burst mode); 0 when idle.
   */
  burstUntil: number;
  /**
   Package watts of the previous pass, for burst detection.
   */
  previousPassWatts: number;
  /**
   Local date of the last sample file, to prune once per day.
   */
  sampleDay: string;
  /**
   Streaks of the session watch: one per session and kind, plus the host's memory.
   */
  sessionWatch: SessionWatchState;
}>;

/**
 Streaks of the session watch carried from one pass to the next.
 */
export type SessionWatchState = Readonly<{
  /**
   Streak per session and kind, keyed `<pid>:<start ticks>:<kind>`; a key that disappears is a session that ended.
   */
  sessions: Readonly<Record<string, Streak>>;
  /**
   Streak of the host's memory taken percent.
   */
  memory: Streak;
  /**
   Whether the pass has already said that it cannot tell a hook run from a tool command on this host, so it says it once
   instead of every 2 seconds.
   */
  toldCannotTell: boolean;
  /**
   What the hook-run watch keeps of every run it judged, keyed by the run's process id and start time.
   */
  hookRuns: HookRunWatch;
  /**
   Idle-since timestamps of Pants daemons this watch saw idle, keyed by process id and start time.
   */
  pantsdIdle: PantsdIdleState;
}>;

/**
 What the hook-run watch keeps of one hook run between two passes: the run still being watched for progress, or one the end
 signal has already gone to and which waits for the signal that cannot be refused.
 */
export type HookRunQuiet =
  | Readonly<{
    /**
     The run is watched for progress: the end signal has not gone to it and is not due.
     */
    phase: 'watching';
    /**
     The set of processes the run was read as at the last pass: its own process and every descendant of it.
     */
    members: readonly HookRunMember[];
    /**
     How many of the watcher's intervals in a row, up to the last pass, nothing of the run moved.
     */
    quiet: number;
    /**
     The reason the run could not be told at all, once it has been reported, so it is reported once and not every interval.
     */
    told: string;
  }>
    | Readonly<{
      /**
       The ordinary end signal has gone to the run, or would have in the report mode, and the next pass is the one that
       sends the signal which cannot be refused.
       */
      phase: 'stopping';
      /**
       The set of processes the run was read as at the last pass.
       */
      members: readonly HookRunMember[];
      /**
       How many of the watcher's intervals in a row nothing moved before the run was judged.
       */
      quiet: number;
      /**
       The members the ordinary end signal went to, or would have gone to in the report mode.
       */
      stopped: readonly HookRunMember[];
      /**
       Whether the pass after the end signal has already sent, or said it would send, the signal that cannot be refused.
       */
      reinforced: boolean;
      /**
       The reason the run could not be told at all, once it has been reported.
       */
      told: string;
      /**
       Process id of the session the run belongs to, kept so the signal that cannot be refused can name it on a pass where the
       run is no longer judged, which is a pass whose reading of the session may already be gone.
       */
      sessionPid: number;
      /**
       Program name of the run, kept for the same line.
       */
      program: string;
      /**
       The deadline the run stood past before the watcher ended it, when its claim named one. The line then says a call
       went through unjudged by it.
       */
      unjudgedDeadlineMs?: number;
    }>;

/**
 What the hook-run watch keeps of every run it judged, keyed `<process id>:<start ticks>`.
 */
export type HookRunWatch = Readonly<Record<string, HookRunQuiet>>;

/**
 Idle-since timestamps of Pants daemons keyed by `<process id>:<start ticks>`; a key missing from the map is a daemon
 that is not idle.
 */
export type PantsdIdleState = Readonly<Record<string, number>>;

/**
 Limits of the session watch, each bad at or above its value, so a limit of 0 is the positive control that makes it fire.
 */
export type SessionLimits = Readonly<{
  /**
   Descendant processes of one Claude Code process.
   */
  processes: number;
  /**
   Summed resident memory of one Claude Code process's descendants, in MiB.
   */
  residentMib: number;
  /**
   Age in seconds of the oldest hook run of one Claude Code process.
   */
  hookRunAgeSeconds: number;
  /**
   Percent of the host's memory that is not available, counting the ZFS ARC above its minimum as available.
   */
  memoryTakenPercent: number;
}>;

/**
 What one pass saw of one session's hook runs: the oldest run its test judged, or why it judged none.

 The states a session without a judged run can be in are kept apart, because a person reading an alert line acts differently
 on each: no run is open, this host cannot tell a hook run from a tool command at all, or a child that has the shape of a hook
 run had a `cgroup` line that could not be read, so none of it was judged.
 */
export type HookRunReading =
  | Readonly<{
    /**
     The oldest run the test judged.
     */
    state: 'oldest';
    /**
     Process id of that hook run.
     */
    pid: number;
    /**
     Program the run is, by its executable's base name or the kernel's own name for it.
     */
    program: string;
    /**
     How long it has lived, in seconds.
     */
    ageSeconds: number;
  }>
    | Readonly<{
      /**
       Every direct child of the session was judged, and none was a hook run.
       */
      state: 'none-open';
    }>
    | Readonly<{
      /**
       This host has no tool cgroup, so no child is judged a hook run.
       */
      state: 'host-cannot-tell';
      /**
       Last component of the tool cgroup's path, the directory this host lacks.
       */
      toolCgroupLeaf: string;
    }>
    | Readonly<{
      /**
       No run was judged, and children that have the shape of a hook run had a `cgroup` line that could not be read.
       */
      state: 'children-not-classified';
      /**
       How many of the session's direct children were never judged.
       */
      children: number;
    }>;

/**
 What one pass saw of one Claude Code process: how many descendants it holds, how much they hold, and its hook runs.
 */
export type SessionReading = Readonly<{
  /**
   Process id of the Claude Code process.
   */
  pid: number;
  /**
   Start time of the Claude Code process in clock ticks since boot; with the pid it tells one session from a later one that
   reuses the pid.
   */
  startTicks: number;
  /**
   Descendant processes, of every depth.
   */
  processes: number;
  /**
   Summed resident memory of the descendants in MiB.
   */
  residentMib: number;
  /**
   Descendants that are not in the tool cgroup, the ones with no memory limit of Claude Code's over them.
   */
  outsideToolProcesses: number;
  /**
   Summed resident memory of the descendants outside the tool cgroup, in MiB.
   */
  outsideToolResidentMib: number;
  /**
   What this pass saw of the session's hook runs: the oldest run the test judged, or why it judged none.
   */
  hookRun: HookRunReading;
  /**
   Every run this pass's test judged, which is the set the hook-run watch compares between two passes and ends.
   */
  judgedRuns: readonly ProcessEntry[];
}>;

/**
 What one pass saw of the host's memory.
 */
export type MemoryReading = Readonly<{
  /**
   Percent of `MemTotal` that is not available.
   */
  takenPercent: number;
  /**
   Available memory in MiB, with the ZFS ARC above its minimum counted as available.
   */
  roomMib: number;
  /**
   `MemTotal` in MiB.
   */
  totalMib: number;
  /**
   `MemAvailable` in MiB, as `<procRoot>/meminfo` reports it.
   */
  availableMib: number;
  /**
   ZFS ARC size above its `c_min`, in MiB, counted as available because the kernel reclaims it (0 when this host has no ZFS).
   */
  arcAboveMinMib: number;
}>;

/**
 Delivers one desktop notification; the pass never waits for it and never fails by it.
 */
export type NotifyDesktop = (notification: Readonly<{
  title: string;
  body: string;
  /**
   Kind of notification this is, which the person can switch apart from the others.
   */
  channel: NotificationChannel;
}>) => void;

/**
 Which of the two things the watcher's hook-run watch does: name a run it would end, or end it.

 The unit starts the watcher with the word in `CPU_WATCH_HOOK_RUN_MODE`, and the repository's unit file starts it in `end`:
 the day of lines that was waited for held one run the watcher named and left alone, and the owner switched the ending on at
 2026-12-06T07:48:51-05:00 once the session named the two hooks that wait by design. `report` stays a mode this program has,
 and it is the default for a watcher started with no word.
 */
export type HookRunEndingMode =
  | 'report'
    | 'end';

/**
 What the kernel did with one signal this program sent.
 */
export type SignalDelivery =
  | Readonly<{
    /**
     The kernel accepted the signal for the process.
     */
    state: 'sent';
  }>
    | Readonly<{
      /**
       No process holds that number any more, so nothing was delivered.
       */
      state: 'gone';
    }>
    | Readonly<{
        /**
         The signal was refused, and the reason is the system's own words.
         */
      state: 'refused';
      reason: string;
    }>;

/**
 The signal boundary the hook-run watch sends through, and the interval between two of its passes.

 A test hands it one that records instead of sending, which is how every control runs on stand-in sessions.
 */
export type HookRunEnding = Readonly<{
  /**
   Whether a run that makes no progress is ended, or only named as one that would be.
   */
  mode: HookRunEndingMode;
  /**
   Milliseconds between two passes, which is the only clock the test has: the count of intervals it waits is measured in this.
   */
  intervalMs: number;
  /**
   Sends one signal to one process, and answers what the kernel did with it, so a line never claims a signal the kernel
   refused.
   */
  send: (request: Readonly<{
    pid: number;
    signal: NodeJS.Signals
  }>) => SignalDelivery;
}>;
