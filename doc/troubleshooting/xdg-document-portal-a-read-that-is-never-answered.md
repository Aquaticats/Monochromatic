# xdg-document-portal 1.18.4: a read from the FUSE mount that never answers

**Written by Claude.**
Trial of 2026-12-26 on a rented Ubuntu 24.04 machine.
The one recorded case is from a Flatpak player built from commit `5dd849bcfbbafc9c11d097df76be0a738702e602`;
the later harness runs used `xdg-desktop-portal 1.18.4-1ubuntu1.24.04.1`,
`fuse3` and `libfuse3-3` `3.14.0-5build1`,
and kernel `7.0.0-1022-gcp`.
No hang was reproduced in the harness runs below.

## Symptom

The music player's engine waited for the first piece of a song handed over through the document portal.
Nothing played and later second starts logged
`the running player took songs from a later start has_activation_token=false files=1`,
but no `queue applied; the library rows are projected next` followed.
`/proc/<pid>/task/<tid>/stack` of the player's `read-ahead` thread showed:

```text
[<0>] folio_wait_bit_common+0x143/0x390
[<0>] filemap_update_page+0x31d/0x350
[<0>] filemap_get_pages+0x448/0x500
[<0>] filemap_read+0x115/0x510
[<0>] generic_file_read_iter+0xbb/0x110
[<0>] fuse_file_read_iter+0xe0/0x170
[<0>] vfs_read+0x261/0x390
[<0>] __x64_sys_pread64+0x98/0xd0
```

The `pread64` was 12380 bytes at offset 0 of
`/run/flatpak/doc/<id>/song-006.flac`,
a document lent by the portal.
The portal's `fuse mainloop` threads were all in `fuse_dev_do_read`,
and its main thread was in `poll()`.
The player's engine thread was waiting on a futex.
Two file descriptors of the player pointed at `/run/flatpak/doc/...` files marked `(deleted)` in `/proc/<pid>/fd`
(the known `/proc/self/fd` display of document portal files,
issue 1975).
`/sys/fs/fuse/connections/<n>/waiting` was not recorded in that run.

## What the one recorded case shows

The read was issued by the player's read-ahead thread for a document lent by `flatpak run --file-forwarding`.
The kernel waited in the FUSE page cache path for that read,
not in a named-path or queue path of the player.
The document portal process had no fuse worker in the read handler at the time of the dump;
either its answer never left the portal,
or the kernel was waiting on a folio lock held elsewhere.
The recorded stacks cannot tell those apart,
and no `/sys/fs/fuse/connections` counter was kept.

Two earlier readings are disproved:

- The twenty-file `Open` was not the cause.
  A clean session applied one `Open` with 2,
  5,
  20 and 200 songs in 74,
  77,
  86 and 225 ms.
  The one-`Open`-with-20 attempt in round 1 ran in a holder already stalled by earlier one-file opens.
- The `TIMEOUT waiting for queue applied names=2` run was not this hang.
  That run handed `file:///home/ubuntu/Documents/...` paths to the sandbox,
  which has no permission to read `/home/ubuntu/Documents`,
  because the portal mount had failed with `Can't mount path /run/user/1000/doc`.

## Verification

The harness has two parts,
both kept in the run's scratch `keep/` folder:
`portal_reader.c` reads a list of paths in rounds.
Each round starts one thread per path;
the thread opens the file,
asks its size with `fstat`,
reads 1 MiB from offset 0 with one `pread`,
and holds the file until the main thread releases it.
The main thread starts files back to back,
releases file `i-2` when file `i` has opened,
and detects a read that does not finish within 3 s.
`stream_test.py` runs the reader in `--stream` mode and,
for each file,
adds a fresh document with `org.freedesktop.portal.Documents.AddFull`
and sends the resulting `/run/user/1000/doc/<id>/<name>` path to the reader.
For the sandbox run it sends `flatpak run dev.monochromatic.musicplayer ...` the same paths under `/run/flatpak/doc/`.
The tiny Flatpak app uses app id `dev.monochromatic.musicplayer` and runtime `org.freedesktop.Platform//26.08`.
The machine setup is `recipe-round3.sh`.

Patterns tried,
all with 20 files of 2 MiB per round:

- 200 rounds outside the sandbox,
  20 documents created before the rounds,
  delay 0 us:
  0 hangs.
- 200 rounds inside the sandbox,
  same 20 documents,
  delay 0 us:
  0 hangs.
- 200 rounds outside the sandbox,
  a fresh document for every file in every round,
  delay 0 us:
  0 hangs.
- 200 rounds inside the sandbox,
  a fresh document for every file in every round,
  delay 0 us:
  0 hangs.

The four runs lasted 6.6 to 6.8 s each for 4000 file opens and reads per run.
Each run ended with `/sys/fs/fuse/connections/*/waiting` equal to 0 and the portal's fuse workers idle in
`fuse_dev_do_read`.
An earlier run with 200 rounds on pre-created documents and a 200 us delay also passed.
No failing pattern was observed,
so the one recorded case is not explained yet.

## Verified workarounds

None verified.
The player side is being mended separately:
a newer wish ends the wait for a song's first piece,
so the user interface does not stay taken by a silent document portal.

## What does not work

- The harness as above did not reproduce the hang.
  It did not use `flatpak run --file-forwarding` per file;
  it added documents through one host D-Bus connection and passed paths to one long-running reader.
  The recorded case added one document per short `flatpak run --file-forwarding` process.
- The main branch of xdg-desktop-portal checked on 2026-12-26 (`383383e02538af1487e14b9e2acda7a3684bc410`)
  still calls `fuse_lowlevel_notify_inval_entry` for document permission changes
  ([document-portal-fuse.c:4004](https://github.com/flatpak/xdg-desktop-portal/blob/383383e02538af1487e14b9e2acda7a3684bc410/document-portal/document-portal-fuse.c#L3998-L4010))
  and `fuse_lowlevel_notify_expire_entry` for queued dentry cleanup
  ([document-portal-fuse.c:1919](https://github.com/flatpak/xdg-desktop-portal/blob/383383e02538af1487e14b9e2acda7a3684bc410/document-portal/document-portal-fuse.c#L1904-L1926)).
  It was read,
  not run,
  because the harness did not reproduce the failure.
- Upstream issues searched with `gh search issues` on 2026-12-26:
  - issue 2238,
    closed by pull request 2202,
    is a deadlock in `fuse_reverse_inval_entry` with fuse workers in futex waits;
    its main thread is in the kernel,
    not in `poll()`,
    so it does not match the recorded stacks.
  - issue 2026 is a kernel regression from `splice` from a pipe returning `EINVAL`,
    with a portal log line
    `fuse: splice from pipe: Invalid argument`;
    no such line appeared here.
  - issue 2140 says `/run/user/$UID/doc` gets unmounted after using `dbus-run-session`;
    it explains the failed mount in the unrelated `file://` run,
    not a read that hangs.
- No existing report matched the recorded stack and idle portal workers.

## Upstream filing decision

Nothing to file.
No reproduction and no root cause in the portal's source were established in this round,
so the six constraints are not walked further:
the responsible layer is not shown to be upstream,
and no patch can be proposed.
The machine was destroyed after the runs;
no message was posted anywhere.
