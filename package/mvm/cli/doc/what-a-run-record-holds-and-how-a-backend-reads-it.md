# What a run record holds and how a backend reads it

After a measured run,
`mvm` writes one JSON file per job under mvm's data folder,
`~/.local/share/mvm/run-records/<job key>.json`.
The environment variable `MVM_RUN_RECORDS_DIR` points the store at another folder for tests and throwaway homes.
No backend reads these records today:
the package prints the report and saves the record,
and deliberately makes no size choice.

## The file

Each job key is the first 16 hexadecimal digits of the SHA-256 of the job's repository,
package folder and normalized command.
`jobKeyOf` in `src/backend/run-report/job.ts` computes it.

```json
{
  "version": 1,
  "job": {
    "repository": "https://github.com/owner/repo.git",
    "packageFolder": "package/mvm/cli",
    "command": "git show <commit>"
  },
  "records": [
    {
      "version": 1,
      "date": "2026-12-25T10:00:00.000Z",
      "job": {
        "repository": "https://github.com/owner/repo.git",
        "packageFolder": "package/mvm/cli",
        "command": "git show <commit>"
      },
      "provider": "gcloud",
      "kind": "virtual-machine",
      "size": {
        "vcpus": 8,
        "memoryGiB": 8,
        "name": "e2-standard-8"
      },
      "setupSeconds": 5.12,
      "commandSeconds": 31.44,
      "cost": {
        "amount": 0.006123,
        "currency": "USD"
      },
      "usage": {
        "averageProcessors": 2.34,
        "checkoutSeconds": 12.4,
        "commandSeconds": 31.44,
        "cpuSeconds": 73.6,
        "highestProcessors": 5.25,
        "machineCreateSeconds": 5.12,
        "peakMemoryBytes": 536870912,
        "setupSeconds": 320.12,
        "toolsSeconds": 302.6
      },
      "status": 0
    }
  ]
}
```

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
