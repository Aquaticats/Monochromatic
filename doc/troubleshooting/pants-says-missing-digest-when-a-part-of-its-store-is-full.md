# Pants 2.34.0 ends with "Missing digest" when a part of its store is full

Written by Claude on 2027-01-02.
Found and repaired the same day.

## Symptom

`pants --no-pantsd test …` or `export-codegen …` ends after a few seconds,
with no result for any task,
and prints:

```text
# output of pants 2.34.0
IntrinsicError: Could not identify a process to backtrack to for: Missing digest: An error occurred when attempting to
materialize a working directory at "/tmp/pants-sandbox-…": Was not present in the local store: Digest { hash: Fingerprint<a35e3c…>, … }
```

- Nothing says that a store is full.
- It comes back in every run,
  each time with another file.
- The hashes of all files it names begin with the same character.
  `sha256sum` over the files a task reads shows which ones they are.

## Root cause

Pants keeps the files its tasks read in `~/.cache/pants/lmdb_store/files`,
split into sixteen databases by the first character of the hash.
Each may grow to a sixteenth of `local_store_files_max_size_bytes`.
`pants.toml` set 4 GiB,
so 256 MiB each.
On 2027-01-02 the database `a` stood at 268,431,360 bytes,
4 KiB under that,
and the other fifteen at 247 to 266 MB.
A file that no longer fits is not kept,
and the task that wants to read it ends with the message quoted under "Symptom".

Only the background service of Pants makes the store smaller,
[one hour after it starts](https://github.com/pantsbuild/pants/blob/a174b8e950d2ca828c353f5353a6dd75129815de/src/python/pants/pantsd/service/store_gc_service.py#L33):

```python
# src/python/pants/pantsd/service/store_gc_service.py
gc_interval_secs: float = (1 * 60 * 60),
```

Our calls carry `--no-pantsd`,
so nothing ever made it smaller:
it filled in the fifteen days from 2026-12-18.

## Verification

With Pants 2.34.0 and the full store:

- Six runs of checks that read `doc/` ended with the message,
  with and without checks that start a second Pants.
- The same checks with `PANTS_LOCAL_STORE_DIR` at an empty folder ran.
- The same checks with the full store and `local_store_files_max_size_bytes = 68719476736` ran,
  twice,
  the second time from the store,
  and the database `a` grew past 256 MiB.

To see how full it is:

```sh
# from anywhere
ls -l --block-size=M ~/.cache/pants/lmdb_store/files/*/data.mdb
```

## Verified workarounds

- A larger limit,
  in `pants.toml` since 2027-01-02.
  The store then takes more disk,
  so the daily update throws it away once it holds more than a quarter of the limit
  (`package/monorepo-task/core-exec/src/daily-update-large-pants-store.ts`),
  and the next runs take longer because nothing is remembered.
- For worktrees whose `pants.toml` is older:
  the same line under `[GLOBAL]` in `~/.pants.rc`,
  which Pants reads before every run and which outranks `pants.toml`.
  It applies to every repository of the account.
- `PANTS_LOCAL_STORE_DIR` at an empty folder for one run.
  Nothing is remembered from earlier runs then.

## What does not work

- Repeating the run:
  the file still does not fit.
- Waiting for a moment in which no Pants runs,
  to set the store aside:
  on 2027-01-02 there was none in two minutes,
  because some tasks run for minutes.

## Upstream filing decision

Nothing is filed.
The limit was ours,
and Pants does what its settings say.
That the message does not name the full store is worth a report,
which has not been prepared and would be the owner's to post.
