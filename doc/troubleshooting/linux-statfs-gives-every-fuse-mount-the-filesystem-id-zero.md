# Linux 7.3.8, `stat --file-system --format=%i`: every FUSE mount has the filesystem ID zero, so a program that tells mounts apart by it mixes them up

`statfs(2)` leaves `f_fsid` at zero for a FUSE filesystem.
A cloud drive,
the document portal and gvfs then all have the same ID.
`package/fs-id/core` took that zero for an identity until `fb8eaa89f27`.

## Symptom

`resolveFsId` of `@monochromatic-dev/fs-id-core` gave unrelated mounts the same text:

```text
/mnt/pcloud f-fsid_0 false
/run/user/1000/doc f-fsid_0 false
/run/user/1000/gvfs f-fsid_0 false
```

Nothing failed and nothing was logged beyond the usual warning that the identity may change after a reboot.

## Root cause

The kernel clears the whole answer and lets the filesystem fill it in
([`fs/statfs.c:62-66`][statfs-clear]):

```c
// fs/statfs.c
memset(buf, 0, sizeof(*buf));
retval = security_sb_statfs(dentry);
if (retval)
  return retval;
retval = dentry->d_sb->s_op->statfs(dentry, buf);
```

FUSE fills in everything except the ID,
and says so
([`fs/fuse/inode.c:707-719`][fuse-statfs]):

```c
// fs/fuse/inode.c
static void convert_fuse_statfs(struct kstatfs *stbuf, struct fuse_kstatfs *attr)
{
  stbuf->f_type    = FUSE_SUPER_MAGIC;
  /* ... */
  stbuf->f_namelen = attr->namelen;
  /* fsid is left zero */
}
```

The manual documents the zero:
"Fields that are undefined for a particular filesystem are set to 0" ([`statfs(2)`][statfs-man]).
Our package was wrong to treat it as a value.

## Verification

Run on Linux `7.3.8-1-cachyos` on 2026-12-18.
The kernel source was read at commit `5983268911d2` (7.4.0-rc7).

```sh
# any shell
stat --file-system --format='%i %T' <mount point>
stat --format='%d' <mount point>
```

Mounts whose ID is zero,
with their device numbers:

- `/mnt/pcloud` (`fuse`):
  ID `0`,
  device `82`.
- `/run/user/1000/doc` (`fuse`):
  ID `0`,
  device `138`.
- `/run/user/1000/gvfs` (`fuse`):
  ID `0`,
  device `92`.

Mounts with an ID of their own:

- the repository (`zfs`):
  `7f494103003c07f8`.
- `/proc`:
  `1b00000000`.
- `/dev`:
  `3db116a4345652e8`.

A scan of the mounts this account may read found no other filesystem type with the ID zero.

## Verified workarounds

Use the device number (`st_dev`) when `f_fsid` is zero.
Both `package/fs-id/core` and `package/fs-id/core-rust` do.
The tradeoff:
the kernel hands the number out at mount time,
so it changes when the filesystem is mounted again,
and a later mount can get a number an earlier one had.
Both packages report such an identity as not stable.

## What does not work

- Refusing zero without another answer:
  every path on a FUSE mount would become an error.
- `findmnt --output=UUID`:
  it prints an empty line for these mounts.

## Upstream filing decision

Nothing to file.

1. Is it upstream's fault:
   no.
   The zero is deliberate and documented,
   as the source comment and the manual quoted under "Root cause" show.
2. Can upstream fix it:
   not asked,
   because there is no defect.
3. Is the use supported:
   no.
   The same manual page says "Nobody knows what `f_fsid` is supposed to contain".
4. Would a contribution be welcome:
   not checked,
   for the same reason.
5. Will they likely fix it:
   not checked,
   for the same reason.
6. Is a fix prototyped:
   ours is in both packages;
   none is needed in the kernel.

`.out-of-scope/` holds no entry for the Linux kernel.

[statfs-clear]: https://github.com/torvalds/linux/blob/5983268911d2a13d417856b573bf181109798a63/fs/statfs.c#L62-L66
[fuse-statfs]: https://github.com/torvalds/linux/blob/5983268911d2a13d417856b573bf181109798a63/fs/fuse/inode.c#L707-L719
[statfs-man]: https://man7.org/linux/man-pages/man2/statfs.2.html#:~:text=Fields%20that%20are%20undefined%20for%20a%20particular%20filesystem%20are%20set%20to
