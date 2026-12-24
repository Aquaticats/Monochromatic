# plocate 1.1.25 `updatedb` walks every git worktree for hours and keeps folders open

Unapproved and non-final:
the owner declares completion.
This run's agent wrote and ran everything in this record;
no person checked it.
Written 2026-12-24T04:38:53-05:00 from commit `d2d44bab18c764bc4b5deabe8951616e7a237780`.
The owner chose the four folders on 2026-12-24
([the answer](../decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md)),
and `/etc/updatedb.conf` skips them since 16:05:34 that day.
One boundary defect in this release's old-database reuse is recorded in the run report,
not here.

## Symptom

The system timer `plocate-updatedb.timer` starts `updatedb` nightly.
`journalctl --unit=plocate-updatedb.service --no-hostname --since=2026-12-16 --lines=120 --output=short-iso-precise`
shows these wall-clock times:

- 2026-12-17:
  1 h 41 min 17 s wall,
  15 min 44 s CPU.
- 2026-12-18:
  16 min 43 s wall.
- 2026-12-19:
  41 min 43 s wall.
- 2026-12-20:
  15 min 8 s wall.
- 2026-12-21:
  31 min 40 s wall.
- 2026-12-22:
  1 h 27 min 48 s wall.
- 2026-12-23:
  3 h 3 min 28 s wall,
  36 min 7 s CPU,
  2.3 GiB memory peak.
- 2026-12-24:
  1 h 35 min 40 s wall.

`stat --format='%s %y' /var/lib/plocate/plocate.db` at 2026-12-24T04:38-05:00
read `2505614880 2026-12-24 01:54:39.738454346 -0500` (about 2.4 GiB).
The same unit's service file has `ExecStart=/usr/bin/updatedb` at line 6 and `PrivateTmp=true` at line 16
of the host's `/usr/lib/systemd/system/plocate-updatedb.service`.

The holder list written by the worktree removal that was refused at 2026-12-24T06:10:36.610Z
names process `895305 (updatedb)` at line 86,
in namespace `mnt:[4026534904]` at the clone's path,
mount `8629`,
running since `2026-12-24T05:18:59.523Z`.
That list does not prove `updatedb` caused the refusal:
the list names many other holders in many namespaces,
and its own text says seeing a service in the list alone does not show it blocked removal.

## Root cause

The source read for this page is plocate 1.1.25 from `https://plocate.sesse.net/download/plocate-1.1.25.tar.gz`
(`sha256sum` `68c1d5fbb11864403ae39c1a5937f13afd80b03e68041368831ef58cb613578e`).
The installed package is `plocate 1.1.25-1.1` (`pacman -Q plocate`);
`updatedb --version` prints `updatedb (plocate) 1.1.25`.
Every source line this record cites is linked in
[Debian's 1.1.25-4 source copy](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/),
whose `updatedb.cpp`,
`conf.cpp` and `lib.cpp` compare byte-for-byte equal to the tarball's files.
The upstream git web host requires IPv6 and did not answer over IPv4 from this machine.

### How `updatedb` opens folders while it walks

`scan` receives an already open directory descriptor and keeps it until that directory finishes
([updatedb.cpp:523](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L523),
[updatedb.cpp:674](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L674)):

```cpp
// plocate-1.1.25/updatedb.cpp:523-524, 674-687
int scan(const string &path, int fd, dev_t parent_dev, dir_time modified, dir_time db_modified,
         ExistingDB *existing_db, DatabaseReceiver *corpus, DictionaryBuilder *dict_builder)
{
...
    for (entry &e : entries) {
        if (!e.is_directory) {
            e.dt = not_a_dir;
            continue;
        }
...
        e.fd = opendir_noatime(fd, e.name.c_str());
```

For every subdirectory in one directory,
`opendir_noatime` calls `openat` with `O_DIRECTORY`
([updatedb.cpp:91](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L91)),
and all those descriptors are opened before any child is scanned.
Only after all entries of the directory are added to the database does the loop recurse into them
([updatedb.cpp:737](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L737),
[updatedb.cpp:743](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L743)):

```cpp
// plocate-1.1.25/updatedb.cpp:737-746
    // Actually add all the entries we figured out dates for above.
    for (const entry &e : entries) {
        corpus->add_file(path_plus_slash + e.name, e.dt);
        dict_builder->add_file(path_plus_slash + e.name, e.dt);
    }

    // Now scan subdirectories.
    for (const entry &e : entries) {
        if (e.is_directory && e.fd != -1) {
            int ret = scan(path_plus_slash + e.name, e.fd, e.dev, e.dt, e.db_modified, existing_db, corpus, dict_builder);
```

The parent's own descriptor is closed only after all its subdirectories have been scanned
([updatedb.cpp:756](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L756)).
So at any moment below a directory,
it holds:
the descriptor of every ancestor on the current path,
the descriptors of every sibling directory of the current directory that has not yet been scanned,
and the descriptor of the current directory.
The source comment says this can exhaust file descriptors
([updatedb.cpp:669](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L669));
the program raises its own `RLIMIT_NOFILE` toward 131072
([updatedb.cpp:766](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L766)),
and the service file also sets `LimitNOFILE=131072` at line 7 of that file.
The harness under "Container harness:
walk and pruning" shows this with `strace`:
`openat` opens `.cargo`,
`Monochromatic` and `temp` as descriptors 6,
7 and 8 together,
then opens children under `.cargo` while 7 and 8 remain open,
and closes a directory only after its subtree is done.

`PRUNEPATHS` is checked at the start of `scan`,
after the parent has already opened that directory
([updatedb.cpp:525](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L525),
[updatedb.cpp:687](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L687)):

```cpp
// plocate-1.1.25/updatedb.cpp:525-531
    if (string_list_contains_dir_path(&conf_prunepaths, &conf_prunepaths_index, path)) {
        if (conf_debug_pruning) {
            fprintf(stderr, "Skipping `%s': in prunepaths\n", path.c_str());
        }
        close(fd);
        return 0;
    }
```

That means a pruned directory is still opened briefly by its parent,
and its path is still added to the database by the parent's entry loop,
but `scan` returns before reading its contents or opening its children.
The harness trace shows `openat(6, "worktrees") = 13` followed by `close(13)` for a pruned path.

### Does it reread a folder that did not change since the last run?

Usually it does not call `readdir` on a directory whose stored timestamp equals the current one
([updatedb.cpp:587](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L587)):

```cpp
// plocate-1.1.25/updatedb.cpp:587-598
    if (!existing_db->get_error() && db_modified.sec > 0 &&
        modified.sec == db_modified.sec && modified.nsec == db_modified.nsec) {
        // Not changed since the last database, so we can replace the readdir()
        // by reading from the database. (We still need to open and stat everything,
        // though, but that happens in a later step.)
        entries = move(db_entries);
        ...
    } else {
        dir = fdopendir(fd);
```

Three limits of that shortcut matter here.
First,
the scan root is always passed `unknown_dir_time`,
so the root directory is always read with `readdir`
([updatedb.cpp:820](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L820)).
Second,
an unchanged directory still opens and `fstat`s every subdirectory
([updatedb.cpp:674](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L674),
[updatedb.cpp:687](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L687),
[updatedb.cpp:706](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L706)),
adds every entry from the old database ([updatedb.cpp:737](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L737)),
recurses into every subdirectory,
and the whole database is rebuilt by a new `DatabaseBuilder` on every run
([updatedb.cpp:804](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L804),
[updatedb.cpp:829](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L829)).
Third,
a directory counts as changed when its `max(ctime, mtime)` differs from the stored value
([updatedb.cpp:198](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L198));
a directory changed in the last three seconds is stored as `unknown_dir_time` to force rescanning
([updatedb.cpp:115](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L115),
[updatedb.cpp:204](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L204)).

So tens of thousands of new files a day cost hours because:
each new file changes its parent directory's time,
so that directory is read with `readdir` again;
every new worktree,
build tree or temp tree creates new directories that have no old record and must be opened,
`fstat`ed and read;
and even untouched directories are still opened,
`fstat`ed,
walked and written into a newly built database every night.
`updatedb` reads directory names and metadata,
not file contents;
what grows with new files is the number of paths and directory operations.
The service also runs with `Nice=19` at line 9 and `IOSchedulingClass=idle` at line 8 of that unit file,
so its hours pass at the lowest I/O priority.

The harness under "Container harness:
walk and pruning" shows the shortcut and its boundary:
a second run over an unchanged tree calls `getdents64` only on the scan root,
and after one file is added under `tree/b`,
the next run calls `getdents64` on the root and on `tree/b` only.
The fixture gives the last directory enough following files to keep this release's directory-time reader from
setting its old-database error flag;
that separate small-tree boundary is in the run report.

### Removal and the service's own mount namespace

The removal claims in this section were measured in this round,
one in a container with a tmpfs mount and one in a guest with a file-backed ZFS pool:

- **Seen in the container** ("Container harness:
  unmount and mount namespaces"):
  an open directory on a tmpfs mount in the same mount namespace makes `umount` exit 32 with `target is busy`;
  after the holder closes,
  `umount` exits 0.
- **Seen in the guest** ("Guest probe:
  ZFS unmount"):
  on kernel `7.3.5-1-cachyos` and OpenZFS `2.4.4-1`,
  an open directory on a ZFS dataset in the same mount namespace makes `zfs unmount probe/ds`
  exit 1 with `cannot unmount '/root/ds': pool or dataset is busy`,
  and the dataset still reads `mounted=yes`;
  after the holder ends,
  `zfs unmount` exits 0.
- **Seen in the guest**:
  in a second mount namespace with slave propagation under a shared root,
  an open directory on the ZFS dataset also makes the host's `zfs unmount` exit 1 with the same busy message.
  A slave namespace with no open directory lets the host's `zfs unmount` exit 0 and removes the child's copy.
- **Seen in the container and the guest**:
  in a private mount namespace,
  an open directory lets the host's `umount` or `zfs unmount` exit 0,
  but the child namespace keeps its own copy of the mount;
  the guest showed the child's `/proc/<pid>/mountinfo` row still present after the host reported `mounted=no`.
- **An earlier container arm was wrong**:
  it made the parent mount private and saw `umount` exit 0 with an open directory in a child namespace.
  That arm did not model a mount under a shared parent.
  With the parent made shared,
  the slave-namespace arm returned `target is busy`.

The service's own mount namespace is set by `PrivateTmp=true` at line 16 of
`/usr/lib/systemd/system/plocate-updatedb.service`.
On this machine a running system service with the same `PrivateTmp=true` setting,
`upower.service` (`Pid 5873`,
`/usr/lib/systemd/system/upower.service:19`),
shows mount rows of the form `shared:1481 master:1 - zfs zpcachyos/ROOT/cos/root`;
its mount copies carry `master:` numbers,
so they are slave copies of the host's mounts.
The host's own mount table shows the checkout at `/home/user/Monochromatic` as `shared:257`
and each clone under `.claude/worktrees` as `shared:<number>`
(`rg -n "worktrees|Monochromatic" /proc/self/mountinfo`).
**Guess:**
that `plocate-updatedb.service`'s own `PrivateTmp` namespace has slave copies like `upower.service`'s;
I did not observe that unit's namespace directly because starting the unit is forbidden.
If that holds,
the shared worktree clone mounts make the slave-copy arm apply:
an open folder in the service namespace can keep a clone from being unmounted,
while under a private parent the host unmount succeeds and the namespace keeps the copy.
**Not proven:**
that `updatedb` caused the refusal recorded on 2026-12-24;
the holder file only places it among the holders.

## Verification

Versions:
host `plocate 1.1.25-1.1` with `updatedb (plocate) 1.1.25`,
host kernel `7.3.9-2-cachyos`,
`podman version 6.2.1`,
container image `docker.io/cachyos/cachyos-v4:latest` (image ID `5c1f8ff6dc93`),
guest kernel `7.3.5-1-cachyos` with OpenZFS `2.4.4-1`.
The guest was made through `mvm --backend libvirt create --image cachyos-7.3.5-1-zfs-2.4.4`
and destroyed through `mvm --backend libvirt destroy` after the probe;
a following `mvm list --prefix` reported no machine.

The container harnesses bind-mount the host's `/usr/bin/updatedb` and `/usr/bin/strace`
and their library dependencies into the container,
so the binary under test is the installed 1.1.25 build.
They run with `--cpus=1 --memory=512m --pids-limit=128 --network=none`.

### Container harness: walk and pruning

Save this section's block as a shell script and run it with `bash`.
It creates a small tree under `/home/user` inside a throwaway container,
runs the walk twice with `strace`,
and tries `PRUNEPATHS`,
`PRUNENAMES`,
`PRUNEFS`,
command-line options and path forms.

```sh
# doc/troubleshooting/plocate-updatedb-walks-every-git-worktree-for-hours.md: container harness
podman run --rm --cpus=1 --memory=512m --pids-limit=128 --network=none \
  --tmpfs /home/user/Monochromatic/tree/mounted \
  --volume /usr/bin/updatedb:/usr/bin/updatedb:ro \
  --volume /usr/bin/strace:/usr/bin/strace:ro \
  --volume /usr/lib/libunwind-ptrace.so.0:/usr/lib/libunwind-ptrace.so.0:ro \
  --volume /usr/lib/libunwind-x86_64.so.8:/usr/lib/libunwind-x86_64.so.8:ro \
  --volume /usr/lib/libunwind.so.8:/usr/lib/libunwind.so.8:ro \
  docker.io/cachyos/cachyos-v4:latest bash -c '
set -eu
root=/home/user
mkdir -p \
  "$root/Monochromatic/.claude/worktrees/w1" \
  "$root/Monochromatic/.claude/cli-git-trash/t1" \
  "$root/.cargo/build/b1" \
  "$root/temp/a1" \
  "$root/Monochromatic/keep/build" \
  "$root/Monochromatic/keep/temp" \
  "$root/Monochromatic/keep/worktrees" \
  "$root/Monochromatic/keep/cli-git-trash" \
  "$root/Monochromatic/tree/a/deep" \
  "$root/Monochromatic/tree/b" \
  "$root/Monochromatic/tree/mounted" \
  "$root/Monochromatic/with space"
for f in \
  "$root/Monochromatic/.claude/worktrees/w1/file" \
  "$root/Monochromatic/.claude/cli-git-trash/t1/file" \
  "$root/.cargo/build/b1/file" \
  "$root/temp/a1/file" \
  "$root/Monochromatic/keep/build/decoy-file" \
  "$root/Monochromatic/keep/temp/decoy-file" \
  "$root/Monochromatic/keep/worktrees/decoy-file" \
  "$root/Monochromatic/keep/cli-git-trash/decoy-file" \
  "$root/Monochromatic/keep/file" \
  "$root/Monochromatic/keep/file2" \
  "$root/Monochromatic/keep/file3" \
  "$root/Monochromatic/keep/file4" \
  "$root/Monochromatic/keep/file5" \
  "$root/Monochromatic/tree/a/deep/file" \
  "$root/Monochromatic/tree/b/file" \
  "$root/Monochromatic/tree/mounted/mounted-file" \
  "$root/Monochromatic/with space/space-file"
do
  printf "x\n" > "$f"
done
four="/home/user/Monochromatic/.claude/worktrees /home/user/Monochromatic/.claude/cli-git-trash /home/user/.cargo/build /home/user/temp"
conf() {
  paths=$1; out=$2; names=${3-".git .hg .svn"}; fs=${4-""}
  printf "%s\n" \
    "PRUNE_BIND_MOUNTS = \"no\"" \
    "PRUNEFS = \"$fs\"" \
    "PRUNENAMES = \"$names\"" \
    "PRUNEPATHS = \"$paths\"" > "$out"
}
run() {
  updatedb -U /home/user --config-file "$1" -o "$2" \
    --require-visibility=no --debug-pruning -v \
    > "$2.out" 2> "$2.err"
}
pass() { echo "PASS $1"; }
fail() { echo "FAIL $1"; exit 1; }
has() { grep -F -- "$1" "$2" > /dev/null; }
lacks() { ! grep -F -- "$1" "$2" > /dev/null; }
sleep 4
echo "== case 1: PRUNEPATHS with the four paths =="
conf "$four" /tmp/prunepaths.conf
run /tmp/prunepaths.conf /tmp/prunepaths.db
for path in \
  /home/user/Monochromatic/.claude/worktrees \
  /home/user/Monochromatic/.claude/cli-git-trash \
  /home/user/.cargo/build \
  /home/user/temp
do
  has "Skipping \`$path" /tmp/prunepaths.db.err || fail "not skipped: $path"
  has "$path" /tmp/prunepaths.db.out || fail "directory itself not indexed: $path"
done
lacks "$root/Monochromatic/.claude/worktrees/w1" /tmp/prunepaths.db.out || fail "worktree child indexed"
lacks "$root/Monochromatic/.claude/cli-git-trash/t1" /tmp/prunepaths.db.out || fail "trash child indexed"
lacks "$root/.cargo/build/b1" /tmp/prunepaths.db.out || fail "cargo child indexed"
lacks "$root/temp/a1" /tmp/prunepaths.db.out || fail "temp child indexed"
has "$root/Monochromatic/keep/build/decoy-file" /tmp/prunepaths.db.out || fail "decoy build missing"
has "$root/Monochromatic/keep/temp/decoy-file" /tmp/prunepaths.db.out || fail "decoy temp missing"
has "$root/Monochromatic/with space/space-file" /tmp/prunepaths.db.out || fail "space path missing"
pass "four PRUNEPATHS skipped, decoys and space path indexed, four directories themselves indexed"
echo "== walk: second run unchanged and third run after one new file =="
strace -o /tmp/walk2.trace -e trace=openat,getdents64,close \
  updatedb -U /home/user --config-file /tmp/prunepaths.conf -o /tmp/prunepaths.db \
  --require-visibility=no -v > /tmp/walk2.out 2> /tmp/walk2.err
n=$(grep -c getdents64 /tmp/walk2.trace || true)
[ "$n" = 2 ] || fail "unchanged run read directories: getdents64 lines=$n"
pass "unchanged run calls getdents64 only on the scan root (2 lines)"
echo "directory opens, closes and getdents on the unchanged run:"
sed -n "/\/home\/user/,\$p" /tmp/walk2.trace | grep -E "openat|getdents64|close"
printf "x\n" > "$root/Monochromatic/tree/b/new-file"
strace -o /tmp/walk3.trace -e trace=openat,getdents64,close \
  updatedb -U /home/user --config-file /tmp/prunepaths.conf -o /tmp/prunepaths.db \
  --require-visibility=no -v > /tmp/walk3.out 2> /tmp/walk3.err
m=$(grep -c getdents64 /tmp/walk3.trace || true)
[ "$m" = 4 ] || fail "changed run did not read exactly root and tree/b: getdents64 lines=$m"
has "$root/Monochromatic/tree/b/new-file" /tmp/walk3.out || fail "new file missing from verbose output"
pass "run after a new file reads root and tree/b only (4 getdents64 lines)"
echo "== case 2: PRUNENAMES =="
conf "" /tmp/prunenames.conf "worktrees cli-git-trash build temp" ""
run /tmp/prunenames.conf /tmp/prunenames.db
for name in worktrees cli-git-trash build temp; do
  has "Skipping \`$name" /tmp/prunenames.db.err || fail "name not skipped: $name"
done
for decoy in build temp worktrees cli-git-trash; do
  lacks "$root/Monochromatic/keep/$decoy/decoy-file" /tmp/prunenames.db.out || fail "decoy $decoy indexed"
done
has "$root/Monochromatic/.claude/worktrees" /tmp/prunenames.db.out || fail "worktrees directory itself missing"
lacks "$root/Monochromatic/.claude/worktrees/w1/file" /tmp/prunenames.db.out || fail "worktree child indexed"
pass "PRUNENAMES skips every matching directory name anywhere, including decoys"
echo "== case 3: PRUNEFS =="
conf "" /tmp/prunefs.conf ".git .hg .svn" "tmpfs"
run /tmp/prunefs.conf /tmp/prunefs.db
has "excluded due to filesystem type" /tmp/prunefs.db.err || fail "tmpfs mount not excluded"
lacks "$root/Monochromatic/tree/mounted/mounted-file" /tmp/prunefs.db.out || fail "tmpfs file indexed"
has "$root/Monochromatic/.claude/worktrees/w1/file" /tmp/prunefs.db.out || fail "worktree file not indexed when only PRUNEFS is set"
pass "PRUNEFS skips the whole tmpfs mount and does not skip a same-filesystem folder"
conf "" /tmp/prunefs-control.conf
run /tmp/prunefs-control.conf /tmp/prunefs-control.db
has "$root/Monochromatic/tree/mounted/mounted-file" /tmp/prunefs-control.db.out || fail "tmpfs file not seen without PRUNEFS"
pass "control without PRUNEFS indexes the tmpfs file"
echo "== case 4: command-line options =="
conf "" /tmp/cli.conf
updatedb -U /home/user --config-file /tmp/cli.conf -o /tmp/cli.db \
  --require-visibility=no --debug-pruning -v --add-prunepaths "$four" \
  > /tmp/cli.db.out 2> /tmp/cli.db.err
for path in /home/user/Monochromatic/.claude/worktrees /home/user/temp; do
  has "Skipping \`$path" /tmp/cli.db.err || fail "--add-prunepaths missed $path"
done
pass "--add-prunepaths adds paths while keeping the config list"
conf "$four" /tmp/override.conf
updatedb -U /home/user --config-file /tmp/override.conf -o /tmp/override.db \
  --require-visibility=no --debug-pruning -v --prunepaths "/home/user/Monochromatic/.claude/cli-git-trash" \
  > /tmp/override.db.out 2> /tmp/override.db.err
has "Skipping \`/home/user/Monochromatic/.claude/cli-git-trash" /tmp/override.db.err || fail "override path not skipped"
has "$root/Monochromatic/.claude/worktrees/w1/file" /tmp/override.db.out || fail "override did not clear config worktrees path"
pass "--prunepaths replaces the whole PRUNEPATHS list from the config file"
conf "" /tmp/single.conf
updatedb -U /home/user --config-file /tmp/single.conf -o /tmp/single.db \
  --require-visibility=no --debug-pruning -v --add-single-prunepath "/home/user/Monochromatic/with space" \
  > /tmp/single.db.out 2> /tmp/single.db.err
has "Skipping \`/home/user/Monochromatic/with space" /tmp/single.db.err || fail "single path not skipped"
pass "--add-single-prunepath skips a path with a space"
echo "== case 5: path forms that do not match =="
conf "/home/user/Monochromatic/.claude/worktrees/" /tmp/slash.conf
run /tmp/slash.conf /tmp/slash.db
lacks "Skipping \`/home/user/Monochromatic/.claude/worktrees" /tmp/slash.db.err || fail "trailing slash matched"
has "$root/Monochromatic/.claude/worktrees/w1/file" /tmp/slash.db.out || fail "trailing slash skipped contents"
pass "trailing slash does not match"
conf "Monochromatic/.claude/worktrees" /tmp/relative.conf
run /tmp/relative.conf /tmp/relative.db
lacks "Skipping \`/home/user/Monochromatic/.claude/worktrees" /tmp/relative.db.err || fail "relative path matched"
has "$root/Monochromatic/.claude/worktrees/w1/file" /tmp/relative.db.out || fail "relative path skipped contents"
pass "relative path does not match"
conf "/home/user/Monochromatic/.claude/worktrees*" /tmp/glob.conf
run /tmp/glob.conf /tmp/glob.db
lacks "Skipping \`/home/user/Monochromatic/.claude/worktrees" /tmp/glob.db.err || fail "glob matched"
has "$root/Monochromatic/.claude/worktrees/w1/file" /tmp/glob.db.out || fail "glob skipped contents"
pass "a trailing * is literal, not a pattern"
conf "/home/user/Monochromatic/with space" /tmp/spaceconf.conf
run /tmp/spaceconf.conf /tmp/spaceconf.db
has "$root/Monochromatic/with space/space-file" /tmp/spaceconf.db.out || fail "space path was skipped by config"
pass "a PRUNEPATHS config value splits on whitespace and cannot name a path with a space"
'
```

Its output (exit 0) was:

```text
== case 1: PRUNEPATHS with the four paths ==
PASS four PRUNEPATHS skipped, decoys and space path indexed, four directories themselves indexed
== walk: second run unchanged and third run after one new file ==
PASS unchanged run calls getdents64 only on the scan root (2 lines)
directory opens, closes and getdents on the unchanged run:
openat(AT_FDCWD, "/home/user", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 5
getdents64(5, 0x55b6582ae9c0 /* 5 entries */, 32768) = 144
getdents64(5, 0x55b6582ae9c0 /* 0 entries */, 32768) = 0
openat(5, ".cargo", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 6
openat(5, "Monochromatic", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 7
openat(5, "temp", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 8
openat(6, "build", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 9
close(9)                                = 0
close(6)                                = 0
openat(7, ".claude", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 6
openat(7, "keep", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 9
openat(7, "tree", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 10
openat(7, "with space", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 11
openat(6, "cli-git-trash", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 12
openat(6, "worktrees", O_RDONLY|O_NOFOLLOW|O_NOATIME|O_DIRECTORY) = 13
close(12)                               = 0
close(13)                               = 0
...
PASS run after a new file reads root and tree/b only (4 getdents64 lines)
== case 2: PRUNENAMES ==
PASS PRUNENAMES skips every matching directory name anywhere, including decoys
== case 3: PRUNEFS ==
PASS PRUNEFS skips the whole tmpfs mount and does not skip a same-filesystem folder
PASS control without PRUNEFS indexes the tmpfs file
== case 4: command-line options ==
PASS --add-prunepaths adds paths while keeping the config list
PASS --prunepaths replaces the whole PRUNEPATHS list from the config file
PASS --add-single-prunepath skips a path with a space
== case 5: path forms that do not match ==
PASS trailing slash does not match
PASS relative path does not match
PASS a trailing * is literal, not a pattern
PASS a PRUNEPATHS config value splits on whitespace and cannot name a path with a space
```

Working and failing catalogs from this run:

- Clean:
  a quoted,
  absolute,
  no-trailing-slash `PRUNEPATHS` list of the four directories;
  `PRUNENAMES` for basenames that really are unwanted everywhere;
  `PRUNEFS` for a whole mounted filesystem type;
  `--add-prunepaths`,
  `--prunepaths`,
  `--add-single-prunepath`.
- Failing form:
  trailing slash,
  relative path,
  trailing `*`,
  and a space inside a `PRUNEPATHS` config value all leave the tree in the database.
- `PRUNEPATHS` still enters the pruned directory's own path in the database,
  and its parent still opens the directory;
  only the directory's contents and descendants are left out.

### Container harness: unmount and mount namespaces

This harness runs in the same container image inside a user and mount namespace,
mounts tmpfs directories,
and checks `umount` with open directories in the same and other mount namespaces.

```sh
# doc/troubleshooting/plocate-updatedb-walks-every-git-worktree-for-hours.md: unmount harness
podman run --rm --interactive --cpus=1 --memory=512m --pids-limit=128 --network=none \
  docker.io/cachyos/cachyos-v4:latest bash -s <<'SCRIPT'
cat > /tmp/probe.sh <<'INNER'
set -u
if [ "${1-}" = inner ]; then
  set -eu
  mkdir -p /mnttest
  mount -t tmpfs tmpfs /mnttest
  mount --make-shared /mnttest
  echo "== arm A: same mount namespace, open directory =="
  mkdir -p /mnttest/same
  mount -t tmpfs tmpfs /mnttest/same
  mkdir -p /mnttest/same/dir
  printf "x\n" > /mnttest/same/dir/file
  sh -c "exec 9</mnttest/same/dir; sleep 60" &
  p1=$!
  sleep 0.5
  set +e
  umount /mnttest/same
  echo "same-namespace umount exit=$?"
  set -e
  kill "$p1"
  wait "$p1" 2>/dev/null || true
  umount /mnttest/same
  echo "same-namespace umount after close exit=$?"
  echo "== arm B: slave mount namespace under a shared parent, open directory =="
  mkdir -p /mnttest/slave-open
  mount -t tmpfs tmpfs /mnttest/slave-open
  mkdir -p /mnttest/slave-open/dir
  printf "x\n" > /mnttest/slave-open/dir/file
  unshare --mount --propagation slave sh -c "exec 9</mnttest/slave-open/dir; sleep 60" &
  p2=$!
  sleep 0.5
  echo "child before:"
  grep /mnttest/slave-open "/proc/$p2/mountinfo" 2>/dev/null || true
  set +e
  umount /mnttest/slave-open
  echo "slave-open umount exit=$?"
  set -e
  echo "child after:"
  grep /mnttest/slave-open "/proc/$p2/mountinfo" 2>/dev/null || true
  kill "$p2"
  wait "$p2" 2>/dev/null || true
  echo "== arm C: slave mount namespace under a shared parent, no open directory =="
  mkdir -p /mnttest/slave-idle
  mount -t tmpfs tmpfs /mnttest/slave-idle
  unshare --mount --propagation slave sleep 60 &
  p3=$!
  sleep 0.5
  echo "child before:"
  grep /mnttest/slave-idle "/proc/$p3/mountinfo" 2>/dev/null || true
  set +e
  umount /mnttest/slave-idle
  echo "slave-idle umount exit=$?"
  set -e
  echo "child after:"
  grep /mnttest/slave-idle "/proc/$p3/mountinfo" 2>/dev/null || true
  kill "$p3"
  wait "$p3" 2>/dev/null || true
  echo "== arm D: private mount namespace under a shared parent, open directory =="
  mkdir -p /mnttest/private-open
  mount -t tmpfs tmpfs /mnttest/private-open
  mkdir -p /mnttest/private-open/dir
  printf "x\n" > /mnttest/private-open/dir/file
  unshare --mount --propagation private sh -c "exec 9</mnttest/private-open/dir; sleep 60" &
  p4=$!
  sleep 0.5
  echo "child before:"
  grep /mnttest/private-open "/proc/$p4/mountinfo" 2>/dev/null || true
  set +e
  umount /mnttest/private-open
  echo "private-open umount exit=$?"
  set -e
  echo "child after:"
  grep /mnttest/private-open "/proc/$p4/mountinfo" 2>/dev/null || true
  kill "$p4"
  wait "$p4" 2>/dev/null || true
  exit 0
fi
INNER
exec unshare --user --map-root-user --mount --propagation private sh /tmp/probe.sh inner
SCRIPT
```

Its output was:

```text
== arm A: same mount namespace, open directory ==
umount: /mnttest/same: target is busy.
same-namespace umount exit=32
same-namespace umount after close exit=0
== arm B: slave mount namespace under a shared parent, open directory ==
child before:
7517 7441 0:210 / /mnttest/slave-open rw,relatime master:698 - tmpfs tmpfs rw,uid=1000,gid=1000,inode64,huge=advise
umount: /mnttest/slave-open: target is busy.
slave-open umount exit=32
child after:
7517 7441 0:210 / /mnttest/slave-open rw,relatime master:698 - tmpfs tmpfs rw,uid=1000,gid=1000,inode64,huge=advise
== arm C: slave mount namespace under a shared parent, no open directory ==
child before:
7519 7517 0:211 / /mnttest/slave-idle rw,relatime master:699 - tmpfs tmpfs rw,uid=1000,gid=1000,inode64,huge=advise
slave-idle umount exit=0
child after:
== arm D: private mount namespace under a shared parent, open directory ==
child before:
7519 7517 0:211 / /mnttest/private-open rw,relatime - tmpfs tmpfs rw,uid=1000,gid=1000,inode64,huge=advise
private-open umount exit=0
child after:
7519 7517 0:211 / /mnttest/private-open rw,relatime - tmpfs tmpfs rw,uid=1000,gid=1000,inode64,huge=advise
```

### Guest probe: ZFS unmount

This script ran in the throwaway `cachyos-7.3.5-1-zfs-2.4.4` guest as root,
after `mvm --backend libvirt push` placed it at `/mnt/shared/zfs-probe.sh`.

```sh
# doc/troubleshooting/plocate-updatedb-walks-every-git-worktree-for-hours.md: ZFS guest probe
set -u
is_mounted() { [ "$(zfs list -H -o mounted probe/ds)" = yes ]; }
mount_ds() { if ! is_mounted; then zfs mount probe/ds; fi; }
truncate -s 512M /root/probe.img
zpool create -f -o cachefile=none -O mountpoint=none probe /root/probe.img
zfs create -o mountpoint=/root/ds probe/ds
mkdir -p /root/ds/dir
printf "x\n" > /root/ds/dir/file
echo "kernel=$(uname -r) zfs=$(zfs version | head -1) root_propagation=$(findmnt -no PROPAGATION /)"
echo "== control: no holder =="
set +e
zfs unmount probe/ds 2>&1
echo "control zfs unmount status=$?"
set -e
mount_ds
echo "== arm 1: open directory in the same mount namespace =="
sh -c "exec 9</root/ds/dir; sleep 60" &
p1=$!
sleep 0.5
set +e
zfs unmount probe/ds 2>&1
echo "same-ns zfs unmount status=$?"
set -e
echo "same-ns still mounted=$(is_mounted && echo yes || echo no)"
kill "$p1"
wait "$p1" 2>/dev/null || true
set +e
zfs unmount probe/ds 2>&1
echo "same-ns after close status=$?"
set -e
mount_ds
echo "== arm 2: slave mount namespace under shared root, open directory =="
unshare --mount --propagation slave sh -c "exec 9</root/ds/dir; sleep 60" &
p2=$!
sleep 0.5
echo "child before: $(grep " /root/ds " "/proc/$p2/mountinfo" || echo none)"
set +e
zfs unmount probe/ds 2>&1
echo "slave-open zfs unmount status=$?"
set -e
echo "child after: $(grep " /root/ds " "/proc/$p2/mountinfo" || echo none)"
echo "mounted column=$(zfs list -H -o mounted probe/ds)"
kill "$p2"
wait "$p2" 2>/dev/null || true
if is_mounted; then
  set +e
  zfs unmount probe/ds 2>&1
  echo "slave-open after kill status=$?"
  set -e
fi
mount_ds
echo "== arm 3: slave mount namespace under shared root, no open directory =="
unshare --mount --propagation slave sleep 60 &
p3=$!
sleep 0.5
echo "child before: $(grep " /root/ds " "/proc/$p3/mountinfo" || echo none)"
set +e
zfs unmount probe/ds 2>&1
echo "slave-idle zfs unmount status=$?"
set -e
echo "child after: $(grep " /root/ds " "/proc/$p3/mountinfo" || echo none)"
echo "mounted column=$(zfs list -H -o mounted probe/ds)"
kill "$p3"
wait "$p3" 2>/dev/null || true
if is_mounted; then
  set +e
  zfs unmount probe/ds 2>&1
  echo "slave-idle after kill status=$?"
  set -e
fi
mount_ds
echo "== arm 4: private mount namespace under shared root, open directory =="
unshare --mount --propagation private sh -c "exec 9</root/ds/dir; sleep 60" &
p4=$!
sleep 0.5
echo "child before: $(grep " /root/ds " "/proc/$p4/mountinfo" || echo none)"
set +e
zfs unmount probe/ds 2>&1
echo "private-open zfs unmount status=$?"
set -e
echo "child after: $(grep " /root/ds " "/proc/$p4/mountinfo" || echo none)"
echo "mounted column=$(zfs list -H -o mounted probe/ds)"
kill "$p4"
wait "$p4" 2>/dev/null || true
echo "== cleanup =="
if is_mounted; then zfs unmount probe/ds || true; fi
zfs destroy probe/ds 2>&1 || true
zpool destroy probe 2>&1 || true
echo done
```

Its output,
key lines verbatim:

```text
kernel=7.3.5-1-cachyos zfs=zfs-2.4.4-1 root_propagation=shared
== control: no holder ==
control zfs unmount status=0
== arm 1: open directory in the same mount namespace ==
cannot unmount '/root/ds': pool or dataset is busy
same-ns zfs unmount status=1
same-ns still mounted=yes
same-ns after close status=0
== arm 2: slave mount namespace under shared root, open directory ==
child before: 302 276 0:55 / /root/ds rw,relatime master:235 - zfs probe/ds rw,xattr,noacl,casesensitive
cannot unmount '/root/ds': pool or dataset is busy
slave-open zfs unmount status=1
child after: 302 276 0:55 / /root/ds rw,relatime master:235 - zfs probe/ds rw,xattr,noacl,casesensitive
mounted column=yes
slave-open after kill status=0
== arm 3: slave mount namespace under shared root, no open directory ==
slave-idle zfs unmount status=0
child after: none
mounted column=no
== arm 4: private mount namespace under shared root, open directory ==
private-open zfs unmount status=0
child after: 302 276 0:55 / /root/ds rw,relatime - zfs probe/ds rw,xattr,noacl,casesensitive
mounted column=no
== cleanup ==
done
```

### Container check of the drop-in

Inside a `--systemd=always` container with the host's unit file mounted at
`/etc/systemd/system/plocate-updatedb.service` and this drop-in mounted at
`/etc/systemd/system/plocate-updatedb.service.d/add-prunepaths.conf`:

```ini
# /etc/systemd/system/plocate-updatedb.service.d/add-prunepaths.conf (not applied)
[Service]
ExecStart=
ExecStart=/usr/bin/updatedb --config-file=/work/updatedb.conf --add-prunepaths="/home/user/Monochromatic/.claude/worktrees /home/user/Monochromatic/.claude/cli-git-trash /home/user/.cargo/build /home/user/temp" --database-root=/home/user --output=/work/out.db --require-visibility=no --debug-pruning -v
```

The systemd container started the unit (`start exit=0`,
`Result=success`,
`ExecMainStatus=0`),
`systemctl show -p ExecStart` named the drop-in's command line,
and `journalctl --unit=plocate-updatedb.service --output=cat` contained:

```text
Skipping `/home/user/.cargo/build': in prunepaths
Skipping `/home/user/Monochromatic/.claude/cli-git-trash': in prunepaths
Skipping `/home/user/Monochromatic/.claude/worktrees': in prunepaths
Skipping `/home/user/temp': in prunepaths
```

Copying `/work/out.db` to the only database path the host's AppArmor profile allows inside the container,
`/var/lib/plocate/plocate.db`,
and running `plocate -w /home/user` returned only the directory paths themselves,
not their children.
The container also showed for a `Type=oneshot` unit that a drop-in with no empty `ExecStart=` leaves both
commands in the list:
the journal printed `original` then `added`;
with `ExecStart=` it printed only `added`.

## Verified workarounds

### Ways to leave folders out

All five forms were tried in the container with the small tree.
The tradeoff of each is what `locate` stops finding and what future package updates can disturb.

- **`PRUNEPATHS` in `/etc/updatedb.conf`**:
  a whitespace-separated list inside double quotes of absolute directory paths exactly as `locate` reports them,
  with no trailing slash,
  no relative paths and no globbing.
  `var_add_values` splits on whitespace ([conf.cpp:97](https://sources.debian.org/src/plocate/1.1.25-4/conf.cpp/#L97)),
  and matching is exact directory-path equality by `dir_path_cmp`
  ([lib.cpp:41](https://sources.debian.org/src/plocate/1.1.25-4/lib.cpp/#L41),
  [lib.cpp:77](https://sources.debian.org/src/plocate/1.1.25-4/lib.cpp/#L77)).
  It leaves out the contents of each named directory anywhere in the tree,
  keeps the directory's own path in the database,
  and does not affect directories with the same basename elsewhere.
  It gives up `locate` results for files a person later puts inside those four folders.
  A path containing a space cannot be written in this quoted line,
  because the value is split on whitespace.
- **`PRUNENAMES`**:
  a whitespace-separated list of plain directory basenames.
  It skips every directory of that name at every depth
  ([updatedb.cpp:680](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L680)).
  In the harness it also skipped decoy directories under `keep/build`,
  `keep/temp`,
  `keep/worktrees` and `keep/cli-git-trash`.
  It gives up all same-named directories anywhere,
  not only the four intended ones.
- **`PRUNEFS`**:
  a whitespace-separated list of filesystem types matched against `/proc/mounts` at a mount boundary
  ([updatedb.cpp:162](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L162),
  [updatedb.cpp:725](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L725)).
  It skipped the tmpfs mount in the harness and cannot skip a folder on the same filesystem.
  Adding `zfs` would skip whole ZFS mounts,
  including unrelated datasets and the checkout,
  so it gives up far more than the four folders.
- **Command-line options**:
  `--add-prunepaths` appends to the config list
  ([conf.cpp:548](https://sources.debian.org/src/plocate/1.1.25-4/conf.cpp/#L548));
  `--prunepaths` clears and replaces the whole config list
  ([conf.cpp:514](https://sources.debian.org/src/plocate/1.1.25-4/conf.cpp/#L514));
  `--add-single-prunepath` adds one path and is the only form that handles a space
  ([conf.cpp:553](https://sources.debian.org/src/plocate/1.1.25-4/conf.cpp/#L553)).
  A bare `ExecStart=/usr/bin/updatedb` passes none of these to the nightly service,
  so options typed by hand give up the nightly effect until the unit calls them.
  `--prunepaths` also drops the default paths such as `/tmp` unless they are repeated in its value.
- **A drop-in for `plocate-updatedb.service`**:
  the drop-in in `Container check of the drop-in` adds the four paths through `--add-prunepaths`
  and worked in the systemd container.
  It gives up the package's original `ExecStart` in future updates,
  because the drop-in overrides it;
  it must include an empty `ExecStart=` line or the original command runs too,
  and `systemctl daemon-reload` is required after writing it.
  It leaves `/etc/updatedb.conf` unchanged,
  so a manual `updatedb` still scans the four folders.

### The four-folder change, applied 2026-12-24T16:05:34-05:00

The old file stands beside it as `/etc/updatedb.conf.before-the-four-folders-2026-12-24`;
putting it back undoes the change.
This line of `/etc/updatedb.conf` was replaced:

```diff
--- /etc/updatedb.conf
+++ /etc/updatedb.conf
@@
-PRUNEPATHS = "/afs /media /mnt /net /sfs /tmp /udev /var/cache /var/lib/pacman/local /var/lock /var/run /var/spool /var/tmp"
+PRUNEPATHS = "/afs /media /mnt /net /sfs /tmp /udev /var/cache /var/lib/pacman/local /var/lock /var/run /var/spool /var/tmp /home/user/Monochromatic/.claude/worktrees /home/user/Monochromatic/.claude/cli-git-trash /home/user/.cargo/build /home/user/temp"
```

This gives up `locate` results for files under those four folders.
It keeps every other folder,
needs no daemon reload,
and leaves the unit's own hardening unchanged.

Seen right after it,
with `updatedb --database-root <folder> --output <scratch file> --require-visibility no --debug-pruning`:
`/home/user/Monochromatic/.claude` took 108 ms and printed that `.claude/worktrees` is skipped,
and `/home/user/.cargo` took 6.9 seconds and printed the same of `~/.cargo/build`.
`.claude/cli-git-trash` did not exist at that moment,
and `~/temp` was not tried by itself.
The first nightly run with it is that of 2026-12-25.

## What does not work

- `PRUNEFS` cannot target these four folders:
  they are on ZFS filesystems with other wanted trees,
  and the harness showed it only acts at mount boundaries.
- `PRUNENAMES` cannot target only the intended directories:
  all four basenames also occur elsewhere,
  and the harness showed those decoys skipped too.
- A trailing slash,
  a relative path,
  or a trailing `*` in `PRUNEPATHS` matches nothing;
  the harness showed the children remain in the database.
- A path with a space cannot be written in a `PRUNEPATHS` value in `updatedb.conf`;
  the whitespace split breaks it.
  Use `--add-single-prunepath` or a unit drop-in for such a path.
- `PRUNEPATHS` does not prevent the parent from opening the pruned directory once,
  and does not remove the directory's own path from the database;
  the harness trace and verbose output showed both.
- Starting the unit or stopping it to test its namespace was forbidden by the brief,
  and changing `/etc/updatedb.conf` was forbidden;
  the page records the container and guest substitutes instead.

## Upstream filing decision

Nothing to file.

1.  Is it upstream's fault:
    no.
    The manual says `updatedb` reuses old data and can be configured with `PRUNEPATHS`,
    `PRUNENAMES` and `PRUNEFS`;
    the source does first ([updatedb.cpp:587](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.cpp/#L587)),
    and the hours belong to this machine's directory layout and the configuration that scans it.
    Keeping directories open is a consequence of the documented walk and reuse design,
    not a defect for this report.
2.  Can upstream fix it:
    not applicable,
    since there is no defect to fix for the worktree walk or the four folders.
3.  Is upstream supporting the use case:
    yes;
    the manual documents the pruning variables and their exact-path string matching
    ([updatedb.conf(5)](https://sources.debian.org/src/plocate/1.1.25-4/updatedb.conf.5.in/)).
4.  Would the repository welcome a contribution:
    not applicable,
    since nothing is proposed.
5.  Will upstream fix it:
    nothing to fix for this report's behavior.
6.  A minimal prototype:
    the change this machine needs is the `PRUNEPATHS` line under "The four-folder change",
    applied on 2026-12-24.

No issue is drafted or recommended.
The duplicate search ran on 2026-12-24 with `gh search issues "plocate updatedb worktree prune" --limit 10`,
`gh search issues "plocate updatedb PRUNEPATHS" --limit 10` and `gh search prs "plocate updatedb" --limit 10`:
the first two returned no results,
and the pull-request search returned only third-party configuration pull requests in `omacom/omarchy`,
not upstream `plocate` code.
that search listed only forks and mirrors,
not an official plocate repository,
and the upstream git host was unreachable over IPv4;
no upstream issue or work-in-progress branch was found to link or comment on.
`.out-of-scope/` holds no `plocate` entry (its files are listed in the repository;
none names plocate).
**Nothing to file** for this behavior:
the program does what its manuals say about the walk,
reuse and pruning,
the four-folder change is configuration,
and filing would be the poster's own decision,
because it puts that account before strangers and any trust or blocklist system the project uses.
