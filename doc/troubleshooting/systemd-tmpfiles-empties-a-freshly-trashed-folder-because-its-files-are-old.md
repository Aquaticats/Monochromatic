# systemd-tmpfiles 262.2 empties a folder that was just put in the trash, because the files in it are old

## Symptom

A trash folder is given an age in `tmpfiles.d`,
so that deleted things go after a day.
Files trashed one by one last that long.
A folder trashed a moment ago stays in the trash,
but the old files in it are gone at the next cleaning,
so restoring it brings back an empty folder.
There is no error message.

## Root cause

`systemd-tmpfiles` walks into every folder and judges each file by the file's own times.
In `src/tmpfiles/tmpfiles.c`,
`dir_cleanup()` calls itself for a folder before it looks at the age of that folder:

```c

                                q = dir_cleanup(c, i,
                                                sub_path, sub_dir,
                                                atime_nsec, mtime_nsec, cutoff_nsec,
                                                rootdev_major, rootdev_minor,
                                                false, maxdepth-1, false,
                                                age_by_file, age_by_dir);
                                if (q < 0)
                                        r = q;
                        }

                        /* Note: if you are wondering why we don't support the sticky bit for excluding
```

Source:
[systemd 262.2 `tmpfiles.c`, the call for a folder inside](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/tmpfiles/tmpfiles.c#L789-L800).

Every file met there is then checked alone:

```c
                        if (!needs_cleanup(atime_nsec, btime_nsec, ctime_nsec, mtime_nsec,
                                           cutoff_nsec, sub_path, age_by_file, false))
                                continue;
```

Source:
[systemd 262.2 `tmpfiles.c`, the age check of a file](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/tmpfiles/tmpfiles.c#L870-L872).

Putting a folder in the trash renames it.
That renews the change time of the folder,
and not one time of the files in it.
So no choice of timestamps in the age field helps:
the file holds no trace of when its folder was trashed.

That moment is written down elsewhere,
as `DeletionDate` in the `.trashinfo` file beside it,
which `systemd-tmpfiles` does not read.

## Verification

Tried on 2026-12-17 with `systemd 262 (262.2-1-arch)` and `trash-cli 0.24.5.26-3`:

```sh
# run in an empty throwaway folder
d="$PWD"
mkdir --parents "$d/data/Trash/files" "$d/data/Trash/info" "$d/work"
cd -- "$d/work"
mkdir folder
echo old > folder/inside.txt
echo old > single.txt
sleep 5
XDG_DATA_HOME="$d/data" trash-put folder single.txt
echo "e $d/data/Trash/files - - - abcmABCM:3s -" > "$d/expire.conf"
systemd-tmpfiles --user --clean "$d/expire.conf"
find "$d/data/Trash/files"
```

### What stays, as it should

- `single.txt`,
  because the rename renewed its own change time.
- `folder` itself,
  for the same reason.

### What is lost

- `folder/inside.txt`,
  although its folder was trashed in the same second.

## Verified workarounds

`trash-empty 1` from the package `trash-cli` goes by `DeletionDate`.
It removed a folder trashed 25 hours before
and kept a folder of old files trashed just then,
with its files.

The owner chose it on 2026-12-17 ("Timers with trash-empty (Recommended)").
The unit `empty-trash-older-than-a-day.timer` runs it every hour,
once for the owner's account in `~/.config/systemd/user/`
and once for root in `/etc/systemd/system/`:

```ini
# empty-trash-older-than-a-day.service
[Service]
Type=oneshot
ExecStart=/usr/bin/trash-empty -f 1
IOWeight=1
```

The one for root also has `User=root`,
so that systemd sets `HOME`,
by which `trash-empty` finds the trash of root.

What it costs:

- Trash lasts 24 to 25 hours and not exactly a day.
- Trash on a drive that is not mounted stays until the first full hour after it is mounted.
- The trash of other accounts is not touched.
- A file in a trash folder without its `.trashinfo` has no date,
  so it goes at the next run (tried with a throwaway file).

`systemctl --user list-timers empty-trash-older-than-a-day.timer` shows the next run,
and without `--user` the one for root.

## What does not work

- `e …/Trash/files - - - 1d -` with any choice of timestamps,
  for the reason in "Root cause".
- A `~` before the age.
  By `man tmpfiles.d` it keeps what lies directly in the folder and cleans one level further in,
  which is the wrong way round here.
- The limit in Dolphin's settings (`~/.config/ktrashrc`).
  It works only when a KDE program puts something in the trash,
  so it does not see `trash-put`,
  and root's trash is left alone.
  This is from how the setting is described,
  and was not tried.

## Upstream filing decision

Nothing to file.

1. Is it upstream's fault?
   No.
   `man tmpfiles.d` says the age of an entry comes from its own timestamps,
   and it does what it says.
2. Can upstream fix it?
   Only by reading `.trashinfo` files,
   which is the work of a trash program.
3. Do they support this use?
   No mention of trash was found in `man tmpfiles.d`.
4. Would they welcome it?
   Not looked up,
   because the first answer is no.
5. Will they likely fix it?
   Not looked up,
   for the same reason.
6. Is there a prototype?
   No,
   for the same reason.
