# The macOS user for jobs and how it is made

**Unapproved and non-final**,
written by Claude on 2027-01-02.
Measured in one fresh virtual Mac (macOS 27.3.1 build 26C91,
arm64,
4 vCPUs,
4 GiB) made by `mvm --backend utm`,
named below only as the trial machine.
No setting of the real Mac was changed,
no user was created there and no `sudo` was used there.
The trial machine was destroyed when the trial ended;
`mvm --backend utm list` printed `no VMs found`,
and `gh api repos/Aquaticat/mac-job-ways-trial/actions/runners` gave `total_count: 0`.

## Steps in plain words

1. Inside the guest only,
   the script created a hidden macOS user in a group of its own,
   outside `staff` and `admin`,
   with a random password handed to `sysadminctl` only on standard input,
   an SSH key outside its home,
   its home and work folder below `/Volumes/MacData`,
   a small sandbox profile and a marker.
2. The user signed in over SSH with that key.
   Without the sandbox profile it wrote files,
   ran `hdiutil create` (a 16,875-byte image),
   attached and detached it,
   ad-hoc signed `/usr/bin/true` with `codesign --sign -`,
   and ran two concurrent shell jobs.
   The guest has no Xcode or Command Line Tools:
   `xcode-select -p` printed `Unable to get active developer directory`,
   and the compiler failed in both arms,
   so nothing was compiled.
3. As the job user under the original profile,
   writing to its own folder worked,
   but `hdiutil create` failed with `Operation not permitted`,
   `hdiutil attach` failed with `Permission denied`,
   `codesign` failed with `Operation not permitted`,
   and the runner failed with `Permission to read the directory contents is required ... Access to the path ... is denied`.
   A profile variant with `(allow file-read-metadata ...)` fixed `codesign` but not `hdiutil`;
   allowing reads on each ancestor directory (`literal` lines) made `hdiutil create`,
   `attach`/`detach`,
   `codesign` and the runner work while reading and writing the other folder stayed refused (`Operation not permitted`).
   The script now emits those ancestor lines.
4. The base folder was mode `711`,
   which also stopped the runner from resolving its own path.
   It is now `755`,
   so the job user can list names under its base while its key folder stays mode `700`.
5. GitHub's runner 2.339.1,
   run as the job user in its own folder,
   took two queued `job-on-a-mac` jobs of the private trial repository at once.
   Both runs completed `success`;
   the logs show `user-name-length 5, home-entries 2, ... ssh-entry-count 1`,
   `seed absent`,
   `trial-folder not writable`,
   the compiler absent with `compile-exit 1`,
   and `hdiutil create` creating `trial.dmg` (17,000 bytes) in the job workspace.
6. Must-nots,
   measured once as the job user and once as the first user who can:
   - first user's `.zshrc`,
     `.gitconfig`,
     `.config` and `.ssh` files:
     the first user read each marker;
     the job user got `Permission denied` (the first user's home is `drwxr-x---+` with a group the job user is not in);
   - the other folder on the big disk:
     with the script's original profile and with the ancestor profile the job user read and wrote nothing there (`Operation not permitted`);
     before the final profile change,
     without the sandbox it could read the file while the first user could;
   - first user's keychain:
     the first user listed its login keychain and `security list-keychains`;
     the job user got `Permission denied` on the keychain file and saw only the system keychain;
   - signals to and memory of first user's processes:
     the first user signalled and inspected its own process;
     the job user's `kill -0`,
     `kill` and `vmmap` all reported `Operation not permitted` / no privileges;
   - `sudo`:
     the first user answered;
     the job user got `sudo: a password is required` (exit 1);
   - a login item or launch agent for somebody else:
     writing into the first user's `Library/LaunchAgents` gave `Permission denied` and `launchctl bootstrap gui/<uid>` exited 5.
7. Ending all job-user processes:
   `launchctl bootout user/<uid>` exited 0 but left the SSH session and its two `sleep` children running.
   `pkill -U <uid>` exited 0 and `ps -u <uid>` then showed no process,
   including the detached and session sleepers.
   `endMacosJobUserProcesses` now runs that command beside the scripts.
8. Removal:
   the second script deleted the user,
   group,
   key,
   folder and marker while the first user's four marker files and the other folder's file stayed readable and unchanged.
   Creating the same user again worked.
   A create killed after it started its user took back its user and group and a second create succeeded;
   a second create that ran while the new account had not yet answered `dscl` failed with `created user ... has no UniqueID` and took back,
   and a later create succeeded.
   The scripts now name how to clear a leftover from an interrupted create.
9. Node v26.15.1 for the guest was fetched from `https://nodejs.org/dist/v26.15.1/node-v26.15.1-darwin-arm64.tar.gz` into a folder below `/Volumes/MacData`.

## Commands for the real Mac

Inside a root shell on the Mac,
with Node and these two scripts beside each other:

- create:
  `sudo node create-macos-job-user.ts <name>`
- check:
  `dscl /Local/Default -read /Users/<name>` and `id <name>`;
  `id` must list neither `staff` nor `admin`,
  and the profile is at `/Volumes/MacData/job-users/<name>/job-user.sb`
- remove:
  `sudo node remove-macos-job-user.ts <name>`
- end the job user's processes:
  `sudo pkill -U <uid>`

## What remains open

- A runner job was run as the job user without the sandbox profile;
  the runner itself was started under the ancestor profile only for `run.sh --version` (it printed `2.339.1`) and not for a full job.
- The guest has no compiler,
  so a compile inside the profile was not measured.
- The killed-create race where a fresh account answers no `dscl` record for several seconds still needs a longer settle or a retry inside the script;
  only the error path was observed.
- The first user's home being closed relies on its group and mode on the real Mac;
  only the guest's shipped home mode was measured.
- A real-Mac run with `sudo` was deliberately not done.

## Ending one job while another runs, 2027-01-02

**Unapproved and non-final**,
added by Claude on 2027-01-02.
What was checked:
unit tests and one process measurement in a fresh virtual Mac,
named the trial machine only.
No setting,
user or `sudo` was used on the real Mac.

The trial machine was macOS 27.3.1 build 26C91 on arm64,
4 vCPUs and 4 GiB,
made and ended with `mvm --backend utm`;
`mvm --backend utm list` printed `no VMs found` after `destroy`.
It ran Node v26.15.1 and GitHub's runner 2.339.1
(`actions-runner-osx-arm64-2.339.1.tar.gz`,
`shasum -a 256` matched the release digest `7858ee3f0b31047857e4d2a5ab1858ac57dc585152033cc3c806434376826962`).
Two ephemeral runners ran as the user `ghjob` (uid 502),
in `runner-one` and `runner-two` below `/Volumes/MacData/job-users/ghjob/work`.
Both printed `Listening for Jobs` at 02:27:13Z.
Runs `53235858507` (`leave-detached`) and `53235861436` (`stay-green`)
started at 02:28:04Z and 02:28:06Z in the private trial repository.
The job log showed `tracking-var set` in both,
`detached-pid 1549` in the first,
and the second run completed `success` at 02:30:12Z.

The detached `/bin/sleep 600` (pid 1549) started at 02:28:08Z
with parent pid 1 and its own process group,
so the runner's process tree no longer reached it.
`lsof -a -u 502 -d cwd -Fn` printed
`p1549` with `n/Volumes/MacData/job-users/ghjob/work/runner-one/_work/mac-job-ways-trial/mac-job-ways-trial`,
and the same command printed the sibling runner's processes under `runner-two`.
`ps eww -p 1549 -o command=` and `ps -Eww -p 1549 -o command=`
printed no environment on this guest,
for a live child of the same user,
for root and for a process of the same script;
a marker variable set with `export` was absent from `ps -E` output,
so this macOS did not show another process's environment here.
The job log of run `53235858507` printed `Cleaning up orphan processes` at 02:38:08Z
and the run completed `success` at 02:38:11Z,
but the detached `sleep 600` had already ended by itself at about 02:38:08Z,
so this measurement did not prove what the runner's own cleanup would have left.
A later job on a fresh runner that leaves a longer detached process
is still needed to measure that.

What ends with a job and what may stay:
when a job is ended,
every process of the job user whose working folder or open files lie below that job's folder is ended,
together with its descendants and any detached process that kept that folder,
and then the job's folder is removed.
A process that moved its working folder,
closed every file under the job folder and has no tie to it may stay while another job of the user stands,
and is ended only by `pkill -U` when no other job of the user stands,
or when the user is removed,
which ends all its processes before deleting the user.

Changes proven by unit tests only:
`remove-macos-job-user.ts` now reads `ps -axo pid=,ppid=,uid=` and
`lsof -a -u <uid> -Fn`,
kills only the job folder's processes when a sibling job stands,
falls back to `pkill -U <uid>` only when no other job stands,
and `removeMacosJobUser` runs `pkill -U <uid>` before `sysadminctl -deleteUser`
and removes the folder with `rm`.
The fake Mac in `create-macos-job-user.unit.test.ts` gained simulated processes
whose `lsof` shape was copied from the raw `lsof -a -u 502 -Fn` output above.

Tests:
`pants --no-pantsd run //:buildAndTest -- package/mvm/cli/src/backend/hosts/create-macos-job-user.unit.test.ts`
was red before the change:
`ending one job ends its processes and its detached process without ending the other job`
failed `expected false to equal true` on `mac.processes.has(otherRunner)`,
and `remove ends the job user processes before deleting its user`
failed `expected [ 1 ] to deeply equal [ +0 ]` on `processesAliveAtDelete`.
After the change the same command printed
`[PASS] create-macos-job-user.unit.test.ts: 16 tests`.
`pants --no-pantsd export-codegen //package/mvm/cli:lint.types` exited 0.
`pants --no-pantsd export-codegen //package/mvm/cli:lint.oxlint` exited 1
with pre-existing findings in the branch's macOS job user files
and remaining findings on lines added by this change;
`quick-checks-before-main.ts` was not run.
The two-job end and removal of the user while a job runs were not yet run
in the virtual Mac with the new code,
because the run reached its wall clock time;
they stay open.
