# systemd-tmpfiles 262 ages a directory without its change time, so `chmod` keeps no empty folder from the day-old clean of `~/temp`

## Status

Written by the coordinating agent session on 2026-12-06,
unapproved and non-final.
A real run met it,
the driver package's reader now makes the folder again,
and on 2026-12-06 the owner had the rule count a folder's change time too
("Change all my systemd-tmpfiles to account change times too.",
recorded in `doc/decision/scratch-expires-after-a-day-and-the-coordinator-keeps-what-lasts.md`).
Nothing is filed upstream:
the behaviour is documented.

## Symptom

The session keeps scratch under `~/temp/agent`,
which the owner's user tmpfiles rule cleans a day after an entry's last use:

```text
# ~/.config/user-tmpfiles.d/temp.conf
e %h/temp - - - 24h -
```

To keep a folder past the clean,
the session ran `chmod` of the same mode over every file and folder,
which sets each entry's change time (ctime) to now.
At 04:57 on 2026-12-06 it did that over the folders it keeps.
The clean ran at 05:24:27 (`systemd-tmpfiles-clean.timer`,
user instance).
At 05:25 the empty folder `~/temp/agent/held-batches-started-at-the-writers-pace-2026-12-01/waiting` was gone,
while every file of the same folders stayed.
That folder is the queue of the held-batches pass of `package/pi-shared/subagent-driver`.
The pass lists it with `readdir`,
so its next look would have ended it with:

```text
Error: ENOENT: no such file or directory, scandir '<the waiting folder>'
```

## Root cause

1.  tmpfiles ages a file by four timestamps and a directory by three.
    systemd 262.2's `src/tmpfiles/tmpfiles.c` at commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`,
    lines 128 to 129
    ([source](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/tmpfiles/tmpfiles.c#L128-L129)):

    ```c
            AGE_BY_DEFAULT_FILE = AGE_BY_ATIME | AGE_BY_BTIME | AGE_BY_CTIME | AGE_BY_MTIME,
            AGE_BY_DEFAULT_DIR  = AGE_BY_ATIME | AGE_BY_BTIME | AGE_BY_MTIME,
    ```

    An item takes these defaults when its age names no age-by letters,
    at lines 4314 to 4315 of the same file:

    ```c
            item->age_by_file = ab_f > 0 ? ab_f : AGE_BY_DEFAULT_FILE;
            item->age_by_dir = ab_d > 0 ? ab_d : AGE_BY_DEFAULT_DIR;
    ```

2.  The manual says so and why.
    `man 5 tmpfiles.d` of systemd 262
    ([manual page](https://man.archlinux.org/man/tmpfiles.d.5#:~:text=ctime%20for%20directories%20is%20ignored%20by%20default)):
    "If not specified,
    the age-by field defaults to abcmABM",
    and "the aging logic itself will alter the ctime whenever it deletes a file inside it.
    To ensure that running the aging logic does not feed back into the next iteration of itself,
    ctime for directories is ignored by default."

3.  So `chmod` renews a file and not a folder.
    A file whose ctime is new stays.
    A folder is judged by its access,
    birth and modification times alone,
    and an empty folder born more than a day ago whose last listing and last write are more than a day old goes.
    The queue folder was born on 2026-12-01.
    The pass reads it by listing it,
    and nothing had been written into it for longer than a day.
    A folder that still holds a file stays,
    because the clean removes a folder only once it is empty.

The session's own rule said scratch "expires a day after its last change" (`AGENTS.md`,
rule `SXD`).
For a folder that reading was wrong:
the change time is the one timestamp the clean leaves out.

## Verification

Under test:
systemd 262 (`systemd-tmpfiles --version`:
262.2-1-arch).
The harness is a probe under `~/temp/agent`,
cleaned by its own configuration file with `systemd-tmpfiles --user --clean <file>`.
A probe cannot fake a birth time,
so its age names the letters without `b` and `B`;
everything else matches the default.

```sh
# one probe folder, made and aged two days, then renewed the two ways
p="${HOME}/temp/agent/<probe>"
mkdir --parents "${p}/empty-folder-renewed-by-chmod" "${p}/empty-folder-renewed-by-touch"
printf 'x\n' > "${p}/old-file-renewed-by-chmod"
touch --date='2 days ago' "${p}/empty-folder-renewed-by-chmod" "${p}/empty-folder-renewed-by-touch" "${p}/old-file-renewed-by-chmod"
chmod u+r "${p}/empty-folder-renewed-by-chmod" "${p}/old-file-renewed-by-chmod"
touch "${p}/empty-folder-renewed-by-touch"
printf 'e %s - - - acmAM:24h -\n' "${p}" > "${p}.conf"
systemd-tmpfiles --user --clean "${p}.conf"
```

Run on 2026-12-06 at 05:29:

### What stays

- A file aged two days and renewed by `chmod`:
  its ctime is new,
  and files are aged by ctime too.
- An empty folder aged two days and renewed by `touch`:
  its access and modification times are new.
- Every entry,
  under the same probe aged by `acmACM:24h`:
  with `C` named,
  a folder's ctime counts again.
- Every entry,
  under the default age:
  the probe folders were born that minute,
  so their birth time kept them,
  which is why the harness leaves `b` and `B` out.

### What goes

- An empty folder aged two days and renewed by `chmod`,
  under `acmAM:24h`.
  It is the case of the queue folder.

## Verified workarounds

### The reader makes its folder

`package/pi-shared/subagent-driver/src/held-batches.ts`,
`heldBatchesIn`,
calls `mkdir` with `recursive` before it lists the folder (commit `1c5bf67481`;
its control in `held-batches.unit.test.ts` was committed alone first and was red by name with `ENOENT`).
Tradeoff:
a folder a person removed on purpose comes back at the next pass.

### Renew a folder with `touch`

Renew a kept folder with `touch` over its folders (it sets their access and modification times) and `chmod` over its files.
Tradeoff:
a folder's modification time no longer says when its contents last changed,
which no tool of the session reads.

### Count a folder's change time in the rule (the owner's choice)

`~/.config/user-tmpfiles.d/temp.conf` reads `e %h/temp - - - abcmABCM:24h -` since 2026-12-06,
so a folder's change time keeps it as a file's does.
On the probe an empty folder renewed by `chmod` stays under that age,
and a dry run of the real file parses and leaves the same 23 folders unopened ("Permission denied") as the line before.
Tradeoff:
the clean's own deletions change a folder's change time,
so a folder it emptied stays another day,
which is the feedback the manual names.

## What does not work

- `chmod` alone under the default age:
  the case of the symptom.

## Upstream filing decision

Nothing is filed.
`.out-of-scope/` was not consulted,
because the first constraint fails:
it is not upstream's fault.
The behaviour is the documented default and the manual states its reason.
Constraints 2 to 6 were not pursued.
