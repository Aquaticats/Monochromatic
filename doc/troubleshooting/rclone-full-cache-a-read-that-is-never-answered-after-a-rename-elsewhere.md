# rclone 1.76.1 mount with full VFS cache stalls a read whose GET starts after a server-side rename and blocks later opens of the old path

Status:
written by an agent on 2026-12-24 (UTC),
unapproved and non-final.
Reproduced in a throwaway guest without the music player,
cause traced to rclone v1.76.1 source,
workarounds measured,
and nothing posted upstream.
Open:
the upstream comment draft was not run as a clean-machine reproduction,
no clean-runner workflow or public reproduction repository exists,
and the newer HWE kernel is tested on the same release only.

## Symptom

A program reads a file through `rclone mount :webdav: /mnt/n --vfs-cache-mode full --tpslimit 10`.
The directory listing was fetched before a server-side `mv` renamed the file,
and the read of the old path starts after the rename.
The read syscall does not return and its thread sits in state `D`.
A later `open()` of the same path in another process also does not return,
in `fuse_open_common` waiting on the page lock the first read holds.
`/sys/fs/fuse/connections/<n>/waiting` is nonzero while this lasts,
and rclone logs a repeating sequence of `ChunkedReader.RangeSeek`,
`ChunkedReader.Read` and `ChunkedReader.openRange` at the transaction limit rate,
with no error line naming the stuck read.

Kernel stacks observed in the reproduction (Ubuntu 24.04.5,
kernel 6.8.0-155-generic):

```text
# /proc/<first-reader>/stack
[<0>] folio_wait_bit_common+0x136/0x350
[<0>] filemap_update_page+0x28d/0x2a0
[<0>] filemap_get_pages+0x24f/0x3b0
[<0>] filemap_read+0xfd/0x470
[<0>] generic_file_read_iter+0xbb/0x110
[<0>] fuse_file_read_iter+0xa5/0x150
```

```text
# /proc/<later-opener>/stack
[<0>] folio_wait_bit_common+0x136/0x350
[<0>] __folio_lock+0x17/0x30
[<0>] invalidate_inode_pages2_range+0x369/0x4f0
[<0>] invalidate_inode_pages2+0x17/0x30
[<0>] fuse_open_common+0x1cc/0x270
[<0>] fuse_open+0x10/0x20
[<0>] do_dentry_open+0x21d/0x570
```

The incident evidence (`guest-stuck-quit.txt`,
`guest-stuck-quit-file.txt`) shows the same `invalidate_inode_pages2_range` stack in later opens,
`state D` with a sibling process left a zombie after the application quit,
and `rclone v1.76.1` on the same 6.8.0-155-generic kernel.
When the FUSE connection is later aborted,
the blocked callers return `Transport endpoint is not connected`.
If the server instead starts answering `404` for the old path,
the read returns `Input/output error` after about two seconds.

## Root cause

The hang combines a trigger from `rclone serve webdav` with a client accounting gap in the
full-cache downloader and chunked reader.

### The server answers 200 with a content length and then zero bytes

`rclone serve webdav` serves through the VFS layer,
whose default directory cache lifetime is five minutes
([vfs/vfscommon/options.go:29-32](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscommon/options.go#L29-L32)):

```go
// vfs/vfscommon/options.go:29-32
	Name:    "dir_cache_time",
	Default: fs.Duration(5 * 60 * time.Second),
	Help:    "Time to cache directory entries for",
```

After the file is renamed on the server,
the cached directory entry still names the old path,
so `WebDAV.OpenFile` succeeds through `VFS.OpenFile`
([cmd/serve/webdav/webdav.go:604-616](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/cmd/serve/webdav/webdav.go#L604-L616)):

```go
// cmd/serve/webdav/webdav.go:604-616
func (w *WebDAV) OpenFile(ctx context.Context, name string, flags int, perm os.FileMode) (file webdav.File, err error) {
	VFS, err := w.getVFS(ctx)
	if err != nil {
		return nil, err
	}
	f, err := VFS.OpenFile(name, flags, perm)
	if err != nil {
		return nil, err
	}
	return Handle{Handle: f, w: w, ctx: ctx}, nil
}
```

The response headers are produced from the cached size before any byte is read.
The first backend read then calls `o.lstat()`,
which fails with `ENOENT` because the path no longer exists
([backend/local/local.go:1581-1608](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/backend/local/local.go#L1581-L1608)):

```go
// backend/local/local.go:1604-1608
	// Update the file info before we start reading
	err = o.lstat()
	if err != nil {
		return nil, err
	}
```

A real `curl` against `rclone serve webdav` after the rename measured this response:

```text
# curl -sS -D - -o /dev/null http://127.0.0.1:18362/000.wav
HTTP/1.1 200 OK
Accept-Ranges: bytes
Content-Length: 180224
Content-Type: audio/wav
Etag: "18f40dec04bda2b32c000"
Last-Modified: Thu, 24 Dec 2026 01:57:38 GMT
Server: rclone/v1.76.1
Date: Thu, 24 Dec 2026 01:57:39 GMT

curl: (18) end of response with 180224 bytes missing
```

### The mount treats the zero-byte 200 body as a successful empty download

The WebDAV backend's `Object.Open` accepts the `200 OK` response and returns its body.
`sequential.Read` reads with `io.ReadFull` and rewrites `io.ErrUnexpectedEOF` to `io.EOF`
([fs/chunkedreader/sequential.go:87-96](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/fs/chunkedreader/sequential.go#L87-L96)):

```go
// fs/chunkedreader/sequential.go:87-96
		var rn int
		rn, err = io.ReadFull(cr.rc, buf)
		n += rn
		cr.offset += int64(rn)
		if err != nil {
			if err == io.ErrUnexpectedEOF {
				err = io.EOF
			}
			return
		}
```

With an empty body `io.ReadFull` returns `0, io.EOF` directly,
and `Account.WriteTo` passes that through `io.Copy`
([fs/accounting/accounting.go:540-554](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/fs/accounting/accounting.go#L540-L554)):

```go
// fs/accounting/accounting.go:543-553
func (acc *Account) WriteTo(w io.Writer) (n int64, err error) {
	acc.mu.Lock()
	in := acc.in
	acc.mu.Unlock()
	wrappedWriter := accountWriteTo{w: w, acc: acc}
	if do, ok := in.(io.WriterTo); ok {
		n, err = do.WriteTo(&wrappedWriter)
	} else {
		n, err = io.Copy(&wrappedWriter, in)
	}
	return
}
```

`io.Copy` treats `io.EOF` as normal completion,
so `downloader.download` returns `0, nil`
([vfs/vfscache/downloaders/downloaders.go:635-645](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L635-L645)):

```go
// vfs/vfscache/downloaders/downloaders.go:635-645
func (dl *downloader) download() (n int64, err error) {
	defer vfscommon.RecoverPanic(dl.dls.src, &err)
	// defer log.Trace(dl.dls.src, "")("err=%v", &err)
	n, err = dl.in.WriteTo(dl)
	if err != nil && !errors.Is(err, asyncreader.ErrorStreamAbandoned) {
		return n, fmt.Errorf("vfs reader: failed to write to cache file: %w", err)
	}

	return n, nil
}
```

### The zero-byte success never advances the error counter and restarts the downloader forever

`_countErrors` only resets on `n != 0` with no error,
and only increments when `err != nil`
([vfs/vfscache/downloaders/downloaders.go:145-161](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L145-L161)):

```go
// vfs/vfscache/downloaders/downloaders.go:145-161
func (dls *Downloaders) _countErrors(n int64, err error) {
	if err == nil && n != 0 {
		if dls.errorCount != 0 {
			fs.Infof(dls.src, "vfs cache: downloader: resetting error count to 0")
			dls.errorCount = 0
			dls.lastErr = nil
		}
		return
	}
	if err != nil {
		//if err != syscall.ENOSPC {
		dls.errorCount++
		//}
		dls.lastErr = err
		fs.Infof(dls.src, "vfs cache: downloader: error count now %d: %v", dls.errorCount, err)
	}
}
```

With `n == 0` and `err == nil`,
neither branch runs.
The downloader goroutine then calls `kickWaiters`
([vfs/vfscache/downloaders/downloaders.go:192-203](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L192-L203)):

```go
// vfs/vfscache/downloaders/downloaders.go:192-203
	dl.wg.Go(func() {
		n, err := dl.download()
		_ = dl.close(err)
		dl.dls.countErrors(n, err)
		if err != nil {
			fs.Errorf(dl.dls.src, "vfs cache: failed to download: %v", err)
		}
		err = dl.dls.kickWaiters()
		if err != nil {
			fs.Errorf(dl.dls.src, "vfs cache: failed to kick waiters: %v", err)
		}
	})
```

`_dispatchWaiters` keeps the waiter because the range is still missing
([vfs/vfscache/downloaders/downloaders.go:387-408](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L387-L408)),
and `kickWaiters` calls `_ensureDownloader` again for each waiter
([vfs/vfscache/downloaders/downloaders.go:412-447](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L412-L447)):

```go
// vfs/vfscache/downloaders/downloaders.go:423-444
	for _, waiter := range dls.waiters {
		err = dls._ensureDownloader(waiter.r)
		if err != nil {
			// Failures here will be retried by background kicker
			fs.Errorf(dls.src, "vfs cache: restart download failed: %v", err)
		}
	}
	if fserrors.IsErrNoSpace(dls.lastErr) {
		fs.Errorf(dls.src, "vfs cache: out of space %d/%d: last error: %v", dls.errorCount, maxErrorCount, dls.lastErr)
		dls._closeWaiters(dls.lastErr)
		return dls.lastErr
	}

	if dls.errorCount > maxErrorCount {
		fs.Errorf(dls.src, "vfs cache: too many errors %d/%d: last error: %v", dls.errorCount, maxErrorCount, dls.lastErr)
		dls._closeWaiters(dls.lastErr)
		return dls.lastErr
	}
```

`maxErrorCount` is ten
([vfs/vfscache/downloaders/downloaders.go:20-30](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L20-L30)),
but `errorCount` stays zero because every attempt ends `0, nil`.
Each pass starts a fresh downloader that receives the same empty `200` body,
so the loop continues at the `--tpslimit` rate,
which was about ten GETs per second with `--tpslimit 10`.

### The FUSE read waits on errChan and later opens wait on its locked page

The read path in the mount blocks in `Downloaders.Download` on `<-errChan`
([vfs/vfscache/downloaders/downloaders.go:249-269](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L249-L269)):

```go
// vfs/vfscache/downloaders/downloaders.go:266-268
	dls.waiters = append(dls.waiters, waiter)
	dls.mu.Unlock()
	return <-errChan
```

The call chain is `Item.ReadAt` to `Item.readAt` to `Item._ensure`
([vfs/vfscache/item.go:1398-1412](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/item.go#L1398-L1412))
and then `item.downloaders.Download(r)`
([vfs/vfscache/item.go:1282-1299](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/item.go#L1282-L1299)):

```go
// vfs/vfscache/item.go:1297-1299
		item.downloaders = downloaders.New(item.c.ctx, item, item.c.opt, item.name, item.o)
	}
	return item.downloaders.Download(r)
}
```

The waiter is not woken,
so the FUSE READ request is not answered,
the page stays locked,
and every later `open()` of that inode waits in `invalidate_inode_pages2_range` inside `fuse_open_common`.

### The in-flight reading from the incident report was wrong

The incident report's reading was:
"rclone never answers a read of the file that was in flight when it was renamed".
A GET that is already streaming when the rename happens is not the failing case.
In the reproduction,
an 8 MiB read whose GET opened before the rename completed normally with exit 0,
because the server's open file descriptor survives the rename.
The failure needs a GET that begins after the rename while the mount still has the old directory entry cached:

- `ls` and `stat` populated the mount's entry cache,
  then the server renamed the file,
  then `cat` started a new GET and hung.
- Opening and closing the file without reading succeeded after the rename,
  and the read that followed hung.
- Renaming before any lookup made the mount look up again and return `No such file or directory` instead of hanging.

## Verification

Version under test:
`rclone v1.76.1` Linux amd64 release zip,
source tag commit `90b51bb9bccc1df9ab0edb9524b30345315ab00b`.
The rclone release list checked on 2026-12-24 has v1.76.1 (published 2026-12-09) as latest stable;
no newer release existed to test.

Guest:
Ubuntu 24.04.5,
4 vCPUs and 6 GiB,
created with `mvm --backend libvirt create --vcpus 4 --memory 6 --network user`.
Kernels tested:
6.8.0-155-generic (the original incident kernel)
and 7.0.0-56-generic (installed from `linux-image-generic-hwe-24.04` and rebooted).
Both reproduced the same hang and the same two kernel stacks,
with the 7.0.0-56-generic offsets shifted by the newer kernel.

### Reproduction harness

Inside the guest,
with the v1.76.1 binary at `/mnt/shared/rclone-1.76.1`,
this script produced the hang (literal paths,
no music player):

```sh
#!/bin/bash
# /root/repro-full-cache-rename.sh
set -u
RCLONE=/mnt/shared/rclone-1.76.1
BASE=/root/rc-full
rm -rf /root/rc-full
mkdir -p /root/rc-full/served /root/rc-full/mnt /root/rc-full/cache
dd if=/dev/urandom of=/root/rc-full/served/000.wav bs=1 count=180224 status=none
"$RCLONE" serve webdav /root/rc-full/served --addr 127.0.0.1:18358 \
  --log-file /root/rc-full/serve.log --log-level DEBUG > /root/rc-full/serve.stderr 2>&1 &
sleep 1
tc qdisc add dev lo root netem delay 45ms || true
"$RCLONE" mount :webdav: /root/rc-full/mnt \
  --vfs-cache-mode full --cache-dir /root/rc-full/cache \
  --tpslimit 10 --webdav-url http://127.0.0.1:18358 \
  --log-file /root/rc-full/mount.log --log-level DEBUG > /root/rc-full/mount.stderr 2>&1 &
sleep 2
ls -la /root/rc-full/mnt > /root/rc-full/ls1.out 2>&1
stat /root/rc-full/mnt/000.wav > /root/rc-full/stat1.out 2>&1
mv /root/rc-full/served/000.wav /root/rc-full/served/renamed.wav
( cat /root/rc-full/mnt/000.wav > /root/rc-full/out1.bin 2> /root/rc-full/reader1.err;
  echo "reader1-done $?" > /root/rc-full/reader1.done ) > /dev/null 2>&1 &
sleep 0.2
( cat /root/rc-full/mnt/000.wav > /dev/null 2> /root/rc-full/reader2.err;
  echo "reader2-done $?" > /root/rc-full/reader2.done ) > /dev/null 2>&1 &
sleep 3
ps -eo pid,ppid,stat,wchan:30,args | grep -E "rclone|cat " | grep -v grep
for f in /sys/fs/fuse/connections/*/waiting; do echo "$f = $(cat "$f")"; done
```

At `+3s` both `cat` processes were in state `D`,
one in `folio_wait_bit_common` through `filemap_update_page`,
and the later opener in `folio_wait_bit_common` through `invalidate_inode_pages2_range` and `fuse_open_common`.
`/sys/fs/fuse/connections/43/waiting` was `2`.
The `mount.log` had repeating lines at about ten per second:

```text
# mount.log excerpt
000.wav: ChunkedReader.RangeSeek from -1 to 0 length -1
000.wav: ChunkedReader.Read at -1 length 32768 chunkOffset 0 chunkSize 134217728
000.wav: ChunkedReader.openRange at 0 length 134217728
```

A SIGQUIT goroutine dump of the hanging mount showed two FUSE read handlers blocked in
the downloader waiter and one downloader goroutine cycling through `sequential.Read`,
`openRange` and `webdav.Object.Open`:

```text
# goroutine dump excerpt
vfs/vfscache/downloaders.(*Downloaders).Download(...)
	.../vfs/vfscache/downloaders/downloaders.go:268 +0x1b3
vfs/vfscache.(*Item)._ensure(...)
	.../vfs/vfscache/item.go:1299 +0x526
vfs/vfscache.(*Item).readAt(...)
	.../vfs/vfscache/item.go:1410 +0x152
vfs/vfscache.(*Item).ReadAt(...)
	.../vfs/vfscache/item.go:1375 +0x108
vfs.(*RWFileHandle)._readAt(...)
	.../vfs/read_write.go:276 +0x386
vfs.(*RWFileHandle).ReadAt(...)
	.../vfs/read_write.go:288 +0xd4
cmd/mount.(*FileHandle).Read(...)
	.../cmd/mount/handle.go:28 +0x1b2
```

### Patterns that work cleanly

- Fresh lookup after rename:
  with no cached directory entry in the mount,
  `cat /root/rc-extra/mnt/000.wav` returned `No such file or directory` and exited 1.
- Open without read:
  after listing,
  stat,
  and server-side rename,
  `python3` `open()` then `close()` succeeded and printed `open-close-ok`;
  the read started afterwards hung.
- Active GET before rename:
  an 8 MiB `dd` read whose GET was already streaming when the file was renamed
  completed with exit 0 (the first read done record was `first-read-done 0`).
- Server answering 404 after rename:
  killing and restarting the webdav server after the rename made the old path return 404;
  the read returned `Input/output error` after about two seconds
  (the mount log printed `too many errors 12/10: last error: ... Not Found: 404 Not Found`).
- Cache modes `writes` and `off` (controls):
  the read did not hang indefinitely.
  Each FUSE read did ten low-level retries of the empty `200` response
  (`ReadFileHandle.Read error: low level retry 1/10: EOF` through `10/10: EOF`),
  then returned an empty file with exit 0 in about seven to ten seconds.
  During that retry window a later open still waited in `invalidate_inode_pages2_range`.
  These modes hide the hang but return silent empty output instead of an error.

### Patterns that fail

- Cache mode `full` plus a cached directory entry in both the mount and `rclone serve webdav`,
  rename before the GET,
  then read the old path:
  the read hung and the later open hung,
  with the two kernel stacks and `fuse connections/43/waiting = 2` measured on kernel 6.8.0-155-generic.
- The same case with `--tpslimit 0` hung;
  `--tpslimit 10` only paced the retry loop.
- The same case with no loopback netem delay hung;
  the 90 ms round-trip delay is not required.
- The same case on HWE kernel 7.0.0-56-generic hung with the same two stacks
  and `fuse connections/50/waiting = 2`.
- The 180224-byte repro and the 8 MiB file whose read started after the rename both reached the same empty-200 loop.

## Verified workarounds

Both workarounds act on the whole FUSE connection,
not on one file.
After either,
the stuck reader returns `Transport endpoint is not connected` and `waiting` drops to `0`.

### Abort the FUSE connection

Run as root:

```sh
# abort one FUSE connection
echo 1 > /sys/fs/fuse/connections/<connection-number>/abort
```

Measured effect in the guest:
both blocked `cat` processes wrote `reader1-done 1` and `reader2-done 1` with `Transport endpoint is not connected`,
`/sys/fs/fuse/connections/43/waiting` changed from `2` to `0`,
and the rclone mount process stayed alive but its mount stopped answering.

Tradeoff:
this aborts every pending and future request on that mount,
not only the stuck file,
and rclone's mount process remains until unmounted and restarted.
Any other open file on the same mount fails with `Transport endpoint is not connected`,
and dirty cache uploads in progress were not verified after the abort.

### Terminate the rclone mount process

```sh
# terminate only the mount process, then remount
kill -TERM <rclone-mount-pid>
```

Measured effect in the guest:
`kill -TERM` to the mount process ended the hang within two seconds,
the mount process exited,
both blocked readers returned `Transport endpoint is not connected`,
and `waiting` returned to `0`.
No `SIGKILL` was needed.

Tradeoff:
the whole mount is unavailable while it is restarted,
all open files and in-flight requests on that mount fail,
and the operator must start `rclone mount` again.
If the server side still serves the old path with a cached `200` empty body,
a new mount that again caches the old listing repeats the same hang.

## What does not work

- `fusermount3 -u /root/rc-full/mnt` while the read is stuck:
  prints `fusermount3: failed to unmount /root/rc-full/mnt: Resource busy` and exits 1.
- `fusermount3 -uz /root/rc-full/mnt` alone:
  returns 0 and removes the mount from the mount table,
  but both readers stay in state `D`,
  `fuse connections/43/waiting` stays `2`,
  and the mount process keeps running.
  After the lazy unmount,
  only aborting the connection or terminating the mount process ended the hang.
- `--vfs-cache-mode writes` or `off`:
  not a workaround for data correctness,
  because the read ends with an empty file and exit 0 after ten low-level retries.
- `--tpslimit 0` and removing loopback netem:
  the hang remains.

## What a program that reads the mount can and cannot do

A thread blocked in that open or read is in uninterruptible kernel state `D`.
User-space code cannot cancel it,
a signal does not end the syscall,
and a thread join or process exit waits for it;
the incident evidence shows the process left as a zombie with the `D` thread still present.
The program can keep its UI responsive and keep measuring other files by not joining that blocked operation,
so the music player leaves the window at once and measures on without the file.
The program cannot recover the old path or free that thread by itself;
of the actions tried,
only aborting the FUSE connection or terminating the mount process releases it,
and after that the mount must be remounted.

## Upstream filing decision

Checked `.out-of-scope/` on 2026-12-24:
its files cover other projects and tools
(`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`).
No rclone exemption matches this bug.

### Duplicate and work-in-progress search (2026-12-24)

Searches run with `gh api search/issues` and `gh search` on `rclone/rclone`:

- `repo:rclone/rclone "vfs cache" rename` returned 209 results;
  the closest were issue #9900,
  PR #9901,
  issue #10049,
  PR #10127,
  and PR #10171.
- `repo:rclone/rclone "vfs-cache-mode full" rename hang` returned 29 results,
  including #9900 and #10519.
- `repo:rclone/rclone "ChunkedReader" EOF` returned 15 results,
  including open PR #10127 "chunkedreader:
  report premature source EOF as an error".
- `repo:rclone/rclone "premature EOF"` returned 5 results,
  with #10127 first.
- `repo:rclone/rclone "downloader" "rename" read` returned 18 results,
  with #9900 first.
- Open pull requests touching `fs/chunkedreader/sequential.go` or `vfs/vfscache/downloaders/downloaders.go`:
  the search returned one open PR on `downloaders.go`,
  #9368 (cap concurrent download streams),
  and #10127 is the open chunkedreader EOF PR whose files list includes `sequential.go`.
- Recent commits on those paths:
  `vfs/vfscache/downloaders/downloaders.go` last changed at `2033adc32a` on 2026-11-12
  (`vfs: add --vfs-cache-downloader-idle-time and --vfs-cache-downloader-max-errors`),
  and `fs/chunkedreader/sequential.go` last changed at `27b281ef69` on 2024-08-14.

Result:
PR #10127 is the matching work in progress.
Its description names the exact mechanism
("the sequential chunked reader converts `io.ErrUnexpectedEOF` to ordinary EOF.
Callers using `io.Copy` can consequently report a successful incomplete transfer.
With VFS full caching,
this can leave a requested range missing without advancing the downloader's error count;
direct mounted reads can instead return successful empty output.")
and it links #10049 for short responses and #9900 and #9916 for parallel-reader hangs.
Issue #9900 is the parallel-reader (`--vfs-read-chunk-streams > 0`) directory-rename hang,
closed PR #9901 was superseded by open PR #9916,
and issue #10049 is the non-zero short S3 body cached as data.
PR #10127 has no comments,
so there is additive material:
the `rclone serve webdav` stale directory cache producing `200 OK` with `Content-Length: 180224` and zero bytes,
the two kernel stacks,
the `writes` and `off` empty-file controls,
and the verified abort and process-termination workarounds.

### The 6-constraint upstream-filing check

1. Is it really upstream's fault?
   Yes.
   The rclone client accepts a `200` response with a known content length and a zero-byte body,
   converts it to ordinary `EOF`,
   returns `0, nil` from the downloader,
   and never advances its error counter.
   The stale `serve webdav` directory cache is the trigger,
   not an excuse for an unbounded client retry loop.
2. Can upstream fix it?
   Yes.
   Open PR #10127 proposes a fix in `fs/chunkedreader/sequential.go` with regression tests;
   there is no architectural blocker.
3. Are they supporting this use case?
   Yes.
   `--vfs-cache-mode full` and `rclone serve webdav` are supported commands,
   and a server-side rename while a mount is live is normal remote behavior;
   PR #10127 and issues #9900 and #10049 already treat this class as a bug.
4. Would the repo welcome our contribution?
   Yes with disclosure.
   `CONTRIBUTING.md` has an "AI-assisted contributions" section that welcomes AI tools
   while requiring the submitter to understand and test the change and disclose assistance.
   `AGENTS.md` repeats that expectation.
   The issue form `bug.yml` requires a reproducible problem,
   version output,
   OS,
   and problem steps;
   `config.yml` disables blank issues and routes questions to the forum;
   `PULL_REQUEST_TEMPLATE.md` asks for linked issues and the AI checkbox.
   No trust or blocklist system was found:
   on 2026-12-24 a GitHub code search for `VOUCHED` in rclone/rclone returned 0,
   and `.github/workflows` holds only build,
   publish,
   notify and winget workflows.
5. Will they likely fix it?
   Plausible.
   PR #10127 is open with a fix and tests,
   PR #10171 for configurable downloader limits was merged on 2026-11-12,
   and no maintainer won't-fix statement was found.
6. Have we prototyped a minimal fix compatible with their architecture?
   Yes,
   through the open upstream PR #10127,
   which is a candidate fix absent from installed v1.76.1 source
   and whose stated mechanism matches this reproduction;
   per the candidate-fix gate this incident did not create a second patch,
   and no prototype clone was modified.

Risk to the poster:
posting a comment or issue puts the poster's GitHub account in a public rclone thread.
No vouch or blocklist system was found in the repository on 2026-12-24,
but maintainers can still judge an AI-assisted report as low value,
and that judgement is public.
The poster should check the live repository and trust lists on the day of posting;
posting is the poster's decision.

### Readiness check (2026-12-24, rclone v1.76.1, commit 90b51bb9bccc1df9ab0edb9524b30345315ab00b)

1. Latest release and other maintained lines:
   v1.76.1 is the latest stable release in the release list on 2026-12-24 and was tested.
   Older v1.76.0 was not run;
   rclone has no separate maintained major line in the list read.
2. Prior art:
   read #9900, #9901, #9916, #10049, #10127 and #10171 in full descriptions and comments.
   #10127 is open and directly covers the sequential EOF mechanism.
3. Target intake:
   read `CONTRIBUTING.md`,
   `AGENTS.md`,
   `.github/ISSUE_TEMPLATE/bug.yml`,
   `config.yml` and `.github/PULL_REQUEST_TEMPLATE.md`.
   The draft is a comment on PR #10127,
   so it uses the PULL_REQUEST_TEMPLATE checklist as the surrounding form and has no reviewer-only fields.
   The draft includes AI-assistance disclosure and no credentials or personal data.
4. Automation:
   the workflow list holds build,
   publish Docker image,
   publish Docker plugin,
   notify and winget workflows;
   `bug.yml` applies the `bug` label,
   and no auto-close or trust-list workflow was found.
5. Re-run duplicate,
   work-in-progress and trust searches on 2026-12-24:
   queries and results are in the duplicate search list and constraint 4.
   `fs/chunkedreader/sequential.go` lines 92-93 still normalize `io.ErrUnexpectedEOF`
   to `io.EOF` on default-branch `master` when read on 2026-12-24.
6. Draft reproduction run exactly as written:
   not run as a copied comment snippet.
   The equivalent harness in this document was run in the guest,
   but a clean machine and a fresh copy of the exact comment commands were not run.
7. Runnable reproduction by others:
   not created.
   No public reproduction repository or CI workflow exists;
   the draft comment does not have two failing runs to link.
8. Verdict:
   not ready to post.
   Missing items are the exact-comment reproduction on a clean machine and the public reproduction repository/CI run;
   the poster's check of live trust lists on posting day is also still to do.
   No recommendation to post is made while these are missing.

### Additive comment draft (do not file as-is)

~~~markdown
AI-assisted investigation, drafted but not posted.

This is another concrete consequence of the premature-EOF path in this PR:
with `rclone mount --vfs-cache-mode full` over `rclone serve webdav` (v1.76.1),
a server-side rename leaves the old path in both directory caches.
The next GET for the old path gets HTTP 200 with `Content-Length: 180224` and then zero
body bytes, because `serve webdav` serves from the cached entry and the local backend
`o.lstat()` then fails.
In [`sequential.Read`](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/fs/chunkedreader/sequential.go#L87-L96),
a zero-byte body yields `io.EOF`.
[`Account.WriteTo`](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/fs/accounting/accounting.go#L540-L554)
passes that through `io.Copy` as `(0, nil)`,
and [`Downloaders._countErrors(0, nil)`](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L145-L161)
neither resets nor increments the error count.
[`kickWaiters`](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L412-L447)
then keeps starting new downloaders while the waiter remains blocked in
[`Download`](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/vfs/vfscache/downloaders/downloaders.go#L249-L269),
so the FUSE READ is not answered.
The first reader sits in `folio_wait_bit_common` through `filemap_update_page`;
a later `open()` of the same path sits in `invalidate_inode_pages2_range` through
`fuse_open_common`, and `/sys/fs/fuse/connections/<n>/waiting` stays 2.

Minimal reproduction (Ubuntu 24.04, rclone v1.76.1, 180224-byte file):

```sh
mkdir -p /srv/served /mnt/test /root/cache
dd if=/dev/urandom of=/srv/served/000.wav bs=1 count=180224 status=none
rclone serve webdav /srv/served --addr 127.0.0.1:18358 &
rclone mount :webdav: /mnt/test --vfs-cache-mode full --cache-dir /root/cache \
  --tpslimit 10 --webdav-url http://127.0.0.1:18358 &
sleep 1
ls -la /mnt/test
stat /mnt/test/000.wav
mv /srv/served/000.wav /srv/served/renamed.wav
cat /mnt/test/000.wav > /dev/null
cat /mnt/test/000.wav > /dev/null
```

The first `cat` hangs in read, the second hangs in `open()`.
`--vfs-cache-mode writes` and `off` do not hang,
but they do ten low-level retries of the empty 200 and then return an empty file with exit 0.
Releasing the hang needs
`echo 1 > /sys/fs/fuse/connections/<n>/abort`
or terminating the mount process;
`fusermount3 -uz` alone leaves the readers in D state and the connection waiting count at 2.
A fresh lookup after the rename returns `ENOENT`,
and a server that returns 404 makes the read fail with `EIO` after about two seconds.

The source still has the `io.ErrUnexpectedEOF` to `io.EOF` rewrite
at [fs/chunkedreader/sequential.go:92-93](https://github.com/rclone/rclone/blob/90b51bb9bccc1df9ab0edb9524b30345315ab00b/fs/chunkedreader/sequential.go#L87-L96) on v1.76.1.
~~~
