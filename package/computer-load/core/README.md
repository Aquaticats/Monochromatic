# @monochromatic-dev/computer-load-core

Reads how busy this computer is against the line of rule `LXO` in `AGENTS.md`:
the processor,
memory and swap,
the disk space of two folders,
the busy share of the disks below them,
and the optional graphics card reading.
`mvm` and both guardrail plugins take these readings from here,
so the probes and the line stand in one place.

The package reads files under `/proc`,
`/sys` and the udev database,
and runs no program except the optional `nvidia-smi` query the caller injects.
A caller supplies `LocalResourceSources`,
so tests read a computer held in memory and generate no load.

## Exports

- `LXO_THRESHOLD_PERCENT` (`50`) and `LXO_JOB_THRESHOLD_PERCENT` (`75`):
  the two lines of rule `LXO`.
- `readCpu`,
  `readMemoryAndSwap`,
  `readDisk`,
  `readDiskBusy`:
  one reading each,
  the processor and disk readings taken over the sample intervals
  `CPU_SAMPLE_INTERVAL_MS` and `DISK_BUSY_SAMPLE_INTERVAL_MS`.
- `disksBelow`:
  which disks hold a path,
  from the mount table and block devices,
  or why they could not be told.
- `readGpu` readings from an injected answer,
  and `probeLocalResources`:
  every reading at once,
  with the first one at or above the line.
- `jobPassingTheLine`:
  whether processors and memory a job asks for would push the computer past the
  job line.
- `describeResourceReading` and `logLocalResourceReadings`:
  one sentence per reading for diagnostics.
