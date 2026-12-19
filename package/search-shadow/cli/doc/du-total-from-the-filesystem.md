# How a `du` total comes from the file system

This page records the capture behind the `du` total shortcut in `src/du_total.rs`,
the small-file-system measurement of the two ways to count a folder,
and the GNU `du` size-text capture the unit tests hold.

Status:
unapproved and non-final.
The checks and measurements below were run on 2026-12-16 in the
`localhost/monochromatic/search-shadow-test:latest` container image
(GNU coreutils 9.12) with a small `tmpfs` mounted inside the container.
The container was bounded with `--memory=2g --cpus=2 --pids-limit=256`,
the lowest disk weight,
and `--cap-add=SYS_ADMIN --security-opt=seccomp=unconfined` so the mount was possible
inside the container's own namespace.
No workstation folder was walked.

## What the shortcut answers

The shortcut answers `du` only when all of these hold:

- the arguments ask for a summarized total (`-s` or `--summarize`);
- every option is one the shortcut reproduces:
  `-h` / `--human-readable`,
  `--si`,
  `-k`,
  `-m`,
  `-B` / `--block-size`,
  `-x` / `--one-file-system`,
  and `-P` / `--no-dereference`;
- every operand is an existing directory (not a file or a symbolic link),
  and no operand is repeated;
- at least one operand is the root of a file system of its own (its device differs from its parent's),
  or holds such a root below it unless `-x` was asked for;
- no bind mount of a subfolder below a file-system root operand comes from a file system that is not
  itself mounted at or below that operand
  (a bind mount on a file system already counted under the root adds no bytes the root answer misses).

Anything else returns to the real `du` unchanged.

## Small file system in a container

Measured with a 4 MiB `tmpfs` mounted at `/small-parent/inside` inside the container,
with one 1 MiB file on it and one small file on `/small-parent`,
and a stand-in real `du` that prints `WALKED` and exits 99 to prove the shortcut never starts it.

The root answered from the file system:

```text
$ PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s -B1 /small-parent/inside
1048576	/small-parent/inside
search-shadow: answered `du` from the file system instead of walking it: the size of the file system mounted at /small-parent/inside (1048576) came from the file system (statvfs), not from a walk of its files.
$ df -B1 --output=used /small-parent/inside
1048576
```

The folder that holds that root below it combined the walk of its own file system with the nested file system's
used bytes:

```text
$ PATH=/shadow-bin:/fakebin:/usr/bin:/bin du -s -B1 /small-parent
1049600	/small-parent
search-shadow: answered `du` from the file system instead of walking it: the size of the file system mounted at /small-parent/inside (1048576) came from the file system (statvfs), not from a walk of its files, and the remaining 1024 of /small-parent was walked on its own file system.
$ /usr/bin/du -sx -B1 /small-parent
1024	/small-parent
```

`1024 + 1048576 = 1049600`,
so the walked remainder plus the nested file system's used bytes is the answer.

A plain folder with no nested file-system root produced the real `du`'s own line byte for byte,
and an option the shortcut does not reproduce (`--apparent-size`) started the stand-in real `du` instead.

## The two ways to count can differ

Measured in the same container on a separate 8 MiB `tmpfs` mounted at `/mnt/t`,
with a 1 MiB file written on it and a second 1 MiB file written then unlinked while descriptor 9 still held it open:

```text
after a: walk=1048576 df=1048576
after unlinked open: walk=1048576 df=2097152
after close: walk=1048576 df=1048576
```

The walk sum came from `du -s -B1 /mnt/t`;
the file system's count came from `df -B1 --output=used /mnt/t`.
The file system's used count includes the one-megabyte file that was unlinked while still open,
which no walk can see.
Compression and blocks shared between copies are other reasons the two counts can differ on a file system that has
them.
The shortcut reports the file system's used bytes from `statvfs`:
`(f_blocks - f_bfree) * f_frsize`,
the same figure `df` shows in its Used column,
not the sum a walk of the entries would produce.

## Size-text capture from GNU `du`

Captured from `du (GNU coreutils) 9.12` inside the same container with `--apparent-size` over sparse files:

```text
0     h=[0]       B1=[0]        k=[0]
1     h=[1]       B1=[1]        k=[1]
999   h=[999]     B1=[999]      k=[1]
1023  h=[1023]    B1=[1023]     k=[1]
1024  h=[1.0K]    B1=[1024]     k=[1]
1025  h=[1.1K]    B1=[1025]     k=[2]
1536  h=[1.5K]    B1=[1536]     k=[2]
10240 h=[10K]     B1=[10240]    k=[10]
102400 h=[100K]   B1=[102400]   k=[100]
1048575 h=[1.0M]  B1=[1048575]  k=[1024]
1048576 h=[1.0M]  B1=[1048576]  k=[1024]
1048577 h=[1.1M]  B1=[1048577]  k=[1025]
1572864 h=[1.5M]  B1=[1572864]  k=[1536]
10485760 h=[10M]  B1=[10485760] k=[10240]
1073741823 h=[1.0G] B1=[1073741823] k=[1048576]
1073741824 h=[1.0G] B1=[1073741824] k=[1048576]
1099511627776 h=[1.0T] B1=[1099511627776] k=[1073741824]
```

The `--si` column without `-h` was captured separately:

```text
1000 si=[1.0k] 1024 si=[1.1k] 1536 si=[1.6k] 9999 si=[10k]
10000 si=[10k] 99999 si=[100k] 100000 si=[100k] 1500000 si=[1.5M]
```

The unit tests in `src/du_total/size_text_tests.rs` read these values.
