# Amazon's local NVMe disks answer one temperature read every half second, so reading sensors in a row stalls

Seen on GitHub's hosted runners that run on Amazon EC2,
kernel `7.0.0-1021-aws`,
on 2026-12-26.

## Symptom

Reading `/sys/class/hwmon/hwmon*/temp1_input` of a disk with the model `Amazon EC2 NVMe Instance Storage`
answers two or three times at once,
and then takes 500 ms for each further read.
No error appears.

The test `everything::tests::a_look_at_everything_is_quick` of `package/system-monitor/core-rust` failed with it,
on some runs only:

```text
thread 'everything::tests::a_look_at_everything_is_quick' panicked at src/everything_tests.rs:101:5:
500.29817ms
```

## Root cause

The kernel keeps no temperature.
Each read of `temp1_input` sends the disk a command and waits for the answer,
and readers of one disk wait for each other
([`drivers/nvme/host/hwmon.c`, lines 62 to 95](https://github.com/torvalds/linux/blob/3c7868085e20455dcca86628f074cae4af8d0a0a/drivers/nvme/host/hwmon.c#L62-L95)):

```c
// drivers/nvme/host/hwmon.c
static int nvme_hwmon_get_smart_log(struct nvme_hwmon_data *data)
{
	return nvme_get_log(data->ctrl, NVME_NSID_ALL, NVME_LOG_SMART, 0,
			   NVME_CSI_NVM, data->log, sizeof(*data->log), 0);
}
// ... in nvme_hwmon_read, for every read of a temperature:
	mutex_lock(&data->read_lock);
	err = nvme_hwmon_get_smart_log(data);
```

Amazon's side limits how often such commands are answered.
Its page on the statistics of these disks says so for a neighbouring command:
"[If requests are made more frequently than 1 second intervals,
the NVMe driver might queue the requests,
along with other admin commands,
to be processed at a later time](https://docs.aws.amazon.com/AWSEC2/latest/UserGuide/nvme-detailed-performance-stats.html#:~:text=If%20requests%20are%20made%20more%20frequently)".
That page names no 500 ms and does not mention temperatures;
both were measured here.

Two suspicions were wrong:

- A wait in our crate or in `sysinfo`:
  neither has one on the path of a look.
  The only sleep in `sysinfo` 0.40.5 for Linux waits for a process to end (`src/unix/utils.rs`,
  `wait_process`).
- A slow kind of machine:
  a probe that read each file five times found nothing on 24 machines,
  because it stayed near the first few answers that come at once.

## Verification

```sh
# on the computer in question: 20 reads of each NVMe disk, one after the other
for chip in /sys/class/hwmon/hwmon*; do
  [ "$(cat "$chip/name")" = nvme ] || continue
  cat "$chip/device/model"
  for _ in $(seq 20); do
    start=$(date +%s%N)
    cat "$chip/temp1_input" > /dev/null
    echo "$(( ($(date +%s%N) - start) / 1000000 )) ms"
  done
done
```

Up to 300 reads in a row of each disk,
on 24 runners:

- Slow:
  `Amazon EC2 NVMe Instance Storage`,
  on every one of the runners that had it,
  in `us-east-1` and `us-west-2`.
  The middle read took 500.0 ms,
  and the first slow one was the third or fourth.
- Quick,
  no read above 10 ms:
  `Amazon Elastic Block Store`,
  `MSFT NVMe Accelerator v1.0` of Azure,
  and on the owner's computer an Intel and an SPCC disk.

## Verified workarounds

- Read each chip on a thread of its own,
  wait a bounded time for all of them,
  and ask no chip again while it owes an answer:
  `package/system-monitor/core-rust/src/asking_a_slow_device.rs`.
  The price:
  the number of a slow disk is one look old,
  and missing from the first.
- Read each disk at most once a second.
  The price:
  two programs that read the same disk share the limit and can still be slow.

## What does not work

- Raising the limit of the test:
  every other reading would still wait for the disk.
- Leaving out the disks of Amazon by their model:
  any disk can be slow to answer,
  and the name would be a list to keep up.

## Upstream filing decision

Nothing to file.
`.out-of-scope/` has no entry for the kernel or for Amazon.

1. Upstream's fault:
   no.
   The kernel hands the read on as documented,
   and Amazon documents that frequent requests are queued.
2. Can it be fixed there:
   the kernel could keep the last answer for a second.
3. Is the use supported:
   yes,
   at the pace Amazon names.
4. Would a report be welcome:
   not looked into,
   because the first point fails.
5. Will they fix it:
   not looked into,
   for the same reason.
6. A prototype:
   none,
   for the same reason.
