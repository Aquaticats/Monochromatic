# Windows reads the volume serial of the file itself

## The decision

On Windows,
`fs-id` reads the serial number of the volume that holds a path from the opened path,
and asks PowerShell nothing.
It opens the path with no rights to its contents,
as Rust's own `canonicalize` does,
and refuses a serial of zero.
A path on a drive keeps the text it had,
`volume-serial_` with eight hexadecimal digits.
A volume mounted in a folder now gets its own serial;
before,
it got the identity of the drive that holds the folder.
A network share keeps an identity that may change at the next reboot.

The owner asked on 2026-12-19 whether the generated identity could be made more stable across reboots.
In the question tool the owner then chose "Check it in a Windows VM (Recommended)",
whose text read:
"Pros:
may let volumes without a drive letter count as stable,
and the source name would then say what it reads.
Cons:
a Windows VM run;
network shares may still have to stay "may change"."
Earlier in the same work the owner had said:
"Hey if you discovered a bug in the original ver,
fix it too."
The TypeScript code this package replaced asked about the drive of the path too
(`git show fb8eaa89f27:package/fs-id/core/src/platform-resolvers.ts`,
the lines that call `windowsDriveRoot` and `Win32_LogicalDisk`).

Claude Code ran the check,
built the change and tested it in the virtual machine of "What the check found".
The source names did not change:
a path on a drive was already `volume-serial`,
and a network share stays `device-number`.

## What the check found

Run 2026-12-19T03:03:12+00:00 to 2026-12-19T03:20:40+00:00 in a throwaway virtual machine,
Windows Server 2025 Standard Evaluation 10.0.26100.
`C:\mnt\vol` and `C:\mnt\vol2` were NTFS volumes on virtual disks,
mounted in folders of `C:` and given no drive letter.
`\\localhost\fsidshare` shared `C:\mnt\vol`,
and `Y:` mapped that share.

- The serial read from an opened file equals the one WMI prints for the drive,
  for `C:` (`00885821`) and for the mapped drive `Y:` (`2A794519`).
- After a reboot every serial was the same:
  `C:`,
  both folder volumes,
  and the share.
- Formatting `C:\mnt\vol` again changed its serial from `2A794519` to `ACBF3EA5`,
  so the probe could see a change.
- `GetFinalPathNameByHandleW`,
  which Rust's `canonicalize` calls
  ([Rust 1.100.1](https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/sys/fs/windows.rs#L1649-L1656),
  [its `get_path_canonical`](https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/sys/fs/windows.rs#L1589-L1591)),
  gives `\\?\C:\mnt\vol\x.txt` for a file of the folder volume,
  and `\\?\UNC\localhost\fsidshare\x.txt` for `Y:\x.txt`.
  A resolved path on a drive is therefore on a volume of this computer.

The example program of `package/fs-id/core-rust` before and after the change,
for `C:\fsidtest`,
`C:\mnt\vol`,
`C:\mnt\vol2`,
`\\localhost\fsidshare` and `Y:\`:

```text
# cargo run --example print_filesystem_identity, before the change
volume-serial_00885821	stable
volume-serial_00885821	stable
volume-serial_00885821	stable
device-number_2898214565	runtime	no volume-serial: the path does not start with a drive letter
device-number_2898214565	runtime	no volume-serial: the path does not start with a drive letter
# after the change, 2026-12-19T03:21:50+00:00
volume-serial_00885821	stable
volume-serial_acbf3ea5	stable
volume-serial_4479a33e	stable
device-number_2898214565	runtime	no volume-serial: the resolved path has no drive letter, as a path on a network share has none
device-number_2898214565	runtime	no volume-serial: the resolved path has no drive letter, as a path on a network share has none
```

## A file another program holds open

[`winapi_util::Handle::from_path_any`](https://github.com/BurntSushi/winapi-util/blob/803874c57dc1f10ecd42f7c86d9de72f53818432/src/win.rs#L66-L76) asks for the right to read.
A file another program holds open for itself refuses that,
while Rust's own [`metadata`](https://github.com/rust-lang/rust/blob/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/sys/fs/windows.rs#L1484-L1494) and `canonicalize` open a path with no rights to its contents.
So the first version of this change,
`f6264fbbe43`,
failed on such a file where asking about the drive had worked.
Run 2026-12-19T03:33:24+00:00 in a second throwaway Windows Server 2025 machine,
on a file PowerShell held open with no sharing:

```text
# cargo run --example print_filesystem_identity -- C:\fsidtest\held.txt C:\fsidtest
# at f6264fbbe43
Error: Unresolved { path: "C:\\fsidtest\\held.txt", stable_failure: "no volume-serial: The process cannot access the file because it is being used by another process. (os error 32)", runtime_failure: "no runtime number: The process cannot access the file because it is being used by another process. (os error 32)" }
# opened with no rights
volume-serial_00885821	stable
volume-serial_00885821	stable
```

The test `a_file_held_open_elsewhere_names_its_volume` holds a file open that way.
It passes,
and with the right to read put back it fails.

## Why a network share stays one that may change

A share's serial is what its server reports.
A Windows server reported the serial of the shared volume.
Samba by default [makes the serial from the names of the share and the server](https://github.com/samba-team/samba/blob/90457660b180e435e95dd0a1f46c6aa63b50af50/source3/smbd/smb2_trans2.c#L5081-L5089):
`str_checksum(lp_servicename(...)) ^ (str_checksum(get_local_machine_name())<<16)`.
Nothing of the disk goes into it,
so a disk replaced behind the same share keeps the serial,
and a record about the old disk would match the new one.

## Limits

- `preserve_target_path` asks about a path as it is typed,
  so a path on a mapped drive keeps its letter there and counts as a drive of this computer,
  as it did before.
- Network storage other than Samba and Windows Server was not checked.
- A serial has 32 bits,
  so two volumes can share one by chance,
  as before.
