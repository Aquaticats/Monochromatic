/**
 Reading the metrics one guest run wrote and turning them into the run's usage:
 processor seconds, average and highest processors over a minute, peak memory,
 and the guest's setup and command times.

 All arithmetic happens here, on the host, so the guest only writes raw kernel
 counts and never needs a floating-point helper.

 @module
 */

import { busyTickSecondsOf, } from './guest-processor-ticks.ts';
import {
  memoryKillCountsFromMetrics,
  memoryKillsOf,
} from './memory-kill-counts.ts';

//region Constants

/**
 Format version the guest writes on the first line of its metrics file.
 */
export const GUEST_METRICS_VERSION = 1;

/**
 Microseconds in one second, the unit `cpu.stat`'s `usage_usec` counts in.
 */
const MICROSECONDS_PER_SECOND = 1_000_000;

/**
 Centiseconds in one second, the resolution `/proc/uptime` and the guest's
 processor peak carry.
 */
const CENTISECONDS_PER_SECOND = 100;

/**
 Milliseconds in one second, the unit the host measures create time in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds in the window whose highest average processor count the guest reports.
 */
export const PROCESSOR_PEAK_WINDOW_SECONDS = 60;

/**
 Smallest measured wall time used to divide processor seconds, so a zero
 span never divides by zero.
 */
const MINIMUM_MEASURED_SECONDS = 1e-9;

/**
 Returned when the text is not a version-one guest metrics file.
 */
export const NO_GUEST_METRICS: unique symbol = Symbol('Missing version 1 guest metrics reading');

//endregion Constants

//region Shapes

/**
 What one guest metrics file states, after parsing.
 */
export type GuestMetricsReading = {
  /**
   Guest uptime when the guest script started, in seconds.
   */
  readonly startUptimeSeconds: number;
  /**
   Guest uptime when the caller's command started, when the guest wrote it.
   */
  readonly markUptimeSeconds?: number;
  /**
   Guest uptime right after the caller's command ended, before any sync or
   wrapping the guest does after it, when the guest wrote that mark.
   */
  readonly commandEndUptimeSeconds?: number;
  /**
   Guest uptime right after the flush before a template save ended, when the
   guest wrote that mark.
   */
  readonly syncEndUptimeSeconds?: number;
  /**
   Guest uptime when checkout finished, when the guest wrote that mark.
   */
  readonly checkoutUptimeSeconds?: number;
  /**
   Guest uptime when the caller's command ended, in seconds.
   */
  readonly endUptimeSeconds: number;
  /**
   Processor seconds the guest's kernel counted, when it counted them.
   */
  readonly cpuSeconds?: number;
  /**
   Highest average processors in one minute the guest sampled, in hundredths.
   */
  readonly highestProcessorsCenti?: number;
  /**
   Peak memory bytes the guest reported, when it reported any.
   */
  readonly peakMemoryBytes?: number;
  /**
   Memory-kill count the guest read before the command ran, when it read one.
   */
  readonly memoryKillCountStart?: number;
  /**
   Memory-kill count the guest read after the command ran, when it read one.
   */
  readonly memoryKillCountEnd?: number;
  /**
   Guest processor count `/proc/stat` listed, when the fallback was read.
   */
  readonly guestCpuCount?: number;
  /**
   Processor busy and total ticks from `/proc/stat` at start and end.
   */
  readonly busyStart?: number;
  readonly busyEnd?: number;
  readonly totalStart?: number;
  readonly totalEnd?: number;
};

/**
 One run's measured usage, after the guest reading and the host's create time
 are combined.
 */
export type RunUsage = {
  /**
   Seconds the machine took to be made and prepared before its command started.
   */
  readonly setupSeconds: number;
  /**
   Seconds the caller's command ran.
   */
  readonly commandSeconds: number;
  /**
   Seconds the guest spent after the command ended and before its wrapper
   finished, such as syncing files, when the guest marked the command's end.
   */
  readonly afterCommandSeconds?: number;
  /**
   Seconds the guest spent flushing written pages before saving the kept
   template, when the guest marked that flush's end.
   */
  readonly syncSeconds?: number;
  /**
   Processor seconds the guest's work used.
   */
  readonly cpuSeconds: number;
  /**
   Average processors busy over the guest's setup and command.
   */
  readonly averageProcessors: number;
  /**
   Highest average processors busy over any one-minute window, or over the whole
   run when it was shorter.
   */
  readonly highestProcessors: number;
  /**
   Seconds the host spent asking for, booting and connecting to the machine.
   */
  readonly machineCreateSeconds: number;
  /**
   Seconds the guest spent checking out the commit, when it marked that end.
   */
  readonly checkoutSeconds?: number;
  /**
   Seconds the guest spent preparing its toolchain after checkout, when checkout
   was marked.
   */
  readonly toolsSeconds?: number;
  /**
   Highest memory the guest held, in bytes.
   */
  readonly peakMemoryBytes: number;
  /**
   Processes killed for memory while the command ran, zero when none was killed
   or the guest offered no count.
   */
  readonly memoryKills: number;
};

//endregion Shapes

//region Parsing

/**
 Reads one key=value line set into a map, ignoring blank lines and unknown keys.

 @param text - metrics file contents

 @returns values keyed by field name

 @example
 ```ts
 metricsMapOf('version=1');
 ```
 */
function metricsMapOf(text: string,): ReadonlyMap<string, string> {
  /**
   Values keyed by the field name before the first equals sign.
   */
  const values = new Map<string, string>();
  for (const line of text.split('\n',)) {
    /**
     Position of the field's equals sign.
     */
    const equals = line.indexOf('=',);
    if (equals <= 0)
      continue;
    values.set(
      line.slice(
        0,
        equals,
      )
        .trim(),
      line.slice(equals + 1,)
        .trim(),
    );
  }
  return values;
}

/**
 Reads one decimal field, answering an empty object for an absent or non-numeric one.

 @param map - parsed fields

 @param name - field name to read

 @returns parsed value when present and numeric

 @example
 ```ts
 decimalField({ map: metricsMapOf('a=1'), name: 'a' });
 ```
 */
function decimalField({
  map,
  name,
}: {
  readonly map: ReadonlyMap<string, string>;
  readonly name: string;
},): { readonly value?: number } {
  /**
   Raw field text.
   */
  const raw = map.get(name,);
  if ((raw === undefined) || (raw === ''))
    return {};
  /**
   Parsed amount.
   */
  const value = Number(raw,);
  return Number.isFinite(value,) ? { value, } : {};
}

/**
 Reads one whole-number field, answering an empty object for an absent or invalid one.

 @param map - parsed fields

 @param name - field name to read

 @returns parsed value when present and an integer

 @example
 ```ts
 wholeField({ map: metricsMapOf('a=1'), name: 'a' });
 ```
 */
function wholeField({
  map,
  name,
}: {
  readonly map: ReadonlyMap<string, string>;
  readonly name: string;
},): { readonly value?: number } {
  /**
   Parsed amount.
   */
  const { value, } = decimalField({
    map,
    name,
  },);
  return ((value !== undefined) && Number.isInteger(value,))
    ? { value, }
    : {};
}

/**
 Parses the metrics file a guest script wrote.

 @param text - file contents

 @returns the reading, or {@link NO_GUEST_METRICS} when the text is no version-one metrics file

 @example
 ```ts
 const reading = parseGuestMetrics('version=1\nstart_uptime=100.00\nend_uptime=105.00\n');
 ```
 */
export function parseGuestMetrics(text: string,): GuestMetricsReading | typeof NO_GUEST_METRICS {
  /**
   Fields the file carries.
   */
  const map = metricsMapOf(text,);
  if (wholeField({
    map,
    name: 'version',
  },)
    .value
    !== GUEST_METRICS_VERSION)
    return NO_GUEST_METRICS;
  /**
   Guest uptime at the start of the guest script.
   */
  const startUptimeSeconds = decimalField({
    map,
    name: 'start_uptime',
  },)
    .value;
  /**
   Guest uptime when the caller's command ended.
   */
  const endUptimeSeconds = decimalField({
    map,
    name: 'end_uptime',
  },)
    .value;
  if ((startUptimeSeconds === undefined) || (endUptimeSeconds === undefined)
    || (endUptimeSeconds < startUptimeSeconds))
    return NO_GUEST_METRICS;
  /**
   Guest uptime when the caller's command started, when the guest recorded it.
   */
  const markUptimeSeconds = decimalField({
    map,
    name: 'mark_uptime',
  },)
    .value;
  /**
   Guest uptime right after the command ended, when the guest recorded that mark.
   */
  const commandEndUptimeSeconds = decimalField({
    map,
    name: 'command_end_uptime',
  },)
    .value;
  /**
   Guest uptime right after the flush before a template save ended, when recorded.
   */
  const syncEndUptimeSeconds = decimalField({
    map,
    name: 'sync_end_uptime',
  },)
    .value;
  /**
   Guest uptime when checkout finished, when the guest recorded that mark.
   */
  const checkoutUptimeSeconds = decimalField({
    map,
    name: 'checkout_uptime',
  },)
    .value;
  /**
   Usage reported from the control group's own processor count.
   */
  const usecStart = decimalField({
    map,
    name: 'cpu_usage_usec_start',
  },)
    .value;
  /**
   Usage reported at the end of the command.
   */
  const usecEnd = decimalField({
    map,
    name: 'cpu_usage_usec_end',
  },)
    .value;
  /**
   Processor seconds, from the control group when readable, else from the
   `/proc/stat` ticks the guest read, else absent.
   */
  const cpuSeconds = (usecStart !== undefined) && (usecEnd !== undefined)
    && (usecEnd >= usecStart)
    ? (usecEnd - usecStart) / MICROSECONDS_PER_SECOND
    : undefined;
  /**
   Highest average processors the guest sampled, in hundredths.
   */
  const highestProcessorsCenti = wholeField({
    map,
    name: 'highest_processors_centi',
  },)
    .value;
  /**
   Peak memory bytes the guest read.
   */
  const peakMemoryBytes = wholeField({
    map,
    name: 'peak_memory_bytes',
  },)
    .value;
  /**
   Busy processor ticks at the guest read before the command.
   */
  const busyStart = decimalField({
    map,
    name: 'proc_busy_start',
  },)
    .value;
  /**
   Busy processor ticks at the guest read after the command.
   */
  const busyEnd = decimalField({
    map,
    name: 'proc_busy_end',
  },)
    .value;
  /**
   Processors the guest kernel counted.
   */
  const guestCpuCount = wholeField({
    map,
    name: 'proc_cpus',
  },)
    .value;
  /**
   All processor ticks at the guest read before the command.
   */
  const totalStart = decimalField({
    map,
    name: 'proc_total_start',
  },)
    .value;
  /**
   All processor ticks at the guest read after the command.
   */
  const totalEnd = decimalField({
    map,
    name: 'proc_total_end',
  },)
    .value;
  return {
    ...(busyStart === undefined ? {} : { busyStart, }),
    ...(busyEnd === undefined ? {} : { busyEnd, }),
    ...(checkoutUptimeSeconds === undefined ? {} : { checkoutUptimeSeconds, }),
    ...(commandEndUptimeSeconds === undefined ? {} : { commandEndUptimeSeconds, }),
    ...(syncEndUptimeSeconds === undefined ? {} : { syncEndUptimeSeconds, }),
    ...(cpuSeconds === undefined ? {} : { cpuSeconds, }),
    endUptimeSeconds,
    ...(guestCpuCount === undefined ? {} : { guestCpuCount, }),
    ...(highestProcessorsCenti === undefined ? {} : { highestProcessorsCenti, }),
    ...memoryKillCountsFromMetrics(text,),
    ...(markUptimeSeconds === undefined ? {} : { markUptimeSeconds, }),
    ...(peakMemoryBytes === undefined ? {} : { peakMemoryBytes, }),
    startUptimeSeconds,
    ...(totalEnd === undefined ? {} : { totalEnd, }),
    ...(totalStart === undefined ? {} : { totalStart, }),
  };
}

//endregion Parsing

//region Combining with the host's setup

/**
 Combines one guest metrics reading with the host's machine-create duration.

 The guest's setup time is the span from its script's first read to the mark
 before the caller's command; the total setup adds the machine create time the
 host measured before the guest started. Processor time falls back to the
 `/proc/stat` fraction when no cgroup usage was readable.

 @param reading - parsed guest metrics

 @param machineCreateSeconds - seconds the host spent creating the machine before
 the guest command started

 @returns the run's usage

 @example
 ```ts
 const usage = runUsageFromGuestMetrics({ machineCreateSeconds: 5, reading });
 ```
 */
export function runUsageFromGuestMetrics({
  machineCreateSeconds,
  reading,
}: {
  readonly machineCreateSeconds: number;
  readonly reading: GuestMetricsReading;
},): RunUsage {
  /**
   Guest script duration in seconds.
   */
  const guestSeconds = reading.endUptimeSeconds - reading.startUptimeSeconds;
  /**
   Guest uptime the caller's command started at, or the end when no mark came.
   */
  const mark = reading.markUptimeSeconds ?? reading.endUptimeSeconds;
  /**
   Guest uptime when checkout finished, when the guest recorded that mark.
   */
  const checkoutMark = reading.checkoutUptimeSeconds;
  /**
   Seconds the guest spent from script start to checkout end, when marked.
   */
  const checkoutSeconds = (checkoutMark === undefined)
    ? undefined
    : Math.max(
      0,
      Math.min(
        guestSeconds,
        checkoutMark - reading.startUptimeSeconds,
      ),
    );
  /**
   Seconds the guest spent from checkout end to command start, when marked.
   */
  const toolsSeconds = (checkoutMark === undefined)
    ? undefined
    : Math.max(
      0,
      Math.min(
        guestSeconds,
        mark - checkoutMark,
      ),
    );
  /**
   Guest setup time.
   */
  const guestSetupSeconds = Math.max(
    0,
    Math.min(
      guestSeconds,
      mark - reading.startUptimeSeconds,
    ),
  );
  /**
   Guest uptime the command ended at: its own end mark when written, else the
   wrapper's end.
   */
  const commandEnd = reading.commandEndUptimeSeconds ?? reading.endUptimeSeconds;
  /**
   Command seconds after the mark and up to the command's own end mark.
   */
  const commandSeconds = Math.max(
    0,
    commandEnd - mark,
  );
  /**
   Seconds after the command ended and before the wrapper finished, when the
   guest wrote a command-end mark.
   */
  const afterCommandSeconds = (reading.commandEndUptimeSeconds === undefined)
    ? undefined
    : Math.max(
      0,
      reading.endUptimeSeconds - Math.max(
        mark,
        reading.commandEndUptimeSeconds,
      ),
    );
  /**
   Seconds from the command's end to the flush's end, when the guest flushed.
   */
  const syncSeconds = (reading.syncEndUptimeSeconds === undefined)
    ? undefined
    : Math.max(
      0,
      reading.syncEndUptimeSeconds - Math.max(
        mark,
        commandEnd,
      ),
    );
  /**
   Total setup: host create plus guest preparation.
   */
  const setupSeconds = Math.max(
    0,
    machineCreateSeconds,
  ) + guestSetupSeconds;
  /**
   Processor seconds from the control group, or from `/proc/stat` ticks when
   the guest had no cgroup usage.
   */
  const busyTickSeconds = (reading.busyStart !== undefined) && (reading.busyEnd !== undefined)
    && (reading.totalStart !== undefined)
    && (reading.totalEnd !== undefined)
    ? busyTickSecondsOf({
      busyEnd: reading.busyEnd,
      busyStart: reading.busyStart,
      guestCpuCount: reading.guestCpuCount ?? 1,
      guestSeconds,
      totalEnd: reading.totalEnd,
      totalStart: reading.totalStart,
    },)
    : undefined;
  /**
   Processor seconds the guest's work used.
   */
  const cpuSeconds = reading.cpuSeconds ?? busyTickSeconds
    ?? 0;
  /**
   Whole time the guest was alive, used to average the processors.
   */
  const measuredSeconds = guestSeconds > 0
    ? guestSeconds
    : Math.max(
      MINIMUM_MEASURED_SECONDS,
      setupSeconds + commandSeconds,
    );
  /**
   Average processors busy over the guest's measured time.
   */
  const averageProcessors = cpuSeconds / measuredSeconds;
  /**
   Highest average processors the guest sampled, in whole processors.
   */
  const sampledHighest = (reading.highestProcessorsCenti ?? 0) / CENTISECONDS_PER_SECOND;
  return {
    ...(afterCommandSeconds === undefined ? {} : { afterCommandSeconds, }),
    ...(syncSeconds === undefined ? {} : { syncSeconds, }),
    averageProcessors,
    ...(checkoutSeconds === undefined ? {} : { checkoutSeconds, }),
    commandSeconds,
    cpuSeconds,
    highestProcessors: Math.max(
      sampledHighest,
      averageProcessors,
    ),
    machineCreateSeconds: Math.max(
      0,
      machineCreateSeconds,
    ),
    memoryKills: memoryKillsOf(reading,),
    peakMemoryBytes: Math.max(
      0,
      reading.peakMemoryBytes ?? 0,
    ),
    setupSeconds,
    ...(toolsSeconds === undefined ? {} : { toolsSeconds, }),
  };
}

/**
 Converts a host millisecond duration to seconds, never below zero.

 @param milliseconds - host duration in milliseconds

 @returns duration in seconds

 @example
 ```ts
 secondsFromMilliseconds(1500); // 1.5
 ```
 */
export function secondsFromMilliseconds(milliseconds: number,): number {
  return Math.max(
    0,
    milliseconds,
  ) / MILLISECONDS_PER_SECOND;
}

//endregion Combining with the host's setup
