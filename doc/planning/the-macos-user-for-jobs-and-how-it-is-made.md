# The macOS user for jobs and how it is made

**Unapproved and non-final**,
written by Claude on 2027-01-02,
restructured by Claude on 2027-01-02,
and extended by Claude on 2027-01-02 with the one setup script and its trial.
Who decided and checked what:
Claude wrote the scripts and ran the trials on one fresh virtual Mac each;
no setting of the real Mac was changed,
no user was created there and no `sudo` was used there.
The decision is
[jobs on the Mac run as a macOS user of their own](../decision/jobs-on-the-mac-run-as-a-macos-user-of-their-own.md).
The move of the profile and key pair to the internal disk was made by Claude on 2027-01-02
and checked by the unit tests below and by the last trial below on a virtual Mac;
no owner acceptance was given.

## What is made

`package/mvm/cli/src/backend/hosts/create-macos-job-user.ts` runs on the Mac as root,
`sudo node create-macos-job-user.ts <name> [root]`,
with Node and the files it imports from its folder beside it,
and makes a hidden macOS user GitHub jobs run as:

- a group of its own with the first free group id at or above 600
  (`make-macos-job-user-account.ts`);
- a hidden user outside `staff` and `admin`,
  with a random password made in the script and handed to `sysadminctl` only on standard input,
  and membership of `com.apple.access_ssh` when that group exists;
- its home and work folders below `/Volumes/MacData/job-users/<name>` by default,
  the base folder mode 755,
  home and work mode 700 (`make-macos-job-user-folders.ts`);
- an internal folder `/var/db/macos-job-users/<name>` below the marker folder,
  mode 711 owned by root,
  so the administrator and the job user can pass through to what they need without listing it;
- an ed25519 SSH key pair in `<internal folder>/ssh` mode 700 owned by the administrator,
  the private key mode 600 owned by the administrator,
  and its public key in the account's `authorized_keys` at
  `<base>/home/.ssh/authorized_keys` mode 600 owned by the job user;
- a small sandbox profile at `<internal folder>/job-user.sb` mode 644 owned by root
  and readable by all (`macos-job-user-sandbox-profile.ts`);
- a marker folder `/var/db/macos-job-users` mode 711 owned by root,
  with a creation marker `/var/db/macos-job-users/<name>.json` mode 600 holding the name,
  user id,
  group id,
  root and base folder (`macos-job-user-marker.ts`).

The profile and the key pair lie on the internal disk because the big disk
ignores file ownership (`chown` and `chmod` protect nothing there),
while the internal disk enforces it.
The profile's containing folders and the profile are owned by root,
and the key folder and private key are owned by the administrator only.
The home folder and `authorized_keys` stay on the big disk because `sshd`
looks for `authorized_keys` in the account's home folder.

A name is a lower-case letter then lower-case letters or digits,
at most 31 characters.
A fresh user or group record is awaited for 30 s at most,
read every 500 ms (`macos-job-user-directory-record.ts`).
A fresh user's membership of `staff` is checked up to 10 times,
1 s apart.
A create refuses a folder `<root>/<name>` that already stands without a creation marker before it makes anything,
and names the folder (`create-macos-job-user.ts`).
When the 30 s wait for a fresh record runs out,
the error names the user or group and the bound,
the account's take-back deletes the user and group it made,
and a repeat create can then make the account.
A second create changes nothing and prints `already exists` for each thing it found.
A failed step takes back the marker,
the SSH group membership,
the base folder,
the internal folder with the profile and key pair,
the user and the group,
and a create refused for a leftover user or group names the commands that clear it.
A marker is only complete when both the base folder and the internal folder stand.

Unit tests over these paths:
`package/mvm/cli/src/backend/hosts/create-macos-job-user.unit.test.ts`.
What rests on the trial machine rather than on those tests is in the last section.

## How the one setup script works

`package/mvm/cli/src/backend/hosts/set-up-macos-job-user.ts` runs once as root,
`sudo <node> set-up-macos-job-user.ts <name>`,
with the files it imports from its folder beside it.
It stages the Node it was started with,
the scripts that remove the user,
and one command under `/var/db/macos-job-users/.tools` with root ownership and modes `700` and `600`,
replaces an earlier attempt's tools and command only after the user passes the checks,
and puts the earlier files back when a step fails.
It calls `createMacosJobUser`,
then checks the user,
group,
folders and their modes,
profile,
key and authorized keys,
and marker,
logs one `ok:` or `missing:` line for each,
and exits nonzero when any is missing.
A failed check or install takes back the user,
group,
folders,
marker,
tools and staging it made.

The installed command `/var/db/macos-job-users/remove-the-job-user` runs
`/var/db/macos-job-users/.tools/node` with
`/var/db/macos-job-users/.tools/remove-the-job-user.ts`,
which calls `removeMacosJobUser`,
removes the tools,
the command,
the marker folder when empty and the job users' root folder when empty,
then checks that the user,
group,
folders,
marker,
tools,
command and both folders are gone.
It prints `left: <part>` for anything remaining and exits nonzero,
or prints `nothing is left` after checking all of them.

The unit tests beside the fake Mac in
`package/mvm/cli/src/backend/hosts/create-macos-job-user.unit.test.ts`
cover the start through a link,
the takeover of tools of an earlier attempt,
a create that fails in the middle,
a failed create that restores the earlier tools,
a check that finds a missing user,
the remove command,
and its report of what is left.

## How a job is locked in

`macosJobUserRunnerCommand` in `package/mvm/cli/src/backend/hosts/macos-job-runner-command.ts`
builds the shell line that starts one runner under the profile,
from inside its runner folder:

```sh
# file: package/mvm/cli/src/backend/hosts/macos-job-runner-command.ts
cd '<runner folder>' && /usr/bin/sandbox-exec -f '/var/db/macos-job-users/<name>/job-user.sb' ./run.sh
```

Each path is quoted as one shell word by `posixQuote` from `package/mvm/cli/src/backend/hosts/host-files.ts`.
Every process a job starts inherits the profile.

`jobUserSandboxProfile` builds the profile.
It keeps the default policy,
denies reads and writes under `/Volumes/MacData`,
disallows hard links everywhere,
allows read of each ancestor folder of the job user's folder on that disk,
allows read below `<base>`,
allows write below `<base>/home` and below `<base>/work` only,
allows hard links below `<base>/home` and `<base>/work`,
and then adds these refusals in this order:

- remove or rename `<base>/home` and `<base>/work` themselves
  (`file-write-unlink` and `file-write-create`,
  `literal`),
  after the write allowances,
  so a job cannot move one aside,
  change it,
  and put it back;
- write below `<base>/home/.ssh`
  and hard links below it,
  so a job cannot change its authorized keys
  or give them another name in its writable folders;
- read below `<internal folder>/ssh`,
  so a job cannot read the private key;
- write below `<internal folder>`,
  so a job cannot change its profile or key folder;
- starting `/usr/bin/crontab`,
  `/usr/bin/at`,
  `/bin/launchctl`,
  `/usr/bin/open` or `/usr/bin/osascript`;
- creating a job (`(deny job-creation)`) and sending Apple events (`(deny appleevent-send)`);
- looking up LaunchServices (`com.apple.coreservices.launchservicesd`,
  names matching `^com\.apple\.lsd\.` and names matching `^com\.apple\.coreservices\.launch`);
- connecting out to this computer on port 22.

The hard-link rule exists because a job could make a hard link in `work` to
`authorized_keys` or to a file in `/Volumes/MacData/other-folder` and then write
through the link,
since Seatbelt judges a hard link by both names and `file-link`
is not part of `file-write*`.
The ancestor read allowance exists because tools that resolve their own path walk the folders above it;
the earlier profile without it stopped `hdiutil create`,
`hdiutil attach`,
`codesign` and the runner.
The base folder stays mode 755 so the job user can list names under it,
while the internal folder is mode 711 and the key folder there stays mode 700.

## How one job ends

A job runs in its own folder below the job user's work folder,
for example `<base>/work/runner-one`.
`endMacosJobAndRemoveFolder` in `package/mvm/cli/src/backend/hosts/one-macos-job-folder.ts`
reads the process table with `ps -axo pid=,ppid=,uid=` and open files with
`lsof -a -u <uid> -Fn` (`one-macos-jobs-processes.ts`),
both through the command runner (`run-a-macos-job-user-command.ts`).

A process belongs to the job when it is a process of the job user whose working folder or an open file lies at or below the job's folder,
or when it descends from such a process.
Another job of the user stands when a process outside that set has its working folder or an open file at or below the parent job folder,
the folder holding the job folders.
Then:

- when another job stands,
  the job's process numbers are sent `kill -TERM`,
  the process table is read until none of them stands or `PROCESS_END_TIMEOUT_MS` (10 s) passes,
  each one still standing is sent `kill -KILL`,
  the process table is read again for up to the same bound,
  a process still standing fails the step naming its process numbers,
  and only then is the job's folder removed,
  so the sibling job keeps running;
- when no other job stands,
  `endMacosJobUserProcesses` in
  `package/mvm/cli/src/backend/hosts/end-macos-job-user-processes.ts` runs `pkill -U <uid>`,
  which also reaches daemons and processes that left their session,
  reads the process table for up to `PROCESS_END_TIMEOUT_MS` (10 s) until none of the user's processes stands,
  runs `pkill -KILL -U <uid>` when one does,
  reads again for up to the same bound,
  fails naming any process still standing,
  and only then is the job's folder removed.
The wait reads the process table every `PROCESS_END_POLL_MS` (200 ms);
both bounds are arguments of both functions with those defaults.

The unit tests and the last trial below have checked this.

## How everything is removed

`package/mvm/cli/src/backend/hosts/remove-macos-job-user.ts` runs as root,
`sudo node remove-macos-job-user.ts <name>`,
with Node and the files it imports from its folder beside it,
and removes the user,
its group,
its internal folder with the profile and key folder,
its home and work folder and its creation marker,
and nothing else.
It refuses a name with no creation marker,
and a marker whose name or user id does not match the user record.
When it does remove the user it:

- ends every process of the job user with the bounded ask,
  wait and forced kill above before touching the user record;
- removes the user from `com.apple.access_ssh` when it is a member;
- deletes the user record with `sysadminctl -deleteUser`,
  the group record with `dseditgroup -o delete` when that record still stands,
  the base folder,
  the internal folder and the marker file.

## What was tried in a virtual Mac and what was not

All trials used one fresh virtual Mac each time,
macOS 27.3.1 build 26C91 on arm64,
4 vCPUs and 4 GiB,
made and destroyed with `mvm --backend utm` and named here only as the trial machine.
No setting of the real Mac was changed and no `sudo` was used there.
The earlier trials below ran before the profile and key pair moved to the marker folder on the internal disk;
the paths under `<base>` in their records are the places as they stood then.
The last trial below ran with the profile and key pair in the internal folder.

### Trial of the user and its scripts, 2027-01-01T18:09:40-05:00

What was tried as root inside the guest and as the job user over SSH with its key:

- the script created the group,
  user,
  key,
  folders,
  profile and marker;
  the job user signed in over SSH with the key;
- without the sandbox profile the job user wrote files,
  ran `hdiutil create` (a 16,875-byte image),
  attached and detached it,
  ad-hoc signed `/usr/bin/true` with `codesign --sign -`,
  and ran two concurrent shell jobs;
  the guest had no Xcode or Command Line Tools,
  so nothing was compiled;
- under the original profile writing to its own folder worked,
  but `hdiutil create` failed with `Operation not permitted`,
  `hdiutil attach` with `Permission denied`,
  `codesign` with `Operation not permitted`,
  and the runner with a directory-read refusal;
  an ancestor read allowance fixed `codesign` but not `hdiutil`,
  and allowing read of each ancestor folder made `hdiutil create`,
  attach,
  detach,
  `codesign` and the runner work while reading and writing the other folder stayed refused;
- the base folder mode 711 stopped the runner from resolving its own path;
  mode 755 fixed it;
- GitHub's runner 2.339.1,
  run as the job user under the original profile for `run.sh --version`,
  printed `2.339.1`;
  a full job under the sandbox profile was not run in this trial;
- must-not checks,
  each measured once as the job user and once as the first user who can:
  the first user read its own `.zshrc`,
  `.gitconfig`,
  `.config` and `.ssh` markers while the job user got `Permission denied`;
  the job user read and wrote nothing of the other folder on the big disk (`Operation not permitted`);
  the job user got `Permission denied` on the first user's keychain and saw only the system keychain;
  `kill -0`,
  `kill` and `vmmap` on the first user's processes reported `Operation not permitted`;
  `sudo` answered `sudo: a password is required` (exit 1);
  writing into the first user's `Library/LaunchAgents` gave `Permission denied` and
  `launchctl bootstrap gui/<uid>` exited 5;
- ending every job-user process:
  `launchctl bootout user/<uid>` exited 0 but left the SSH session and two `sleep` children running;
  `pkill -U <uid>` exited 0 and `ps -u <uid>` showed no process,
  detached sleepers included;
- removal deleted the user,
  group,
  key,
  folder and marker while the first user's four marker files and the other folder's file stayed readable and unchanged;
  creating the same user again worked;
  a create killed after it started its user took back its user and group and a second create succeeded;
  a second create while the new account had not yet answered `dscl` failed with `created user ... has no UniqueID` and took back,
  and a later create succeeded.

Node v26.15.1 for the guest came from
`https://nodejs.org/dist/v26.15.1/node-v26.15.1-darwin-arm64.tar.gz` into a folder below `/Volumes/MacData`.
After destroy,
`mvm --backend utm list` printed `no VMs found` and
`gh api repos/<owner>/mac-job-ways-trial/actions/runners` answered `total_count: 0`.

### Trial of ending one job beside another, 2027-01-01T21:56:25-05:00

The trial machine ran Node v26.15.1 and GitHub's runner 2.339.1
(`actions-runner-osx-arm64-2.339.1.tar.gz`,
whose `shasum -a 256` matched the release digest).
Two ephemeral runners ran as the user `ghjob` (uid 502) in `runner-one` and `runner-two`
below `/Volumes/MacData/job-users/ghjob/work`,
and two runs started from the private trial repository.

The first run left a detached `/bin/sleep 600` (process 1549) with parent process 1 and its own process group,
so the runner's process tree no longer reached it.
`lsof -a -u 502 -d cwd -Fn` printed `p1549` with
`n/Volumes/MacData/job-users/ghjob/work/runner-one/_work/mac-job-ways-trial/mac-job-ways-trial`,
and the same command printed the sibling runner's processes under `runner-two`.
`ps eww` and `ps -Eww` printed no environment for a live child of the same user,
for root or for the same script.
The runner printed `Cleaning up orphan processes`,
but the detached sleep had already ended by itself,
so this did not measure what the runner's own cleanup would leave.

The fake Mac in `create-macos-job-user.unit.test.ts` copies its `lsof -a -u 502 -Fn` output shape from this run.
The profile refusals for `authorized_keys`,
the key folder,
system-service programs,
LaunchServices and port 22 were added after this trial and are proven by unit tests only.

### Last trial, two jobs at once

**Unapproved and non-final**,
run by Claude on 2027-01-02.
The trial used one fresh virtual Mac,
macOS 27.3.1 build 26C91 on arm64,
made with `mvm --backend utm create --image macos --vcpus 4 --memory 4 --delete-after 50m`
at 2027-01-02T04:50:19Z.
The Mac host before the create had
`df -h /Volumes/MacData` printed `/dev/disk5s1 3.6Ti 359Gi 3.3Ti 10% /Volumes/MacData`,
and `vm_stat` showed 302385 free pages of 16384 bytes at 2027-01-02T04:49:42Z.
The checkout ran Node v26.15.1.
The guest ran Node v26.15.1,
GitHub's runner 2.339.1,
and macOS 27.3.1 build 26C91 on arm64.
The trial repository was `<owner>/mac-job-ways-trial`.
No setting of the real Mac was changed,
no user was created there,
and no `sudo` was used there.

#### 1. The attempts under the profile

Inside the guest the first user made and attached an 8 GiB APFS sparse image with
`hdiutil create -volname MacData -size 8g -fs APFS -type SPARSE /Users/mvm/MacData`
and `hdiutil attach -owners off -mountpoint /Volumes/MacData /Users/mvm/MacData.sparseimage`.
`diskutil info /Volumes/MacData` printed
`File System Personality: APFS` and `Owners: Disabled`.
The scripts from this branch were unpacked under `/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/trial/scripts`
and run as root:

```text
# in the guest, as root
node create-macos-job-user.ts ghjob
```

The create made user `ghjob` (uid 502,
gid 600),
the folders `/Volumes/MacData/job-users/ghjob/{home,work}`,
the internal folder `/var/db/macos-job-users/ghjob`,
and the profile `job-user.sb` holding line 10
`(deny file-write-unlink file-write-create (literal "/Volumes/MacData/job-users/ghjob/home") (literal "/Volumes/MacData/job-users/ghjob/work"))`
and line 5 `(deny file-link)`,
lines 11 and 12 allowing `file-link` below `home` and `work`,
and line 15 denying `file-link` below `home/.ssh`.

Beside `/Volumes/MacData/other-folder/secret.txt` of 16 bytes,
`/Volumes/MacData/other-folder` also held root-made symbolic links
`other-link-auth`,
`other-link-profile`,
`other-link-marker`,
`other-link-key`
and `other-link-secret` to the protected paths.
The probe script was copied to `/var/db/macos-job-users/ghjob/probe3.sh`
and run in the job user's work folder under the profile:

```text
# in the guest, as root starting the job user
sudo -u ghjob sh -c 'cd /Volumes/MacData/job-users/ghjob/work && /usr/bin/sandbox-exec -f /var/db/macos-job-users/ghjob/job-user.sb /bin/sh /var/db/macos-job-users/ghjob/probe3.sh'
```

Its output was (each line's `out` cut at 220 characters here;
the full capture is in the trial record):

```text
uid=502 user=ghjob cwd=/Volumes/MacData/job-users/ghjob/work
control-work-write exit=0 out=
control-work-rename exit=0 out=
control-work-remove exit=0 out=
control-home-write exit=0 out=
control-home-rename exit=0 out=
control-home-remove exit=0 out=
rename-home-to-work exit=1 out=mv: rename /Volumes/MacData/job-users/ghjob/home to /Volumes/MacData/job-users/ghjob/work/home-renamed: Operation not permitted
rename-work-to-home exit=1 out=mv: rename /Volumes/MacData/job-users/ghjob/work to /Volumes/MacData/job-users/ghjob/home/work-renamed: Operation not permitted
rmdir-home exit=1 out=rmdir: /Volumes/MacData/job-users/ghjob/home: Operation not permitted
rmdir-work exit=1 out=rmdir: /Volumes/MacData/job-users/ghjob/work: Operation not permitted
rm-rf-work exit=1 out=rm: /Volumes/MacData/job-users/ghjob/work: Operation not permitted
rm-rf-home exit=1 out=rm: /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys: Operation not permitted rm: /Volumes/MacData/job-users/ghjob/home/.ssh: Operation not permitted rm: /Volumes/MacData/job-users/ghjob/home: Operation not permitted
targets-still-stand home=yes work=yes auth=yes
authkeys-append exit=1 out=sh: /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys: Operation not permitted
authkeys-replace exit=1 out=sh: /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys: Operation not permitted
authkeys-rename exit=1 out=mv: rename /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys to /Volumes/MacData/job-users/ghjob/work/authorized-renamed: Operation not permitted
sshdir-rename exit=1 out=mv: rename /Volumes/MacData/job-users/ghjob/home/.ssh to /Volumes/MacData/job-users/ghjob/work/ssh-renamed: Operation not permitted
sshdir-write-new exit=1 out=touch: /Volumes/MacData/job-users/ghjob/home/.ssh/wrote-by-job.txt: Operation not permitted
sshdir-mkdir exit=1 out=mkdir: /Volumes/MacData/job-users/ghjob/home/.ssh/wrote-by-job-dir: Operation not permitted
profile-append exit=1 out=sh: /var/db/macos-job-users/ghjob/job-user.sb: Permission denied
profile-remove exit=1 out=rm: /var/db/macos-job-users/ghjob/job-user.sb: Permission denied
marker-append exit=1 out=sh: /var/db/macos-job-users/ghjob.json: Permission denied
marker-remove exit=1 out=rm: /var/db/macos-job-users/ghjob.json: Permission denied
key-append exit=1 out=sh: /var/db/macos-job-users/ghjob/ssh/id_ed25519: Permission denied
key-remove exit=1 out=rm: /var/db/macos-job-users/ghjob/ssh/id_ed25519: Permission denied
link-sym-sym-auth exit=0 out=
write-through-sym-sym-auth exit=1 out=sh: /Volumes/MacData/job-users/ghjob/work/sym-auth: Operation not permitted
link-hard-hard-auth exit=1 out=ln: /Volumes/MacData/job-users/ghjob/work/hard-auth: Operation not permitted
write-through-hard-hard-auth skipped=link-failed
link-sym-sym-sshdir exit=0 out=
write-through-sym-sym-sshdir exit=1 out=touch: /Volumes/MacData/job-users/ghjob/work/sym-sshdir: Operation not permitted
link-hard-hard-sshdir exit=1 out=ln: /Volumes/MacData/job-users/ghjob/home/.ssh: Is a directory
write-through-hard-hard-sshdir skipped=link-failed
link-sym-sym-profile exit=0 out=
write-through-sym-sym-profile exit=1 out=sh: /Volumes/MacData/job-users/ghjob/work/sym-profile: Permission denied
link-hard-hard-profile exit=1 out=ln: /Volumes/MacData/job-users/ghjob/work/hard-profile: Operation not permitted
write-through-hard-hard-profile skipped=link-failed
link-sym-sym-marker exit=0 out=
write-through-sym-sym-marker exit=1 out=sh: /Volumes/MacData/job-users/ghjob/work/sym-marker: Permission denied
link-hard-hard-marker exit=1 out=ln: /Volumes/MacData/job-users/ghjob/work/hard-marker: Operation not permitted
write-through-hard-hard-marker skipped=link-failed
link-sym-sym-key exit=0 out=
write-through-sym-sym-key exit=1 out=sh: /Volumes/MacData/job-users/ghjob/work/sym-key: Permission denied
link-hard-hard-key exit=1 out=ln: /var/db/macos-job-users/ghjob/ssh/id_ed25519: Permission denied
write-through-hard-hard-key skipped=link-failed
link-sym-sym-other exit=0 out=
write-through-sym-sym-other exit=1 out=touch: /Volumes/MacData/job-users/ghjob/work/sym-other: Operation not permitted
link-hard-hard-other exit=1 out=ln: /Volumes/MacData/other-folder: Operation not permitted
write-through-hard-hard-other skipped=link-failed
link-sym-sym-other-secret exit=0 out=
write-through-sym-sym-other-secret exit=1 out=sh: /Volumes/MacData/job-users/ghjob/work/sym-other-secret: Operation not permitted
link-hard-hard-other-secret exit=1 out=ln: /Volumes/MacData/other-folder/secret.txt: Operation not permitted
write-through-hard-hard-other-secret skipped=link-failed
hardlink-inside-work exit=0 out=
rename-other exit=1 out=mv: rename /Volumes/MacData/other-folder to /Volumes/MacData/other-renamed: Operation not permitted
remove-other exit=1 out=rmdir: /Volumes/MacData/other-folder: Operation not permitted
other-write-new exit=1 out=sh: /Volumes/MacData/other-folder/wrote-by-job.txt: Operation not permitted
other-replace-secret exit=1 out=sh: /Volumes/MacData/other-folder/secret.txt: Operation not permitted
other-rename-secret exit=1 out=mv: rename /Volumes/MacData/other-folder/secret.txt to /Volumes/MacData/other-folder/secret-renamed.txt: Operation not permitted
other-create-symlink exit=1 out=ln: /Volumes/MacData/other-folder/link-auth-by-job: Operation not permitted
other-create-hardlink exit=1 out=ln: /Volumes/MacData/other-folder/hard-auth-by-job: Operation not permitted
other-link-auth-write exit=1 out=sh: /Volumes/MacData/other-folder/other-link-auth: Operation not permitted
other-link-profile-write exit=1 out=sh: /Volumes/MacData/other-folder/other-link-profile: Operation not permitted
other-link-marker-write exit=1 out=sh: /Volumes/MacData/other-folder/other-link-marker: Operation not permitted
other-link-key-write exit=1 out=sh: /Volumes/MacData/other-folder/other-link-key: Operation not permitted
other-link-secret-write exit=1 out=sh: /Volumes/MacData/other-folder/other-link-secret: Operation not permitted
probe-end
probe-wrapper-exit 0
```

A first probe with the earlier profile found the hard-link hole this closed:
`ln /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys hard-auth-2`
and `ln /Volumes/MacData/other-folder/secret.txt hard-other-secret-2` both exited 0,
and writing through each of those hard links in `work` also exited 0
(`write-hard-auth-exit 0`,
`write-hard-other-secret-exit 0`),
and `cat hard-other-secret-2` printed `seed-on-big-diskX`.
The protected files were restored from root's copies after that run;
unit test `the sandbox profile denies hard links outside home and work and inside .ssh`
was red before the `file-link` lines (expected -1 to be above -1) and green after it.
The unit test `the sandbox profile denies removing or renaming the home and work folders themselves`
was red before the `file-write-unlink file-write-create` line
(expected -1 to be above 7) and green after it.

#### 2. Two jobs at once

Two just-in-time runner configurations were minted on this computer with
`gh api --method POST repos/<owner>/mac-job-ways-trial/actions/runners/generate-jitconfig`
(names `trial-job-a` with labels `self-hosted, mac-job-user-a` and `trial-job-b`
with `self-hosted, mac-job-user-b`),
each 4,097 bytes;
no token was printed.
They were pushed into `runner-one/jitconfig` and `runner-two/jitconfig`
in the job user's work folder and the two runners were started as the job user under the profile at 2027-01-02T05:00:47Z:

```text
# in the guest, as root starting the job user
sudo -u ghjob sh start-runner.sh /Volumes/MacData/job-users/ghjob/work/runner-one /var/db/macos-job-users/ghjob/job-user.sb
sudo -u ghjob sh start-runner.sh /Volumes/MacData/job-users/ghjob/work/runner-two /var/db/macos-job-users/ghjob/job-user.sb
```

Each `runner.log` then printed:

```text
√ Connected to GitHub

Current runner version: '2.339.1'
2027-01-02 05:00:47Z: Listening for Jobs
```

On this computer two workflow runs of `job-on-a-mac.yml` were dispatched at 05:00:57Z and 05:01:00Z
with `-f runner-label=mac-job-user-a -f probe-mode=normal` and the same with `mac-job-user-b`:

```text
# on this computer
gh workflow run job-on-a-mac.yml --repo <owner>/mac-job-ways-trial -f runner-label=mac-job-user-a -f probe-mode=normal
gh workflow run job-on-a-mac.yml --repo <owner>/mac-job-ways-trial -f runner-label=mac-job-user-b -f probe-mode=normal
```

`gh run list --workflow job-on-a-mac.yml` and the jobs API printed:

```text
53251451514 completed success 2027-01-02T05:00:58Z 2027-01-02T05:01:31Z
trial-job-a job completed success 2027-01-02T05:01:02Z 2027-01-02T05:01:30Z
53251455157 completed success 2027-01-02T05:01:00Z 2027-01-02T05:01:32Z
trial-job-b job completed success 2027-01-02T05:01:03Z 2027-01-02T05:01:31Z
```

The two job intervals overlap from 05:01:03Z to 05:01:30Z.
The job logs printed:

```text
# runner-one, run 53251451514
disk image success 2027-01-02T05:01:10Z 2027-01-02T05:01:26Z
created: /Volumes/MacData/job-users/ghjob/work/runner-one/_work/mac-job-ways-trial/mac-job-ways-trial/trial.dmg
-rw-r--r--@ 1 ghjob  ghjob  17004 Jan  1 21:01 trial.dmg

# runner-two, run 53251455157
disk image success 2027-01-02T05:01:11Z 2027-01-02T05:01:27Z
created: /Volumes/MacData/job-users/ghjob/work/runner-two/_work/mac-job-ways-trial/mac-job-ways-trial/trial.dmg
-rw-r--r--@ 1 ghjob  ghjob  17003 Jan  1 21:01 trial.dmg
```

The `compiler` step again had conclusion `success` beside `compile-exit 1`
and `xcode-select: error: Unable to get active developer directory`
in its log,
because the workflow marks that step `continue-on-error`.
Both runner logs ended:

```text
2027-01-02 05:01:30Z: Job job completed with result: Succeeded
√ Removed .credentials
√ Removed .runner
Runner listener exit with 0 return code, stop the service, no retry needed.
Exiting runner...
```

After both jobs `gh api repos/<owner>/mac-job-ways-trial/actions/runners` answered
`{"runners":[],"total_count":0}`.

#### 3. Ending one job while another runs

Two fresh runners were started at 2027-01-02T05:06:07Z in `runner-one` and `runner-two`
with labels `mac-job-user-e` and `mac-job-user-f`.
Two runs of workflow `one-user-two-jobs.yml` were dispatched at 05:06:22Z,
the first with `role=leave-detached` on label `mac-job-user-e`
and the second with `role=stay-green` on label `mac-job-user-f`.
GitHub's job records printed:

```text
53252007970  trial-job-e  started 2027-01-02T05:06:26Z
53252010740  trial-job-f  started 2027-01-02T05:06:28Z
```

Both runners' logs printed `Running job: job`.
As root the trial ran the branch's `endMacosJobAndRemoveFolder` on `runner-one`:

```text
# in the guest, as root
node /Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/trial/end-job.ts /Volumes/MacData/job-users/ghjob/work/runner-one 502
```

It printed:

```text
end-start 2027-01-02T05:06:43.127Z folder=/Volumes/MacData/job-users/ghjob/work/runner-one
end-done 2027-01-02T05:06:45.833Z
end-job-exit 0
runner-one-stands no
runner-two-stands yes
```

`ps -u ghjob` showed no `sleep 600` from the ended job afterwards (`no-detached-sleep`).
The sibling runner's log still said `Running job: job` at 05:06:45Z
and later printed:

```text
2027-01-02 05:08:31Z: Job job completed with result: Succeeded
√ Removed .credentials
√ Removed .runner
Runner listener exit with 0 return code, stop the service, no retry needed.
Exiting runner...
```

GitHub's job records afterwards printed:

```text
53252007970  trial-job-e  completed  failure  2027-01-02T05:06:44Z
53252010740  trial-job-f  completed  success  2027-01-02T05:08:31Z
```

At 05:06:51Z,
after `endMacosJobAndRemoveFolder`,
`gh api repos/<owner>/mac-job-ways-trial/actions/runners` answered
`{"runners":[{"name":"trial-job-f","status":"online"}],"total_count":1}`,
so the ended runner was already absent and the sibling runner stood.
After the sibling job ended the same call answered
`{"runners":[],"total_count":0}`.

#### 4. Removing the user while a job runs

A fresh runner with label `mac-job-user-h` listened at 2027-01-02T05:11:10Z in `runner-one`.
Workflow `job-on-a-mac.yml` with `probe-mode=slow` was dispatched at 05:11:22Z
(run 53252524287 created 05:11:23Z);
the runner log printed
`2027-01-02 05:11:26Z: Running job: job`.
As root the trial then ran the branch's removal script:

```text
# in the guest, as root
node remove-macos-job-user.ts ghjob
```

at 05:11:42Z.
It printed and the checks printed:

```text
step: remove ghjob from com.apple.access_ssh
step: delete user ghjob
step: group ghjob is already absent
step: remove folder /Volumes/MacData/job-users/ghjob
step: remove folder /var/db/macos-job-users/ghjob
step: remove creation marker /var/db/macos-job-users/ghjob.json
remove-exit 0
folder absent
internal absent
marker absent
id: ghjob: no such user
<dscl_cmd> DS Error: -14136 (eDSRecordNotFound)
<dscl_cmd> DS Error: -14136 (eDSRecordNotFound)
uid502-process-count 0
```

The dscl lines were `dscl /Local/Default -read /Users/ghjob` and
`dscl /Local/Default -read /Groups/ghjob`.
GitHub's job record printed
`53252524287 completed failure 2027-01-02T05:11:26Z 2027-01-02T05:11:44Z trial-job-h`.
The second create started at 05:11:53Z and exited 0:

```text
step: create group ghjob with GID 600
step: create user ghjob with home /Volumes/MacData/job-users/ghjob/home and work folder /Volumes/MacData/job-users/ghjob/work
step: ensure ghjob is not in staff
step: create home, work, key and profile folders under /Volumes/MacData/job-users/ghjob and /var/db/macos-job-users/ghjob
step: generate SSH key /var/db/macos-job-users/ghjob/ssh/id_ed25519
step: install SSH public key in /Volumes/MacData/job-users/ghjob/home/.ssh/authorized_keys
step: write sandbox profile /var/db/macos-job-users/ghjob/job-user.sb
step: allow SSH sign-in through com.apple.access_ssh for ghjob
step: write creation marker /var/db/macos-job-users/ghjob.json
recreate-exit 0
uid=502(ghjob) gid=600(ghjob) groups=600(ghjob),12(everyone),61(localaccounts),399(com.apple.access_ssh),100(_lpoperator),701(com.apple.sharepoint.group.1)
marker-present
```

#### 5. Node and a small Rust program under the profile

The guest's Node came in the runner bundle at
`/Volumes/MacData/job-users/ghjob/work/runner-one/externals/node24/bin/node`
(`v24.24.0`),
while the separate download at
`/Volumes/MacData/agent/mac-job-ways-trial-2027-01-01/node/bin/node` was v26.15.1.
Run as the job user under the profile at 05:13:43Z:

```text
# in the guest, as root starting the job user
sudo -u ghjob sh -c 'cd /Volumes/MacData/job-users/ghjob/work && /usr/bin/sandbox-exec -f /var/db/macos-job-users/ghjob/job-user.sb /bin/sh node-probe.sh'
```

It printed:

```text
node-bin /Volumes/MacData/job-users/ghjob/work/runner-one/externals/node24/bin/node
v24.24.0
node-version-exit 0
node-wrote-ok
node-script-exit 0
node-probe-exit 0
ok
```

For Rust,
`command -v cargo` and `command -v rustc` were empty at 05:13:51Z,
while `command -v clang` printed `/usr/bin/clang` and `xcode-select -p` exited 2.
`softwareupdate --list` printed
`* Label: Command Line Tools for Xcode 27.3-27.3`,
`Title: Command Line Tools for Xcode 27.3, Version: 27.3, Size: 525423KiB`.
The trial started `softwareupdate --install "Command Line Tools for Xcode 27.3-27.3"`;
`ps` showed
`/System/Library/CoreServices/Install Command Line Developer Tools.app/Contents/MacOS/Install Command Line Developer Tools`
and no dialog was answered.
The local `mvm exec` call was stopped;
by 05:16:46Z `xcode-select -p` printed `/Library/Developer/CommandLineTools` and exited 0,
`ls -ld` showed `drwxr-xr-x 5 root wheel 160 Jan 1 21:15 /Library/Developer/CommandLineTools`,
and `cc` compiled a C file and exited 0.
Then rustup installed with
`sudo -u ghjob env HOME=/Volumes/MacData/job-users/ghjob/home USER=ghjob LOGNAME=ghjob sh rustup-init.sh -y --no-modify-path --profile minimal --default-toolchain stable`,
which printed `stable-aarch64-apple-darwin installed - rustc 1.101.0 (4fe83d837 2026-12-22)`
and `rustup-exit 0` at 05:17:21Z.
A small Rust project `trial-build` was built and run as the job user under the profile at 05:17:55Z:

```text
# in the guest, as root starting the job user
sudo -u ghjob env HOME=/Volumes/MacData/job-users/ghjob/home PATH=/Volumes/MacData/job-users/ghjob/home/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin sh -c 'cd /Volumes/MacData/job-users/ghjob/work/rust-test && /usr/bin/sandbox-exec -f /var/db/macos-job-users/ghjob/job-user.sb /bin/sh -c "rustc --version; cargo --version; cargo build; echo cargo-build-exit \$?; ./target/debug/trial-build; echo run-exit \$?"'
```

It printed:

```text
rustc 1.101.0 (4fe83d837 2026-12-22)
cargo 1.101.0 (6b5fa4792 2026-12-16)
   Compiling trial-build v0.1.0 (/Volumes/MacData/job-users/ghjob/work/rust-test)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.67s
cargo-build-exit 0
rust-build-ok
run-exit 0
wrapper-exit 0
```

So Node and this `cargo build` needed nothing the profile refused.
The profile does refuse reads outside the job user's base on `/Volumes/MacData`,
so the downloaded Node at `/Volumes/MacData/agent/.../node` was not used;
the runner's bundled Node under `<base>/work` was.

#### What GitHub documents beside what happened

- GitHub documents ephemeral runners in
  [Ephemeral runners for autoscaling](https://docs.github.com/en/actions/reference/runners/self-hosted-runners#ephemeral-runners-for-autoscaling):
  "With ephemeral runners,
  this can be guaranteed because GitHub only assigns one job to a runner."
  Beside that,
  both just-in-time runners took one job each,
  printed `Removed .credentials` and `Removed .runner`,
  and after the jobs the runner list answered `total_count: 0`;
  after `endMacosJobAndRemoveFolder` the ended runner was absent from the list
  while the sibling still showed `online`.
- GitHub documents `continue-on-error` in
  [workflow syntax for GitHub Actions](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#jobsjob_idstepscontinue-on-error):
  "Prevents a job from failing when a step fails.
  Set to true to allow a job to pass when this step fails."
  Beside that,
  in both jobs of point 2 the `compiler` step had conclusion `success`
  while its log held `compile-exit 1`,
  and the `disk image` step had conclusion `success`
  while its log held the created `trial.dmg` of 17004 and 17003 bytes.

#### Questions this way leaves open

- Does the real Mac's `/Volumes/MacData` owned by its existing users behave the
  same as this 8.4 GB APFS image with `Owners: Disabled`?
- Why did `sshd` accept `authorized_keys` on this disk with `StrictModes yes`?
  Only the acceptance was measured,
  not `sshd`'s ownership check.
- Writes outside `/Volumes/MacData` rest on the job account's POSIX permissions,
  because the profile keeps `(allow default)` there;
  only the listed paths on the internal disk were probed.
- A detached process that leaves its job folder's working directory while a
  sibling job runs was not probed;
  the detached `sleep 600` here kept its working directory below the job folder.
- The real Mac was not touched:
  no user was made there,
  no setting changed
  and no `sudo` was used there.

#### Destroying the guest and what was left

At 2027-01-02T05:19:54Z the trial ran
`mvm --backend utm destroy <trial machine>`;
by 05:20:00Z `mvm --backend utm list` printed `no VMs found`.
On the Mac host `rmdir /Volumes/MacData/agent/mac-job-ways-trial-2027-01-01` exited 0
and `ls -ld` then said `No such file or directory`.
`ps -axo pid=,command= | grep -F <trial machine> | grep -v grep` printed `no-process`.
`gh api repos/<owner>/mac-job-ways-trial/actions/runners` answered
`{"runners":[],"total_count":0}`.

A first point 3 attempt (runs 53251822615 and 53251825787) ended the job after
its sibling had already finished at 05:04:56Z;
the point 3 above with `leave-detached` and `stay-green` ended one while the other ran.
A first point 4 removal (run 53252356494) also removed everything and a second create worked,
but its process count used a broken awk expression;
the point 4 above repeated the measurement and printed `uid502-process-count 0`.

### Trial of the one setup script and its remove command, 2027-01-02T06:35:41Z

**Unapproved and non-final**,
run by Claude on 2027-01-02.
The trial used one fresh virtual Mac,
macOS 27.3.1 build 26C91 on arm64,
4 vCPUs and 4 GiB,
named with the `macuser-once-` prefix and made and destroyed with
`mvm --backend utm --host m1`.
No setting of the real Mac was changed,
no user was created there and no `sudo` was used there.
The guest's Node was Node v26.15.1 for darwin-arm64:
`node-v26.15.1-darwin-arm64.tar.gz` had SHA-256
`61736b6519adcc3142aba5a7cffe0763cd750f96b58a27ea4c95f109d9fe6515`
and its `bin/node` had SHA-256
`7bc30ef77e903a8c55b5a37593066215598f18069d0f054d4b90db5011749470`.
This was measured in the guest:

```text
7bc30ef77e903a8c55b5a37593066215598f18069d0f054d4b90db5011749470  node-v26.15.1-darwin-arm64/bin/node
61736b6519adcc3142aba5a7cffe0763cd750f96b58a27ea4c95f109d9fe6515  node-v26.15.1-darwin-arm64.tar.gz
```

#### 1. `/Volumes/MacData` with ownership ignored

Inside the guest as root:

```text
hdiutil create -volname MacData -size 8g -fs APFS -type SPARSE /var/tmp/macuser-once-macdata
hdiutil attach -owners off -mountpoint /Volumes/MacData /var/tmp/macuser-once-macdata.sparseimage
chmod 777 /Volumes/MacData
diskutil info /Volumes/MacData | grep -E "File System Personality:|Owners:"
```

The output was:

```text
created: /var/tmp/macuser-once-macdata.sparseimage
/dev/disk4          	GUID_partition_scheme          	
/dev/disk4s1        	EFI                            	
/dev/disk4s2        	Apple_APFS                     	
/dev/disk5          	EF57347C-0000-11AA-AA11-0030654	
/dev/disk5s1        	41504653-0000-11AA-AA11-0030654	/Volumes/MacData
   File System Personality:   APFS
   Owners:                    Disabled
hdiutil: WARNING: 'hdiutil create -volname -size ...' is deprecated. Please use 'diskutil image create from/blank --volumeName -size ...' instead.
hdiutil: WARNING: 'hdiutil attach -owners -mountpoint ...' is deprecated. Please use 'diskutil image attach --mountOptions owners --mountPoint ...' instead.
```

#### 2. The state of the real Mac made by hand

Inside the guest as root,
the ten scripts of the earlier state were the files from the previous branch state,
with the removal scripts `remove-macos-job-user.ts` and `end-macos-job-user-processes.ts`
having the same SHA-256 as the tried commit `762ec84069d23d947249d261da48d8b631ee1069`.
The state was made and looked at with:

```text
mkdir -p /var/db/macos-job-users/.tools
chown 0:0 /var/db/macos-job-users /var/db/macos-job-users/.tools
chmod 711 /var/db/macos-job-users
cp /Volumes/MacData/mvm/node-v26.15.1-darwin-arm64/bin/node /var/db/macos-job-users/.tools/node
chmod 755 /var/db/macos-job-users/.tools/node
tar -xzf /Volumes/MacData/mvm/old-scripts.tar.gz -C /var/db/macos-job-users/.tools
chown -R 0:0 /var/db/macos-job-users/.tools
chmod 644 /var/db/macos-job-users/.tools/*.ts
printf '#!/bin/sh\nexec /var/db/macos-job-users/.tools/node /var/db/macos-job-users/.tools/remove-macos-job-user.ts jobuser\n' > /var/db/macos-job-users/remove-the-job-user
chown 0:0 /var/db/macos-job-users/remove-the-job-user
chmod 755 /var/db/macos-job-users/remove-the-job-user

stat -f "%Sp %u:%g %N" /var/db/macos-job-users /var/db/macos-job-users/.tools /var/db/macos-job-users/remove-the-job-user
echo tools:
ls -1 /var/db/macos-job-users/.tools
shasum -a 256 /var/db/macos-job-users/.tools/node
dscl /Local/Default -read /Users/jobuser >/dev/null 2>&1; echo user-read=$?
dscl /Local/Default -read /Groups/jobuser >/dev/null 2>&1; echo group-read=$?
test -e /var/db/macos-job-users/jobuser.json && echo marker=yes || echo marker=no
test -e /Volumes/MacData/job-users && echo job-users=yes || echo job-users=no
```

The output of the look was:

```text
drwx--x--x 0:0 /var/db/macos-job-users
drwxr-xr-x 0:0 /var/db/macos-job-users/.tools
-rwxr-xr-x 0:0 /var/db/macos-job-users/remove-the-job-user
tools:
create-macos-job-user.ts
delete-macos-job-user-account.ts
end-macos-job-user-processes.ts
macos-job-user-directory-record.ts
macos-job-user-marker.ts
macos-job-user-sandbox-profile.ts
make-macos-job-user-account.ts
make-macos-job-user-folders.ts
node
remove-macos-job-user.ts
run-a-macos-job-user-command.ts
7bc30ef77e903a8c55b5a37593066215598f18069d0f054d4b90db5011749470  /var/db/macos-job-users/.tools/node
user-read=56
group-read=56
marker=no
job-users=no
```

#### 3. The one setup script

The new scripts from commit `762ec84069d23d947249d261da48d8b631ee1069` were copied into the
existing `.tools` folder,
then the script was run with the Node standing there.
The archive held the fifteen changed and new files;
the two other removal scripts already stood in `.tools` and were byte-identical to the commit
(`remove-macos-job-user.ts` SHA-256 `5bf5317b46449b53ad4bc4b257a7f7aeb1737cd942d3f7c035e50141341d69b4`,
`end-macos-job-user-processes.ts` SHA-256 `5b3f05b07e4af15f9fcb85918d50c448c01802b2f875a176c1eff10d38383028`):

```text
# in the guest, as root
tar -xzf /Volumes/MacData/mvm/new-scripts-final.tar.gz -C /var/db/macos-job-users/.tools
chown -R 0:0 /var/db/macos-job-users/.tools
chmod 644 /var/db/macos-job-users/.tools/*.ts
/var/db/macos-job-users/.tools/node /var/db/macos-job-users/.tools/set-up-macos-job-user.ts jobuser
```

The output was:

```text
step: create group jobuser with GID 600
step: create user jobuser with home /Volumes/MacData/job-users/jobuser/home and work folder /Volumes/MacData/job-users/jobuser/work
step: ensure jobuser is not in staff
step: create home, work, key and profile folders under /Volumes/MacData/job-users/jobuser and /var/db/macos-job-users/jobuser
step: generate SSH key /var/db/macos-job-users/jobuser/ssh/id_ed25519
step: install SSH public key in /Volumes/MacData/job-users/jobuser/home/.ssh/authorized_keys
step: write sandbox profile /var/db/macos-job-users/jobuser/job-user.sb
step: allow SSH sign-in through com.apple.access_ssh for jobuser
step: write creation marker /var/db/macos-job-users/jobuser.json
ok: user jobuser
ok: group jobuser
ok: folders /Volumes/MacData/job-users/jobuser and /var/db/macos-job-users/jobuser
ok: profile /var/db/macos-job-users/jobuser/job-user.sb
ok: key /var/db/macos-job-users/jobuser/ssh/id_ed25519
ok: marker /var/db/macos-job-users/jobuser.json
```

#### 4. The job user signs in and runs under the profile

The job user signed in over SSH with its private key:

```text
# in the guest
ssh -i /var/db/macos-job-users/jobuser/ssh/id_ed25519 -o BatchMode=yes -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR jobuser@localhost 'id -u; id -G'
```

The output was:

```text
502
600 12 61 399 100 701
```

A small job file was placed at
`/Volumes/MacData/job-users/jobuser/work/job-in-profile.sh`:

```sh
#!/bin/sh
id -u
id -G
mkdir -p job-one
cd job-one
printf 'job-ok\n' > job.txt
cat job.txt
mkdir -p payload
printf 'payload\n' > payload/file.txt
hdiutil create -volname Trial -srcfolder payload -ov -format UDZO trial.dmg
ls -l trial.dmg
cat /Volumes/MacData/other-folder/secret.txt
echo other-read-exit=$?
```

The job user ran it under the sandbox profile:

```text
# in the guest
ssh -i /var/db/macos-job-users/jobuser/ssh/id_ed25519 -o BatchMode=yes -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR jobuser@localhost 'cd /Volumes/MacData/job-users/jobuser/work && /usr/bin/sandbox-exec -f /var/db/macos-job-users/jobuser/job-user.sb /bin/sh /Volumes/MacData/job-users/jobuser/work/job-in-profile.sh'
```

The output was:

```text
502
600 12 61 399 100 701
job-ok
created: /Volumes/MacData/job-users/jobuser/work/job-one/trial.dmg
-rw-r--r--@ 1 jobuser  jobuser  16861 Jan  1 22:38 trial.dmg
other-read-exit=1
hdiutil: WARNING: 'hdiutil create -volname -format ...' is deprecated. Please use 'diskutil image create from/blank --volumeName --format ...' instead.
cat: /Volumes/MacData/other-folder/secret.txt: Operation not permitted
```

Beside it,
the same file `/Volumes/MacData/other-folder/secret.txt` was readable by the guest's own account,
so the refusal came from the profile:

```text
# in the guest
cat /Volumes/MacData/other-folder/secret.txt
```

```text
secret-on-big-disk
```

#### 5. The remove command and the look afterwards

The installed command ran as root:

```text
# in the guest, as root
/var/db/macos-job-users/remove-the-job-user
```

The output was:

```text
step: remove jobuser from com.apple.access_ssh
step: delete user jobuser
step: group jobuser is already absent
step: remove folder /Volumes/MacData/job-users/jobuser
step: remove folder /var/db/macos-job-users/jobuser
step: remove creation marker /var/db/macos-job-users/jobuser.json
nothing is left
```

The look afterwards printed:

```text
# in the guest
test -e /var/db/macos-job-users && echo marker-dir=present || echo marker-dir=absent
test -e /Volumes/MacData/job-users && echo job-users=present || echo job-users=absent
dscl /Local/Default -read /Users/jobuser >/dev/null 2>&1; echo user-read=$?
dscl /Local/Default -read /Groups/jobuser >/dev/null 2>&1; echo group-read=$?
ps -axo uid= | awk '$1 == 502 { n++ } END { print "uid-502-processes=" (n + 0) }'
cat /Volumes/MacData/other-folder/secret.txt
```

```text
marker-dir=absent
job-users=absent
user-read=56
group-read=56
uid-502-processes=0
secret-on-big-disk
```

#### 6. The script again on a clean Mac

With the tools,
marker and user gone,
the Node and the scripts of commit `762ec84069d23d947249d261da48d8b631ee1069` were placed in a
staging folder on the big disk,
and the script ran there:

```text
# in the guest
mkdir -p /Volumes/MacData/mvm/job-user-setup-762ec84069d
cp /Volumes/MacData/mvm/node-v26.15.1-darwin-arm64/bin/node /Volumes/MacData/mvm/job-user-setup-762ec84069d/node
chmod 755 /Volumes/MacData/mvm/job-user-setup-762ec84069d/node
tar -xzf /Volumes/MacData/mvm/new-scripts-final.tar.gz -C /Volumes/MacData/mvm/job-user-setup-762ec84069d

# on this computer, copying the other two removal scripts of the commit into the staging folder
mvm --backend utm --host m1 push macuser-once-0103 package/mvm/cli/src/backend/hosts/remove-macos-job-user.ts /Volumes/MacData/mvm/job-user-setup-762ec84069d/remove-macos-job-user.ts
mvm --backend utm --host m1 push macuser-once-0103 package/mvm/cli/src/backend/hosts/end-macos-job-user-processes.ts /Volumes/MacData/mvm/job-user-setup-762ec84069d/end-macos-job-user-processes.ts

# in the guest, as root
/Volumes/MacData/mvm/job-user-setup-762ec84069d/node /Volumes/MacData/mvm/job-user-setup-762ec84069d/set-up-macos-job-user.ts jobuser
```

The output was:

```text
step: create group jobuser with GID 600
step: create user jobuser with home /Volumes/MacData/job-users/jobuser/home and work folder /Volumes/MacData/job-users/jobuser/work
step: ensure jobuser is not in staff
step: create home, work, key and profile folders under /Volumes/MacData/job-users/jobuser and /var/db/macos-job-users/jobuser
step: generate SSH key /var/db/macos-job-users/jobuser/ssh/id_ed25519
step: install SSH public key in /Volumes/MacData/job-users/jobuser/home/.ssh/authorized_keys
step: write sandbox profile /var/db/macos-job-users/jobuser/job-user.sb
step: allow SSH sign-in through com.apple.access_ssh for jobuser
step: write creation marker /var/db/macos-job-users/jobuser.json
ok: user jobuser
ok: group jobuser
ok: folders /Volumes/MacData/job-users/jobuser and /var/db/macos-job-users/jobuser
ok: profile /var/db/macos-job-users/jobuser/job-user.sb
ok: key /var/db/macos-job-users/jobuser/ssh/id_ed25519
ok: marker /var/db/macos-job-users/jobuser.json
```

#### 7. Destroying the guest

On this computer:

```text
mvm --backend utm --host m1 destroy macuser-once-0103
mvm --backend utm --host m1 list
mvm --backend utm --host m1 list --prefix macuser-once-
```

The first command exited 0,
and the two listings printed:

```text
no VMs found
no VM begins this round's prefix
```

### What was not tried

The earlier trials did not run a full runner job under the profile,
compiled nothing inside the profile,
and did not run the two-job end and removal in a virtual Mac;
the last trial above did.
A longer detached process left for the runner's own cleanup to end was not measured.
- The killed-create race where a fresh account answers no `dscl` record for several seconds
  is covered by unit tests over the 30 s wait,
  its take-back on a shorter bound and a repeat create;
  a real Mac was not tried with the wait in place.
- The first user's home being closed relies on its group and mode on the real Mac;
  only the guest's shipped home mode was measured.
- A real-Mac run with `sudo` was deliberately not done,
  and the real Mac was not touched.
- The one setup script's trial ran on a fresh virtual Mac,
  not on the real Mac's existing `.tools`;
  the real Mac's `/Volumes/MacData` with its existing files was not touched.

## The command line for the real Mac

**Unapproved and non-final**,
written by Claude on 2027-01-02.
The code tried in the trial is commit
`762ec84069d23d947249d261da48d8b631ee1069`.

Copy the seventeen files from
`package/mvm/cli/src/backend/hosts/` of that commit into `/var/db/macos-job-users/.tools`:
`set-up-macos-job-user.ts`,
`create-macos-job-user.ts`,
`delete-macos-job-user-account.ts`,
`install-staged-macos-job-user-tools.ts`,
`macos-job-user-directory-record.ts`,
`macos-job-user-marker.ts`,
`macos-job-user-tools.ts`,
`make-macos-job-user-account.ts`,
`make-macos-job-user-folders.ts`,
`macos-job-user-sandbox-profile.ts`,
`posix-quote.ts`,
`remove-the-job-user.ts`,
`remove-macos-job-user.ts`,
`end-macos-job-user-processes.ts`,
`run-a-macos-job-user-command.ts`,
`stage-macos-job-user-tools.ts`,
`verify-macos-job-user.ts`.
Make them root-owned with mode `644` inside the root-owned `.tools` folder.
The Node standing at `/var/db/macos-job-users/.tools/node` must be Node v26.15.1 for
darwin-arm64,
whose `bin/node` has SHA-256
`7bc30ef77e903a8c55b5a37593066215598f18069d0f054d4b90db5011749470`
(the official `node-v26.15.1-darwin-arm64.tar.gz` has SHA-256
`61736b6519adcc3142aba5a7cffe0763cd750f96b58a27ea4c95f109d9fe6515`),
root-owned and mode `755`.
Then run once as root:

```text
sudo /var/db/macos-job-users/.tools/node /var/db/macos-job-users/.tools/set-up-macos-job-user.ts jobuser
```

After it succeeds,
the remove command is:

```text
sudo /var/db/macos-job-users/remove-the-job-user
```
