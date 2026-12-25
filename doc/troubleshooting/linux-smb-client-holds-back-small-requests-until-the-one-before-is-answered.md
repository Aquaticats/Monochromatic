# Linux 7.0 SMB client holds back a small request until the one before is answered, so two concurrent folder questions gain nothing over a distant share

**Written by Claude.**
Unapproved and non-final;
nothing here was accepted by the owner.

## Symptom

On an SMB 3.1.1 share about 90 ms away,
a folder walk that asks one folder at a time and the same
walk asking two folders at a time take about the same time:

- 16 folders of 5 audio files,
  one question per folder,
  1 thread:
  7393 ms,
  mean 462 ms per folder.
- Same 16 folders with 2 threads:
  8200 ms,
  mean 1002 ms per folder.

Each question takes twice as long as soon as a second question is out,
while eight at once still
gain about 3 times over one.
Mounting the same share with `tcpnodelay` removes the wait:
with two
threads each question then takes 428 ms and the total is 3426 ms.

## Measured

2026-12-25,
a rented Google Cloud machine with its own kernel (the image printed
`7.0.0-1022-gcp` in the previous round's log on the same image,
`trace-1.log`),
Ubuntu 24.04,
Samba `2:4.19.5+dfsg-4ubuntu9.12` (`4.19.5+dfsg-4ubuntu9.12`),
SMB 3.1.1 over the
loopback with `tc netem delay 45ms` in each direction (90 ms round trip),
mounted with
`-o guest,vers=3.1.1`.
Log:
`cause-run-3.log` in the same scratch folder as this round's report.

Probe:
`read_folder_listing` of the player,
16 folders of 5 files,
one thread per folder at once.

Mount without `tcpnodelay`:

- 1 at once:
  7393 ms total,
  mean 462 ms,
  median 360 ms,
  2.16 folders/s.
- 2 at once:
  8200 ms total,
  mean 1002 ms,
  median 1261 ms,
  1.95 folders/s.
- 3 at once:
  5586 ms total,
  mean 1002 ms,
  2.86 folders/s.
- 4 at once:
  4505 ms total,
  mean 1030 ms,
  3.55 folders/s.
- 8 at once:
  2523 ms total,
  mean 1194 ms,
  6.34 folders/s.

Mount with `-o guest,vers=3.1.1,tcpnodelay`:

- 1 at once:
  7394 ms total,
  mean 462 ms,
  median 360 ms,
  2.16 folders/s.
- 2 at once:
  3426 ms total,
  mean 428 ms,
  median 360 ms,
  4.67 folders/s.
- 3 at once:
  2705 ms total,
  mean 462 ms,
  5.91 folders/s.
- 4 at once:
  1984 ms total,
  mean 496 ms,
  8.06 folders/s.
- 8 at once:
  722 ms total,
  mean 338 ms,
  22.16 folders/s.

The packet capture of two questions at once (`tcpdump -i lo -n -tt -s 0 -l tcp port 445`),
without `tcpnodelay`,
shows every client request 90 ms after the one before and never a pair:

```text
# cause-run-3.log, CAP normal-fixed2-request-only
t=0ms gap=-ms len=356
t=90ms gap=90ms len=372
t=181ms gap=90ms len=278
t=271ms gap=90ms len=102
```

The server answers 45 ms after each request,
so the client waits for the reply and its ACK
before sending the next small request:

```text
# cause-run-3.log, CAP normal-fixed2
C>S t=1010ms len=356
S>C t=1055ms len=532
C>S t=1100ms len=372
S>C t=1145ms len=548
```

With `tcpnodelay` two requests leave at the same millisecond and two replies arrive together:

```text
# cause-run-3.log, CAP tcpnodelay-fixed2-request-only
t=722ms gap=90ms len=310
t=722ms gap=0ms len=310
# cause-run-3.log, CAP tcpnodelay-fixed2
C>S t=1729ms len=310
C>S t=1729ms len=310
S>C t=1774ms len=980
S>C t=1774ms len=980
```

Samba answered 45 ms after each request it received;
two requests sent together under
`tcpnodelay` were answered together.
The player's threads show the same timing as the probe,
so
the cause is not in the player.
What the imitation adds is only the loopback delay around real
Samba;
the kernel SMB client and Samba are the same programs a real distant SMB share uses,
so a
real share on the same mount options is expected to behave the same (not measured against a real
share).

## Root cause

The kernel SMB client disables Nagle's algorithm on its TCP socket only when the mount option
`tcpnodelay` is given.
Without it,
the socket's Nagle algorithm holds each small write while the
previous segment is unacknowledged:
the client's request leaves only after the server's reply
arrives one round trip later.

- `fs_context.c` registers `tcpnodelay` as a yes/no file system parameter at
  [`fs_context.c:126`](https://github.com/torvalds/linux/blob/f34f528bf1e2b44b4a728a792dfca78f3da4474f/fs/smb/client/fs_context.c#L126):

  ```c
  // fs/smb/client/fs_context.c
  fsparam_flag_no("tcpnodelay", Opt_tcp_nodelay),
  ```

- Parsing it sets the context's one-bit field
  [`fs_context.c:1903-1908`](https://github.com/torvalds/linux/blob/f34f528bf1e2b44b4a728a792dfca78f3da4474f/fs/smb/client/fs_context.c#L1903-L1908):

  ```c
  // fs/smb/client/fs_context.c
  case Opt_tcp_nodelay:
      /* tcp nodelay should not usually be needed since we CORK/UNCORK the socket */
      if (result.negated)
          ctx->sockopt_tcp_nodelay = false;
      else
          ctx->sockopt_tcp_nodelay = true;
      break;
  ```

  The field is declared as
  [`bool sockopt_tcp_nodelay:1;`](https://github.com/torvalds/linux/blob/f34f528bf1e2b44b4a728a792dfca78f3da4474f/fs/smb/client/fs_context.h#L311).
  The context is allocated with
  [`ctx = kzalloc_obj(struct smb3_fs_context);`](https://github.com/torvalds/linux/blob/f34f528bf1e2b44b4a728a792dfca78f3da4474f/fs/smb/client/fs_context.c#L1964),
  so the bit starts zero (off).
  No other line in `fs_context.c`,
  `fs_context.h` or `connect.c`
  sets it true;
  the mount option `tcpnodelay` (or its `notcpnodelay` negation) is the only way.
  It is not the default anywhere in this client.

- The connection takes the bit at
  [`connect.c:1832`](https://github.com/torvalds/linux/blob/c1a388a3cbab277bd5751f6782b075611de59fc2/fs/smb/client/connect.c#L1832):

  ```c
  // fs/smb/client/connect.c
  tcp_ses->tcp_nodelay = ctx->sockopt_tcp_nodelay;
  ```

- When the socket is made,
  `tcp_sock_set_nodelay(socket->sk)` is called only if the bit is set,
  at [`connect.c:3501-3502`](https://github.com/torvalds/linux/blob/c1a388a3cbab277bd5751f6782b075611de59fc2/fs/smb/client/connect.c#L3501-L3502):

  ```c
  // fs/smb/client/connect.c
  if (server->tcp_nodelay)
      tcp_sock_set_nodelay(socket->sk);
  ```

The option was added in Linux commit
[`7ae5e588b0a53a72819e661106cbe99dde83b41d`](https://github.com/torvalds/linux/commit/7ae5e588b0a53a72819e661106cbe99dde83b41d),
whose message says corking and uncorking usually suffices but `tcpnodelay` covers cases where the
network stack waits for more SMB requests before sending.

## Verification

The measured harness was the temporary probe `cause` mode in commit
`2bf74da912e42cb60ee489ca99baccee73e34e13` (removed from the tree after the measurement):

```sh
# inside the guest, software as above
node package/imitated-storage/core/src/walk-bench-temporary.ts cause /path/to/music_player-test-binary
```

It mounts `smb-distant` once without and once with `MP_CIFS_OPTIONS=tcpnodelay`,
lists 16 folders
with 1,
2,
3,
4 and 8 threads using `read_folder_listing`,
and records `tcpdump` on port 445 for a
walk with two folders asked at once.
The command to reproduce the packet timing by hand:

```sh
# inside the guest while the share is mounted
sudo tcpdump -i lo -n -tt -s 0 -l 'tcp port 445'
```

Patterns that fail:

- Two folder questions at once with `-o guest,vers=3.1.1`:
  the second request leaves 90 ms after
  the first,
  each question takes about twice as long (462 to 1002 ms),
  total time does not fall
  (7393 to 8200 ms for 16 folders).
- 3,
  4 and 8 at once still wait for the previous reply for each request;
  throughput rises only as
  more requests are queued in one segment.

Patterns that work cleanly:

- One question at a time with either mount:
  7393 and 7394 ms.
- Two and more questions at once with `-o guest,vers=3.1.1,tcpnodelay`:
  two requests leave in the
  same millisecond,
  each question keeps its single-thread time (428 ms),
  total halves (3426 ms),
  and at 8 at once the total is 722 ms.

## Verified workarounds

- Mount the share with `-o tcpnodelay` (for example
  `mount -t cifs //host/share /mnt/n -o guest,vers=3.1.1,tcpnodelay`).
  Tradeoff:
  every small request is sent as its own packet instead of waiting for an ACK,
  so more
  and smaller packets cross the link;
  the client sets `TCP_NODELAY` on the one SMB socket.
  This is
  the kernel's own mount option;
  it changes no file data or protocol semantics.
- In the player,
  the folder walk's search tries more folders at once after a trial that brought
  nothing when the drive is slow to answer (see `package/music-player/desktop-app/src/measure/how_many_readers.rs` and `folders_read_ahead.rs`).
  Tradeoff:
  more requests are in flight on the
  share simultaneously,
  so on a drive that serves one request at a time the extra readers queue;
  the search returns to one when a trial gains nothing or falls,
  and asks more than two folders at once only while no song file is open on the drive.
  A person cannot set a mount's
  options from the player,
  so this is the player-side workaround.

## What does not work

- Asking only two folders at once without `tcpnodelay`:
  the second request is held back by the
  first one's ACK,
  so the pair takes as long as one after the other.
- Expecting Samba to answer sooner:
  the server replies 45 ms after receiving each request,
  which
  is the configured one-way delay;
  it answers two requests sent together together.
- The `tcpnodelay` option is not on by default:
  `kzalloc_obj` leaves the bit zero and only the
  mount option parses it true;
  a plain `-o guest,vers=3.1.1` mount stays off.

## Upstream filing decision

Nothing is reported upstream and no draft is kept,
per this round's instructions;
nothing is planned.
`.out-of-scope/`
holds no Linux kernel exemption.

1. Upstream's fault:
   not established as a defect.
   The option exists and is documented in the
   kernel source for cases where corking is not enough;
   the default is a performance tradeoff.
2. Upstream could change it:
   possibly by defaulting `TCP_NODELAY` on,
   but that costs more small
   packets;
   not attempted.
3. Use case supported:
   SMB over a high-latency link is a normal SMB use case.
4. Contribution welcome:
   not checked.
5. Likely to be fixed:
   not checked;
   no upstream search was run because nothing is filed.
6. Prototype:
   none beyond the mount option already in the kernel.

## Releases measured

- Linux `7.0.0-1022-gcp` (Google Cloud instance image,
  own kernel;
  `trace-1.log` line 3084 of the
  previous round's log on the same image).
- Samba `4.19.5+dfsg-4ubuntu9.12` (Ubuntu 24.04 package `2:4.19.5+dfsg-4ubuntu9.12`,
  installed by
  apt in `cause-run-3.log` line 3501).
- The client lines above are from `torvalds/linux` at commit
  `f34f528bf1e2b44b4a728a792dfca78f3da4474f` (`fs_context.c`,
  2026-12-18) and
  `c1a388a3cbab277bd5751f6782b075611de59fc2` (`connect.c`,
  2026-12-19).
