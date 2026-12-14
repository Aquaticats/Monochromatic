# A process is named after the last segment of the path its start was given

Unapproved and non-final.
Written on 2026-11-30,
from the kernel's own source and from measurements on two kernels;
every line says which.

## What a person meets

A program started through `/proc/self/fd/<n>`
(a common way to start the file that was checked rather than whatever the path names by then)
shows `<n>` as its process name:

```text
$ cat /proc/<pid>/comm
4
$ pgrep --exact rg       # nothing, status 1
$ pkill rg               # no target
```

`ps -f` and `/proc/<pid>/cmdline` still show the command line,
so the process is found by it,
but every tool that matches the kernel's own name
(`pgrep`,
`pkill`,
`killall`,
`top`,
`htop`,
and a test's `pgrep --exact`) sees nothing.
`search-shadow` 0.2.3-alpha.3 is where this was found (finding M1 and finding L7 of
`package/search-shadow/cli/doc/second-pass-read-of-0.2.3-alpha.3-of-2026-11-30.md`),
and its container check hung on exactly this.

## Why, from the kernel's source

`begin_new_exec` in `fs/exec.c` names the process at the end of every start.
At `v6.13` that is one line:

```c
	__set_task_comm(me, kbasename(bprm->filename), true);
```

and `alloc_bprm` decides what `bprm->filename` holds,
including the path it makes up for a start by a descriptor:

```c
	if (fd == AT_FDCWD || filename->name[0] == '/') {
		bprm->filename = filename->name;
	} else {
		if (filename->name[0] == '\0')
			bprm->fdpath = kasprintf(GFP_KERNEL, "/dev/fd/%d", fd);
```

At `v6.14` the same function asks the file instead,
for a start by a descriptor with an empty name:

```c
	if (bprm->comm_from_dentry) {
		/*
		 * Hold RCU lock to keep the name from being freed behind our back.
		 */
		rcu_read_lock();
		__set_task_comm(me, smp_load_acquire(&bprm->file->f_path.dentry->d_name.name),
				true);
		rcu_read_unlock();
	} else {
```

The `v6.13` passage is that tag's `fs/exec.c` line 1344,
its second is lines 1520-1522,
and the `v6.14` passage is that tag's lines 1343-1355;
each was copied from the file it names and checked against it
(`git.kernel.org`,
`/pub/scm/linux/kernel/git/torvalds/linux.git/plain/fs/exec.c?h=v6.13` and `...?h=v6.14`),
and the same code stands at `v6.12.20` lines 1360 and 1553 of the stable tree.

What that comes to,
route by route:

- An **absolute path** is named after its **last segment as written**,
  never after the file it resolves to.
  So `/proc/self/fd/4` is named `4`,
  and a link `/somewhere/rg` that points at `/proc/self/fd/4` is named `rg`
  while still opening the descriptor's file.
- A **descriptor with an empty name**
  (`execveat(fd, "", ..., AT_EMPTY_PATH)`)
  is named after the **file's own name** from commit `543841d1806029889c2f69f040e88b247aba8e22`
  ("exec:
  fix up /proc/pid/comm in the execveat(AT_EMPTY_PATH) case",
  committed 2024-12-17),
  and after `/dev/fd/<n>`'s number before it.
  That commit is in the torvalds tree from `v6.14`
  (absent at `v6.13`,
  present at `v6.14-rc1`),
  and it was backported to the stable branches:
  absent at `v6.12.5`,
  `v6.12.10`,
  `v6.6.70`,
  `v6.1.120`,
  `v5.15.180`,
  `v5.10.230`;
  present at `v6.12.20`,
  `v6.6.80`,
  `v6.1.130`,
  `v6.13.7` (the presence of `comm_from_dentry` in each tag's `fs/exec.c`).

Measured,
not only read:
on `7.3.6-3-cachyos` and on `6.12.100+deb13-cloud-amd64`,
a start by `/proc/self/fd/<n>` was named `4`,
a start by `execveat` with an empty path was named after the file,
and a start through a link named `rg` was named `rg`,
with `/proc/<pid>/exe` the same checked file in every case.

## What does not work, and why

- **Renaming the process from outside.**
  `/proc/<pid>/comm` is writable,
  but `comm_write` in `fs/proc/base.c` answers `-EINVAL` unless the writer is in the target's thread group
  (`if (same_thread_group(current, p)) ... else count = -EINVAL;`),
  and a process's children are not.
  So a launcher cannot name a program it starts this way.
- **A directory removed from the filesystem**,
  kept open by a descriptor,
  so that the link inside it has no name on disk to be swapped:
  `vfs_rmdir` sets `S_DEAD` on the directory
  (`fs/namei.c`,
  `dentry->d_inode->i_flags |= S_DEAD;`) and `may_create` refuses to create any name in a dead directory with `ENOENT`
  (`if (IS_DEADDIR(dir)) return -ENOENT;`).
  Measured:
  `symlinkat` into a removed directory,
  and `symlink` through `/proc/self/fd/<dir>/<name>`,
  both answer `ENOENT` on 7.3.6.
- **An unnamed temporary file** (`O_TMPFILE`) given a name with `linkat(..., AT_EMPTY_PATH)`:
  that form needs `CAP_DAC_READ_SEARCH`,
  and no `O_TMPFILE` form exists for directories at all.

## What does work

A symbolic link whose own name is the tool's name,
in a folder made for one start,
pointing at `/proc/self/fd/<n>`:
the kernel follows the link to the checked file,
`/proc/<pid>/exe` is the checked file,
and `comm` is the link's name on every kernel measured,
because on every kernel the name is the last segment of the path as written.

What it costs and what it leaves:
one folder and one link per start.
A start that returns (a child the shadow waits for) removes both at once;
a start that replaces the process cannot,
and the next start removes a folder older than a minute,
so the number of folders left behind falls by one per start while any are left.
Since 2026-12-06 (`686c3e7891`) the sweep leaves alone a name in that folder that is a symbolic link,
and removes nothing in the folder it leads to.
The three crates that walk this path
(`package/cargo-shadow/cli`,
`package/pnpm-shadow/cli` and `package/search-shadow/cli`)
hold the code as `src/shadow_identity/start_name_directory.rs`,
and the root folder a start's folder is made in as `src/shadow_identity/start_name_root_folder.rs`.

The measured cost,
on `7.3.6-3-cachyos`:
twenty starts per arm and five rounds,
one binary per arm,
the arms alternating every round,
no run-to-run control arm,
so these are context and not a finding.
Named arm 1.639 to 2.520 ms per start,
descriptor arm 1.508 to 2.167 ms per start,
and a bare `/usr/bin/true` 0.718 ms.
Four of the five rounds differ by 1 % to 6 %,
and the fifth by 33 %;
the spread within one arm across rounds is 1.44 to 1.54 times,
so the difference between the arms is inside the noise this host shows.
The round's own log,
with each round's two numbers,
is `package/search-shadow/cli/doc/start-names/start-cost-arms.txt`.
