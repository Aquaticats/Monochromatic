/**
 Milliseconds in one second, for converting between the loop interval and rates.
 */
export const MS_PER_SECOND = 1_000;

/**
 Micro-units (microjoules, microwatts) in one unit.
 */
export const MICRO_PER_UNIT = 1_000_000;

/**
 Milli-units (millidegrees Celsius) in one unit.
 */
export const MILLI_PER_UNIT = 1_000;

/**
 Milliseconds in one day, for the sample retention cutoff.
 */
export const MS_PER_DAY = 86_400_000;

/**
 Milliseconds between two watcher passes.
 */
export const INTERVAL_MS = 2_000;

/**
 Argument that makes the watcher resolve its paths, sensors and limits, log its start line and exit zero without running a pass.
 The installer runs the installed bundle with it as the start check before switching the `current` link.
 */
export const CHECK_START_ARGUMENT = '--check-start';

/**
 The watcher's own intervals in a row across which nothing of a hook run may move before the run is ended.

 Two, and not a number of seconds: the test is an equality of two readings of counters the kernel keeps, so no threshold is
 typed, and the window follows the watcher's own interval instead of a second clock. The count cites the measurement of the
 progress real hook runs made on this host on 2026-12-04
 (`doc/measurement-of-the-progress-real-hook-runs-make-2026-12-04.md`, the section of
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` headed "A hook run
 makes no progress when nothing of it moved across two of the watcher's own intervals"): with one interval one real run of
 the 1,011 would have been ended, with two none, and the planted stand-in is ended either way.
 */
export const HOOK_RUN_QUIET_INTERVALS = 2;

/**
 CFS bandwidth period in microseconds; the quota written to `cpu.max` is the thread count times this.
 */
export const PERIOD_USEC = 100_000;

/**
 Hardware threads the default cap leaves out of the quota, used when the cap file is absent or invalid: the default is
 all of the machine's threads but these, and at least `MIN_THREADS`. On the 32-thread host this was written for it is 30.
 */
export const THREADS_LEFT_UNCAPPED = 2;

/**
 Default IO weight of the `claude-code-bash` cgroup (the kernel default is 100). It is a proportional share, so it only
 matters while a disk is contended. The cgroup has two weight files, one per controller: `io.bfq.weight` is read
 when the disk uses the BFQ scheduler, and `io.weight` is read by the iocost controller (which stays off until
 `io.cost.qos` enables it). The watcher writes both.
 */
export const DEFAULT_IO_WEIGHT = 10;

/**
 Smallest weight either weight file accepts. `io.weight` is documented as `[1, 10000]` in
 `Documentation/admin-guide/cgroup-v2.rst` and checked in `block/blk-iocost.c` (`CGROUP_WEIGHT_MIN`);
 `io.bfq.weight` is documented as `1..1000` in `Documentation/block/bfq-iosched.rst` and checked in
 `block/bfq-iosched.h` (`BFQ_MIN_WEIGHT`), both at Linux v7.2.11.
 */
export const IO_WEIGHT_MIN = 1;

/**
 Largest weight `io.weight` accepts (iocost); a write of a larger weight fails with `EINVAL`.
 */
export const IO_WEIGHT_MAX = 10_000;

/**
 Largest weight `io.bfq.weight` accepts (`BFQ_MAX_WEIGHT`); a write of a larger weight fails with `ERANGE`.
 */
export const IO_BFQ_WEIGHT_MAX = 1_000;

/**
 Consecutive bad samples before a metric raises an alert (3 samples, 6 seconds).
 */
export const BAD_AFTER_SAMPLES = 3;

/**
 Consecutive good samples before an alerting metric clears (5 samples, 10 seconds).
 */
export const CLEAR_AFTER_SAMPLES = 5;

/**
 Thread-count step suggested in the alert text when the cap should be toned down.
 */
export const TONE_DOWN_STEP = 2;

/**
 Smallest thread count the default cap takes and the alert text will suggest.
 */
export const MIN_THREADS = 1;

/**
 Loop passes between two sample log lines (5 passes, 10 seconds).
 */
export const SAMPLE_EVERY_ITERATIONS = 5;

/**
 Days of sample log files kept before pruning.
 */
export const SAMPLE_RETENTION_DAYS = 14;

/**
 How long, in milliseconds, every pass is logged after a load step (burst mode).
 */
export const BURST_MS = 90_000;

/**
 Chiplet split: cores 0 to 7 are read as the first chiplet, cores 8 to 15 as the second.
 */
export const CORES_PER_CHIPLET = 8;

/**
 Core count of the Ryzen 9 7950X; the per-core energy counters are used only when all of them exist.
 */
export const EXPECTED_CORES = 16;

/**
 Thermal target of Zen 4 in degrees Celsius; the chip regulates clocks to sit here under sustained load.
 */
export const DEFAULT_THERMAL_TARGET_CELSIUS = 95;

/**
 Clock in MHz the 7950X holds on all busy cores with boost disabled (observed 4477 to 4494 MHz in the sample log).
 */
export const DEFAULT_BOOST_OFF_MHZ = 4_490;

/**
 Package power step in watts between two passes that starts burst mode.
 */
export const DEFAULT_BURST_STEP_WATTS = 25;

/**
 How many unlabeled motherboard temperature inputs the `gigabyte_wmi` driver exposes.
 */
export const BOARD_SENSOR_COUNT = 6;

/**
 Numbers of the six unlabeled motherboard temperature inputs (`temp1_input` to `temp6_input`).
 */
export const BOARD_SENSOR_INDEXES: readonly number[] = Array.from(
  { length: BOARD_SENSOR_COUNT, },
  function sensorNumber(
    _unused,
    index,
  ): number {
    return index + 1;
  },
);

/**
 How many columns the sample log keeps for the Corsair controller (six fan speeds and a probe temperature).
 They stay in the header so rows written before 2026-10-18 keep their positions, and are empty in new rows.
 */
export const LEGACY_CORSAIR_COLUMN_COUNT = 7;

/**
 How many fan inputs the `nct6687` chip exposes (`fan1_input` to `fan8_input`), one per motherboard fan header.
 */
export const MB_FAN_COUNT = 8;

/**
 Numbers of the `nct6687` fan inputs, in the order of the sample log columns.
 */
export const MB_FAN_INPUTS: readonly number[] = Array.from(
  { length: MB_FAN_COUNT, },
  function fanNumber(
    _unused,
    index,
  ): number {
    return index + 1;
  },
);

/**
 Number of the first logged `nct6687` temperature input, `temp2_input` (System). `temp1_input` (CPU) repeats
 the CPU temperature and is not logged.
 */
export const MB_FIRST_TEMPERATURE_INPUT = 2;

/**
 How many `nct6687` temperature inputs are logged: System, VRM MOS and PCH (`temp2_input` to `temp4_input`).
 */
export const MB_TEMPERATURE_COUNT = 3;

/**
 Numbers of the logged `nct6687` temperature inputs, in the order of the sample log columns.
 */
export const MB_TEMPERATURE_INPUTS: readonly number[] = Array.from(
  { length: MB_TEMPERATURE_COUNT, },
  function temperatureNumber(
    _unused,
    index,
  ): number {
    return index + MB_FIRST_TEMPERATURE_INPUT;
  },
);

/**
 Marks a sensor directory or file that does not exist on this host. It is the empty string, so readers check for it before
 joining a path: an empty string joined with a name is a relative path in the process's working directory, not nowhere.
 */
export const ABSENT: string = '';

/**
 Marks a quantity that could not be measured in this pass (no previous reading, counter reset, missing sensor).
 */
export const NOT_MEASURED: number = Number.NaN;

/**
 Header line of the sample log CSV; column order is part of the interface read by `summarize-samples.ts`.
 New columns are appended, never inserted, so older rows keep their positions.
 */
export const SAMPLE_HEADER: string =
  'utc_time,tctl_c,tccd1_c,tccd2_c,package_w,average_mhz,cpu_pressure_some_avg10,load1,cap_threads,'
    + 'fan1_rpm,fan2_rpm,fan3_rpm,fan4_rpm,fan5_rpm,fan6_rpm,corsair_probe_c,'
    + 'chiplet1_w,chiplet2_w,board1_c,board2_c,board3_c,board4_c,board5_c,board6_c,acpi_c,nvme_c,burst,'
    + 'gpu_edge_c,gpu_w,igpu_edge_c,igpu_w,'
    + 'cpu_fan_rpm,pump_fan_rpm,sys_fan1_rpm,sys_fan2_rpm,sys_fan3_rpm,sys_fan4_rpm,sys_fan5_rpm,sys_fan6_rpm,'
    + 'mb_system_c,mb_vrm_c,mb_pch_c\n';

/**
 Clock ticks in one second, the unit `<procRoot>/<pid>/stat` counts a process's start time in (the kernel's `USER_HZ`).
 `getconf CLK_TCK` read 100 on this host at 2026-12-02T23:44:00-05:00; every architecture this package runs on uses 100.
 */
export const CLOCK_TICKS_PER_SECOND = 100;

/**
 KiB in one MiB, for turning `VmRSS` into the summed resident memory a limit is set in.
 */
export const KIB_PER_MIB = 1_024;

/**
 MiB in one GiB, for the room the memory alert line reports.
 */
export const MIB_PER_GIB = 1_024;

/**
 Program name the kernel reports for a Claude Code session process (`comm`), which is how a pass finds the sessions.
 Measured on this host at 2026-12-02T23:44:57-05:00: four sessions, every one of them `comm` `claude`.
 */
export const CLAUDE_PROGRAM_NAME = 'claude';

/**
 The terminal field of a `<procRoot>/<pid>/stat` line for a process with no controlling terminal, which is the field's value
 7 (`tty_nr`) and its value for a process that leads a POSIX session without a terminal, as a command hook's process is.
 The kernel writes `0` there for every process whose session has no controlling terminal.
 */
export const NO_CONTROLLING_TERMINAL = 0;

/**
 Executable implementing the Freedesktop desktop-notification boundary, the one `package/pi-shared/subagent-driver` and
 `package/pi-plugin/agent-settled-notification` use.
 */
export const NOTIFICATION_COMMAND = 'notify-send';

/**
 Application name the desktop attributes a watcher notification to, so it is told from Pi's and Claude Code's own.
 */
export const NOTIFICATION_APP_NAME = 'Claude Code watch';

/**
 Channel of the notification about a session over its limits: the name of the `.notifyrc` file in `notification-channel/`,
 for which Plasma keeps switches of its own.

 The owner wants these in the notification history and not on the screen, so `ShowPopups` is off for this name in
 `plasmanotifyrc`. A notification about the host's memory names no channel and pops up.
 */
export const SESSION_LIMITS_CHANNEL = 'monochromatic-claude-code-over-limits';

/**
 Hint a notification carries its channel in, which Plasma reads as the name of a `.notifyrc` file.
 */
export const CHANNEL_HINT = 'x-kde-appname';

/**
 Milliseconds after which one notification attempt is killed.

 The driver's bound for one `notify-send` (`NAMED_CALL_NOTIFICATION_ATTEMPT_MILLISECONDS` in
 `package/pi-shared/subagent-driver/src/notification-of-a-named-call.ts`), which it sized from twenty real notifications taking
 20 ms to 3 060 ms on this host at load average 81 to 96: about twice the worst of them, and far below the 25 s GLib
 method-call default such a call would otherwise wait.
 */
export const NOTIFICATION_ATTEMPT_MILLISECONDS = 6_000;

/**
 Bytes of a notification attempt's standard error kept for a diagnostic, the driver's own capture limit: Plasma's refusal is
 about 200 bytes.
 */
export const NOTIFICATION_CAPTURE_LIMIT_BYTES = 4_096;

/**
 Text appended to a captured standard error that reached its limit, so a reader knows the executable said more than is quoted.
 */
export const STDERR_TRUNCATION_MARKER = ' [stderr truncated]';
