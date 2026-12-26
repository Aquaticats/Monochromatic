/**
 Reads how busy this computer is: processor, memory, disk space and the busy
 share of the disks below a folder, against the `LXO` line. Used by `mvm` and by
 the Claude Code and Pi guardrail plugins, so the readings and the line stand in
 one place.

 @module
 */

export * from './reading-types.ts';
export * from './read-load-readings.ts';
export * from './read-disk-busy.ts';
export * from './disks-below-a-path.ts';
export * from './read-gpu.ts';
export * from './job-asking-over-the-line.ts';
export * from './read-computer-load.ts';
export * from './memory-and-processor-limits.ts';

//region Internal exports for built-artifact tests

/**
 A computer’s mount table, block devices and disk counters held in memory, so a
 disk case reads nothing of the host.

 @internal
 */
export {
  diskstatsText,
  mountLine,
  standInSources,
} from './stand-in-computer.ts';
export type {
  StandInComputer,
  StandInDevice,
} from './stand-in-computer.ts';

//endregion Internal exports for built-artifact tests
