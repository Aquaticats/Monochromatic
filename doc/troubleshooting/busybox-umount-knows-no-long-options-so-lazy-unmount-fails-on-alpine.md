# BusyBox `umount` on Alpine 3.25.1 rejects `--lazy`, so a test that unmounts with it fails

## Symptom

On Alpine,
whose `umount` is BusyBox's:

```text
# output of umount --lazy <folder>
umount: unrecognized option: lazy
Usage: umount [-rlfda] [-t FSTYPE] [-O FSOPT] FILESYSTEM|DIRECTORY
```

The test `an_unmounted_drive_keeps_the_list_and_comes_back_when_it_is_mounted_again`
of `package/music-player/desktop-app/src/controller_folder_gone_tests.rs` failed there with `umount failed`.

## Root cause

BusyBox's `umount` reads single-letter options only.
[`umount.c`, its option string and `getopt32` call](https://github.com/mirror/busybox/blob/371fe9f71d445d18be28c82a2a6d82115c8af19d/util-linux/umount.c#L85-L108):

```c
// util-linux/umount.c
#define OPTION_STRING           "fldnrat:" "cvi"
// ...
	opt = getopt32(argv, OPTION_STRING, &fstype);
```

`getopt32` is given no table of long names here,
so `--lazy` is no option.
The lazy unmount is [`-l`, as its usage text says](https://github.com/mirror/busybox/blob/371fe9f71d445d18be28c82a2a6d82115c8af19d/util-linux/umount.c#L43-L54).

The source read is the mirror's commit of the link (BusyBox 1.37.0),
which need not be the exact build Alpine ships;
the usage text Alpine's program printed agrees with it.

## Verification

Run on 2026-12-24 in the `music-player-alpine-build` image of `Containerfile.alpine`
(base `alpine:3.25.1`),
in a privileged container so the test may make its mount namespace:

- With `umount -l`:
  `1 test run: 1 passed`.
- With `umount --lazy`:
  `umount: unrecognized option: lazy`,
  `1 test run: 0 passed, 1 failed`.

A container that forbids the namespace (rootful Podman with its default filters)
makes the test print `skipped: no mount namespace can be made here` and pass,
so such a run shows nothing about either flag.

## Verified workaround

Write `-l`,
which util-linux and BusyBox both take.
Tradeoff:
the call no longer says in words what it does,
so the helper's doc comment says it.

## What does not work

`umount --lazy`,
for the reason given in this page's "Root cause".

## Upstream filing decision

Nothing to file.

1. Upstream's fault:
   no.
   BusyBox's usage text lists the options it takes,
   and `--lazy` is not among them.
2. to 6.
   Not walked further,
   as the first constraint fails;
   no duplicate search,
   prototype or draft was made.

`.out-of-scope/` was searched for `busybox` on 2026-12-24.
