# How Linux tells folders that cannot be written apart, produced on 2026-12-23

Each situation of [the notice for a folder that cannot be written](../planning/music-player-cache-in-the-music-folder.md)
was made for real in a throwaway virtual machine (Ubuntu,
kernel 6.8),
and a small program run as an ordinary account asked the system about the folder:
it made a file and wrote 64 KiB to it,
then read the `ST_RDONLY` flag of `statvfs`,
the file system and its options from `/proc/self/mountinfo`,
the folder's owner,
what `access(W_OK)` answers,
and for a drive `ro` and `removable` from `/sys/dev/block`.
Run and read by the session itself;
checked by nobody else.

```text
writable-folder                    write=OK | flag_ro=0 | fs=ext4 mount=rw super=rw | owner_is_me=True mode=755 | access_w=True | ro=0
image-iso-loop                     create=EROFS | flag_ro=1 | fs=iso9660 mount=ro super=ro | owner_is_me=False mode=755 | access_w=False | ro=1 | removable=0
loop0 loop1 loop2 loop3 loop4 loop5 loop6 loop7 sr0 sr1 vda vda1 vda14 vda15 vda16 
sr0: type=5 ro=1
scsi_debug sda: ro=1 vendor=Linux   
image-squashfs                     create=EROFS | flag_ro=1 | fs=squashfs mount=rw super=ro | owner_is_me=False mode=755 | access_w=False | ro=0 | removable=0
btrfs-writable                     write=OK | flag_ro=0 | fs=btrfs mount=rw super=rw | owner_is_me=True mode=755 | access_w=True | subvol_flags=0
btrfs-readonly-snapshot            create=EROFS | flag_ro=0 | fs=btrfs mount=rw super=rw | owner_is_me=True mode=755 | access_w=False | subvol_flags=2
ext4-writable                      write=OK | flag_ro=0 | fs=ext4 mount=rw super=rw | owner_is_me=True mode=755 | access_w=True | ro=0 | removable=0
ext4-mounted-readonly              create=EROFS | flag_ro=1 | fs=ext4 mount=ro super=ro | owner_is_me=True mode=755 | access_w=False | ro=0 | removable=0
device-write-protected             create=EROFS | flag_ro=1 | fs=ext4 mount=ro super=ro | owner_is_me=True mode=755 | access_w=False | ro=1 | removable=0
ext4-before-error                  write=OK | flag_ro=0 | fs=ext4 mount=rw super=rw | owner_is_me=True mode=755 | access_w=True | ro=0 | removable=0
ext4-turned-readonly-by-error      create=EIO | flag_ro=0 | fs=ext4 mount=rw super=rw | owner_is_me=True mode=755 | access_w=True | ro=0 | removable=0
bind-mounted-readonly              create=EROFS | flag_ro=1 | fs=ext4 mount=ro super=rw | owner_is_me=True mode=755 | access_w=False | ro=0
other-accounts-folder              create=EACCES | flag_ro=0 | fs=ext4 mount=rw super=rw | owner_is_me=False mode=755 | access_w=False | ro=0
own-folder-without-w               create=EACCES | flag_ro=0 | fs=ext4 mount=rw super=rw | owner_is_me=True mode=555 | access_w=False | ro=0
full-drive-tmpfs                   write=ENOSPC after create | flag_ro=0 | fs=tmpfs mount=rw super=rw | owner_is_me=False mode=1777 | access_w=True
full-drive-ext4                    write=ENOSPC after create | flag_ro=0 | fs=ext4 mount=rw super=rw | owner_is_me=False mode=1777 | access_w=True | ro=0 | removable=0
ntfs-mounted-readonly              create=EROFS | flag_ro=1 | fs=ntfs3 mount=ro super=ro | owner_is_me=False mode=777 | access_w=False | ro=1 | removable=0
nfs-export-readonly                create=EROFS | flag_ro=0 | fs=nfs4 mount=rw super=rw | owner_is_me=False mode=755 | access_w=False
nfs-export-readonly-own-folder     create=EROFS | flag_ro=0 | fs=nfs4 mount=rw super=rw | owner_is_me=True mode=755 | access_w=False
smb-share-readonly                 create=EACCES | flag_ro=0 | fs=cifs mount=rw super=rw | owner_is_me=True mode=755 | access_w=True
smb-share-writable                 write=OK | flag_ro=0 | fs=cifs mount=rw super=rw | owner_is_me=True mode=755 | access_w=True
```

What it shows:

- Only a real write decides.
  `access` said yes for a Windows share that refused the write,
  and for a drive in an error state.
- A full drive let the file be made and refused the first bytes.
- An ext4 drive that met an error answered `EIO`,
  not the read-only error,
  and none of its flags changed on this kernel.
- A btrfs snapshot shows none of the read-only flags;
  the subvolume's own flag (`BTRFS_IOC_SUBVOL_GETFLAGS`,
  bit 2) tells it apart.
- A read-only share shows as a network file system without a read-only flag;
  NFS answers `EROFS`,
  SMB `EACCES`.
- A drive that is itself write-protected has `ro=1`,
  one that was only mounted read-only `ro=0`.
  `ro=1` does not say that it is a card with a lock:
  images and other devices have it too.
- A disc drive has the device type 5.
- Another account's folder and one's own folder without the write permission both answer `EACCES`;
  the owner tells them apart.

Not tried:
a real disc,
a real card with a lock,
macOS,
Windows,
Android,
and newer kernels' answer for a drive with an error.
