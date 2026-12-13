# Sizing the shared Codex shell budget

## Selection at 2026-12-13T09:20:41-05:00

The owner chose the 24 GiB and 2400% alternatives with 4,096 tasks and zero swap.
The [decision record](../decision/codex-shell-worker-limits.md) holds the selected defaults.
Codex recorded the comparison here.
This is a non-final estimate of demand and the proposed smaller defaults are superseded.

## Proposal at 2026-12-13T09:19:07-05:00

Codex measured the machine and restored the [selected limits](../decision/codex-shell-worker-limits.md).
These were the candidates before the selection.
The four settings are independent.
They apply to all shells that remain in the slice together.
A separate `systemd-run --user --scope --slice=agent-work.slice` command has its own budget.
The direct probe joined the Codex slice and the scoped probe reported a path under `agent-work.slice`.
A limit grants no reservation of physical memory or CPU time.

- Prefer `MemoryMax=16G` for overlapping work.
  [Actual builds](../troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md)
  peaked at 7.15 to 7.97 GiB each.
  Twice the upper observation just fits,
  with little room for anything else at those peaks.
  `MemoryMax=8G` leaves more memory for desktop applications but only fits one such build.
  At `4G` even one would exceed the ceiling.
  The [earlier lint workload](../troubleshooting/pi-worker-memory-budget.md) used 3,622,907,904 bytes.
  `free --mebi` showed 13,045 MiB available out of 63,152 MiB.
  The desktop's `app.slice/memory.current` was 20,964,564,992 bytes.
  A ceiling of 24 GiB accommodates three such peaks at greater risk of host pressure.
- Prefer `CPUQuota=1600%` as a starting point for parallel builds,
  half the 32 logical CPUs reported by `lscpu`.
  A quota of 2400% leaves less CPU time for other sessions at saturation.
  The restored 200% caps even an otherwise idle machine at two CPUs of time.
  CPU shares do not pin threads or reserve physical cores.
  These are scheduling choices without a measured speedup.
- Prefer `TasksMax=4096` to accommodate a mix of helper processes and threads.
  The separate `agent-work.slice/pids.peak` read 2,759.
  The restored 2,048 would stop a runaway job earlier but could reject that degree of concurrency.
  Only [the old 256-task limit](../troubleshooting/codex-shell-worker-limits.md) has a documented Codex refusal.
- Keep `MemorySwapMax=0` to avoid contributing worker swap traffic.
  This trades the ability to move cold pages out for a firmer bound on pressure.
  `swapon --show` showed both compressed RAM and a second swap device.
  The [swap incident](../troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md)
  documents the consequence of many competing builds.

The compile and task peaks come from other workloads.
They suggest possible demand without measuring this installation's future concurrency.
The restored slice itself had a task peak of three and no CPU throttling at the observation time.
A future sizing check should read its `memory.peak`,
`memory.events`,
`pids.peak`,
`pids.events` and `cpu.stat` during the work it actually carries.
