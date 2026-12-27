# monochromatic-system-monitor

Reads every number a Linux computer reports about itself,
once for each call.
[Monochromatic System Monitor](../app/README.md) draws them.

## Use

```rust monochromatic-lint-skip-rustdoc
// any caller
use monochromatic_system_monitor::Everything;

let mut everything = Everything::default();
everything.read();
std::thread::sleep(std::time::Duration::from_secs(1));
let sheet = everything.read();
for (line, reading) in sheet.lines().iter().zip(sheet.readings()) {
    println!("{} {}: {reading:?}", line.first_graph.title, line.name);
}
```

A speed needs two looks,
so the first sheet has none.
A line keeps its position in the sheet for as long as the program runs,
and a sensor that stops answering leaves `None` there.

Each line says what a program needs to draw it without knowing the sensor:
its unit,
the end of its scale when it has a natural one,
what adding it to others would mean,
and the graph it starts in.

## Where the numbers come from

- Processor and its threads:
  the time counters of `/proc/stat`.
  The time a processor waits for a disk is a line of its own,
  because it does nothing then.
  Clock speeds come from `sysinfo`.
- Load and pressure:
  `/proc/loadavg` and `/proc/pressure`.
  Only the load of the last minute:
  the longer averages are its past.
- Limits:
  `temp*_crit`,
  `fan*_max` and `power*_cap` of `/sys/class/hwmon`,
  `pp_dpm_sclk` and `pp_dpm_mclk` of AMD graphics cards,
  and `cpuinfo_max_freq` of each thread.
  The kernel hides the highest temperature of AMD processors since Zen,
  so it comes from [the list AMD publishes](https://www.amd.com/en/products/specifications/processors.html),
  which `bin/highest-temperatures-amd-publishes.ts` writes into the program.
  A sensor nobody gives a limit for has none.
- Memory,
  swap and swap traffic:
  `/proc/meminfo` and `/proc/vmstat`.
  Memory in ZFS's cache is a part of its own,
  because the kernel counts it as used by programs.
- ZFS's cache:
  `/proc/spl/kstat/zfs/arcstats`.
- Used space of ZFS pools:
  the kernel module itself,
  through `package/zfs/request-to-openzfs-kernel-device`.
  The number is the pool's top dataset with everything below it,
  snapshots included,
  which `df` leaves out.
  Before the first question it compares the layout that the running module publishes with that of OpenZFS 2.4.4.
  Another release with the same layout works;
  with another layout pools have no line,
  and `Everything::take_missing` says why.
- Used space of other disks:
  the mount table and `statvfs`,
  once for each device.
  Read-only volumes are left out,
  because an image is always full.
- Disks:
  `/proc/diskstats`,
  without partitions and without devices that have no hardware behind them.
- Network:
  `/proc/net/dev`,
  without connections that are down and without the ends of containers' cables.
- Graphics cards:
  use and memory from `sysinfo`,
  power and clock speed from `/sys/class/hwmon`.
  The memory of an Intel card,
  or of an Nvidia card without Nvidia's own driver,
  is left out:
  for those `sysinfo` only learns what this program itself has allocated.
- Temperatures and fans:
  `/sys/class/hwmon`,
  read here and not by `sysinfo`:
  its list merges sensors with the same name,
  so a second graphics card or memory module would be missing.
  Each chip is asked on a thread of its own,
  because some disks take
  [half a second to tell their temperature](../../../doc/troubleshooting/amazon-local-disks-answer-one-temperature-read-every-half-second.md).
  A chip that is late leaves a gap,
  and its answer counts at the next look.

No program is started,
and nothing needs more rights than a user has.

## How much it costs

One look at everything took 0.7 to 1.1 ms on 2026-12-25,
on a server with 4 threads,
8 disks and no sensors,
built with optimization.
A test fails when a look takes more than 100 ms.

## What was seen on real hardware

The tests read files that stand in for the kernel's.
On 2026-12-25 the owner of a CachyOS computer with two Radeon cards and a ZFS pool ran the program:
both cards had their graphs,
and the used space of the pool matched `zfs list`.
Fans,
ZFS's cache and cards of other makers were not compared with another program.
