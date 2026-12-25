# What a run record holds and how a backend reads it

After a measured run,
`mvm` writes one JSON file per job under mvm's data folder,
`~/.local/share/mvm/run-records/<job key>.json`.
The environment variable `MVM_RUN_RECORDS_DIR` points the store at another folder for tests and throwaway homes.
A leftover machine ended by a later command's sweep gets no report,
because its caller is gone:
its numbers would go into this same run-records folder,
written by the sweep under the job stored in the run-owned provider record and only if that record also kept the job key.

No backend reads these records today:
the package prints the report and saves the record,
and deliberately makes no size choice.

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

## How a future backend would read it

A backend that wants to choose a size for a job reads
`~/.local/share/mvm/run-records/` (or `runRecordsDir()`),
computes the job key with `jobKeyOf` from the job's repository,
package folder and normalized command,
and reads `<job key>.json`.
It should treat missing,
unreadable or malformed files as no history,
match only records with the same job,
and prefer recent records on the same provider and kind.

A size choice would compare `usage.averageProcessors` and `usage.highestProcessors` with `size.vcpus` across several records,
using `cost.amount` only when `cost.currency` matches the candidate's currency.
One record is a single observation at one size and is no proof that another size will cost less or run faster.
The record carries no advice line:
the printed advice uses fixed thresholds and says so,
and a backend choosing a size owns its own rule.
