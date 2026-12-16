# Parts 1 and 3 of issue 6991: the waiting processes, measured 2026-12-16

Issue 6991 measured 20 agents on a 61 GiB workstation at 2026-12-15T22:54:
per run `pi` 233 MB,
the driver `drive-pi-subagent.ts` 123 MB,
`mise run` 124 MB,
and the launcher
`start-pi-run-in-a-worktree.ts` 50 MB,
and asked for an agent run with a finished start to hold less than 350 MB beside its own commands.
Parts 1 and 3 landed;
part 2 was written down and not built
(`part-2-of-issue-6991-the-launcher-keeps-its-wait-because-the-systemd-unit-has-no-caller-2026-12-16.md`).

## How one run was measured

One run was started in a throwaway repository,
runs folder,
home and bin folder under the run's own
scratch folder,
with the stand-in programs `mise`,
`systemctl`,
`systemd-run` and `pi` of the same shape as
`check-a-start-after-a-merge-to-the-drivers-source` uses.
The stand-in Pi holds 183 MiB and waits 20 s before its `message_end`,
so the processes that wait for the model are the ones measured.
Eight seconds after the start,
the Pss of every process in the run's process tree was summed from
`/proc/<pid>/smaps_rollup`.

## Before and after

Each row is one measurement,
all on 2026-12-16 with the same harness:

- Before part 1,
  with the launcher started through `mise run` as a coordinator does:
  359.7 MB total:
  `mise` 10.9 MB,
  launcher node 46.0 MB,
  driver node 107.0 MB,
  stand-in Pi 195.8 MB.
- Before part 1,
  with the launcher started through `mise exec -- node`:
  348.6 MB total:
  launcher node 46.6 MB,
  driver node 106.2 MB,
  stand-in Pi 195.8 MB;
  no mise process.
- Before part 3,
  started through `mise exec -- node`,
  driver still importing Pi:
  the same shape:
  46 MB launcher,
  106 MB driver,
  196 MB Pi.
- After part 3,
  started through `mise exec -- node`,
  driver importing no Pi package:
  288.2 MB total:
  launcher node 45.6 MB,
  driver node 46.9 MB,
  stand-in Pi 195.7 MB.

The driver fell from about 106 MB to about 47 MB of Pss.
The one import that held 72 MB was `parseArgs` from `@earendil-works/pi-coding-agent`,
imported only by
`free-form-arguments-of-pi.ts`;
reading the free-form words with the package's own option grammar removed it while keeping every refusal and
the no-session reading.
A control (`the-driver-imports-no-pi-package.unit.test.ts`) imports the supervisor in a fresh Node and holds it
below 70 MB of Pss;
it read 109 MB before the change and about 47 MB after.

The launcher's own wait (part 2) remains:
the launcher process is still in the measured tree at about 46 MB.
Without part 2,
one run with finished start measures about 288 MB,
under the issue's 350 MB bound,
where it measured about 360 MB with `mise run` before.

## What part 1 changed

`mise run` keeps a mise process as parent for the whole life of the command it started;
`mise exec -- node ...`
replaces the mise process with node.
The package's own long-lived starts already used their own Node (`process.execPath`);
the only documented coordinator start for a long-lived unit was the held-batches pass in `README.md`,
which now names `mise exec -- node <entry>` and is held by a test.
The `mise` tasks themselves stay for `--help` and short work.
