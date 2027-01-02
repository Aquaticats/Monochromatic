# The job user on a disk that ignores ownership

**Unapproved and non-final**,
written by Claude on 2027-01-02.
Who decided,
did and checked:
the owner asked for this trial in the task for branch `docs/planning-the-job-user-on-a-disk-that-ignores-ownership`;
Claude ran it on one fresh virtual Mac and wrote this page;
no owner acceptance or edit was given.
What is open:
the questions under "Questions this way leaves open" and "What was not checked".
Related:
[the macOS user for jobs and how it is made](the-macos-user-for-jobs-and-how-it-is-made.md).

## Versions, masking and clock

- The Mac host ran macOS 27.2.1 build 26B131 on arm64,
  with 8 processors and 16 GiB (`sysctl -n hw.ncpu hw.memsize` printed `8` and `17179869184`).
  Before the trial `df -h /Volumes/MacData` printed `/dev/disk5s1 3.6Ti 359Gi 3.3Ti 10% /Volumes/MacData`,
  and `vm_stat` showed 181261 free,
  257980 inactive and 187237 speculative pages of 16384 bytes.
- The guest was macOS 27.3.1 build 26C91 on arm64,
  4 vCPUs and 3 GiB (`sysctl -n hw.ncpu hw.memsize` printed `4` and `3221225472`).
  It was made with `mvm` 0.0.495 from this worktree,
  `mvm --backend utm create --image macos --vcpus 4 --memory 3 --delete-after 50m`,
  with deadline 2027-01-02T04:49:23Z.
- Node in the guest was v26.15.1 from `https://nodejs.org/dist/v26.15.1/node-v26.15.1-darwin-arm64.tar.gz`.
  The checkout ran Node v26.15.1 and `gh` 2.108.0 (2026-12-16).
- GitHub's runner was `actions-runner-osx-arm64-2.339.1.tar.gz`,
  87,173,018 bytes,
  whose `shasum -a 256` in the guest matched the release asset digest
  `7858ee3f0b31047857e4d2a5ab1858ac57dc585152033cc3c806434376826962`.
- The private trial repository was `<owner>/mac-job-ways-trial`,
  workflow `job-on-a-mac` at commit `92797fdab9ad82e1daffc7582404d7cd96a2f22c`.
- Masking:
  the Mac host name and account,
  the GitHub owner name and every registration or just-in-time token are replaced here by `<the Mac>`,
  `<owner>` or omitted.
- Times are from the system clock in UTC.
  The guest was created at 2027-01-02T03:59:40Z,
  the trial started at 2027-01-02T04:00:17Z,
  the machine was destroyed at 2027-01-02T04:10:49Z,
  and `mvm --backend utm list` answered `no VMs found` at 2027-01-02T04:12:02Z.

## Trial on a disk that ignores ownership, 2027-01-02T04:00:17Z

### 1. An APFS disk image with owners off at `/Volumes/MacData`

Inside the guest as the first user,
the disk image was made and attached:

```sh
# in the guest, as the first user
mkdir -p /Volumes/MacData
hdiutil create -volname MacData -size 8g -fs APFS -type SPARSE /Users/mvm/MacData
hdiutil attach -owners off -mountpoint /Volumes/MacData /Users/mvm/MacData.sparseimage
diskutil info /Volumes/MacData
```

The output was:

```text
mkdir: /Volumes/MacData: Permission denied
created: /Users/mvm/MacData.sparseimage
/dev/disk4          	GUID_partition_scheme          	
/dev/disk4s1        	EFI                            	
/dev/disk4s2        	Apple_APFS                     	
/dev/disk5          	EF57347C-0000-11AA-AA11-0030654	
/dev/disk5s1        	41504653-0000-11AA-AA11-0030654	/Volumes/MacData
   Device Identifier:         disk5s1
   Volume Name:               MacData
   Mount Point:               /Volumes/MacData
   File System Personality:   APFS
   Name (User Visible):       APFS
   Owners:                    Disabled
   Disk Size:                 8.4 GB (8380178432 Bytes)
   Container Total Space:     8.4 GB (8380178432 Bytes)
   Container Free Space:      8.4 GB (8353767424 Bytes)
   Encrypted:                 No
```

`hdiutil` also warned that its `create` and `attach` forms are deprecated
in favour of `diskutil image create` and `diskutil image attach`.
The image was APFS and `diskutil info /Volumes/MacData` reported `Owners: Disabled`.
The failed `mkdir` did not stop the mount:
`hdiutil attach` created `/Volumes/MacData`.

That the disk ignores ownership was then measured on a file of mode 600:

```sh
# in the guest, as root
printf secret-from-mvm > /Volumes/MacData/owners-test.txt
chown 501:20 /Volumes/MacData/owners-test.txt
chmod 600 /Volumes/MacData/owners-test.txt
ls -ln /Volumes/MacData/owners-test.txt
stat -f "%Su %Sg %Sp %N" /Volumes/MacData/owners-test.txt
sudo -u mvm cat /Volumes/MacData/owners-test.txt
sudo -u _www cat /Volumes/MacData/owners-test.txt
printf secret-internal > /Users/mvm/internal-secret.txt
chown mvm:staff /Users/mvm/internal-secret.txt
chmod 600 /Users/mvm/internal-secret.txt
ls -ln /Users/mvm/internal-secret.txt
sudo -u _www cat /Users/mvm/internal-secret.txt
```

The output was:

```text
-rw-------  1 99  99  15 Jan  1 20:00 /Volumes/MacData/owners-test.txt
_unknown _unknown -rw------- /Volumes/MacData/owners-test.txt
secret-from-mvm
secret-from-mvm
-rw-------  1 501  20  15 Jan  1 20:00 /Users/mvm/internal-secret.txt
cat: /Users/mvm/internal-secret.txt: Permission denied
```

So on `/Volumes/MacData` the other user `_www` read the 15-byte file of mode 600,
while on the internal disk the same attempt gave `Permission denied`.
The first user was uid 501 and group 20 (`mvm:staff`).

### 2. Creating the user with the script as it is

The scripts were copied from this worktree without a change,
and the script was run as root:

```sh
# in the guest, as root
node /Users/mvm/trial/scripts/create-macos-job-user.ts ghjob
```

It exited 0 and printed:

```text
step: create group ghjob with GID 600
step: create user ghjob with home /Volumes/MacData/job-users/ghjob/home and work folder /Volumes/MacData/job-users/ghjob/work
step: ensure ghjob is not in staff
step: create home, work and key folders under /Volumes/MacData/job-users/ghjob
step: generate SSH key /Volumes/MacData/job-users/ghjob/ssh/id_ed25519
step: install SSH public key in /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
step: write sandbox profile /Volumes/MacData/job-users/ghjob/job-user.sb
step: allow SSH sign-in through com.apple.access_ssh for ghjob
step: write creation marker /var/db/macos-job-users/ghjob.json
```

The script went through on the disk that ignores ownership.
It created the same group,
user,
folders,
key,
profile and marker as reported in [the user page](the-macos-user-for-jobs-and-how-it-is-made.md).
The marker stayed on the internal disk:

```sh
# in the guest, as root
ls -ln /var/db/macos-job-users/ghjob.json
stat -f "%u:%g %Su:%Sg %Sp %N" /var/db/macos-job-users/ghjob.json
```

```text
-rw-------  1 0   0   115 Jan  1 20:01 /var/db/macos-job-users/ghjob.json
0:0 root:wheel -rw------- /var/db/macos-job-users/ghjob.json
```

The modes on `/Volumes/MacData` matched what the script asked for,
but each caller saw the files as owned by itself.
As root:

```sh
# in the guest, as root
id
ls -lnd /Volumes/MacData/job-users/ghjob /Volumes/MacData/job-users/ghjob/home /Volumes/MacData/job-users/ghjob/work /Volumes/MacData/job-users/ghjob/ssh /Volumes/MacData/job-users/ghjob/home/.ssh
ls -ln /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 /Volumes/MacData/job-users/ghjob/ssh/id_ed25519.pub /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys /Volumes/MacData/job-users/ghjob/job-user.sb
for p in /Volumes/MacData/job-users/ghjob /Volumes/MacData/job-users/ghjob/home /Volumes/MacData/job-users/ghjob/ssh /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys; do stat -f "%u:%g %Su:%Sg %Sp %N" "$p"; done
```

```text
uid=0(root) gid=0(wheel)
drwxr-xr-x  6 99  99  192 Jan  1 20:01 /Volumes/MacData/job-users/ghjob
drwx------  3 99  99   96 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home
drwx------  3 99  99   96 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home/.ssh
drwx------  4 99  99  128 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/ssh
drwx------  2 99  99   64 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/work
-rw-------  1 99  99   87 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
-rw-r--r--  1 99  99  923 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/job-user.sb
-rw-------  1 99  99  387 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/ssh/id_ed25519
-rw-r--r--  1 99  99   87 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/ssh/id_ed25519.pub
99:99 _unknown:_unknown drwxr-xr-x /Volumes/MacData/job-users/ghjob
99:99 _unknown:_unknown drwx------ /Volumes/MacData/job-users/ghjob/home
99:99 _unknown:_unknown drwx------ /Volumes/MacData/job-users/ghjob/ssh
99:99 _unknown:_unknown -rw------- /Volumes/MacData/job-users/ghjob/ssh/id_ed25519
99:99 _unknown:_unknown -rw------- /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
```

As the job user:

```sh
# in the guest, as root running the job user
sudo -u ghjob id
sudo -u ghjob ls -lnd /Volumes/MacData/job-users/ghjob /Volumes/MacData/job-users/ghjob/home /Volumes/MacData/job-users/ghjob/ssh /Volumes/MacData/job-users/ghjob/home/.ssh
sudo -u ghjob ls -ln /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
for p in /Volumes/MacData/job-users/ghjob /Volumes/MacData/job-users/ghjob/home /Volumes/MacData/job-users/ghjob/ssh /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys; do sudo -u ghjob stat -f "%u:%g %Su:%Sg %Sp %N" "$p"; done
sudo -u ghjob sh -c 'wc -c < /Volumes/MacData/job-users/ghjob/ssh/id_ed25519'
```

```text
uid=502(ghjob) gid=600(ghjob) groups=600(ghjob),12(everyone),61(localaccounts),399(com.apple.access_ssh),100(_lpoperator),701(com.apple.sharepoint.group.1)
drwxr-xr-x  6 502  600  192 Jan  1 20:01 /Volumes/MacData/job-users/ghjob
drwx------  3 502  600   96 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home
drwx------  3 502  600   96 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home/.ssh
drwx------  4 502  600  128 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/ssh
-rw-------  1 502  600   87 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
-rw-------  1 502  600  387 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/ssh/id_ed25519
502:600 ghjob:ghjob drwxr-xr-x /Volumes/MacData/job-users/ghjob
502:600 ghjob:ghjob drwx------ /Volumes/MacData/job-users/ghjob/home
502:600 ghjob:ghjob drwx------ /Volumes/MacData/job-users/ghjob/ssh
502:600 ghjob:ghjob -rw------- /Volumes/MacData/job-users/ghjob/ssh/id_ed25519
502:600 ghjob:ghjob -rw------- /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
     387
```

As the first user:

```sh
# in the guest, as root running the first user
sudo -u mvm id
sudo -u mvm ls -lnd /Volumes/MacData/job-users/ghjob /Volumes/MacData/job-users/ghjob/home /Volumes/MacData/job-users/ghjob/ssh /Volumes/MacData/job-users/ghjob/home/.ssh
sudo -u mvm ls -ln /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
for p in /Volumes/MacData/job-users/ghjob /Volumes/MacData/job-users/ghjob/home /Volumes/MacData/job-users/ghjob/ssh /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys; do sudo -u mvm stat -f "%u:%g %Su:%Sg %Sp %N" "$p"; done
sudo -u mvm sh -c 'wc -c < /Volumes/MacData/job-users/ghjob/ssh/id_ed25519'
sudo -u mvm sh -c 'wc -c < /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys'
```

```text
uid=501(mvm) gid=20(staff)
drwxr-xr-x  6 501  20  192 Jan  1 20:01 /Volumes/MacData/job-users/ghjob
drwx------  3 501  20   96 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home
drwx------  3 501  20   96 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home/.ssh
drwx------  4 501  20  128 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/ssh
-rw-------  1 501  20   87 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
-rw-------  1 501  20  387 Jan  1 20:01 /Volumes/MacData/job-users/ghjob/ssh/id_ed25519
501:20 mvm:staff drwxr-xr-x /Volumes/MacData/job-users/ghjob
501:20 mvm:staff drwx------ /Volumes/MacData/job-users/ghjob/home
501:20 mvm:staff drwx------ /Volumes/MacData/job-users/ghjob/ssh
501:20 mvm:staff -rw------- /Volumes/MacData/job-users/ghjob/ssh/id_ed25519
501:20 mvm:staff -rw------- /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
     387
      87
```

So `ls -ln` and `stat` showed each caller as the owner,
root saw `99:99 _unknown:_unknown`,
and the first user could read the 387-byte private key and the 87-byte `authorized_keys`.
The script's `chown` and `chmod` calls exited 0 and changed nothing in ownership.

### 3. Signing in by key as the job user inside the guest

The job user signed in to the guest's own SSH port with its key:

```sh
# in the guest, as root starting the job user
cd /tmp
sudo -u ghjob ssh -i /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 \
  -o IdentitiesOnly=yes -o BatchMode=yes -o StrictHostKeyChecking=no \
  -o UserKnownHostsFile=/dev/null -o ConnectTimeout=10 \
  ghjob@127.0.0.1 'id; echo HOME=$HOME; pwd'
```

```text
Warning: Permanently added '127.0.0.1' (ED25519) to the list of known hosts.
uid=502(ghjob) gid=600(ghjob) groups=600(ghjob),12(everyone),61(localaccounts),399(com.apple.access_ssh),100(_lpoperator),701(com.apple.sharepoint.group.1)
HOME=/Volumes/MacData/job-users/ghjob/home
/Volumes/MacData/job-users/ghjob/home
```

The exit status was 0.
`sshd -T` printed `StrictModes yes`,
and verbose `ssh` printed:

```text
debug1: Offering public key: /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 ED25519 SHA256:6rhPWkFQl5OOr8N+C+IZH603u5rrFGIDcWNWielF3Uw explicit
debug1: Server accepts key: /Volumes/MacData/job-users/ghjob/ssh/id_ed25519 ED25519 SHA256:6rhPWkFQl5OOr8N+C+IZH603u5rrFGIDcWNWielF3Uw explicit
Authenticated to 127.0.0.1 ([127.0.0.1]:22) using "publickey".
```

So `sshd` did not refuse the `authorized_keys` on this disk,
even with `StrictModes yes`.
`log show --last 90s --style compact` filtered for public key,
authorized keys,
ownership,
strictness,
refusal and acceptance lines printed only `sshd` network library errors
such as `sshd-session ... si_destination_compare send failed: Invalid argument`;
no ownership or `StrictModes` refusal appeared.
Because it did not refuse,
the fallback with a home folder on the internal disk holding only `.ssh` was not tried.
`sshd` was not changed.

### 4. Under the sandbox profile, started as the runner command does

The profile was the one the script wrote:

```text
(version 1)
(allow default)
(deny file-read* (subpath "/Volumes/MacData"))
(deny file-write* (subpath "/Volumes/MacData"))
(allow file-read* (literal "/Volumes/MacData"))
(allow file-read* (literal "/Volumes/MacData/job-users"))
(allow file-read* (subpath "/Volumes/MacData/job-users/ghjob"))
(allow file-write* (subpath "/Volumes/MacData/job-users/ghjob"))
(deny file-write* (subpath "/Volumes/MacData/job-users/ghjob/home/.ssh"))
(deny file-read* (subpath "/Volumes/MacData/job-users/ghjob/ssh"))
(deny process-exec (literal "/usr/bin/crontab") (literal "/usr/bin/at") (literal "/bin/launchctl") (literal "/usr/bin/open") (literal "/usr/bin/osascript"))
(deny job-creation)
(deny appleevent-send)
(deny mach-lookup (global-name "com.apple.coreservices.launchservicesd") (global-name-regex #"^com\.apple\.lsd\.") (global-name-regex #"^com\.apple\.coreservices\.launch"))
(deny network-outbound (remote ip "localhost:22"))
```

A probe script in `/Volumes/MacData/job-users/ghjob/work/runner-one/run.sh`
was started the way `macosJobUserRunnerCommand` starts a runner:

```sh
# in the guest, as the job user
cd '/Volumes/MacData/job-users/ghjob/work/runner-one' && /usr/bin/sandbox-exec -f '/Volumes/MacData/job-users/ghjob/job-user.sb' ./run.sh
```

The other file on the big disk was `/Volumes/MacData/other-folder/secret.txt`,
mode 600 and 19 bytes,
which root saw as `99:99 _unknown:_unknown`.
The probe printed:

```text
uid=502 cwd=/Volumes/MacData/job-users/ghjob/work/runner-one
other-read exit=1 output=cat: /Volumes/MacData/other-folder/secret.txt: Operation not permitted
other-list-dir exit=1 output=ls: /Volumes/MacData/other-folder: Operation not permitted
other-write-file exit=1 output=sh: /Volumes/MacData/other-folder/wrote-by-job.txt: Operation not permitted
other-write-existing exit=1 output=sh: /Volumes/MacData/other-folder/secret.txt: Operation not permitted
key-read exit=1 output=cat: /Volumes/MacData/job-users/ghjob/ssh/id_ed25519: Operation not permitted
key-list exit=1 output=ls: /Volumes/MacData/job-users/ghjob/ssh: Operation not permitted
key-write-new exit=0 output=
key-write-new-list exit=1 output=ls: /Volumes/MacData/job-users/ghjob/ssh: Operation not permitted
key-remove-new exit=1 output=rm: /Volumes/MacData/job-users/ghjob/ssh/wrote-by-job.txt: Operation not permitted
authkeys-read exit=0 output=      87
authkeys-write exit=1 output=sh: /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys: Operation not permitted
home-write-new exit=0 output=
home-list exit=0 output=wrote-by-job.txt
sandbox-exit=0
```

After the probe,
as root,
`/Volumes/MacData/job-users/ghjob/ssh` held the 1-byte `wrote-by-job.txt` beside the key,
so `key-write-new` had created it.
A second probe wrote into an existing file in the key folder through the same profile:

```sh
# in the guest, as root
printf 'before\n' > /Volumes/MacData/job-users/ghjob/ssh/test-existing.txt
chmod 600 /Volumes/MacData/job-users/ghjob/ssh/test-existing.txt
sudo -u ghjob sh -c "cd '/Volumes/MacData/job-users/ghjob/work/runner-one' && /usr/bin/sandbox-exec -f '/Volumes/MacData/job-users/ghjob/job-user.sb' /bin/sh -c 'printf after > /Volumes/MacData/job-users/ghjob/ssh/test-existing.txt'"
cat /Volumes/MacData/job-users/ghjob/ssh/test-existing.txt
```

```text
overwrite-exit=0
after
```

An append to another existing 600 file in the key folder,
`test-pub-copy`,
exited 0 and changed its last bytes to `after`.
Without the profile the same job user read the other folder's secret:

```sh
# in the guest, as root starting the job user
sudo -u ghjob sh -c 'cat /Volumes/MacData/other-folder/secret.txt; wc -c < /Volumes/MacData/job-users/ghjob/ssh/id_ed25519'
```

```text
secret-on-big-disk
     387
```

So on this disk ownership and modes protected nothing:
without the profile the job user read the other folder's file and its own key,
and under the profile it could still create and overwrite files in its key folder,
while the profile refused reading the key folder,
reading or writing the other folder,
writing `authorized_keys`,
and removing the file it had created in the key folder.
The profile's read denial on the key folder was the only lock on the private key there,
and it did not deny writes to that folder.

### 5. One whole job under the profile

A just-in-time one-job runner was configured in the trial repository's commit
`92797fdab9ad82e1daffc7582404d7cd96a2f22c`,
unpacked at `/Volumes/MacData/job-users/ghjob/work/runner-two`,
and started as the job user over SSH under the same sandbox profile:

```sh
# in the guest, as the job user over SSH
cd "/Volumes/MacData/job-users/ghjob/work/runner-two"
nohup /usr/bin/sandbox-exec -f "/Volumes/MacData/job-users/ghjob/job-user.sb" \
  ./run.sh --jitconfig "$(cat jitconfig)" > runner.log 2>&1 < /dev/null &
```

The runner log printed:

```text
√ Connected to GitHub

Current runner version: '2.339.1'
2027-01-02 04:09:15Z: Listening for Jobs
2027-01-02 04:09:34Z: Running job: job
2027-01-02 04:10:03Z: Job job completed with result: Succeeded
√ Removed .credentials
√ Removed .runner
Runner listener exit with 0 return code, stop the service, no retry needed.
Exiting runner...
```

The workflow run `53246289510` was created at 2027-01-02T04:09:30Z,
its job ran from 2027-01-02T04:09:33Z to 2027-01-02T04:10:03Z,
and its conclusion was `success`.
The steps were read in the log,
not only their colours:

- `what the job sees` printed:
  `macOS 27.3.1`,
  `26C91`,
  `arm64`,
  `launchctl-managername /Volumes/MacData/job-users/ghjob/work/runner-two/_work/_temp/...sh: line 4: /bin/launchctl: Operation not permitted`,
  `uid-matches-ssh-user yes`,
  `user-name-length 5, home-entries 2, volumes 2, ssh-entry-count 1`,
  `home-kinds dirs 1, files 1, symlinks 0, hidden 1`,
  `home-path-component-count 5, workspace-basename mac-job-ways-trial, runner-temp-basename _temp`,
  `4`,
  `3221225472`,
  `seed absent`,
  `seed not readable`,
  `trial-folder-previous-marker absent`,
  and `trial-folder not writable`.
- `cache` restored `kept-macOS-ARM64` of 300 bytes,
  and `cache hit or first fill` printed `cache-when-present Fri Jan  1 12:42:46 PST 2027`.
- `compiler` failed in its log while its step conclusion was `success`
  because the workflow gives it `continue-on-error`.
  The log printed `xcode-select: error: Unable to get active developer directory`,
  `xcrun-sdk-version-exit 1`,
  `compile-exit 1`,
  `xcodebuild-exit 1`,
  and `xcode-select: error: No developer tools were found and no install could be requested (possibly because there is no active GUI session)`.
- `disk image` succeeded in its log and its step conclusion was `success`:
  `hdiutil create -volname trial -srcfolder image -ov trial.dmg` printed
  `created: /Volumes/MacData/job-users/ghjob/work/runner-two/_work/mac-job-ways-trial/mac-job-ways-trial/trial.dmg`,
  and `ls -l trial.dmg` printed `-rw-r--r--@ 1 ghjob ghjob 17009 Jan  1 20:09 trial.dmg`.
  The step ran from 2027-01-02T04:09:41.65Z to 2027-01-02T04:09:57.82Z.
- `hand the file in` uploaded `trial-diskowners1-1.zip` of 5,549 bytes,
  artifact ID `18443773848`.

After the job `gh api repos/<owner>/mac-job-ways-trial/actions/runners` answered `{"runners":[],"total_count":0}`,
and no runner process remained.
The job user still had system processes of its own after the job,
such as `distnoted`,
`cfprefsd`,
`trustd`,
`mdbulkimport`,
`pkd`,
`lsd`,
`secd` and `containermanagerd`;
no runner process was among them.
Destroying the trial machine took 24 s,
from 2027-01-02T04:10:49Z to 2027-01-02T04:11:17Z,
and `mvm --backend utm list` answered `no VMs found` afterwards.

### What GitHub documents beside what happened

- GitHub documents ephemeral runners in
  [Ephemeral runners for autoscaling](https://docs.github.com/en/actions/reference/runners/self-hosted-runners#ephemeral-runners-for-autoscaling):
  "With ephemeral runners,
  this can be guaranteed because GitHub only assigns one job to a runner."
  Beside that,
  our just-in-time runner took one job,
  printed `Removed .credentials` and `Removed .runner`,
  and the repository's runner list answered `total_count: 0`.
- GitHub documents `continue-on-error` for a step in
  [workflow syntax for GitHub Actions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_idstepscontinue-on-error):
  "Prevents a job from failing when a step fails.
  Set to true to allow a job to pass when this step fails."
  Beside that,
  the `compiler` step had conclusion `success` while its log held `compile-exit 1` and `xcodebuild-exit 1`,
  and the `disk image` step had conclusion `success` while its log held the created 17,009-byte `trial.dmg`.

## Questions this way leaves open

- Does the real Mac's `/Volumes/MacData` owned by its existing users behave the same as this 8.4 GB APFS image?
  This trial used only a guest disk image with `Owners: Disabled`.
- Why did `sshd` accept the job user's key on this disk with `StrictModes yes`?
  Only the acceptance was measured;
  `sshd`'s ownership check was not traced,
  and the fallback with a home folder on the internal disk was therefore not tried.
- Can a job replace `ssh/id_ed25519` itself under the profile?
  Writing a new file and overwriting an existing test file in that folder were allowed,
  but overwriting the key itself was not tried.
- Does `remove-macos-job-user.ts` remove the user and folder on a disk that ignores ownership?
  It was not run in this trial.
- Does a real Mac with more than one job user keep the same behaviour when two users' folders stand side by side?
  Only one job user was made.

## What was not checked

- Nothing on the real Mac's settings or its users was changed;
  no `sudo` was used there and no dialog was answered.
- The scripts `create-macos-job-user.ts`,
  `remove-macos-job-user.ts` and the files beside them were not changed.
- The removal script was not run on this disk.
- The fallback with a home folder on the internal disk holding only `.ssh`,
  with the work folder on the big disk,
  was not tried because `sshd` did not refuse the key.
- The compiler could not build in the guest,
  so compilation under the profile was not checked;
  only the workflow's failing compiler step log was read.
- The key file itself was not overwritten or removed under the profile.
