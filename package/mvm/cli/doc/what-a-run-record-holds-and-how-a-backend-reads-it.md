# What a run record holds and how a backend reads it

After a measured run,
`mvm` writes one JSON file per job under mvm's data folder,
`~/.local/share/mvm/run-records/<job key>.json`.
The environment variable `MVM_RUN_RECORDS_DIR` points the store at another folder for tests and throwaway homes.
A leftover machine ended by a later command's sweep gets no report,
because its caller is gone:
its numbers would go into this same run-records folder,
written by the sweep under the job stored in the run-owned provider record and only if that record also kept the job key.

`mvm run` and `mvm run-commit` on a rented machine read these records when the caller
writes neither `--vcpus` nor `--memory`:
they take the size at which the job cost least so far,
setup included,
through one pure choice every rented provider shares
(`chooseSizeFromRunRecords` in `src/backend/run-report/size-choice-from-run-records.ts`).
A caller's number always wins,
both numbers and each alone,
and containers and local machines (podman,
libvirt,
beam-container,
gcloud-run)
keep their defaults because nothing is rented there.
With no record of the job the default floors of 4 vCPUs and 8 GiB stay as they were.

## The file

Each job key is the first 16 hexadecimal digits of the SHA-256 of the job's repository,
package folder and normalized command.
`jobKeyOf` in `src/backend/run-report/job.ts` computes it.

One real record,
written by `mvm run` on Beam on 2026-12-25 in a throwaway folder named `real-run-cwd`:

```json
{
  "job": {
    "command": "true",
    "packageFolder": ".",
    "repository": "real-run-cwd"
  },
  "records": [
    {
      "commandSeconds": 0,
      "cost": {
        "amount": 0.000029819357745000006,
        "currency": "USD"
      },
      "date": "2026-12-25T11:04:55.063Z",
      "job": {
        "command": "true",
        "packageFolder": ".",
        "repository": "real-run-cwd"
      },
      "kind": "virtual-machine",
      "provider": "beam",
      "size": {
        "vcpus": 2,
        "memoryGiB": 4,
        "name": "spot"
      },
      "setupSeconds": 5.963871549,
      "status": 0,
      "usage": {
        "averageProcessors": 0.00009842599646506906,
        "commandSeconds": 0,
        "cpuSeconds": 0.000587,
        "highestProcessors": 0.00009842599646506906,
        "machineCreateSeconds": 5.963871549,
        "peakMemoryBytes": 3932160,
        "setupSeconds": 5.963871549
      },
      "version": 1
    }
  ],
  "version": 1
}
```

A `run-commit` record also carries `checkoutSeconds` and `toolsSeconds` when the guest wrote its checkout mark,
so setup splits into `machineCreateSeconds` (asking for,
booting and connecting to the machine),
checkout and tools.
When the guest wrote its command-end mark,
`usage` also carries `afterCommandSeconds`,
the time from the command's own end to the wrapper's finish,
and `syncSeconds` when the guest flushed before a kept template save;
the summary line names a notable flush as `sync before template save`
and other after-command work as `after command` when it reaches one second;
command time ends at that mark.
The measurements and when a flush runs are in
[what flushing a guest disk costs](what-flushing-a-guest-disk-costs-and-when-it-runs.md).
The 2026-12-25T10:17:13.903Z Google Cloud record had setup 357.72 s and command 47.14 s;
its log times split that setup as 63.8 s asking and choosing (including 35.8 s removing a stale disk),
32.4 s booting,
14.4 s first connection,
and 247.1 s guest preparation (checkout and tools,
tools by far the longest part).
The summary line names the longest measured part when setup takes longer than command,
for example `longest setup part: tools 247.10 s`.

Records are newest first and at most 20 are kept per job.
Each write goes to a hidden temporary file and is renamed into place,
so a reader sees the previous whole file or the new whole file,
never a half-written one.
Adding a record reads the existing list and drops the oldest beyond the bound;
two processes saving one job at the same moment can lose one of their records,
which is acceptable for measurements.

Commit hashes and generated machine names in the command are replaced with `<commit>` and `<machine>` so runs of the same work share one job key.
The repository is the anonymous remote URL when known,
else the checkout folder name.
The package folder is relative to the checkout top,
`.` at the top.

## How a rented run reads it

Both shared run helpers read
`~/.local/share/mvm/run-records/` (or `runRecordsDir()`),
compute the job key with `jobKeyOf` from the job's repository,
package folder and normalized command,
and read `<job key>.json`.
A missing,
unreadable,
malformed or foreign record file is no history and never an error;
only records whose job matches the asked job are kept.
A container or local machine keeps its defaults and reads none of this.

Only records with `status` zero (runs whose command did not fail),
a measured `usage`
and a `cost` count.
Costs are compared in one currency:
the caller's when named,
else the newest usable record's,
and a record priced in another currency is ignored.
Each processor count's records are reduced to their median cost and median whole-run time
(`setupSeconds + commandSeconds`,
so setup is included).
The cheapest count wins,
except that a count within `NEARLY_EQUAL_COST_SHARE` (5%) of the cheapest cost gives way to the faster one.

Two neighbours are tried while those records stand:
when the cheapest count had `highestProcessors` at or below half its processors
(`SMALLER_SIZE_HIGHEST_SHARE`,
0.5) the next run asks for half,
never below `MINIMUM_CHOSEN_VCPUS` (2);
when its `averageProcessors` reached `LARGER_SIZE_AVERAGE_SHARE` (0.8) of its processors
the next run asks for double,
never above the largest processor count the provider's own list offers.
A neighbour with records that cost more than the cheapest,
or no less and no faster,
is not tried again while those records stand.

Memory is at least the memory the cheapest recorded size had,
at least the highest measured `usage.peakMemoryBytes` plus `MEMORY_HEADROOM_SHARE` (25%),
and twice the memory of the largest machine on which `usage.memoryKills` grew (`MEMORY_AFTER_KILL_FACTOR`),
whether that run succeeded or failed:
a run that dies for want of memory says nothing about its cost and everything about the memory,
rounded up to whole gibibytes.

One plain line on standard error says which size was taken,
why,
the median cost and time it rests on,
and that `--vcpus` and `--memory` name another size.
One record is a single observation at one size and is no proof another size costs less;
the printed advice after a run still uses its own fixed thresholds.
