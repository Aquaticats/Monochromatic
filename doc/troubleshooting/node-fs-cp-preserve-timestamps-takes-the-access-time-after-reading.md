# Node.js 26.15.1 `fs.cp` with `preserveTimestamps` gives the copy the time of the copy as its access time

Written 2026-12-24T21:31:37-05:00 by Claude.
Unapproved and non-final.

## Symptom

A file or folder copied with
`fs.cp(source, destination, { recursive: true, preserveTimestamps: true, })`
keeps the source's modification time and loses its access time:
the copy carries the moment of the copy.
It happens on a file system that moves the access time when a file is read,
`relatime` among them.
It does not happen on a `noatime` mount,
so a test of it can pass on one computer and fail on another.

It showed as a failed assertion of `package/backup-path/cli/src/backup-path.unit.test.ts`
in run 51698837273 of `push-checks.yml`,
on a GitHub-hosted Ubuntu runner:

```text
# the job log
AssertionError: expected '2026-12-25T01:11:47.122Z' to equal '2021-04-05T06:07:08.000Z'
```

## Root cause

Node reads the source's times after it has read the source.

The walk in JavaScript,
which copies a single file and any tree given a `filter`,
takes a second `stat` on purpose
([`lib/internal/fs/cp/cp.js:287-293`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/internal/fs/cp/cp.js#L287-L293)):

```js
// lib/internal/fs/cp/cp.js, nodejs/node at v26.15.1
async function setDestTimestamps(src, dest) {
  // The initial srcStat.atime cannot be trusted
  // because it is modified by the read(2) system call
  // (See https://nodejs.org/api/fs.html#fs_stat_time_values)
  const updatedSrcStat = await stat(src);
  return utimes(dest, updatedSrcStat.atime, updatedSrcStat.mtime);
}
```

The value that reading has changed is the one set on the copy;
the one taken before reading is the source's.

A tree without a `filter` is copied in C++
([`cp.js:318-321`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/lib/internal/fs/cp/cp.js#L318-L321)),
which also calls `stat` when it sets the times
([`src/node_file.cc:4845-4871`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/src/node_file.cc#L4845-L4871)),
after the data was copied
([`src/node_file.cc:5188-5193`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/src/node_file.cc#L5188-L5193)).

`relatime`,
from [`mount(8)`](https://man7.org/linux/man-pages/man8/mount.8.html#:~:text=Access%20time%20is%20only%20updated%20if%20the%20previous%20access%20time):
"Access time is only updated if the previous access time
was earlier than or equal to the current modify or change time."
A source whose access time is older than its last change therefore gets a new one when it is read.

The documentation says the opposite of what happens
([`doc/api/fs.md:1407-1408`](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/api/fs.md?plain=1#L1407-L1408)):
"When `true` timestamps from `src` will be preserved."

## Verification

Node.js v26.15.1
(tag commit `941629326e97614302fbb7094fc4881da338ca26`),
GNU coreutils 9.12,
Linux 7.3.9.
The mount is a tmpfs of the probe's own,
in a private mount namespace:

```sh
# from a scratch folder holding probe.mjs and an empty folder mnt
unshare --user --map-root-user --mount --propagation private bash -c \
  'mount -t tmpfs -o relatime tmpfs mnt && node probe.mjs mnt/fixture'
```

```js
// probe.mjs
import { cp, mkdir, writeFile, utimes, stat } from 'node:fs/promises';
import { join } from 'node:path';
const base = process.argv[2];
await mkdir(join(base, 'tree'), { recursive: true });
const atime = new Date('2021-04-05T06:07:08.000Z');
const mtime = new Date('2021-03-04T05:06:07.000Z');
for (const file of ['single.txt', 'tree/deep.txt']) {
  await writeFile(join(base, file), 'x');
  await utimes(join(base, file), atime, mtime);
}
const options = { recursive: true, preserveTimestamps: true };
await cp(join(base, 'single.txt'), join(base, 'single-copy.txt'), options);
await cp(join(base, 'tree'), join(base, 'tree-copy'), options);
for (const file of ['single-copy.txt', 'tree-copy/deep.txt']) {
  console.log(file, (await stat(join(base, file))).atime.toISOString());
}
```

Loses the access time there:

- `fs.cp` of a single file.
- `fs.cp` of a tree without a `filter`:
  its files and folders.

Keeps it:

- The modification time,
  in both cases.
- `cp --preserve=timestamps` of GNU coreutils,
  for a single file.

On this computer's ZFS dataset mounted `relatime`,
the same probe did not move the source's access time,
so nothing was lost there;
why was not traced.

## Verified workarounds

### Read the times in `filter` and set them after the copy

`package/backup-path/cli/src/backup-path.ts`,
`copyIntoBackup`:
`fs.cp` calls `filter` for every entry before it reads it,
so an `lstat` there holds the source's own times,
and `utimes` sets them once the whole copy is done.
`preserveTimestamps` is left out.

Tradeoffs:

- A `filter` makes `fs.cp` walk the tree in JavaScript instead of its one native request.
  On a tree of 2,000 small files on this computer's ZFS,
  three alternating rounds after a warm-up took 1,096,
  2,165 and 1,840 ms natively
  and 1,469,
  1,356 and 1,849 ms with the `filter` and `utimes`:
  no difference beyond the spread.
- The times of every entry are held in memory until the copy ends.
- Symbolic links are left out,
  because `utimes` follows a link.

### Copy with GNU `cp`

`cp --preserve=timestamps` kept the access time in the probe.
It needs an external program,
and only GNU coreutils was tried.

## What does not work

- `preserveTimestamps: true` alone,
  with or without `recursive`.
- A test that only runs on a `noatime` mount:
  it passes with the fault in place.

## Upstream filing decision

Do not file as is.

No exemption for Node.js is in `.out-of-scope/`.
`gh search issues` and `gh search prs` on `nodejs/node` for
"preserveTimestamps atime",
"cp preserveTimestamps relatime" and
"fs.cp preserveTimestamps access time"
returned nothing on 2026-12-24,
open or closed.
The same second `stat` is in `cp.js` on `main` that day.

1. Upstream's fault:
   yes,
   with the reservation that the second `stat` is deliberate.
   The documentation promises preserved times.
2. Upstream can fix it:
   yes;
   both walks can take the times before they read.
3. A supported use:
   yes,
   a documented option.
4. Contributions welcome:
   yes.
   The [AI use policy](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/contributing/ai-guidelines.md?plain=1#L18)
   permits AI tools with disclosure,
   and [forbids pull requests opened by automated tooling](https://github.com/nodejs/node/blob/941629326e97614302fbb7094fc4881da338ca26/doc/contributing/ai-guidelines.md?plain=1#L34).
5. Likely to be fixed:
   no sign either way.
6. A prototyped fix:
   **in part only,
   so not met**.
   [The patch](node-fs-cp-preserve-timestamps-takes-the-access-time-after-reading.patch) mends the JavaScript walk:
   the unpatched module,
   loaded with `node --expose-internals`,
   gave a single file and a tree the time of the copy,
   and the patched one gave them the source's access time.
   The C++ walk is not prototyped:
   it needs Node built from source,
   which this computer was too busy to do.

Readiness items not run:
other release lines,
a clean-runner reproduction,
the draft's steps as written.
The links were checked by reading the cited lines through the GitHub API and the manual page with `curl`,
not in `agent-browser`.
No trust or blocklist file was found at the top of `nodejs/node` or in its `.github` folder on 2026-12-24;
check again on the day of posting.
Filing puts the poster's account in front of strangers,
and an agent-written report a maintainer judges careless can cost that account elsewhere;
filing is the poster's decision,
and none is recommended here.

### Draft issue, not to be filed as is

```markdown
# fs.cp with preserveTimestamps sets the access time of the copy to the time of the copy on relatime

Version: v26.15.1, Linux.

`fs.cp(src, dest, { preserveTimestamps: true })` keeps `mtime` and loses `atime` on a `relatime` mount:
`setDestTimestamps` in `lib/internal/fs/cp/cp.js` calls `stat(src)` again after the data was read,
and `CopyUtimes` in `src/node_file.cc` does the same for trees.
The documentation says timestamps from `src` are preserved, and GNU `cp --preserve=timestamps` keeps `atime`.

Suggested fix: take the times before reading the source, in both walks.
```
