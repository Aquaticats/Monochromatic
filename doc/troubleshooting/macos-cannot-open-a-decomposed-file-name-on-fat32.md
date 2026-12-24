# macOS 27.2.1 lists a decomposed file name on FAT32 and then cannot open it

## Symptom

A FAT32 volume holds a file whose long name is stored decomposed
(`U` followed by `U+0308` for `Ü`).
macOS lists the name,
and every call on it answers "No such file or directory",
`ls -l` included:

```text
# macOS 27.2.1, mount flags: msdos, local, nodev, nosuid, noowners, noatime, fskit
ls: Über NFD.flac: No such file or directory
ls: fts_read: No such file or directory
```

## Root cause

Not traced.
The mount carries the `fskit` flag,
so the FAT driver is an FSKit module.
Its source was not cloned or read.
An inference from the behavior,
not checked:
the name is handed out decomposed and looked up precomposed,
so a name stored decomposed matches neither.

## Verification

Tried on 2026-12-23 with macOS 27.2.1 on Apple Silicon,
on a disk image,
not a physical drive.
Linux made the image with dosfstools 4.2 and mtools 4.0.50.

```bash
# Linux: one name precomposed, one decomposed
truncate -s 64M linuxfat.img
mkfs.fat -F32 -n LINUXFAT linuxfat.img
printf x > "$(printf 'Caf\303\251.txt')"
printf x > "$(printf 'U\314\210ber.txt')"
env LC_ALL=C.UTF-8 mcopy -i linuxfat.img ./*.txt ::

# macOS
hdiutil attach -imagekey diskimage-class=CRawDiskImage -nomount linuxfat.img
diskutil mount LINUXFAT
ls -l /Volumes/LINUXFAT
```

The commands as written here use `.txt` files;
the run itself used `.flac` files and was not repeated with these.

- Opened:
  `Café NFC.flac`,
  `Ångström NFC.flac`,
  `がぎ NFC.flac`,
  `Dossier été/élan.flac`,
  all stored precomposed.
- Failed:
  `Über NFD.flac`,
  stored decomposed,
  asked for in either spelling.
  The image was checked to hold the UTF-16 units `U+0055 U+0308`.
- Not tried:
  exFAT,
  HFS+,
  APFS or a physical drive with a name stored decomposed by another system.

## Verified workarounds

None on macOS was tried.
Renaming the file to a precomposed name on Linux or Windows is expected to work,
because precomposed names opened;
the rename itself was not run.

## What does not work

- Asking for the name precomposed.
- Asking for the name decomposed.

## Upstream filing decision

No `.out-of-scope/` check,
duplicate search or draft was done.
Apple takes such reports through Feedback Assistant,
which needs a person's Apple account,
and whose reports are private.
The 6-constraint check is therefore not walked here:
constraint 6 (a prototyped fix) cannot be met from outside without the driver's source having been read,
which was not done.
This is owed work if anyone wants to report it.
