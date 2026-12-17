# What the abandoned-lock pass spends its time on

Unapproved and non-final:
the owner declares completion.

Measured 2026-12-15T19:02:18-05:00 in the main checkout `/home/user/Monochromatic`
with the installed release `monochromatic-git-policy-cli 0.6.1-alpha.107`,
before the optional-index-lock change of this branch.

## The trace

One `git describe --always` was traced with:

```sh
# in /home/user/Monochromatic, under a user scope with CPU quota, memory cap, task cap and IO weight
strace -f -tt -T -s 4096 --decode-fds=path \
  -e abbrev=execve \
  -e trace=execve,getdents64,openat,openat2,read,close,unlinkat,newfstatat,statx,fstat,flock \
  -o <trace> git describe --always
```

The trace followed the wrapper's own process across its replacement by `/usr/bin/git`.
The wrapper-to-real-Git span was 577.434 ms under the tracer.
The checkout held 564,585 record files in `.git/cli-git-lock-holders` and no lock candidate,
so the proof loop did no work and the pass was one walk followed by one record-folder window read
and sweep.
`strace` adds a stop per syscall,
so a wall span carries tracer overhead;
the syscall duration sum is the kernel time the trace reports for each call.

## Where the time went

- **Startup,
  Git directory lookup and the start's own record**:
  71 traced calls,
  3.876 ms wall span,
  0.564 ms syscall duration sum.
- **The walk of Git directories**:
  511 directory paths opened,
  1,022 `getdents64` calls,
  2,555 traced calls,
  83.236 ms wall span,
  21.701 ms syscall duration sum
  (`getdents64` 12.229 ms,
  `openat` 4.279 ms,
  `fstat` 2.745 ms,
  `close` 2.448 ms).
  It read no `.git/rr-cache` folder and no record folder.
- **The record folder window,
  its record reads and its sweep**:
  6 `getdents64` calls of the folder,
  512 distinct record files opened,
  4,343 traced calls,
  379.364 ms wall span,
  266.668 ms syscall duration sum
  (`read` 2,789 calls for 215.431 ms,
  `openat` 518 calls for 44.414 ms,
  `close` 515 calls for 3.203 ms,
  `statx` 513 calls for 3.000 ms,
  `getdents64` 6 calls for 0.358 ms,
  `unlinkat` 1 call for 0.255 ms,
  `newfstatat` 1 call for 0.007 ms).
  The sweep removed one record.
- **After the pass,
  before the real Git start**:
  3,073 traced calls,
  110.101 ms wall span,
  21.639 ms syscall duration sum.
  This is wrapper work outside the lock pass,
  including the shadow-drawn folder scan.

Inside the pass,
the syscall duration sum was 288.933 ms:
the walk was 21.701 ms,
or 7.5 percent,
and the record window read and sweep was 266.668 ms,
or 92.3 percent.
The record reading,
not the walk of references and worktrees,
was the largest share of the pass on this checkout.
The record folder's listing itself was 6 calls and 0.358 ms,
the part the issue's own trace had already seen;
the rest of the record cost was opening and reading the 512 records of one bounded window.

## The command that takes only the optional lock

`git status` asks Git for `index.lock` only when optional locks are enabled,
and Git goes on without refreshing the index on disk when it cannot take that lock.
Its start now writes its own record,
looks only for `<git-dir>/index.lock`,
and reads a record window only when that lock stands.
With no index lock standing it makes neither the walk nor any record read.
The full pass stays for every command that must take a lock,
so an abandoned lock is still found and cleared by the command it would stop.
