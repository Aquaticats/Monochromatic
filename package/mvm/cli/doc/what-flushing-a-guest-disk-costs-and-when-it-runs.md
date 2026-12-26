# What flushing a guest disk costs and when a run-commit does it

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-26,
and its report cites no owner acceptance.
What is done:
`run-commit` flushes a guest disk only where a kept template needs it.
What is checked:
the measurements below on rented 8-vCPU spot machines on 2026-12-26,
and the unit controls in
`src/run-commit-flushes-only-before-kept-template.unit.test.ts`
and `src/backend/run-report/run-report.unit.test.ts`.
What is open:
the Google Cloud disk detach path was not directly probed after removing the
setup-phase flush;
only the kept-disk template save is assumed to need the command-phase flush.

## When a flush runs

- Beam:
  a template made of a running machine keeps files written but not flushed.
  The phase scripts carry no `sync`,
  and setup sets no writeback threshold.
- Google Cloud:
  the boot disk itself is kept as the template,
  so the command phase runs `sync || true` after the command and before the
  template save only when the run keeps a template
  (`templatePresent` or no `keepsNoNewTemplate` wrapper).
  The setup never flushes,
  and lowers `/proc/sys/vm/dirty_background_bytes`
  to 16 MiB (`GUEST_EARLY_WRITEBACK_BYTES`) at its start so writeback starts
  during the run.
- A run that keeps no new template,
  such as a container-kind job on a rented
  virtual machine,
  runs no flush and sets no writeback threshold.

A flush is marked after the command's end mark,
and the summary names it as `sync before template save X.XX s` when it reaches
`AFTER_COMMAND_NOTABLE_SECONDS`,
never as command time.

## Beam keeps unflushed files in its template

On 2026-12-26 on a Beam 8-vCPU spot machine:
a command wrote `/root/unflushed.bin`,
64 MiB from `/dev/urandom`,
ran no `sync`,
and ended.
`run-commit` saved the template after the command.
A second `run-commit` booted a new machine from that template and found
`/root/unflushed.bin` at 67,108,864 bytes,
and `sha256sum` printed the same digest as the first run.
So the template holds the unflushed file and Beam needs no guest flush.

## Beam measurements

On a fresh Beam 8-vCPU spot template on 2026-12-26,
after the real setup of this repository (checkout plus pinned tool dev-tools,
rustup and workspace dependency install):

- `/proc/meminfo` had `Dirty: 551632 kB` and `Writeback: 0 kB`.
- `sync` took 277 ms.
- Afterwards `/proc/meminfo` had `Dirty: 180 kB` and `Writeback: 0 kB`.

Then 4 GiB was written as 64 files of 64 MiB with eight parallel `dd`s:

- `/proc/meminfo` had `Dirty: 507904 kB` and `Writeback: 434176 kB`.
- `sync` took 322 ms.
- Afterwards `/proc/meminfo` had `Dirty: 212 kB` and `Writeback: 0 kB`.

## Google Cloud measurements

On a fresh Google Cloud 8-vCPU `n2-highcpu-8` spot machine on 2026-12-26,
after the same real setup of this repository:

- `/proc/meminfo` had `Dirty: 464776 kB` and `Writeback: 92 kB`.
- `sync` took 2,843 ms.
- Afterwards `/proc/meminfo` had `Dirty: 24 kB` and `Writeback: 192 kB`.

Then the same 4 GiB write of 64 files with eight parallel `dd`s:

- `/proc/meminfo` had `Dirty: 999424 kB` and `Writeback: 32768 kB`.
- `sync` took 6,503 ms.
- Afterwards `/proc/meminfo` had `Dirty: 0 kB` and `Writeback: 0 kB`.

## Lowering the background writeback threshold on Google Cloud

A later Google Cloud run on the kept 8-vCPU spot template,
whose setup lowered `/proc/sys/vm/dirty_background_bytes` to 16,777,216 bytes
at its start,
then wrote the same 4 GiB:

- `/proc/meminfo` right after the write had `Dirty: 0 kB` and
  `Writeback: 8192 kB`.
- One second later it had `Dirty: 460 kB` and `Writeback: 0 kB`.
- `sync` took 4 ms,
  against 6,503 ms without the lower threshold.

At the start of setup that run showed `Dirty: 4880 kB`,
against 464,776 kB without the lowered threshold on the earlier fresh run
(the two runs ran different setup paths,
a kept template against a fresh one).
