# The desktop app's code names folders that cannot be written, tried on 2026-12-23

The code of `folder_write_failure.rs` was built in a throwaway virtual machine (Ubuntu,
kernel 6.8)
and asked about each of [the situations produced there](music-player-how-linux-tells-folders-that-cannot-be-written-apart-2026-12-23.md),
after a real write by an ordinary account had failed.
It was the module's own source without its comments,
with a small stand-in for the `libc` crate.
Run and read by the session that corrected the module;
checked by nobody else.
The slash in a text stands for the end of its bold first line.

```text
writable-folder                    could be written
image-iso-loop                     DiskImage [Read-only file system (os error 30)] :: This is a disk image, so nothing in it can change. / Track levels and your place stay in this app, on this computer.
loop0 loop1 loop2 loop3 loop4 loop5 loop6 loop7 sr0 sr1 vda vda1 vda14 vda15 vda16 
sr0: type=5 ro=1
scsi_debug sda: ro=1 vendor=Linux   
image-squashfs                     DiskImage [Read-only file system (os error 30)] :: This is a disk image, so nothing in it can change. / Track levels and your place stay in this app, on this computer.
btrfs-writable                     could be written
btrfs-readonly-snapshot            Snapshot [Read-only file system (os error 30)] :: This is a snapshot, so nothing in it can change. / Track levels and your place stay in this app, on this computer.
folder-inside-a-snapshot           Snapshot [Read-only file system (os error 30)] :: This is a snapshot, so nothing in it can change. / Track levels and your place stay in this app, on this computer.
folder-inside-a-writable-one       could be written
ext4-writable                      could be written
ext4-mounted-readonly              DriveConnectedReadOnly [Read-only file system (os error 30)] :: This drive is connected read-only. / Track levels and your place stay in this app, on this computer. Once it is connected with write access, they are kept with your music.
device-write-protected             AnythingElse [Read-only file system (os error 30)] :: The app can't add files to this folder. / Track levels and your place stay in this app, on this device. The system's reason: Read-only file system.
ext4-before-error                  could be written
ext4-turned-readonly-by-error      DriveBecameReadOnly [Input/output error (os error 5)] :: This drive has just become read-only. / Your music keeps playing, and new track levels stay in this app for now. Systems can do this when a drive reports errors, so it is worth checking the drive and your backup.
bind-mounted-readonly              DriveConnectedReadOnly [Read-only file system (os error 30)] :: This drive is connected read-only. / Track levels and your place stay in this app, on this computer. Once it is connected with write access, they are kept with your music.
refused-after-it-worked            DriveBecameReadOnly [Read-only file system (os error 30)] :: This drive has just become read-only. / Your music keeps playing, and new track levels stay in this app for now. Systems can do this when a drive reports errors, so it is worth checking the drive and your backup.
other-accounts-folder              AnotherAccountsFolder [Permission denied (os error 13)] :: This folder belongs to another account. / Track levels and your place stay in this app, in your account.
own-folder-without-w               AnythingElse [Permission denied (os error 13)] :: The app can't add files to this folder. / Track levels and your place stay in this app, on this device. The system's reason: Permission denied.
own-folder-refused-after-it-worked FolderCouldBeWrittenBefore [Permission denied (os error 13)] :: The app can no longer add files to this folder. / It still uses the track levels that are there. New ones, and your place, stay in this app until it can.
full-drive-tmpfs                   FullDrive [No space left on device (os error 28)] :: This drive is full. / New track levels and your place stay in this app until there is room.
full-drive-ext4                    FullDrive [No space left on device (os error 28)] :: This drive is full. / New track levels and your place stay in this app until there is room.
ntfs-mounted-readonly              AnythingElse [Read-only file system (os error 30)] :: The app can't add files to this folder. / Track levels and your place stay in this app, on this device. The system's reason: Read-only file system.
nfs-export-readonly                SharedFolder [Read-only file system (os error 30)] :: This shared folder is read-only for you. / Track levels and your place stay in this app, on this computer. If whoever shares it lets you add files, the levels are kept with the music, for everyone who plays from it.
nfs-export-readonly-own-folder     SharedFolder [Read-only file system (os error 30)] :: This shared folder is read-only for you. / Track levels and your place stay in this app, on this computer. If whoever shares it lets you add files, the levels are kept with the music, for everyone who plays from it.
smb-share-readonly                 SharedFolder [Permission denied (os error 13)] :: This shared folder is read-only for you. / Track levels and your place stay in this app, on this computer. If whoever shares it lets you add files, the levels are kept with the music, for everyone who plays from it.
smb-share-writable                 could be written
```

Before the correction the module asked btrfs with a wrong request number,
and only about the opened folder itself,
so no snapshot was recognized;
its unit tests give the flag in and could not show it.

A folder that is itself write-protected on a drive that is no card,
and an NTFS drive connected read-only through a write-protected device,
get the general text:
nothing the system says tells their cause apart.
