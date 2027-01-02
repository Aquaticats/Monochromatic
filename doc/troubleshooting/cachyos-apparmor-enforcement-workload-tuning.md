# AppArmor 4.1.8 default enforcement breaks local snapshot, updater, browser, password-store, development, and container paths

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/binary/binary_ssh_terminal_tests.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_ssh_terminal_tests.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/binary/binary_support.rs` is now `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `c1a4756ef4`.
`package/git-policy/cli/src/native/invocation/child_environment.rs` is now `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/environment_variables_for_git_children/environment_variables_for_git_children.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `783f43efcd`.
`package/git-policy/cli/src/native/landing/service_land_objects_of_batch.rs` is now `package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_objects_of_batch.rs`,
moved 2026-12-08 in `0438c730a8`,
then 2026-12-10 in `cc9762a824`.

## Repository HTML in Helium at 2026-12-27T04:39:54-05:00

Codex verified [the installed project read rule][helium-project]
against the agent wall page and the tracked HTML files.
The owner confirmed the page displayed after a typo.
The separate launcher profile refused the probe.
No change to either profile.

[helium-project]: helium-agent-html-reports.md#repository-html-in-helium-02341-at-2026-12-27t043954-0500

## Confined ZFS worktree events in the guest at 2026-12-13T18:31:47+00:00

Codex tested this local addition with the workstation's packaged `zed` profile in a disposable encrypted guest.
This is a record of that guest,
unapproved for host deployment.
The workstation daemon remained inactive.
The paths and account in the recording belonged to the guest.
Check them against the actual installation before reuse.

With no local addition,
`zfs-zed.service` could be active while AppArmor reported `operation="exec"` and `profile="zed"`
against `history_event-mount_git_worktree_clone_datasets`.
Allowing a read of another process's mount information alone still missed a private copy under another account.
That attempt [lost a test snapshot][guest-private-copy].
The extra capability and the peer read rule together let the scan see the other account in the guest.
Inherited permissions apply to the other event scripts as well.
Review that scope before loading any host change.

In the same guest,
Git `3953dc68ac` removed a test clone and cleared its claim,
then retried another clone whose first request had left no root record.
Both removals returned zero.
A separate holder in mount namespace `4026532382` stopped removal of `zed-keep-attempt`.
The scan also reported eight incomplete namespace reads.
After a subsequent parent event the original mount ID `315`,
snapshot GUID `11193692000336015449` and claim all remained.
This tests one visible holder.
It leaves other confined holders and incomplete scans open.
The two packaged scripts still attempted to open `/dev/tty`.
The guest had no controlling terminal and the test granted no terminal permission.

The checked guest file had SHA-256 `b2affd7e148e0737df75e17540e6d201ea237d00f1291de08efb21fe98e2f449`.
The path comment identifies the recording and is outside that checksum.

```apparmor
# /etc/apparmor.d/local/zed
  /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets rix,
  @{sys}/kernel/btf/{vmlinux,zfs} r,
  @{sys}/module/zfs/notes/.note.gnu.build-id r,
  @{sys}/module/zfs/{srcversion,version} r,
  /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc r,
  @{PROC}/sys/kernel/{osrelease,random/boot_id} r,
  owner @{PROC}/@{pid}/{stat,mountinfo,fdinfo/@{int}} r,
  owner @{run}/git-worktree-clone-mount-propagation/{,*} rw,
  owner @{run}/git-worktree-clone-mount-readiness/result r,
  owner @{run}/git-worktree-clone-mount-probe/{,*} rw,
  owner /var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json r,
  owner @{run}/git-worktree-clone-mount-{sweeps,slot-claims}/{,*} rwl,
  @{HOME}/Monochromatic/{,.claude/,.claude/worktrees/,.claude/worktrees/[a-z0-9]*/} r,
  owner /var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities/ r,
  owner /var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities/{.parent,.[0-9a-f]*,[a-z0-9]*} rwl,
  owner @{run}/git-worktree-clone-mount-results/{,*} rw,
  @{HOME}/Monochromatic/.claude/worktrees/[a-z0-9]*/.git r,
  @{HOME}/Monochromatic/.git/worktrees/*/gitdir r,
  mount options=(rw,move) -> @{HOME}/Monochromatic/.claude/worktrees/[a-z0-9]*/,
  /etc/{nsswitch.conf,passwd} r,
  @{HOME}/{,.cache/} r,
  owner /var/lib/monochromatic-git-policy-cli/user-cache-pin r,
  capability dac_read_search,
  @{HOME}/.cache/monochromatic-git-policy-cli-staging-[0-9]*/ r,
  @{PROC}/ r,
  @{PROC}/@{pid}/task/{,@{pid}/mountinfo,@{pid}/ns/mnt} r,
  ptrace (read) peer=unconfined,
  capability sys_ptrace,
  @{HOME}/.cache/monochromatic-git-policy-cli-staging-[0-9]*.json{,.tmp} rw,
  capability dac_override,
  mount options=(rw,bind) @{HOME}/.cache/monochromatic-git-policy-cli-staging-[0-9]*/ -> @{HOME}/.cache/monochromatic-git-policy-cli-staging-[0-9]*/,
  mount options=(rw,move) @{HOME}/Monochromatic/.claude/worktrees/[a-z0-9]*/ -> @{HOME}/.cache/monochromatic-git-policy-cli-staging-[0-9]*/,
  umount fstype=zfs @{HOME}/.cache/monochromatic-git-policy-cli-staging-[0-9]*/,
  /usr/lib/zfs/zed.d/{all-syslog,history_event-zfs-list-cacher}.sh rix,
  /usr/lib/zfs/zed.d/zed-functions.sh r,
```

[guest-private-copy]: git-zfs-removal-deletes-snapshots-while-a-private-copy-is-mounted.md

## Permanent rules for the installed event scripts at 2026-12-13T19:58:53+00:00

Codex compared the workstation's 13 executable event scripts,
`zed-functions.sh` and `zed.rc` with those of the encrypted guest.
All 15 matched in resolved path,
owner,
group,
mode and SHA-256.
The scripts were root-owned with mode `0755`.
The helper and configuration were root-owned with mode `0644`.
Mail targets the local `root` account.
Enclosure LEDs are on,
`history_event` is excluded from syslog,
and there was no setting to start a scrub after resilver or power off an enclosure slot.
This checks the installed files.
No mail,
disk fault,
LED or power control was triggered on the workstation.

The helper lives at `/etc/zfs/zed.d/zed-functions.sh`.
The installed profile already reads that directory.
Codex removed the unused guest line `/usr/lib/zfs/zed.d/zed-functions.sh r,`.
With the reduced rules in enforce mode,
a real guest add and removal cleared all the expected names.
A separate process under user ID 65534 kept a private copy mounted.
The service found it despite eight other incomplete namespace reads.
The unrelated parent event left mount 304 and snapshot GUID `3952202195080467201` intact.
Only an explicit removal after the process exited destroyed the clone.
The [other-boot controls][guest-worktree-checks] document the identity check.

The [profile decision][zed-profile-choice] places the rules in the local addition inherited by ZED scripts.
The guest needed `dac_override` for the root record and `sys_ptrace` for the other account.
The read permission names only unconfined peers.
This does not guarantee observation of every private namespace.
The packaged scripts' attempts to open `/dev/tty` and the handler's disconnected path lookups remain denied.
This change grants no terminal access and adds no general permission for the other packaged scripts.

The workstation had no local `zed` file.
The unmodified profile's SHA-256 was `e89fc6316dba64f5ba6e3c67f46c9338538a8644cc544f09001b52a972b5c363`.
After checking the service was inactive and disabled,
Codex parsed the full profile offline with the tested addition.
At 2026-12-13T19:57:59+00:00 Codex installed that addition without replacing an existing file.
The source file in the commands is the verified guest recording with the unused helper line removed.
The installation commands produced no output.

```bash
# /etc/apparmor.d/local/zed
sudo --non-interactive install --mode=0644 --owner=root --group=root \
    "$keep/zed-profile-tested-paths" /etc/apparmor.d/local/.zed-guest-tested-20261213
sudo --non-interactive mv --update=none-fail --no-target-directory \
    /etc/apparmor.d/local/.zed-guest-tested-20261213 /etc/apparmor.d/local/zed
sudo --non-interactive apparmor_parser --replace --skip-cache /etc/apparmor.d/zed
```

`apparmor_parser` printed `Failed to create cache: zed` on the pass with cache use disabled.
Codex reloaded the same profile from source and verified its stored cache separately.

```bash
# /etc/apparmor.d/zed
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/zed
sudo --non-interactive apparmor_parser --skip-kernel-load --show-cache /etc/apparmor.d/zed
sudo --non-interactive grep --line-regexp 'zed (enforce)' /sys/kernel/security/apparmor/profiles
systemctl show --property=ActiveState,UnitFileState,SubState zfs-zed.service
```

The parser wrote `/etc/apparmor/earlypolicy/201bfc12.0/zed` and then printed `Cache hit` for that file.
The profile list reported `zed (enforce)`.
The local file read `root:root 644`.
Its SHA-256 was `0fea0561e4389c9e5629894be95d6e7e342d0f7270039aac084bdb34e4f7f618`.
The manager reported `ActiveState=inactive`,
`SubState=dead` and `UnitFileState=disabled`.

To restore the absent file while the service is still inactive,
verify the owner and digest against this record.
If they differ,
preserve the later edit.
For the recorded file alone use these commands.

```bash
# /etc/apparmor.d/local/zed
sudo --non-interactive rm -- /etc/apparmor.d/local/zed
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/zed
```

Workstation delivery and owner review remain open.
Do the [live delivery check][live-cutover] in the chosen window.

[zed-profile-choice]: ../decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md
[guest-worktree-checks]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md
[live-cutover]: ../runbook/zfs-checkout-migration-and-boot-setup.md#start-event-delivery-in-the-chosen-window

## Local rules widened for the day's denials at 2026-12-14T20:07:08-05:00

On 2026-12-14 the owner wrote:
"Update/widen my permanent apparmor rules."
That came after a session working on DNS met an `nft` denial and fed its ruleset through standard input instead
([the DNS record](ivpn-3-15-dns-setting-and-systemd-resolved-dns-over-tls.md)).
The survey read every `apparmor="DENIED"` line in `/var/log/audit/audit.log` and its four rotated files,
which began at 2026-12-14T08:40:04-05:00,
grouped by profile,
operation,
path and mask.
Each rule in section `Local rules widened for the day's denials at 2026-12-14T20:07:08-05:00` answers one group;
the comment above each rule in the installed file names the group and its count.

```apparmor
# /etc/apparmor.d/local/nft (appended)
capability dac_read_search,
@{HOME}/{,**} r,
# /etc/apparmor.d/local/man (new)
/opt/rustup/toolchains/*/share/man/{,**} r,
# /etc/apparmor.d/local/git (appended)
/opt/rustup/toolchains/*/bin/ r,
# /etc/apparmor.d/local/helium (appended)
@{sys}/devices/virtual/dmi/id/{bios,board}_vendor r,
@{bin}/xdg-{desktop-menu,icon-resource} r,
# /etc/apparmor.d/local/lsb-release (appended)
/etc/{nsswitch.conf,passwd} r,
# /etc/apparmor.d/local/kscreenlocker_greet (new)
owner @{tmp}/.org.chromium.Chromium.* r,
# /etc/apparmor.d/local/kscreenlocker_greet_worker (new)
/dev/udmabuf rw,
# /etc/apparmor.d/local/wl-copy (new)
@{bin}/xdg-mime rPx,
# /etc/apparmor.d/local/systemd-coredump (appended)
@{HOME}/** r,
# /etc/apparmor.d/local/systemd-analyze (appended)
owner @{HOME}/{,**} r,
# /etc/apparmor.d/local/systemd-detect-virt (new)
ptrace (read) peer=pacman,
# /etc/apparmor.d/local/gh (appended)
owner @{tmp}/gh-artifact.@{int}.zip rw,
```

What each answers:

- `nft`:
  root `nft --file` on a ruleset under the account's mode-0700 home was refused `dac_read_search`,
  then `dac_override`;
  `dac_read_search` alone was enough,
  and the file rule lets it read the ruleset or an `include` folder.
- `man` and `git`:
  man-db turns each `PATH` folder into a manual folder and Git lists each `PATH` folder;
  both were refused a rustup toolchain under `/opt/rustup`,
  which the host does not have,
  so the processes ran inside another mount namespace (a container or sandbox).
- `helium`:
  the DMI vendor names,
  and the xdg-utils scripts it starts for its desktop entry and icons reading themselves.
- `lsb-release`:
  `/etc/nsswitch.conf` and `/etc/passwd`.
- `kscreenlocker_greet`:
  its image loader and a media cover Helium shares as `/tmp/.org.chromium.Chromium.*`;
  its `worker` child:
  an inherited `/dev/udmabuf` handle.
- `wl-copy`:
  running `xdg-mime`,
  which has its own profile.
- `systemd-coredump`:
  crashed programs built under a worktree's `target` folder and under agent scratch.
- `systemd-analyze`:
  a generated-units folder under `~/.local/state`.
- `systemd-detect-virt`:
  reading pacman's process from a pacman hook.
- `gh`:
  creating a downloaded artifact's zip in `/tmp`.

Left alone,
with the reason:

- `zed` (`/dev/tty`):
  the event scripts get no terminal.
  Its ptrace reads of confined processes and its lookups in other mount namespaces are allowed since 2026-12-17,
  in the sections "The holder scan reads confined processes too" and "The holder scan reads other mount namespaces".
- `lsb-release` creating `monochromatic-shadow-start-names-1000` folders through `find` under `~/.cache`,
  `/tmp` and agent scratch,
  and opening probe homes under agent scratch:
  that is the search-shadow launcher writing its state from inside the caller's confinement,
  in fallback places outside the `@{run}` folder the existing `local/lsb-release` rules allow,
  mostly from Codex test sandboxes;
  the launcher's own session owns that design.

Verification:
each rule that a probe on the host can reach was reproduced before the change and passed after it,
with `aa-exec --profile <profile> -- <reader>`
(`cat`,
`head`,
`ls` or `touch` on the denied path;
the lock-screen probe used a file of the same name shape made for it and deleted after).
Before:
`helium`,
`lsb-release`,
`systemd-analyze`,
`gh`,
`kscreenlocker_greet` and `systemd-coredump` exited non-zero,
and the audit log recorded the same denial shapes as the survey;
`sudo nft --check --file` on the home ruleset exited 1.
After:
all exited 0,
and no new denial named those profiles.
Not reproduced:
`man` and `git` (no `/opt/rustup` on the host),
`wl-copy` (a probe would replace the owner's clipboard),
the lock-screen worker's `/dev/udmabuf` and `systemd-detect-virt`'s ptrace.
Every touched profile listed `(enforce)` in `/sys/kernel/security/apparmor/profiles` afterwards.
`systemd-coredump` loads from `systemd-coredump.apparmor.d`
(the `disable` folder links the other file,
and the parser printed `Skipping profile in /etc/apparmor.d/disable: systemd-coredump`),
so that file is the one to reload.
The earlier batches' `append-a-batch-of-local-rules-and-load.ts` lived in scratch and no longer exists
(no file of that name in the repository on 2026-12-14),
so this batch was installed by hand:
each `local/` file was written whole with `sudo install --mode=0644` and its profile reloaded.
In real use afterwards,
`sudo nft --file` loaded a counting table from a file under `~/temp/agent` for the DNS check.

```sh
sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/<profile>
sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/systemd-coredump.apparmor.d
```

The owner kept the whole-home reads of `nft`,
`systemd-coredump` and `systemd-analyze` on 2026-12-14,
answering "Keep wide" when offered rules narrowed to the denied paths.

Restore:
delete each block under its `# 2026-12-14` comment
(`local/man`,
`local/kscreenlocker_greet`,
`local/kscreenlocker_greet_worker`,
`local/wl-copy` and `local/systemd-detect-virt` were new and hold only that block),
then reload the profile.

## Local rules for programs that AppArmor 5 newly confines at 2026-12-15T06:52:48-05:00

AppArmor 5.0.2 brought enforcing profiles for `curl`,
`tar` and `ssh-keyscan`,
which ran unconfined under 4.1.8.
Claude Code added three files:

- `local/tar`:
  `capability fsetid`,
  `setfcap` and `mknod`.
  Without them root's `tar`,
  also in rootless containers,
  drops setgid bits with exit status 0,
  and cannot restore file capabilities or device nodes.
- `local/curl`:
  `file rw /**` and `capability dac_override`.
  Without them `curl --output` fails outside home directories and `/tmp`,
  also in rootless containers,
  and `--unix-socket` fails.
  The profile's refusal of `~/.ssh` still holds.
- `local/ssh-keyscan`:
  `owner` reads under home directories and `/tmp`,
  for `ssh-keyscan -f`.

At 2026-12-15T06:57:38-05:00 Claude Code added `local/busctl`,
on the owner's "Allow the popup" for the reboot notice of CachyOS.
It lets `busctl` start `systemd-run` under that program's own profile and send it `cont` and `term`.
Keep both rules:
without the signal rule `busctl` waits without end and pacman waits with it.

At 2026-12-15T07:10:05-05:00 Claude Code widened `local/fusermount`,
on the owner's "Make it work" for profile-sync-daemon.
Its rules named Chromium's folders only.
A leftover `~/.config/vivaldi` gave the service a second browser to manage,
`fusermount` refused that overlay,
and the service then undid every one:

```text
fusermount3: mount failed: Permission denied
fuse-overlayfs: cannot mount: Operation not permitted
 Error: Failed to mount /run/user/1000/psd/user-vivaldi
 Error: Sync of vivaldi failed, undoing this start
```

It stopped this way at both logins of 2026-12-09 and at the login of 2026-12-15.
Three rules replace the nine for Chromium:

```apparmor
# /etc/apparmor.d/local/fusermount
mount fstype={fuse,fuse.*} -> @{run}/user/@{uid}/psd/*/,
umount @{run}/user/@{uid}/psd/*/,
owner @{run}/user/@{uid}/psd/{,**} rw,
```

The service's own program ran on throwaway profiles in a separate home folder.
With the old rules it failed as at login.
With the new ones it mounted seven overlays,
Firefox ran on one of them under its enforcing profile,
the hourly copy and the stop succeeded,
the files written meanwhile were on disk afterwards,
and no denial was logged.
The service was not started on the real profiles:
that happens at the next login.
Tradeoff:
`fusermount` may mount any FUSE file system in the account's own `psd` folder,
and a crash can lose up to an hour of browser changes.

At 2026-12-15T15:55:57-05:00 Claude Code widened `local/fusermount` again,
for the pCloud console client of [the backup runbook](../runbook/turn-the-workstations-kopia-backup-back-on.md),
on the owner's "You run everything."
of that day and the standing "Always widen apparmor".
The client mounts its FUSE drive at `/mnt/pcloud`.
`fusermount`,
the setuid helper of `fuse2 2.9.9-6`,
reads the mount point as root to see that it is empty before it mounts,
and the profile's own rules cover that read only for the folder's owner and only for folders below a folder of `/mnt`:
`@{MOUNTS}` is `@{MOUNTDIRS}/*/` with `/mnt/` among the `@{MOUNTDIRS}`,
so `@{MOUNTS}/**/` begins one folder deeper than `/mnt/pcloud/`.
The owner's first login by hand at 15:54:31 therefore reached `status is READY` and printed,
for each try:

```text
fusermount: failed to open mountpoint for reading: Permission denied
```

`/var/log/audit/audit.log` held the denial twice,
for profile `fusermount`,
operation `open`,
name `/mnt/pcloud/`,
denied mask `r`,
with the file system user `root` and the object's owner the account.
Three rules were appended:

```apparmor
# /etc/apparmor.d/local/fusermount (appended)
/mnt/pcloud/ r,
mount fstype={fuse,fuse.*} -> /mnt/pcloud/,
umount /mnt/pcloud/,
```

The file was written whole with `sudo install --mode=0644` and the profile reloaded with
`sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/fusermount`.
At 15:56:23 `systemctl --user start pcloud.service` mounted the drive:
`mountpoint /mnt/pcloud` printed `/mnt/pcloud is a mountpoint` two seconds later,
and the audit log holds no denial naming `pcloud` after the reload.
Only the read was seen denied;
the mount and unmount rules were added with it because the profile's own patterns do not reach this folder either,
and the mount succeeding after the change cannot say which of the three it needed.
Tradeoff:
`fusermount` may mount a FUSE file system at this one folder for any account that can write to it.

A limit met while reading the log:
on this machine `/var/log/audit/audit.log` filled its 8 MiB and rotated about every four minutes that afternoon,
with four older files kept,
so a denial older than about twenty minutes was already gone.
An empty search of that log says nothing about an earlier hour.

Measurements and tradeoffs:
[the AppArmor 5 upgrade record](cachyos-apparmor-5-upgrade-blocked-by-the-apparmor-d-git-version-cap.md).

## Status

Current-boot repairs are measured.
The final enforcement cold boot and owner review remain open.
This is a local deployment record,
not an upstream bug report or a claim that every profile is enforcing.

The rollout uses the broad `apparmor.d` collection at commit `5c34009a6ea104831c9a91a578f9255dbb289fe2`,
with `default enforce`,
`include default`,
`reload yes`,
and `fsp no`.
Package complain and unconfined exceptions remain intentional.

## Symptom

Default enforcement exposed independent workload failures:

- Sanoid 2.3.0 exited with status 2 after snapshot creation.
  Its journal said
  `Timed out waiting for subprocesses to start at /usr/share/perl5/vendor_perl/Capture/Tiny.pm line 271.`
- `checkupdates` 1.13.1 could not create the `local` symlink selected by Cachy-Update 4.4.7.
  The parent user service could still exit 0 with an empty or misleading package comparison.
- `aa-install` and `aa-mode` were denied their transient scope's `cpu.max` file during Go runtime initialization.
- Incus 7.6.0 could launch no test instance because `apparmor_parser` was denied its generated
  cache's `.features` file.
- Git could not create source-audit directories beneath `~/temp/agent`.
- Helium was denied `/etc/os-release` and initially used Chromium's configuration and cache directory names.
  Its crashpad child was denied the real `net.imput.helium/Crash Reports` paths.
- The existing KeePassXC 2.8.0 process repeatedly failed to read `~/Plain/main.kdbx`,
  and its file picker later could not enter `~/Plain` itself.
- qBittorrent 5.3.1 stopped at every start from 2026-12-06T04:09:42-05:00 with
  `An unrecoverable error occurred.` and `database is locked Unable to execute statement.`
  It had also been unable to save `rss/feeds.json` at both starts that reached that save,
  2026-11-26T01:41:33-05:00 and 2026-12-06T04:19:30-05:00.

These are separate AVCs and workloads.
A successful parent unit,
a loaded profile name,
or an empty later denial query does not prove that any of them succeeded.

## Root cause

### Sanoid uses two different temporary filename shapes

[Sanoid's snapshot
path](https://github.com/jimsalterjrs/sanoid/blob/8d4abf14b2bf8d6b98fc8e163fa9895486e8cdeb/sanoid#L664-L674)
calls `tee_stderr` around the real `zfs snapshot` operation:

```perl
# sanoid:666-673
my $stderr;
my $exit;
($stderr, $exit) = tee_stderr {
    if ($recursiveFlag) {
        system($zfs, "snapshot", "-r", "$snap");
    } else {
        system($zfs, "snapshot", "$snap");
    }
};
```

Capture::Tiny 0.50 creates a readiness marker before waiting for its tee child.
The [installed
`lib/Capture/Tiny.pm:202-217`](https://fastapi.metacpan.org/v1/source/DAGOLDEN/Capture-Tiny-0.50/lib/Capture/Tiny.pm#:~:text=scalar(%20tmpnam()%20)%20.%20%24%24)
uses this expression:

```perl
# lib/Capture/Tiny.pm:217
$stash->{flag_files}{$which} = scalar( tmpnam() ) . $$;
```

The exact installed module was compared byte for byte with the CPAN 0.50 archive,
not with the newer 0.51 default branch.
Both copies had SHA-256 `229bdb082963bbb29629da2ef61bf151fd0f4705800e45672127ed11162581a8`.

The installed File::Temp 0.2312 defines ten temporary characters,
including underscore,
at `File/Temp.pm:207-223`.
Its [`tmpnam`
implementation](https://github.com/Perl-Toolchain-Gang/File-Temp/blob/bb40d5b960961c5c37503461e6ca0d6759d37675/lib/File/Temp.pm#L1963-L1978)
applies that template:

```perl
# File/Temp.pm:1963-1975
sub tmpnam {
  my $tmpdir = _wrap_file_spec_tmpdir();
  croak "Error temporary directory is not writable"
    if $tmpdir eq '';
  my $template = File::Spec->catfile($tmpdir, TEMPXXX);
  if (wantarray() ) {
    return mkstemp($template);
  } else {
    return mktemp($template);
  }
}
```

The failed AVC `/tmp/2y2FMN44FE102311` contains ten File::Temp characters followed by confined parent PID `102311`,
with `fsuid=0` and `ouid=0`.
The first narrow rule covered only the ten-character file used by `tempfile`,
not the readiness marker with its PID suffix.
Repeated scheduled runs reproduced that same shape.

### Cachy-Update overrides the checkupdates database location

[`checkupdates`](https://github.com/archlinux/pacman-contrib/blob/75d4a70517c649155959d28260198630fcb8fe51/src/checkupdates.sh.in#L132-L134)
normally uses `${TMPDIR:-/tmp}/checkup-db-${UID}/`:

```bash
# src/checkupdates.sh.in:132-134
if [[ -z $CHECKUPDATES_DB ]]; then
    CHECKUPDATES_DB="${TMPDIR:-/tmp}/checkup-db-${UID}/"
fi
```

The stock profile covers that default location.

Cachy-Update's
[`common.sh:24-32`](https://github.com/Antiz96/arch-update/blob/1010a4ea6b5597a1d7dbc938dbe9d6a5af7cc7dd/src/lib/common.sh#L24-L32)
instead sets a runtime prefix:

```bash
# src/lib/common.sh:24-32
statedir="${XDG_STATE_HOME:-${HOME}/.local/state}/${name}"
tmpdir="${XDG_RUNTIME_DIR:-/run/user/$UID}/${name}"
mkdir -p "${statedir}" "${tmpdir}" || exit 16
checkupdates_db_tmpdir_prefix="${tmpdir}/checkupdates-"
```

Its
[`check.sh:18-26`](https://github.com/Antiz96/arch-update/blob/1010a4ea6b5597a1d7dbc938dbe9d6a5af7cc7dd/src/lib/check.sh#L18-L26)
adds five `mktemp` characters and exports the override:

```bash
# src/lib/check.sh:18-26
checkupdates_db_tmpdir=$(mktemp -d "${checkupdates_db_tmpdir_prefix}XXXXX")
if [ -z "${no_version}" ]; then
    CHECKUPDATES_DB="${checkupdates_db_tmpdir}" checkupdates > "${statedir}/last_updates_check_packages"
else
    CHECKUPDATES_DB="${checkupdates_db_tmpdir}" checkupdates | awk '{print $1}' > "${statedir}/last_updates_check_packages"
fi
```

The installed `check.sh` matches tag `v4.4.7` byte for byte.
Installed `common.sh` differs only in CachyOS tray-icon names;
the allocation lines match.

### Go retains the current cgroup quota descriptor

[Go's runtime documentation](https://github.com/golang/go/blob/go1.27.4/src/runtime/cgroup_linux.go#L11-L16) says
startup opens the current cgroup's limit files and keeps them open for the process lifetime:

```go
// src/runtime/cgroup_linux.go:11-16
// cgroup-aware GOMAXPROCS default
//
// At startup (defaultGOMAXPROCSInit), we read /proc/self/cgroup and /proc/self/mountinfo
// to find our current CPU cgroup and open its limit file(s), which remain open
// for the entire process lifetime. We periodically read the current limit by
// rereading the limit file(s) from the beginning.
```

The cgroup-v2 branch of
[`OpenCPU`](https://github.com/golang/go/blob/go1.27.4/src/internal/runtime/cgroup/cgroup_linux.go#L93-L106)
opens `cpu.max` read-only and stores the descriptor:

```go
// src/internal/runtime/cgroup/cgroup_linux.go:93-106
case 2:
    n2 := copy(base[n:], v2MaxFile)
    path := base[:n+n2]
    maxFD, errno := linux.Open(&path[0], linux.O_RDONLY|linux.O_CLOEXEC, 0)
    if errno != 0 {
        return CPU{}, errSyscallFailed
    }
    c := CPU{version: 2, quotaFD: maxFD, periodFD: -1}
    return c, nil
```

The packaged `golang-strict` abstraction covered `system.slice/*.service/cpu.max`,
but not the observed transient `system.slice/*.scope/cpu.max`.
This is a descriptor-lifetime behavior,
so command success or missing AVCs is weaker evidence than inspecting the real process's open descriptor.

### Incus generates a separate parser profile and cache tree

Incus's
[`InstanceLoad`](https://github.com/lxc/incus/blob/8f5e6c2235f6424ec59d3dc06f12e344a4a416e2/internal/server/apparmor/instance.go#L61-L77)
creates the namespace,
generates the instance profile,
then loads it:

```go
// internal/server/apparmor/instance.go:61-77
func InstanceLoad(sysOS *sys.OS, inst instance, extraBinaries []string) error {
    if inst.Type() == instancetype.Container {
        err := createNamespace(sysOS, InstanceNamespaceName(inst))
        if err != nil {
            return err
        }
    }
    err := instanceProfileGenerate(sysOS, inst, extraBinaries)
    if err != nil {
        return err
    }
    err = loadProfile(sysOS, instanceProfileFilename(inst))
    if err != nil {
        return err
    }
    return nil
}
```

Its
[`loadProfile`](https://github.com/lxc/incus/blob/8f5e6c2235f6424ec59d3dc06f12e344a4a416e2/internal/server/apparmor/apparmor.go#L65-L76)
invokes `apparmor_parser` with the generated cache and profile directories.
The measured AVC named `/var/lib/incus/security/apparmor/cache/48da56f3.0/.features`,
not the system early-policy cache.

The host-init label includes the generated outer profile and the named namespace.
[`driver_lxc.go:1085-1090`](https://github.com/lxc/incus/blob/8f5e6c2235f6424ec59d3dc06f12e344a4a416e2/internal/server/instance/drivers/driver_lxc.go#L1085-L1090)
appends `//&:<instance namespace>:` when stacking is available.
Consequently,
an inner guest `unconfined` label is not sufficient evidence of a missing outer profile.

### KeePassXC's selected database is outside the stock password-store path

The stock KeePassXC profile grants `*.kdbx*` beneath `@{user_passwordstore_dirs}`.
This host leaves
that variable at `.password-store`,
while the selected existing database is `~/Plain/main.kdbx`.

[KeePassXC 2.8.0's
`performSave`](https://github.com/keepassxreboot/keepassxc/blob/1c2f23ef5914c0f442a00533def1689857afb5a7/src/core/Database.cpp#L358-L395)
uses `QSaveFile` for atomic saves:

```cpp
// src/core/Database.cpp:358-382
bool Database::performSave(const QString& filePath, SaveAction action, const QString& backupFilePath, QString* error)
{
    if (!backupFilePath.isNull()) {
        backupDatabase(filePath, backupFilePath);
    }
    QFileInfo info(filePath);
    auto createTime = info.exists() ? info.birthTime() : QDateTime::currentDateTime();
    switch (action) {
    case Atomic: {
        QSaveFile saveFile(filePath);
        if (saveFile.open(QIODevice::WriteOnly)) {
            HashingStream hashingStream(&saveFile, QCryptographicHash::Md5, kFileBlockToHashSizeBytes);
            if (!hashingStream.open(QIODevice::WriteOnly)) {
                return false;
            }
            if (!writeDatabase(&hashingStream, error)) {
                return false;
            }
            saveFile.setFileTime(createTime, QFile::FileBirthTime);
            if (saveFile.commit()) {
                m_fileBlockHash = hashingStream.hashingResult();
                return true;
            }
        }
```

The current local rule covers the database basename and same-basename save or temporary suffixes.
Real database reads are proven.
A later AVC named the directory `~/Plain/` itself,
so the picker also needs directory-only read access.
A save and rename at that path has not been exercised against a disposable database,
so this remains an explicit verification limit.

### Helium and Git require deployment-specific boundaries

The custom Helium profile originally inherited Chromium's configuration and cache directory variables.
That did not match this package's real `.config/net.imput.helium` and `.cache/net.imput.helium` paths.
`/etc/os-release` is root-owned,
so an `owner` qualifier would not match its `ouid=0` read.

Git's source-audit denials were confined to the private source-audit workspace.
A later signed commit also failed on `/tmp/.git_signing_buffer_tmpM40r71`.

[Git 2.56.1's SSH signing
path](https://github.com/git/git/blob/03b41523c576f26ad34085378717a0c1b287470f/gpg-interface.c#L1092-L1112)
creates that exact six-character buffer,
writes it,
and passes it to the signer:

```c
// gpg-interface.c:1092-1112
buffer_file = mks_tempfile_t(".git_signing_buffer_tmpXXXXXX");
if (!buffer_file) {
    error_errno(_("could not create temporary file"));
    goto out;
}
if (write_in_full(buffer_file->fd, buffer->buf, buffer->len) < 0 ||
    close_tempfile_gently(buffer_file) < 0) {
    error_errno(_("failed writing ssh signing key buffer to '%s'"),
                buffer_file->filename.buf);
    goto out;
}
strvec_pushl(&signer.args, use_format->program,
             "-Y", "sign", "-n", "git", "-f", ssh_signing_key_file,
             NULL);
```

At `gpg-interface.c:1128-1130`,
Git appends `.sig` and reads that signature file.
It later removes both temporary paths.
This does not justify access to every personal directory,
arbitrary temporary files,
or execution of repository hooks and build outputs.

Granting only the buffer exposed the next AVC:
`operation="exec" profile="git" name="/usr/bin/ssh-keygen" requested_mask="x"`.
An unlisted executable inside this confined Git profile does not automatically receive an unconfined fallback.
The narrow repair transitions only `ssh-keygen` to its existing enforcing profile and grants the
same buffer and `.sig` paths there.

Auto-push then reached a different missing profile:
managed Git declares `@{bin}/gh px`,
but no packaged `gh` target exists.
The AVCs were `profile transition not found` for exec and a read denial on `/usr/bin/gh`.

GitHub CLI 2.105.0's [keyring
wrapper](https://github.com/cli/cli/blob/e1219499a578b69e3437adaa31cd60614e23c802/internal/keyring/keyring.go#L36-L47)
uses the system keyring through its `Get` function:

```go
// internal/keyring/keyring.go:36-47
func Get(service, user string) (string, error) {
    ch := make(chan struct {
        val string
        err error
    }, 1)
    go func() {
        defer close(ch)
        val, err := keyring.Get(service, user)
        ch <- struct {
            val string
            err error
        }{val, err}
    }()
```

Its [Git client](https://github.com/cli/cli/blob/e1219499a578b69e3437adaa31cd60614e23c802/git/client.go#L80-L93)
executes Git with the caller's standard streams:

```go
// git/client.go:80-93
cmd := exec.CommandContext(ctx, c.GitPath, args...)
cmd.Stderr = c.Stderr
cmd.Stdin = c.Stdin
cmd.Stdout = c.Stdout
return &Command{cmd}, nil
```

After keyring access and the real push reached the repository,
Git denied this repository's own `.git/hooks/pre-push`.
The hook is a POSIX shell script that runs `git lfs pre-push "$@"`.
The exact own-hook inherit-exec rule is separate from third-party hook and build-output policy.

The follow-up auto-push also produced `/proc/154971/cgroup`,
with `comm="git-lfs"` and `ouid=0`.
Git LFS 3.8.1 is built with Go 1.27.3-X:nodwarf5.
The Go runtime source cited in `Go retains the current cgroup quota descriptor` resolves the current cgroup from
`/proc/self/cgroup` before opening its CPU limit.
That root-owned proc file requires no `owner` qualifier.
The local rule covers only this proc read;
any subsequent cgroup-file denial requires its own evidence.

After the proc repair,
Git LFS produced an owner-matched `/proc/<pid>/mountinfo` denial.
It also requested execution of this repository's cached build
`.cache/wrapper-built-by-cargo-from-main-ee0cf2268b-2026-11-22/monochromatic-git-policy-cli`.
At the time the active `git` command resolved through this exact owner-managed wrapper.
Only that binary received inherit-exec permission.
The grants were retired on 2026-12-13T03:08:29+00:00.
A rebuilt wrapper needs a new review.
Third-party build output gets no general grant.

One read this profile does not grant,
and the reading a round took instead of a new rule,
is named in [a Git hook under `git` cannot read a command line](apparmor-git-profile-denies-another-process-command-line.md).

### Loopback SSH forwarding and picker state

The SSH profile's stock `abstractions/network/out/ssh` grants outbound port 22 access,
not local bind.
Reverse forwarding repeatedly failed with `operation="bind"` and loopback source addresses.
The upstream [loopback TCP
abstraction](https://github.com/roddhjav/apparmor.d/blob/5c34009a6ea104831c9a91a578f9255dbb289fe2/apparmor.d/abstractions/network/lo/tcp#L11-L12)
shows the appropriate address-scoped rule shape:

```text
# abstractions/network/lo/tcp:11-12
network (accept bind listen send receive) inet stream ip=127.0.0.1,
network (connect send receive) inet stream peer=(ip=127.0.0.1),
```

KeePassXC's file picker also exercised directory traversal,
KIO bookmark and service-menu state,
anonymous sockets,
its own proc mount table,
thread names,
and its XDG state directory.
These are separate from the selected database permission.
The installed AppArmor manual states that a trailing slash matches directories;
recursive directory-only rules do not grant file contents.

GitHub CLI's own `px` transition to Git worked,
but it then needed the same exact owner-managed policy-wrapper exec path already granted to Git.
Helium's existing KeePassXC integration needed only its native-messaging JSON in `google-chrome/NativeMessagingHosts`.

### qBittorrent's SQLite resume database and RSS feeds file

The stock `qbittorrent` profile grants qBittorrent's data folder `rwl` without `k`,
so SQLite's locks on `torrents.db` fail and SQLite reports `database is locked`;
its configuration folder rule allows link targets only at the top level,
so the atomic save of `rss/feeds.json` fails.
The call chain with source excerpts,
the harness and catalogs,
the reproduction workflow and the upstream filing audit are in
`doc/troubleshooting/apparmor-d-qbittorrent-denies-sqlite-locks-and-the-rss-feeds-save.md`.

## Verification

### Versions and evidence scope

The measured host runs AppArmor 4.1.8-2.1,
Sanoid 2.3.0-2,
Capture::Tiny 0.50-4,
File::Temp from Perl 5.44.0-1.1,
Cachy-Update 4.4.7-1,
pacman-contrib 1.13.1-1.2,
Go 1.27.4-X:nodwarf5,
Incus 7.6.0-1.1,
KeePassXC 2.8.0-4.1,
Git 2.56.1-1.1,
Git LFS 3.8.1-1.1 with Go 1.27.3-X:nodwarf5,
GitHub CLI 2.105.0-1,
and the custom confined Helium package.

Evidence is under `~/temp/agent/apparmor-full-system-cachyos-2026-11-17/`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).
Reports marked `ownerAcceptance: false` are not final approval.

### Failing catalog

- An isolated `AppArmorProfile=sanoid` `tee_stderr` fixture timed out when only the ten-character
  File::Temp rule was installed.
  The AVC contained ten random characters followed by the parent PID.
- A ten-character-only Sanoid `tempfile` fixture was insufficient even though create,
  write,
  read,
  and delete succeeded for that different operation.
- The unchanged native `arch-update.service` denied `checkupdates` creation of
  `/run/user/1000/arch-update/checkupdates-1fHIo/local`.
- A harness-generated six-character `checkupdates-cMs5PD` directory remained denied after the
  five-character rule was installed.
  This was an incorrect fixture,
  not a reason to broaden the rule.
- An `ALLOWED`-only matcher missed explicitly audited successful KeePassXC operations.
  The kernel emitted `AUDIT` with paired `SYSCALL success=yes` instead.
- The first Incus namespace-assertion run completed its workload and cleanup,
  then failed the report writer's no-clobber guard.
  That was not a guest-confinement failure.
- A signed documentation commit initially failed with `fatal: failed to write commit object`.
  The corresponding AVC named `/tmp/.git_signing_buffer_tmpM40r71`;
  this was not a repository ownership problem.
  After the buffer rule,
  the next attempt failed with `fatal: cannot exec 'ssh-keygen': Permission denied`,
  with a separate exec AVC.
  The two denials required separate evidence.
- The first auto-push failed because `/usr/bin/gh` had no transition target.
  After a custom `gh` profile succeeded at `gh auth status`,
  the real push failed on this repository's own `pre-push` hook.
  The follow-up auto-push also recorded Git LFS's `/proc/154971/cgroup` denial,
  followed by `mountinfo` and exact policy-wrapper exec denials.
  These were new workflow stages,
  not repeats of the signing-buffer incident.

### Passing catalog

- The corrected Sanoid tee fixture returned exact captured stderr.
  The already-scheduled 14:00 EST `sanoid.service` exited 0,
  and direct `zfs list -t snapshot` queries confirmed all three reported snapshots.
- `verify-sanoid-narrow-tempfile.ts sanoid-narrow-tempfile-readback` proved nonempty readback and
  deletion while the same confined PID's `/proc/<pid>/attr/current` read remained denied.
- `verify-checkupdates-runtime-database.ts` used native five-character `mktemp` allocation,
  confirmed raw target `/var/lib/pacman//local`,
  canonical target `/var/lib/pacman/local`,
  nonempty synchronized databases,
  package comparisons,
  and fixture removal.
- `verify-go-cpu-quota-descriptor.ts` observed each real enforcing helper with the expected scope's `cpu.max` open.
  Descriptor contents matched direct quota reads.
- The strengthened Incus workload proved the exact outer enforcing profile,
  namespace presence during the workload,
  nonzero host UID/GID mappings,
  payload readback,
  and namespace and profile removal afterward.
- KeePassXC remained enforcing and produced audited successful opens of its existing database.
  After the later directory denial,
  PID 4823 opened `~/Plain/` with paired `SYSCALL success=yes`
  and a returned directory descriptor.
- Fresh Helium rendered Example Domain with renderer seccomp filtering and no unexpected unconfined helper.
  Audited events proved its OS-release read,
  existing crash-report reads,
  settings read/write opens,
  and lock-file operations.
  It did not create a new crash dump.
- After the picker/state and loopback rules,
  the credential helper,
  real Git push,
  and `man setpci` succeeded,
  and no new denials appeared after 2026-11-23T20:47:39Z.
  The selected database directory is traversable without making unrelated file contents readable by that rule alone.
- Signed commits `02f5e836951eaa990e1c6e3f88e5017b51e39d0b`,
  `778f7c5f9bbc5a0cacbdc7ac480bc31f4f360e3a`,
  `d189b6f6d0355cd41c377d1fdfc4b68aff043668`,
  and `2a6969039952edf5564c8f384f03ea9ad4aa7737` reached `main`.
  `gh auth status` read the existing keyring credential through the enforcing custom profile,
  and `git ls-remote` returned the same commit hashes.
  The push also exercised the exact own Git LFS hook.

## Verified workarounds

Install only the measured local rules and reload the affected profile.
Rebuild the complete early-policy cache after all local edits.

### systemd-oomd reading the cgroup tree

During the whole gate of 2026-11-24T01:57:53Z to 02:51:53Z,
with six guests and Rust builds beside it,
the audit log held 224 denials for each of eleven cgroup folders,
all `systemd-oomd` opening a folder under `/sys/fs/cgroup/` for read
(`list-denials-in-a-window.ts` over that window).
Its journal repeated "Considered 0 cgroups for killing,
top candidates were:",
and `oomctl` listed only `/system.slice` and `.../app.slice` with "Swap Usage:
0B" while 47.5 GiB of swap was in use and 1,964 MiB of memory was available.
So under enforcement the daemon meant to end a runaway cgroup before memory runs out could choose none.
On 2026-11-22,
before enforcement,
it read the cgroups
(`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
"Nothing shed load").

```text
# /etc/apparmor.d/local/systemd-oomd
  /sys/fs/cgroup/ r,
  /sys/fs/cgroup/** r,
```

The owner answered "Add the read rule now (Recommended)" on 2026-11-24
(`doc/decision/cli-git-zfs-the-zed-hook-name-selects-a-root-mode-and-oomd-reads-cgroups.md`);
the lines were appended with a comment naming that answer,
and `sudo apparmor_parser --replace /etc/apparmor.d/systemd-oomd` reloaded the profile and wrote its early-policy cache.
Afterwards `oomctl` listed the account's app cgroups one by one.
Tradeoff:
the daemon may read every cgroup file,
which is what it is for;
it gains no write.

### Sanoid temporary files

```text
# /etc/apparmor.d/local/sanoid
owner /tmp/[0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z] rw,
owner /tmp/[0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z][0-9A-Z_a-z]@{pid} rw,
```

Tradeoff:
these owner-matched flat paths cover the installed File::Temp character set and Capture::Tiny PID suffix.
They do not cover other temporary directories or arbitrary filenames.

### Cachy-Update database location

```text
# /etc/apparmor.d/local/checkupdates
owner @{run}/user/@{uid}/arch-update/checkupdates-@{rand4}@{c}/ w,
audit owner @{run}/user/@{uid}/arch-update/checkupdates-@{rand4}@{c}/local w,
```

Tradeoff:
the five-character shape is specific to the installed wrapper.
Pacman remains complain,
so this is not proof of enforcing pacman confinement.
Remove the audit qualifier after final evidence collection if routine audit volume is unwanted.

### Go quota descriptors

```text
# /etc/apparmor.d/local/aa-install and /etc/apparmor.d/local/aa-mode
owner @{sys}/fs/cgroup/system.slice/*.scope/cpu.max r,
```

Tradeoff:
each helper can read any flat scope's quota beneath `system.slice`,
not only its current scope.
The rule does not cover nested scopes or other cgroup files.
Keep it profile-local instead of broadening every Go application through the shared abstraction.

### Incus parser paths

```text
# /etc/apparmor.d/local/apparmor_parser
owner /var/lib/incus/security/apparmor/profiles{,/**} r,
owner /var/lib/incus/security/apparmor/cache{,/**} rw,
```

Tradeoff:
the parser can write Incus's generated cache tree.
This does not unconfine the Incus controller or remove the guest's outer profile.
The strengthened workload must prove namespace creation and cleanup independently.

### KeePassXC selected database

```text
# /etc/apparmor.d/local/keepassxc
audit owner "@{HOME}/Plain/" r,
audit owner "@{HOME}/Plain/main.kdbx*" rwl,
```

The picker also uses these measured state and process boundaries:

```text
# /etc/apparmor.d/local/keepassxc
owner @{HOME}/**/ r,
owner @{user_state_dirs}/keepassxc/ rw,
owner @{user_state_dirs}/keepassxc/* rwl,
owner @{user_share_dirs}/user-places.xbel* rwl,
owner @{user_config_dirs}/kservicemenurc{,.*} r,
owner @{run}/user/@{uid}/#@{int} rw,
@{PROC}/@{pid}/mountinfo r,
@{PROC}/@{pid}/mounts r,
@{PROC}/@{pid}/task/@{pids}/comm w,
@{run}/udev/data/b{8:0,259:1} r,
```

Tradeoff:
recursive directory traversal exposes names and metadata throughout the home directory but not file contents.
The state,
socket,
proc,
and observed udev metadata grants are separate and do
not make the selected database or other personal files generally readable.
KeePassXC save behavior at the selected database path remains unexercised.

### Loopback SSH forwarding

```text
# /etc/apparmor.d/local/ssh
network (bind listen accept send receive) tcp ip=127.0.0.1,
network (bind listen accept send receive) tcp ip=::1,
```

Tradeoff:
this permits SSH listeners and accepted streams on any loopback TCP port,
not arbitrary non-loopback listeners.
Outbound SSH remains governed by the stock outbound abstraction.
This is needed for dynamic reverse-forward ports;
granting only one historical port would be too narrow.

### qBittorrent resume database and RSS feeds file

```text
# /etc/apparmor.d/local/qbittorrent
owner @{user_share_dirs}/{,data/}qBittorrent/torrents.db{,-shm} k,
owner @{user_config_dirs}/qBittorrent/** l -> @{user_config_dirs}/qBittorrent/**/#@{int},
```

`torrents.db-shm` has no measured denial:
SQLite also locks it in WAL mode,
and no run reached WAL mode before the rule.
Each rule parsed with `apparmor_parser --skip-kernel-load --skip-cache`
and loaded with `apparmor_parser --replace /etc/apparmor.d/qbittorrent`,
the lock rule at 2026-12-06T04:19:13-05:00 and the link rule at 04:20:54.
The empty `torrents.db` was removed before the next start.

A desktop start through `kioclient exec` at 2026-12-06T04:19:30-05:00 ran as `qbittorrent (enforce)`
and created `torrents.db` with its `-wal` and `-shm` files,
`PRAGMA journal_mode` `wal`,
`meta` version 10 and the `meta` and `torrents` tables.
It logged no WAL warning and met no `file_lock` denial after the reload.
A start with `QT_QPA_PLATFORM=offscreen` after the link rule wrote `rss/feeds.json` at 04:21:21,
logged no RSS warning and met no qBittorrent denial after 04:20:54.
Both test instances exited through qBittorrent's SIGTERM handler with `Saving resume data completed.`,
and `PRAGMA integrity_check` then returned `ok`.

Tradeoff:
the lock grant names only the database and its shared-memory file,
and the link grant reaches only temporary `#<number>` names inside qBittorrent's own configuration folder.
Not exercised:
a torrent saved into the SQLite store and loaded again after a restart,
and an RSS feed with entries.
No upstream `apparmor.d` report has been filed;
the filing audit and draft are in
`doc/troubleshooting/apparmor-d-qbittorrent-denies-sqlite-locks-and-the-rss-feeds-save.md`.

### Exact wrapper, native messaging, and small service boundaries

`/etc/apparmor.d/local/gh` grants inherit-exec only to the exact current owner-managed
`monochromatic-git-policy-cli` path already measured for Git.
`/etc/apparmor.d/local/helium` adds read-only access to the existing KeePassXC native-messaging JSON.

Other measured local rules grant `basename` to `man//groff`,
logind's exact `+module:uhid` read and its `OsIndications` write,
the portal's own `memory.pressure`,
and the nested profile-sync-daemon Chromium mountpoints.
DMI reads
and `iw`'s explicit `audit deny capability sys_module` remain unchanged.
Portal pressure writes and
new profile-sync-daemon mount operations are not claimed exercised until their real services repeat them.

### The wrapper link a toolchain install repoints

Note 2026-12-15T18:55:05-05:00:
`toolchain.lock.json` is now `chromapm.lock.json`,
and the `mise run toolchain:...` tasks are the `mise run chromapm:...` tasks,
renamed on 2026-12-14 in `f6f0e0ef8b` (`doc/decision/chromapm-adoption.md`).
Records of earlier moments keep the names of their time.

The rules name one exact wrapper build
(`.cache/wrapper-built-by-cargo-from-main-ee0cf2268b-2026-11-22/monochromatic-git-policy-cli`),
and `.cache/monochromatic-git-policy-cli-bin/git` links to it.
A `mise run toolchain:install` in the main checkout rewrites that link to the locked launcher
`.cache/toolchain-launchers/monochromatic-git-policy-cli`,
which the `gh` profile's inherit-exec rule does not name,
so every `gh` call then fails with `fork/exec .../monochromatic-git-policy-cli-bin/git: permission denied`
while `git` itself keeps working.
The fix is to point the link back at the build the rules name,
which the owner asked for on 2026-11-25:
"Repoint the git link too".
Any later toolchain install in the main checkout undoes that the same way,
and it takes a fresh review of the new binary's path to point the rules at a newer build at all
(`doc/handover/full-system-policy-handover.md`,
"a rebuilt wrapper requires a fresh review").
So the session's `git` is the build of `ee0cf2268b` from 2026-11-22,
whose removals still keep the commit service's journals,
a defect fixed after that build;
the fixed build's `service stop-units-of-removed-worktrees` clears them after each batch.
A toolchain install outside the main checkout repoints only that worktree's own link.

Run the sweep with the fixed build by its absolute path,
never as a bare `git`.
On 2026-11-26T08:50-05:00 the sweep was run as
`systemd-run --user --scope --setenv=PATH=<a folder linking alpha.47 as git first> git monochromatic-git-policy-cli service stop-units-of-removed-worktrees`:
the scope passed that `PATH` to the command (a probe printed it),
but `systemd-run` resolved the bare `git` on its own inherited `PATH`,
so the session link's old build ran,
printed its own wording ("remove it yourself if nothing in it is wanted") and kept 147 journals for `rules-repository`,
"a file this release does not know".
The same command naming `0.6.1-alpha.47`'s link by its absolute path
(`.cache/wrapper-release-0.6.1-alpha.47/`,
the release archive whose sha256 matches the release's digest)
removed 201 journals and left 22 entries in `~/.local/state/monochromatic-git-policy-cli/service/`
(logs in `~/temp/agent/wrapper-alpha-47-release-2026-11-26/keep/`).
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).

#### Since 2026-11-28 the rules name the launcher, and the update owns the link

Written 2026-11-28T17:25:12-05:00.
This subsection replaces the fix stated in this section's first paragraphs,
which stay as the record of 2026-11-25 to 2026-11-28.
The owner chose on 2026-11-28 that the rules follow the toolchain's launcher
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The AppArmor rules follow the toolchain's launcher for the wrapper"),
because the daily toolchain update,
turned back on that day,
rewrites the link at every run.

The launcher is one program,
hard-linked once per tool under `.cache/toolchain-launchers/`.
Started as `monochromatic-git-policy-cli`,
it reads `monochromatic-git-policy-cli.launch` beside it
and starts the locked build under
`~/.local/share/monochromatic-dev/toolchain/cargo-monochromatic-git-policy-cli/current/`,
where `current` is a link to the version's folder.

Appended at 2026-11-28T17:24:15-05:00:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/Monochromatic/.cache/toolchain-launchers/monochromatic-git-policy-cli rix,
owner @{HOME}/Monochromatic/.cache/toolchain-launchers/monochromatic-git-policy-cli.launch r,
owner @{HOME}/.local/share/monochromatic-dev/toolchain/cargo-monochromatic-git-policy-cli/{,**} r,
owner @{HOME}/.local/share/monochromatic-dev/toolchain/cargo-monochromatic-git-policy-cli/*/monochromatic-git-policy-cli-*/monochromatic-git-policy-cli rix,
```

```text
# /etc/apparmor.d/local/gh
owner @{HOME}/Monochromatic/.cache/toolchain-launchers/monochromatic-git-policy-cli px -> git,
```

Both profiles parsed with `apparmor_parser --skip-kernel-load --skip-cache` before anything was loaded,
and `apparmor_parser --replace /etc/apparmor.d/git /etc/apparmor.d/gh` loaded them at 17:24:32.

The proof used a scratch folder whose `git` links to the launcher,
put first in `PATH` for one `gh repo view --json name --jq .name` in the main checkout:

- before the reload,
  with the lines already in the files:
  exit 1,
  `failed to run git: fork/exec <scratch>/bin/git: permission denied`,
  which is the failure this section records;
- after the reload:
  exit 0,
  the repository's name.

The launcher run by its own path answered `monochromatic-git-policy-cli 0.6.1-alpha.44, shadowing git at /usr/bin/git`,
the version the lock named at that moment.
The kernel log of those two minutes held no denial for either profile.
What the proof does not show:
a wrapper started through the launcher by a hook or a test under Git's profile,
and the launcher after the update has moved `current` to a newer version;
both are read from the first denials,
if any,
after the update's install.

The rules that named the build of 2026-11-22 stayed until 2026-12-13T03:08:29+00:00.
See “Retire the superseded Git executable”.

#### Since 2026-11-28 the machine-wide launcher, cargo's Git database and the launcher's lock

Written 2026-11-28T18:50:08-05:00.
The machine-wide toolchain plan was restored on 2026-11-28,
and its row for the wrapper makes the link `~/.local/bin/git`
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Link,
rules first (Recommended)").
The link names the machine-wide launcher,
`~/.local/share/monochromatic-dev/toolchain-global/launchers/monochromatic-git-policy-cli`,
whose `.launch` file names the same build the repository's launcher starts and the machine-wide lock.

Appended to `/etc/apparmor.d/local/git` at 2026-11-28T18:20:59-05:00,
before the install that made the link:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/.local/share/monochromatic-dev/toolchain-global/launchers/monochromatic-git-policy-cli rix,
owner @{HOME}/.local/share/monochromatic-dev/toolchain-global/launchers/monochromatic-git-policy-cli.launch r,
owner @{HOME}/.local/share/monochromatic-dev/toolchain-global/cargo-monochromatic-git-policy-cli/{,**} r,
owner @{HOME}/.local/share/monochromatic-dev/toolchain-global/cargo-monochromatic-git-policy-cli/*/monochromatic-git-policy-cli-*/monochromatic-git-policy-cli rix,
```

and to `/etc/apparmor.d/local/gh` at the same time:

```text
# /etc/apparmor.d/local/gh
owner @{HOME}/.local/share/monochromatic-dev/toolchain-global/launchers/monochromatic-git-policy-cli px -> git,
```

Appended to `/etc/apparmor.d/local/git` at 2026-11-28T18:35:19-05:00:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/.cargo/git/ rw,
owner @{HOME}/.cargo/git/** rwlk -> @{HOME}/.cargo/git/**,
```

The reason is a measured failure.
cargo fetches a tool or a dependency that comes from a Git source by running `git fetch` inside its own database
folder,
`~/.cargo/git/db/<source>`,
with `GIT_DIR` naming it.
The profile allowed no read there,
so Git answered `fatal: not a git repository`,
cargo answered `failed to clone into`,
and two tools of the machine-wide plan failed to install.
The audit log holds the denials:
`open` for reading on `HEAD` nineteen times and on `config` four times.
Asked read-only before the change,
the system's own `git rev-parse --git-dir` called a database cargo had filled on an earlier day no repository;
after the reload it printed the folder.

Appended to `/etc/apparmor.d/local/git` at 2026-11-28T18:37:35-05:00:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/.config/monochromatic-dev/toolchain/toolchain.lock.json r,
```

The machine-wide launcher reads the lock its `.launch` file names before it starts the wrapper.
The proof of the link met that denial once,
and the clone still succeeded,
because the launcher goes on without the lock.

The proof,
at 2026-11-28T18:36:31-05:00 and again after the last rule:
`gh repo clone` of a public repository into a scratch folder outside the repository,
with a `PATH` on which the first `git` is `~/.local/bin/git`,
status 0 both times;
`log` and `status` through the link read the clone;
and the audit log holds no denial of the `gh` or `git` profile after 18:37:35.

Two checks of that evening proved nothing and are corrected here.
After the launcher change of 17:24 and after the reload of 18:20 the session read the kernel log
(`journalctl --dmesg`) and reported no denial.
That log shows none on this machine whatever happens,
as this record's section on reading denials says,
so those two readings could not have shown one.
Read from the audit log,
the window from 17:24 to 18:45 holds these denials of other profiles,
none of which was acted on:

- `lsb-release` refused to read and to start the search shadow's program,
  eleven times each:
  something runs `lsb_release` with a `PATH` on which `rg` or `grep` is the repository's shadow.
- `systemd-coredump` refused to read the program of a crashed process,
  `node` and `rust-lld` of the toolchain,
  so those crash records lack what that read gives.
- `systemd-tmpfiles` refused a lock on the folders of `~/.cargo/build`,
  268 times at 18:31.
- `git//ssh` refused to send and to receive a signal,
  twice each at 17:32.

### Helium and Git

Helium uses the real `net.imput.helium` configuration and cache variables.
Its local OS-release rule is `audit /etc/os-release r,` with no `owner` qualifier.
The crashpad local include audits the existing path and permissions without adding access.

Git's local rules are:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/temp/agent{,/**} rwlk -> @{HOME}/temp/agent{,/**},
@{bin}/ssh-keygen px,
owner @{tmp}/.git_signing_buffer_tmp@{rand6}{,.sig} rw,
owner @{HOME}/Monochromatic/.git/hooks/pre-push rix,
@{PROC}/@{pid}/cgroup r,
owner @{PROC}/@{pid}/mountinfo r,
owner @{HOME}/Monochromatic/.cache/wrapper-built-by-cargo-from-main-ee0cf2268b-2026-11-22/monochromatic-git-policy-cli rix,
```

The signer has the same file boundary in its own profile:

```text
# /etc/apparmor.d/local/ssh-keygen
owner @{tmp}/.git_signing_buffer_tmp@{rand6}{,.sig} rw,
```

The custom `/etc/apparmor.d/gh` profile supplies the existing `px` target without an unconfined helper:

```text
# /etc/apparmor.d/gh
abi <abi/4.0>,
include <tunables/global>
@{exec_path} = @{bin}/gh
@{att} = ""
profile gh /{,usr/}bin/gh {
  include <abstractions/base-strict>
  include <abstractions/consoles>
  include <abstractions/golang-strict>
  include <abstractions/nameservice-strict>
  include <abstractions/ssl_certs>
  include <abstractions/bus-session>
  network inet dgram,
  network inet6 dgram,
  network inet stream,
  network inet6 stream,
  network netlink raw,
  @{exec_path} mr,
  @{bin}/git px,
  /etc/gitconfig r,
  /etc/os-release r,
  owner @{HOME}/.gitconfig* r,
  owner @{user_config_dirs}/git/{,*} r,
  owner @{user_config_dirs}/gh/{,**} rw,
  include if exists <local/gh>
}
```

Tradeoff:
`gh` receives its own config,
keyring,
network,
TLS,
and Git subprocess access.
It has no blanket home or temporary-directory grant.
Git can mutate and lock the private source-audit workspace,
but only this repository's measured `pre-push` receives new inherit-exec permission.
Third-party hooks and build output receive none.
Agents and unprofiled development programs remain unconfined outside these specific profile boundaries.

## What does not work

- A universal `/tmp/*` Sanoid grant works around the immediate denial but discards the
  source-derived filename boundary.
- The ten-character-only Sanoid rule misses the readiness marker's PID suffix and leaves scheduled snapshots failing.
- Raising `PERL_CAPTURE_TINY_TIMEOUT` only changes the wait.
  It does not grant the readiness marker
  and is not a repair.
- Running extra Sanoid snapshot cycles solely for testing is unnecessary and changes real backup state.
  Use the isolated tee fixture and observe the configured timer.
- Broad `~/temp` Helium access hides an incorrect disposable-profile location.
  Keep browser state in its permitted native configuration and cache scope.
- `owner /etc/os-release r` does not match root-owned OS metadata.
- `--no-sandbox`,
  `--disable-setuid-sandbox`,
  privileged containers,
  `apparmor=unconfined`,
  and manually supplied fake session runtime paths bypass the workload instead of repairing it.
- A global Go abstraction grant exposes every Go profile to scope quota files.
  The measured helpers need only profile-local reads.
- Read/write access to every file under `~/Plain` is unnecessary for the observed database
  and directory picker.
  Directory-only read access is separate from the selected database-file grant.
- Blanket `~/** rw` is unnecessary for a picker.
  `owner @{HOME}/**/ r` grants directory traversal only;
  file permissions still need their own measured rules.
- Disabling commit signing,
  granting all of `/tmp`,
  or using `pux` would hide the Git buffer and exec mismatches.
  The exact buffer and `.sig` names plus the existing enforcing `ssh-keygen` profile are sufficient;
  the separate literal-key temporary file is not needed for this configured key file.
  Leaving the signer unlisted produced a denial,
  not an unconfined fallback.
- Leaving `gh` unprofiled broke the managed `px` transition.
  Disabling the credential helper or repository hooks would avoid the workload rather than repair it.
  The custom enforcing `gh` profile
  and exact own-hook rule address the measured stages separately.
- Extending the updater rule to six random characters would accommodate a harness error,
  not the installed wrapper's five-character `mktemp` call.
- Unit status,
  profile names,
  empty denial queries,
  CDP readiness,
  and returned process handles are not substitutes for workload behavior,
  process labels,
  kernel maps,
  namespace state,
  or successful syscall evidence.

## The Git wrapper's own tests, gate and helpers under enforcement

Recorded 2026-11-23T17:10:00-05:00 by the session that works on the Git wrapper,
on the owner's word at its return:
"Add rules to unblock whatever you need to do as you go this session."
While the session weighed a profile of the tests' own,
the owner wrote:
"No,
please do rules for everything instead of a dedicated profile that agents would have to remember to use."
Not final:
the whole container gate on `main` that checks these rules is still running.

### Symptoms

- `git init` of the wrapper's test fixtures failed with "Permission denied",
  both in host test runs (fixtures under the shared cargo build folder `~/.cargo/build/<hash>/.../test-fixtures/`)
  and inside the container gate (fixtures under `/work/package/git-policy/cli/target/`).
  The AVCs were `operation="mkdir" profile="git" requested_mask="c"`,
  inside the container with `fsuid=100999`.
- `gh issue view` failed with the wrapper's "Could not find a real Git executable after examining 66 PATH candidates",
  every candidate,
  `/usr/bin/git` included,
  reading "missing,
  not an executable file,
  or unreadable".
- `gh issue create --body-file <draft under ~/temp/agent>` failed with "permission denied" on the draft.
- After the first rules,
  the fixtures' hooks and editor scripts were denied running `/usr/bin/sleep`,
  `git` was denied `ptrace read` of unconfined processes,
  `ssh-keygen` was denied the signing buffer under a Pi run's temporary folder,
  and Git LFS was denied its cgroup's `cpu.max` under the account's user manager.
- The audit log rotated all five of its 8 MiB files within minutes during a gate,
  and `auditctl -s` showed `lost 68735` with `backlog_limit 64`:
  denials were being dropped before they were written.

### Root cause

- AppArmor attaches a profile by the path of the program run,
  and a rootless Podman container's processes are unconfined,
  so the container's own `/usr/bin/git` attaches to the host's `git` profile.
  That profile grants the development paths the rollout measured,
  not the paths the wrapper's tests make their fixtures in.
- The custom `gh` profile let the policy wrapper inherit `gh`'s narrow confinement,
  which cannot read Git,
  the repository,
  the wrapper's own `/proc` files,
  its caller's environment or its user unit.
- The wrapper reads its caller's environment (`/proc/<pid>/environ`),
  which the kernel checks as a ptrace read of the caller.
- The Pi driver points `TMPDIR` into each run's folder,
  so Git writes its signing buffer there and not in `/tmp`.
- `fuse-overlayfs` is in complain mode,
  so every access its profile does not name is logged as `ALLOWED`:
  11,029 of 11,052 AppArmor records in the two newest audit files were its,
  all inside rootless Podman's layer storage.
  With a backlog of 64,
  bursts like that drop records.

### Rules added

All of them are in the `local/` includes,
loaded with `apparmor_parser --replace`,
which also wrote each profile's entry in the early-policy cache.
Backups of each local file as it was are under `~/temp/agent/apparmor-rules-for-the-wrapper-work-2026-11-23/keep/`
(scratch,
deleted on 2026-11-27;
not kept).

```text
# /etc/apparmor.d/local/git, first batch
owner @{HOME}/.cargo/build{,/**} rwlk -> @{HOME}/.cargo/build{,/**},
owner @{HOME}/.cargo/build/** mix,
owner /work{,/**} rwlk -> /work{,/**},
owner /work/** mix,
owner @{PROC}/@{pid}/stat r,
owner @{PROC}/@{pid}/fd/ r,
owner @{PROC}/@{pid}/environ r,
owner @{run}/user/@{uid}/systemd/user/monochromatic-git-policy-cli@.service r,
# /etc/apparmor.d/local/git, second batch
ptrace (read) peer=unconfined,
ptrace (read) peer=gh,
@{bin}/{sleep,cat,touch,mkdir,rm,rmdir,mv,cp,ls,echo,printf,true,false,test,head,tail,wc,sort,uniq,grep,sed,awk,date,kill,stat,sync,id,basename,dirname,readlink,realpath,tr,cut,tee,chmod,ln,mktemp,uname,od,diff,cmp,seq,expr,dd} rix,
@{sys}/fs/cgroup/user.slice/user-@{uid}.slice/user@@{uid}.service/**/cpu.max r,
# /etc/apparmor.d/local/git, third batch
owner @{PROC}/@{pid}/mounts r,
owner @{PROC}/@{pid}/io r,
@{PROC}/loadavg r,
@{sys}/fs/cgroup/{,**/}{cpu,memory,pids}.{max,current} r,
# /etc/apparmor.d/local/git, fourth batch
owner @{PROC}/@{pid}/task/ r,
/etc/machine-id r,
@{sys}/fs/cgroup/{,**/}memory.stat r,
@{bin}/env rix,
```

```text
# /etc/apparmor.d/local/ssh-keygen, fourth batch: signing tests make keys and signatures in their fixtures
owner @{HOME}/.cargo/build/** rw,
owner /work/** rw,
# /etc/apparmor.d/local/gh, fourth batch: its Go runtime's cpu.max
@{sys}/fs/cgroup/user.slice/user-@{uid}.slice/user@@{uid}.service/**/cpu.max r,
```

```text
# /etc/apparmor.d/local/systemd-run (new): a scope runs the account's own programs as the profile runs system ones
owner @{HOME}/** pux,
```

```text
# /etc/apparmor.d/local/gh: the wrapper's line changed from rix, and one rule added
owner @{HOME}/Monochromatic/.cache/wrapper-built-by-cargo-from-main-ee0cf2268b-2026-11-22/monochromatic-git-policy-cli px -> git,
owner @{HOME}/temp/agent/** r,
```

```text
# /etc/apparmor.d/local/ssh-keygen
owner @{HOME}/temp/agent/**/.git_signing_buffer_tmp@{rand6}{,.sig} rw,
```

```text
# /etc/apparmor.d/local/fuse-overlayfs (new); the profile stays in complain mode
@{user_share_dirs}/containers/storage/overlay{,/**} rwlk,
```

The fifth batch came from the denials of the second whole gate on `main`,
each line with the count that gate logged:

```text
# /etc/apparmor.d/local/git, fifth batch: each thread's stat (38), the container's init (1), the cgroup's swap figures (11)
owner @{PROC}/@{pid}/task/@{tid}/stat r,
@{PROC}/1/stat r,
@{sys}/fs/cgroup/{,**/}memory.swap.{current,max} r,
# /etc/apparmor.d/local/ssh-keygen, fifth batch: Git's signature verification buffer (2)
owner @{tmp}/.git_vtag_tmp@{rand6} r,
owner @{HOME}/temp/agent/**/.git_vtag_tmp@{rand6} r,
# /etc/apparmor.d/local/sshd (new): the ssh terminal tests' own sshd reads its fixture under /work (3)
owner /work/** rwlk,
# /etc/apparmor.d/local/gh, fifth batch: its HTTP cache (55 creates, 55 reads)
owner @{user_cache_dirs}/gh/{,**} rwlk,
# /etc/apparmor.d/local/fusermount, fifth batch: Buildah unmounts its build context's overlay (2)
umount /var/tmp/buildah-context-*/overlay/*/merge/,
```

The sixth batch came from host tests,
and the seventh from the whole gate on `main` after the evening's merges (run `native-RxZa1T`):

```text
# /etc/apparmor.d/local/git, sixth batch: hooks of fixtures under the scratch folder (72 exec denials, host lock tests)
owner @{HOME}/temp/agent/**/hooks/* mix,
# /etc/apparmor.d/local/git_ssh (new), sixth batch: the ssh terminal tests' passphrase program (6 exec denials)
@{bin}/false rix,
# /etc/apparmor.d/local/ssh and local/git_ssh, seventh batch: the ssh terminal tests' key and known_hosts in their fixture
# (client_key read 10, client_key.pub read 4, known_hosts create 2, under ssh and under git//ssh alike)
owner /work/** rwk,
# /etc/apparmor.d/local/sshd-session (new), eighth batch: OpenSSH's per-connection sshd-session, its own profile, reads the
# client's authorized_keys in the ssh terminal fixtures (denied once for each of the two ssh_terminal controls)
owner /work/** r,
# /etc/apparmor.d/local/git, eighth batch: the wrapper, run as git, reads the cgroup root's controller list (3 denials)
@{sys}/fs/cgroup/cgroup.controllers r,
```

Seen in the same gate and not granted:
`capability dac_override` for `git` and `git-receive-pack` (nine denials in one second) and for `umount` (three),
since no failing test needs either and the capability lets a program pass every file permission check;
and three reads by the browser `helium`,
which is not this work's.

The whole gate on `main` at `6f2b9ef708`,
after the eighth batch and the stale lock controls' fix
(run `native-JsS2Gw`,
2026-11-24T00:50:45Z to 01:09:53Z),
gave `10085 tests run: 10083 passed (7 slow), 2 failed, 37 skipped`.
The two are the cause-H pair,
which fail on a leftover scratch folder and failed on the Btrfs host too
(`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
"Cause H"),
so no test of the gate fails under this enforcement.
The denials in that window were `umount`'s `dac_override` (three) and six reads by `helium`.

`local/git_ssh` belongs to the `ssh` child of the `git` profile,
so it is loaded with `/etc/apparmor.d/git`.
Each batch after the fourth is appended,
and its profiles loaded,
by `append-a-batch-of-local-rules-and-load.ts` in `~/temp/agent/apparmor-rules-for-the-wrapper-work-2026-11-23/`
(scratch,
deleted on 2026-11-27;
not kept),
which keeps each local file as it was beside the batch in that folder's `keep/`.

On this machine a denial is in `/var/log/audit/audit.log` and nowhere else a session first looks:
on 2026-11-23,
for the 21 minutes of a whole gate,
`journalctl _TRANSPORT=audit` and `journalctl _TRANSPORT=kernel` held no `apparmor="DENIED"` line,
and `sudo ausearch --start 19:20:14 --end 19:41:19 --raw` returned 582 records with no AppArmor record among them,
while the log file itself held 20 denials in that window.
`list-denials-in-a-window.ts` in the same folder reads the file from standard input
(`sudo --non-interactive cat /var/log/audit/audit.log | node list-denials-in-a-window.ts <from> <to>`,
local times of today) and prints each denial and a count per profile,
operation,
name and mask.

Read a window across every rotated file,
once the log rotates:
`audit.log.2`,
`audit.log.1` and `audit.log` together,
because the five 8 MiB files rotate within minutes during a gate and a denial that started a batch
can sit in an earlier file than the one read.
In zsh pass the window's two times as two words,
as `for from to in <from> <to>`,
because an unquoted `$times` reaches the program as one argument and window matching then answers nothing.

### Tradeoffs

- Git may create,
  lock,
  link and run files anywhere in the shared cargo build folder,
  which holds every build's output,
  not only test fixtures.
  `/work` does not exist on the host,
  and only root could make it.
- The listed tools run under Git's confinement,
  so they gain no file access Git does not have.
- Git,
  and the wrapper under it,
  may read the environment of any unconfined process of the account and of `gh`,
  which includes credentials those processes hold.
  The owner's threat model for this machine assumes it is not compromised.
- Under `gh`,
  the wrapper now runs under the `git` profile it runs under everywhere else,
  not under `gh`'s.
  `gh` may read every file the account owns under `~/temp/agent`.
- `fuse-overlayfs` may read and write any file in the layer storage,
  whoever owns it,
  which is its job;
  those accesses are no longer logged.
- `systemd-run --scope` may run any program the account owns under its home folder,
  under that program's own profile or unconfined,
  as the stock profile already lets it run any system program.
  Before the rule,
  a scope of mise's `node`,
  cargo's binaries or the repository's `node_modules/.bin` tools was refused.

### The audit backlog

The kernel's audit backlog limit was its default of 64:
no rule under `/etc/audit` set it,
and `audit-rules.service`,
which loads `/etc/audit/rules.d` with `augenrules --load`,
is disabled.
The owner chose "A:
8192,
kept (Recommended)" on 2026-11-23.
`auditctl -b 8192` set it for the running boot
(`backlog_limit 8192`,
with `lost 69301` as the count before),
and `/etc/audit/rules.d/10-backlog-limit.rules` holds `-b 8192`.
That file is read at boot only once `audit-rules.service` is enabled.
The owner enabled it on 2026-11-23
(`sudo systemctl enable audit-rules.service`,
which linked it into `multi-user.target.wants`),
after the coordinating session had left it to the owner,
and said:
"I didn't need to run it myself but I just ran it as a courtesy."
The rule against acting on the system service manager in the skill `pi-as-subagent` is for the agents a session briefs;
a change the owner has authorised the session to make,
as the rules of this page,
the session makes itself.

### Verification so far

- After the first batch:
  `git init` under the cargo build folder succeeded;
  `gh issue view 6347` printed its title through the wrapper;
  a container fixture under `/work` ran `git init`,
  a commit and its own `post-commit` hook,
  which wrote its file.
- After the `gh` read rule:
  `gh issue create --body-file` filed issue 6396.
- After the `fuse-overlayfs` rule:
  no `fuse-overlayfs` record was logged during the running gate,
  and the denials that followed could be read.
  The kernel still dropped 484 records in the next minutes,
  with the backlog limit unchanged at 64.
- After the second batch:
  no `ssh-keygen` denial was logged.
- After the `systemd-run` rule:
  `systemd-run --user --scope` ran the repository's `node_modules/.bin/mvm --help`,
  which printed its usage.
- The first whole gate on `main` (run `native-pl935G`) began before the second batch
  and was stopped after 47 minutes,
  once its one remaining test,
  `landing::service_work::push_retry_tests::a_stopped_push_is_still_tried_again_after_the_service_restarts`,
  had run for over 36 minutes;
  whole gates took about 29 minutes before enforcement.
  It had about 42 distinct failures,
  most of them before the batches that answer them were loaded.
  It served to find denials,
  not to judge the rules.
- Held,
  not granted:
  two `capability dac_override` denials for `umount` and one for `git`,
  apparently root inside a container.
  A grant to the `git` profile would also let root's `git` on the host pass file permissions,
  so it waits until a failing test is tied to it.
  The second gate logged four more for `umount`,
  and none for `git`.
- The second whole gate on `main`
  (unit `apparmor-second-gate-on-main-20261123`,
  at `a467a1d22c`) ran with all four batches loaded,
  in 21 minutes:
  `Summary [979.117s] 9914 tests run: 9904 passed (8 slow), 10 failed, 36 skipped`.
  Beside the cause-H pair of `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
  it failed `service_native::an_ssh_signed_commit_lands_through_the_service_and_verifies`,
  the three `ssh_terminal` controls (about 10 s each,
  the denied `sshd_config` read),
  three `stale_ref_lock` controls,
  and `worktree::worktree_clone_conversion_size_read::tests::a_process_that_ends_with_a_running_read_leaves_no_child_behind`.
  The fifth batch answers the `sshd` and verification-buffer denials.
  No denial,
  and no signal record at all,
  was logged for the `stale_ref_lock` controls:
  in `a_fetch_after_a_killed_fetch_keeps_the_locks_and_names_them` the wrapper's fetch after the killed one exited 0
  (`left: Some(0)` at `binary_stale_ref_lock_tests.rs:197`),
  so their cause is not shown.
  The lost count stayed at 69,301 through the gate,
  so with the backlog at 8192 the kernel dropped no record.
- The whole gate on `main` at `20c4bfa018`
  (run `native-RxZa1T`,
  after the evening's eleven merges and the sixth batch):
  `Summary [938.002s] 9957 tests run: 9949 passed (7 slow), 8 failed, 37 skipped`.
  The signed-commit control and the unknown-host-key `ssh_terminal` control pass since the fifth batch.
  The eight are the cause-H pair,
  the size read's child control,
  two `ssh_terminal` controls,
  whose denials the seventh batch answers,
  and the three `stale_ref_lock` controls,
  for which the gate's window logged no denial at all;
  the lost count stayed at 69,301.
  Those three are not a denial and not a rule:
  their own control kills the wrong process,
  measured on 2026-11-23 (section "The three stale lock controls killed the `timeout` and not the Git").
- Not yet shown:
  a whole container gate on `main` with no AppArmor denial.
The ninth whole gate's window is read record by record in "Ninth batch:
  the gate at 8519c599d0".

### The three stale lock controls killed the `timeout` and not the Git

Recorded by the round that ran them alone,
at 2026-11-23T19:32:36-05:00 by the fix commit's time
(`fix/git-policy-cli-stale-ref-lock-controls-under-apparmor`,
fix at `0767a62bbb`).
Not approved and not final:
no whole container gate has run with the fix.

`a_fetch_after_a_killed_fetch_keeps_the_locks_and_names_them`,
`a_fetch_after_a_killed_fetch_with_no_pid_file_keeps_the_lock_and_gives_the_command` and
`another_command_gets_no_notice_and_clears_nothing` failed at `binary_stale_ref_lock_tests.rs:197`,
`:217` and `:250`
because the lock they meant to leave was not there at all:
the wrapper's fetch after it exited 0 and printed nothing.

`hold_fetch` started its held fetch through `direct()`,
which puts `/usr/bin/timeout --signal=KILL <bound>` in front of the real Git
(`binary_support_native_git_command.rs`),
so `Held::kill` sent `SIGKILL` to that `timeout`
and the Git behind it kept running,
still waiting on its `reference-transaction` hook.
Ending the hook then made that Git abort the prepared transaction
(`fatal: in 'prepared' phase, update aborted by the reference-transaction hook`) and remove the reference lock,
the packed-refs lock and the `packed-refs.new` staging file,
so the walk of `ref_lock_candidates` found no candidate,
the wrapper printed no notice,
and the fetch it ran succeeded.

That abort is the difference this profile makes,
measured inside the gate's own image on 2026-11-23:
a Git under this profile runs it and removes all three files,
while the same binary at a path no profile names ends without it and leaves them.
No read was refused:
the decision reads the fixture's own files,
which `local/git` grants under `~/.cargo/build` and `/work`,
and the gate's window logged no denial.

So the fix is in the control and not in a rule:
`hold_fetch` and `hold_transaction` start their Git with `direct_held()`,
the Git alone,
which exists for a control that holds the child.
Red before and green after,
on the host and in the gate image.
The unconfined Git's silent ending is not explained:
it is recorded here as measured,
not as understood.

## Ninth batch: the gate at 8519c599d0

Recorded 2026-11-24T02:50:00-05:00 by the round `apparmor-ninth-batch-for-the-gate-at-8519c599d0-2026-11-24`,
on branch `docs/troubleshooting-apparmor-ninth-batch-for-the-gate-at-8519c599d0`.
Not applied,
not approved and not final:
this section names what made each denial of the window and proposes the smallest rule for it,
or says why none belongs,
and only the coordinating session loads the rules,
because loading one needs the root this round never takes.
Every measurement,
script and log named here is under that round's `keep/`.

### What the window held

The whole container gate on `main` at `8519c599d0`,
run `native-bNr3O6`,
reported `10745 tests run: 10741 passed (7 slow), 4 failed, 41 skipped` in 988.793 s
(`gate-gate-on-main-after-the-merges-of-2026-11-24-night-8519c599d0.txt` in
`~/temp/agent/apparmor-rules-for-the-wrapper-work-2026-11-23/keep/`).
Its four failures are the cause-H pair,
the source guard step 10's two `std::thread::sleep` calls trip
(`add_mount.rs:70`,
`add_route_plan.rs:265`),
and the `statmount` control that answers `ENOSYS` in the container.
No AppArmor refusal is among them.

`podman events` still holds the run's containers,
which is what dates every record in section `What the window held`
(`keep/podman-events-in-the-window.txt`).
The suite and the Clippy container were both created and started at 01:30:19,
the Clippy container died and was removed at 01:34:25,
and the suite's death is the one event the log does not hold.
The suite's own 988.793 s therefore ends it at 01:46:48,
and the run's first log line places the image build at 01:18:44 to 01:30:19.
A denial is the gate's only when it falls between 01:30:19 and 01:46:48
and no other container of those minutes made it.

The other containers of the window are the reason most of the list is not the gate's.
The askpass design round
(`~/temp/agent/typed-network-command-next-step-at-a-new-host-key-design-2026-11-24`) (scratch,
deleted on 2026-11-27;
what this record uses from it is stated here) saw throwaway containers at 01:20:00,
01:20:59 and 01:26:36,
and then `cli-git-askpass-probe-2026-11-24` at 01:26:50,
which it removed at 01:47:15.
Its `keep/state-so-far.md` and `keep/probe-transcripts.txt` record,
at their own times,
the host key,
the three agent starts and the askpass refusals named in section `What the window held`.
It ran as the container's root
(its client keys lie in `/root/.ssh` and its sshd served `root@127.0.0.1`),
which is why a capability denial in it can bite,
where the gate's own `"user": "1000:1000"`
(`manifest.json` of run `native-bNr3O6`) has no capability at all.

### A capability record names no file

A `capable` record holds no path and no owner,
so the log cannot say which file a capability was asked for,
nor which container the caller was in.
The kernel's AppArmor capability record adds `capname=` alone
([`security/apparmor/capability.c:47-53`](https://github.com/torvalds/linux/blob/e5f0a698b34ed76002dc5cff3804a61c80233a7a/security/apparmor/capability.c#L47-L53)),
and the common fields are the type,
operation,
class,
profile,
pid,
command and error
([`security/apparmor/audit.c:97-141`](https://github.com/torvalds/linux/blob/e5f0a698b34ed76002dc5cff3804a61a/security/apparmor/audit.c#L97-L141)):

```c
// security/apparmor/capability.c:47-53, the whole callback a capability record adds
static void audit_cb(struct audit_buffer *ab, void *va)
{
	struct common_audit_data *sa = va;

	audit_log_format(ab, " capname=");
	audit_log_untrustedstring(ab, capability_names[sa->u.cap]);
}
```

`list-denials-in-a-window.ts` prints an empty name for them,
and nothing was lost when the window was kept:
there is no `fsuid` in such a record to set a container's process beside a host one.
The two capability families at the end of this section are therefore attributed from the other
evidence named with them,
never from the log alone.

### The `ssh-keygen` record: a host key on a bind mount

`01:20:01 ssh-keygen mknod /probe/hostkey c`.
The design round's first container ran at 01:20:00 and died at 01:20:01,
and its `keep/state-so-far.md` names the command and the time:
`ssh-keygen -f /probe/hostkey` on a bind mount,
at 01:19 to 01:20.
No file of this repository names `/probe/hostkey`,
and the gate's own signing controls write under the fixture root and `/tmp`
(`local/ssh-keygen`),
so no test of the gate made this record.
No rule:
it is a probe's path,
not a workload's.

### The six `ssh-agent` records: three starts in one container

`01:32:06`,
`01:32:11` and `01:32:16` hold one `capable setgid` each,
plus `mknod /work/out/agent.sock`,
`mknod /root/agent.sock` and `open / r`.
The state file names two of the three starts and their exact sentences:
`ssh-agent -a /root/agent.sock` failed with `unix_listener: cannot bind to path /root/agent.sock: Permission denied`,
and `ssh-agent -s` failed with `mkdir_path: open("/"): Permission denied`,
which is the `open` record of the list.
The third start made its socket under the container's own `/work/out`,
which is the round's scratch folder mounted at `/work`.
No test of the gate starts an `ssh-agent`:
`package/git-policy/cli` names it only inside diagnostic sentences
(`lfs_pre_push.rs:678-699`,
`lfs_upload_tests.rs:829-858`),
and `local/ssh-agent` is empty today.
No rule:
the gate runs no agent,
and a rule for one would grant a program no test starts.

### The five askpass programs: two paths of one probe

`01:29:19`,
`01:29:24` and `01:31:06` hold `git//ssh exec /work/stubs/askpass`,
and `01:31:11` holds `git//ssh exec /work/bin/askpass` twice.
`keep/probe-transcripts.txt` of the design round prints both refusals word for word,
under its arms named `askpass`:
`ssh_askpass: exec(/work/stubs/askpass): Permission denied` and
`ssh_askpass: exec(/work/bin/askpass): Permission denied`,
and its state file records the second at 06:31Z with the command that made it.
Neither path exists in this repository:
`git ls-tree --name-only 8519c599d0` has no `stubs` directory,
and the wrapper never names an askpass path of its own,
because the program it gives OpenSSH is the bare name `false`
(`package/git-policy/cli/src/native/invocation/child_environment.rs:497`)
which `ssh_askpass` finds on `PATH` with `execlp`
([`readpass.c:77`](https://github.com/openssh/openssh-portable/blob/V_10_6_P2/readpass.c#L55-L80)).
The gate's own ssh child is `git//ssh`,
and `local/git_ssh` grants it `@{bin}/false rix`,
which is why no exec denial of `false` appears in this window at all.
No rule:
a rule for `/work/stubs/askpass` or `/work/bin/askpass` would grant a probe's program.

### The four programs plain `ssh` ran

`01:30:39 ssh exec /usr/bin/false`,
then `/usr/bin/true`,
`/usr/bin/cat` and `/usr/bin/echo`,
one record each in one second.
The design round's state file names exactly these four programs and the reason:
a person's own `ssh` under `/etc/apparmor.d/ssh` may run none of them,
measured the same way at 06:31Z,
and the round swept them to see which askpass program a plain `ssh` could still start.
One `podman exec` of that container also ended in the same second,
01:30:39
(`keep/podman-events-in-the-window.txt`).
The gate cannot produce these under profile `ssh`:
its plain `ssh` arms run with `env_clear()` and carry no `SSH_ASKPASS` at all
(`package/git-policy/cli/src/native/binary/binary_support.rs:141-161`),
and every `ssh` the wrapper's Git starts inherits the profile `git//ssh`,
where `false` is already granted.
No rule:
the gate runs no plain `ssh` with an askpass program,
and `local/ssh` stays as it is.

### The two `systemd-analyze` folders: a timer install, not a test

`01:22:44` holds two `mkdir` records,
`/tmp/systemd-analyze-XR4rRL/` and `/tmp/systemd-analyze-aGss0w/`,
both before the gate's containers existed.
The only place this repository spawns the tool is the daily-update timer install,
`systemd-analyze --user verify <service> <timer>`
(`package/monorepo-task/core-exec/src/daily-update-timer-install-logic.ts:292-309`),
and nothing under `package/git-policy` starts it,
so no test of the gate made these.
The denial is not harmless:
run by hand on 2026-11-24,
the same command prints `Failed to setup working directory: Permission denied` and exits 1
(`keep/systemd-analyze-verify-under-enforcement.log`).
systemd 262 makes that folder as `mkdtemp_malloc("/tmp/systemd-analyze-XXXXXX", &tempdir)`
([`src/analyze/analyze-verify.c:62-69`](https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/analyze/analyze-verify.c#L62-L69)),
and the stock profile covers only a different name:
`owner @{tmp}/systemd-temporary-*/ rw,`
(`/etc/apparmor.d/systemd-analyze:92`).
The two lines the rule answers are:

```c
// src/analyze/analyze-verify.c:62-69
int verb_verify(int argc, char *argv[], uintptr_t _data, void *userdata) {
        _cleanup_strv_free_ char **filenames = NULL;
        _cleanup_(rm_rf_physical_and_freep) char *tempdir = NULL;
        int r;

        r = mkdtemp_malloc("/tmp/systemd-analyze-XXXXXX", &tempdir);
        if (r < 0)
                return log_error_errno(r, "Failed to setup working directory: %m");
```

The rule for it is proposed below.

### The 26 `git` and the 2 `umount` `dac_override` records

Two capability families are left,
and neither can be tied to a file by the log.

The `git` family holds 26 records in seven groups between 01:36:46 and 01:39:20,
two of them from `git-receive-pack`.
No file record accompanies any of them,
so the profile allowed every path and only the file mode refused it.
The gate's own tests make exactly that shape on purpose:
`binary_commit_tests.rs:1587`
(`a_staging_failure_that_is_not_a_pathspec_matching_nothing_stays_an_engine_failure`)
sets a tracked file to mode 000 and asserts Git's own `Permission denied`,
and the same access asks the capability once and only once.
Measured in the gate's base image as the gate's user,
under `strace`:
`openat(AT_FDCWD, "dir/x.txt", O_RDONLY) = -1 EACCES (Permission denied)`,
one record
(`keep/repro-one-denial-per-refused-open.log`).
A mode-000 file is one such access;
a directory with no search bit and a file without `x` are others,
because the kernel consults the same capability at every refused `inode_permission`
(`generic_permission` in `fs/namei.c` reaches `capable_wrt_inode_uidgid` once the mode bits refuse),
and `package/git-policy/cli/src` holds a dozen such fixtures.
The design round's root container is the other possible maker,
since its Git holds the capability and a refusal there would be real,
but its transcripts report no refused filesystem path at all,
while these five askpass refusals are the only filesystem errors they hold.

The two `umount` records at 01:46:51 are three seconds from the suite's end,
which is when the gate's mount-namespace control unmounts its tmpfs
(`landing/unreachable_git_dir_proven_gone_tests.rs:400-429`),
and that control runs `umount` inside a user namespace of its own,
where the capability is held,
so a refusal there would be real.
Whether these two are that control's or another session's cannot be told:
a capability record names no file,
and the `umount` profile allows its own operation anywhere (`/etc/apparmor.d/umount:27`)
and no `/work` file is refused in this window at all.
Run as the gate runs it,
the sequence completes anyway:
`mount-exit=0` and `umount-exit=0` inside a user namespace of its own under uid 1000
(`keep/repro-nested-userns-mount-and-umount.log`),
and the control's `Drop` ignores the status in any case.

No rule for either family,
and the reason is measured rather than argued:

- The gate's containers run as `1000:1000`,
  and that user's effective capability set is empty:
  `CapEff: 0000000000000000`
  (`keep/repro-capabilities-of-the-gates-user.log`).
  The kernel's own capability check runs before AppArmor's
  (the `capability` LSM is `LSM_ORDER_FIRST` in `security/commoncap.c`,
  and this host's `/sys/kernel/security/lsm` reads `capability,landlock,lockdown,yama,apparmor,bpf`),
  so a caller that holds no capability never reaches AppArmor's check:
  every `capable` denial inside the gate is a log line and nothing else.
- A grant is not free outside the gate.
  `local/git` confines this host's Git as well as the gate's,
  and the `umount` profile is the host's own,
  so a `capability dac_override` line in either would let a root process of that program on
  this machine pass every file permission check,
  for a workload no test needs.
  That is why the first batch held the line and why it stays held.

### The `git` `dac_override` records are the any-name fixture's Git (issue 6459)

Recorded 2026-11-25T07:55:39-05:00 by the round `any-name-fixture-root-git-without-capabilities`,
on branch `fix/git-policy-cli-any-name-fixture-root-git-without-capabilities`.
Not approved and not final.
This corrects the attribution of the two capability families as far as the `git` one goes,
and the ordering the section `## Ninth batch: the gate at 8519c599d0` states for the two capability checks.

The `SYSCALL` record beside each of these denials names the call:
`syscall=86 success=yes` with `/usr/bin/git commit --quiet --allow-empty --message=initial`
in a fixture repository under the run's fixture root,
and its `PATH` record carries `mode=0100444` and `nametype=CREATE`.
System call 86 is `link`,
and Git makes it for a loose object it has just written in its object directory
(`finalize_object_file` links the temporary file into place unless `core.createObject` is `rename`,
and the fixture repositories set no such value).

This host sets `fs.protected_hardlinks = 1`,
so `may_linkat` asks `safe_hardlink_source` (`fs/namei.c`),
which calls `inode_permission(idmap, inode, MAY_READ | MAY_WRITE)`.
The file's mode is `0444`,
so the owner's write bit refuses,
and `generic_permission` asks `capable_wrt_inode_uidgid(..., CAP_DAC_OVERRIDE)`.
That reaches `security_capable`,
which walks the capability hooks and returns at the first refusal.
The `capability` LSM is `LSM_ORDER_FIRST` (`security/commoncap.c`),
and this host's `/sys/kernel/security/lsm` reads `capability,landlock,lockdown,yama,apparmor,bpf`,
so an ordinary process's ask is answered by `cap_capable` and AppArmor is never consulted for it.
That is why no record names an ordinary test's hardlink.

The namespace's root is answered differently,
and that is what makes these records.
`handle_privileged_root` in the same file gives the root of a user namespace
the whole bounding set in permitted and effective at every `exec`,
so a Git started inside the any-name control's inner half holds `CAP_DAC_OVERRIDE`
for an inode whose owner that namespace maps:
`cap_capable` answers 0,
AppArmor's `git` profile is asked next,
refuses,
and logs,
and `may_linkat` then succeeds on its owner check (`inode_owner_or_capable`),
which is why the record says `success=yes`.
Measured inside that half on this host,
an exec'd child starts with `CapPrm: 000001ffffffffff` and `CapEff: 000001ffffffffff`,
and the control's `git` `link()` of each loose object returns 0
(`keep/inner-half-before.trace`).

So the `git` family is the any-name fixture's own Git and no workload outside it,
and the fix belongs to the fixture rather than to a profile.
Once the inner half has mounted its tmpfs it sets `SECURE_NOROOT`
(`src/native/testing/fixture_root_taking_any_name.rs`),
so every program it starts is given no capability of the namespace,
while the inner half keeps its own for the root-owned fixtures it goes on to make.
`cap_capable` then answers the hardlink's ask as it does for an ordinary account,
no profile is consulted,
no record is made,
and the `link()` still returns 0
(`keep/inner-half-after.trace`,
`prctl(PR_SET_SECUREBITS, SECBIT_NOROOT) = 0`).
A run whose fixture root already takes a name that is not UTF-8 starts no namespace,
and the same control runs there as it always did.

The control that holds the fix is
`testing::fixture_root_taking_any_name_of_unit_tests::tests::a_program_started_from_the_any_name_root_holds_no_capability`:
it reads a child's own `/proc/self/status` and requires an empty `CapInh`,
`CapPrm`,
`CapEff` and `CapAmb`.
It was red before the bit,
naming `CapPrm=0x000001ffffffffff`
(`keep/control-red-before-the-fix.log`),
and green after it (`keep/control-green-after-the-fix.log`),
and the guarded controls of `commit::capture_invocation` passed after it
(`keep/module-capture-invocation-after-the-fix.log`).
No rule is added for this family and none is needed:
the ask was the fixture's,
and the fixture now runs as an ordinary account does.

### The tests that would pass with their program refused

No test of the gate passed **because of** a denial in this window:
the only records the gate can have made are capability lines that change nothing for uid 1000.
Two controls are blind to a refusal all the same,
and the sixth batch's six `exec /usr/bin/false` denials under `git//ssh` are proof that the
blind spot was real before the grant.

`a_typed_command_over_ssh_at_a_terminal_asks_no_passphrase`
(`binary_ssh_terminal_tests.rs:376`) and `an_unknown_host_key_is_refused_at_a_terminal_and_never_asked` (`:555`)
read only the pseudo-terminal and the status.
A refused askpass program produces the same status and the same OpenSSH sentence,
because an empty answer and no answer are the same refusal,
and the only trace of the difference is OpenSSH's own line,
`ssh_askpass: exec(<program>): Permission denied`,
which it writes on standard error
([`readpass.c:74-80`](https://github.com/openssh/openssh-portable/blob/V_10_6_P2/readpass.c#L74-L80)):

```c
// readpass.c:74-80, the child that runs the askpass program
	if (pid == 0) {
		close(p[0]);
		if (dup2(p[1], STDOUT_FILENO) == -1)
			fatal_f("dup2: %s", strerror(errno));
		if (env_hint != NULL)
			setenv("SSH_ASKPASS_PROMPT", env_hint, 1);
		execlp(askpass, askpass, msg, (char *)NULL);
		fatal_f("exec(%s): %s", askpass, strerror(errno));
	}
```

`run_at` appends that file to the transcript (`:193`),
so the trace is already in hand;
no assertion reads it.
With `local/git_ssh`'s `@{bin}/false rix` removed,
both controls would stay green while proving nothing about the wrapper's no-answer program.
The fix is one assertion per wrapped arm:
the transcript must not contain `ssh_askpass: exec(`.

The four negative askpass controls are blind in the same way,
without a denial in this window to blame:
`binary_lfs_server_tests.rs:1179` and `:1217` assert that the recorder's log does not exist,
and `service_push_retry_tests.rs:1263` and `:1293` assert that it holds no prompt.
A refused recorder would satisfy both.
Neither route reaches `ssh` (both push over `file://` or `http://`),
so no refusal was logged
for them here,
and the trap is the assertion,
not the run.
The fix is one positive arm per recorder that runs it through the same fixture and the same
profile path and asserts that it logs its question,
so that an empty log means the rule held rather than that the program never started.

### Proposed rules

One rule,
for the timer install's tool;
none for the gate.

```text
# /etc/apparmor.d/local/systemd-analyze (proposed, not applied)
# systemd-analyze verify makes its working folder with mkdtemp("/tmp/systemd-analyze-XXXXXX") and the stock profile
# covers only @{tmp}/systemd-temporary-*. Measured 2026-11-24: the daily-update timer install's own
# `systemd-analyze --user verify` printed "Failed to setup working directory: Permission denied" and exited 1, and the
# window of 01:22:44 holds the two mkdir refusals of that shape.
owner @{tmp}/systemd-analyze-@{rand6}/ rw,
```

Its tradeoff:
`systemd-analyze` may create,
list and remove a folder of six random characters in `/tmp`
that carries its own name prefix and nothing else,
which is what the stock profile already grants the same tool under another prefix.
It gains no read of another tool's folder and no write outside `/tmp`.
A verify given a `src:dest` argument also copies a unit into that folder
([`analyze-verify.c:45-51`](https://github.com/systemd/systemd/blob/8cc40e0c5e9234bf45084751ac53b1fbfe70b492/src/analyze/analyze-verify.c#L45-L51)),
which the rule in section `Proposed rules` does not cover;
the second line `owner @{tmp}/systemd-analyze-@{rand6}/** rw,` belongs beside it only if a run needs that form,
and no run of this repository does today.

### Applied, and what the runs showed

Applied by the coordinator on 2026-11-24 at about 02:35-05:00,
with the two read rules a run showed the folder rule alone does not reach:

```text
# /etc/apparmor.d/local/systemd-analyze
owner @{tmp}/systemd-analyze-@{rand6}/ rw,
owner @{HOME}/.config/systemd/user/{,**} r,
owner @{run}/user/@{uid}/systemd/{,**} r,
```

Before any rule,
`systemd-analyze --user verify` of the two repository units printed "Failed to setup working directory:
Permission denied" and exited 1.
With the folder rule alone,
the working folder was made and the verify then failed reading the user unit search path:
"Failed to open "~/.config/systemd/user",
ignoring:
Permission denied",
the same for `/run/user/1000/systemd/user.control` and `/run/user/1000/systemd/user`,
then "Unit toolchain-daily-update.service not found."
and exit 1;
the audit log held those three `open` denials.
With the two read rules beside it,
the verify of the installed units in `~/.config/systemd/user` (the folder the timer install writes and verifies in)
exited 0.
Two lines remain on every run,
"/usr/lib/systemd/user-environment-generators/30-systemd-environment-d-generator failed with exit status 1,
ignoring."
and the same for `60-flatpak`:
the profile does not let it run the user environment generators,
the verify ignores them,
and no rule is added for them.
The logs are `coordinator-verify-*.log` in
`~/temp/agent/apparmor-ninth-batch-for-the-gate-at-8519c599d0-2026-11-24/keep/`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).
Tradeoff of the read rules:
`systemd-analyze` may read the account's user unit files and the user manager's runtime unit folders,
which is what a `--user` verify is for;
it gains no write there.

### The install that left the timer off

A verify that fails stops `mise run chromapm:timer:install` after it has written both units,
so the timer stays off while the files are in place
(recorded in `doc/planning/toolchain-always-latest.md`,
"The twelve days the timer was off").
On 2026-11-17 this happened before the rules in section `The install that left the timer off` existed,
and the install said nothing about the written units or the disabled timer.
Since 2026-11-28 the install writes one report naming the unit folder,
the step that failed,
the timer that is not enabled,
and the command that finishes,
and a session start says a disabled timer or a stale toolchain lock
(`doc/planning/toolchain-always-latest.md`,
"Saying it where a person meets it").
The rule in section `The install that left the timer off` is still what a verify needs on this installation:
without it the install fails at the verification and reports the failure.

### What would show the proposal right

After the line is appended and `apparmor_parser --replace /etc/apparmor.d/systemd-analyze` reloads the profile,
the same two unit files verify with no output and exit 0,
the daily-update timer install's verify step passes,
and a window of the audit log holds no `systemd-analyze` `mkdir` denial.
None of that is shown yet:
this round reads no audit log and edits no profile.

### What the log cannot decide

The two capability families stay partly unattributed,
and no further reading of the window can settle them,
because the record carries neither a path nor an owner.
The cheapest decider is a run of one named control,
the mount one or `binary_commit_tests.rs:1587`,
with the design round's container stopped and the coordinator reading the audit log as the record appears:
the record then belongs to that control,
and no other process of the machine made it.
It changes no rule either way,
which is why this batch proposes none for `dac_override`.

## The askpass controls read a refusal, and prove the recorder starts

Recorded 2026-11-24T03:23:00-05:00 by the round `askpass-controls-see-a-refused-program-2026-11-24`,
on branch `fix/git-policy-cli-askpass-controls-see-a-refused-program`,
whose one code commit is `2f9d76aaea`.
Not approved and not final:
no whole container gate ran in this round.

The trap the section "The tests that would pass with their program refused" named is answered in the controls
themselves,
and not in a rule:
the sixth batch's `@{bin}/false rix` grant is what kept the two terminal controls green while proving nothing
about the wrapper's no-answer program,
and the four negative askpass controls were blind the same way with no grant to blame.

### What the terminal controls read now

`a_typed_command_over_ssh_at_a_terminal_asks_no_passphrase` and
`an_unknown_host_key_is_refused_at_a_terminal_and_never_asked`
each fail when their transcript holds `ssh_askpass: exec(`
(`REFUSED_ASKPASS_LINE` and `assert_the_no_answer_program_ran` in `src/native/binary/binary_ssh_terminal_tests.rs`).
The line is in the transcript because `run_at` appends the command's standard error to it,
so no new read of the run was needed.
The file's third control needs no such assertion and says why in its own doc:
its key asks nothing,
so a program that could not start would leave the connection succeeding exactly as no program does,
and that success is what both of its arms assert.

### What the four negative askpass controls read now

`an_unattended_push_without_a_controlling_terminal_never_opens_the_password_dialog` and
`a_push_with_a_controlling_terminal_never_opens_the_password_dialog`
(`src/native/binary/binary_lfs_server_tests.rs`)
and `a_background_push_that_needs_a_login_never_starts_the_hosts_askpass_program` and
`a_background_lfs_upload_never_starts_the_hosts_askpass_program`
(`src/native/landing/service_push_retry_tests.rs`) keep their assertions that the recorder's log is empty,
and each now runs the same recorder through the same program first and requires its log to hold the question.
The LFS pair runs the fixture's own `bin/git-lfs` link,
at the path the wrapper's search finds and a profile attaches to,
against the same login-requiring server;
the push control runs real Git at `/usr/bin/git` against its `LoginServer`,
and the LFS-upload control runs the same `git-lfs` stand-in through the same plan with only the rule's empty
`GIT_ASKPASS` replaced by the recorder.
An empty log therefore means the rule held and not that the program never started.

### What the runs showed

Host,
`cargo test --locked --offline --test native_binary -- never_opens_the_password_dialog`
and `cargo test --locked --offline --lib -- never_starts_the_hosts_askpass_program`,
2026-11-24 between 02:52 and 02:56:
all four controls pass with their arms.
With the recorder written mode `0644` so nothing can start it,
the arms fail and say so,
quoting the program's own line
(`fatal: cannot exec '<path>': Permission denied` for Git and for `git-lfs`,
and `/bin/git-lfs: line 4: <path>: Permission denied` for the stand-in);
with the arms removed and the same mode in place,
all four controls pass,
which is the old blindness reproduced.
The patches of each state are `red-demo-lfs-recorder-cannot-start.patch` and
`red-demo-service-recorder-cannot-start.patch` in this round's `keep/`.

Gate image,
built from the committed sources by
`keep/build-the-gate-image-for-a-narrowed-run.ts` under the tag `askpass-refusal-20261124`
(the gate's own build functions,
no suite and no Clippy container),
then run in the gate's own container geometry
(`--memory 2g --cpus 4 --pids-limit 1024`,
the suite's tmpfs fixture root):
`Summary [1.460s] 7 tests run: 7 passed, 10842 skipped`.
The seven are the six controls in section `What the runs showed` and `an_upload_that_needed_a_login_at_a_terminal_is_told_the_same_rule`,
which the filter matched and which passed.
The log is `gate-image-green-run.txt` in this round's `keep/`.
The same image ran every test of the three touched modules,
which is the three `ssh_terminal` controls,
the `lfs_server` controls and the `push_retry_tests` controls,
with `Summary [28.473s] 74 tests run: 74 passed, 10775 skipped`
(`gate-image-touched-modules-run.txt` in this round's `keep/`).

### What the terminal controls cannot show on the host

The three controls of `src/native/binary/binary_ssh_terminal_tests.rs` cannot run on this host at all,
and this is the confinement rather than the controls:
`/etc/apparmor.d/local/sshd` grants `owner /work/** rwlk` and nothing else,
so a throwaway `sshd` reads its configuration only under the gate container's `/work`.
Measured 2026-11-24T02:48:03-05:00:
`sshd -f <round scratch>/sshd-probe/sshd_config -D -e` printed
`<round scratch>/sshd-probe/sshd_config: Permission denied`,
and `cargo test --test native_binary -- at_a_terminal` on the same host failed at
`the throwaway sshd never accepted a connection on port 37481`,
which is before every assertion of either control.
So the red and green of the terminal assertion were shown in the gate image and not on the host.

### Red and green of the terminal assertion, in the gate image

Green:
the six controls' run recorded under "What the runs showed" has both terminal controls passing
with the assertion in place.

Red:
with the demonstration in `red-demo-ssh-false-cannot-start.patch`,
where each wrapped arm's `PATH` holds a link to `/usr/bin/git` and a mode-0600 file named `false`,
both controls fail at the assertion and quote the transcript it read.
The host-key control's transcript holds:

```text
ssh_askpass: exec(false): Permission denied
Host key verification failed.
fatal: Could not read from remote repository.
```

and the passphrase control's holds:

```text
ssh_askpass: exec(false): Permission denied
user@127.0.0.1: Permission denied (publickey).
fatal: Could not read from remote repository.
```

Every other assertion of both arms still holds in that state,
which is the trap itself:
the status is 128,
the key is refused,
and no question is asked,
and only the assertion this round added separates a program that answered nothing from one that never started.
`Summary [1.334s] 5 tests run: 3 passed, 2 failed, 10844 skipped`
(`gate-image-red-ssh-run.txt` in this round's `keep/`).

With the same `PATH` and the two assertion calls removed
(`old-blindness-ssh-same-state-without-the-assertion.patch`),
the same run passes every one of the five:
`Summary [1.436s] 5 tests run: 5 passed, 10844 skipped`
(`gate-image-old-blindness-run.txt` in this round's `keep/`),
which is the blindness the ninth batch predicted and this round closes.
The `PATH` has to hold a `git` link because the wrapper resolves the real Git from `PATH`:
a `PATH` naming no Git stopped the command before it reached `ssh`,
with `Could not find a real Git executable after examining 1 PATH candidates`,
which was the first attempt at this demonstration and is recorded here rather than kept,
because the run's log was overwritten by the second run of the same file.

## Upstream filing artifact

### Upstream filing decision

Nothing to add upstream.
These incidents are local policy mismatches for this host's configured paths and the custom Helium profile.

- Upstream fault:
  not established.
  The applications expose the paths and behavior used here;
  the local profile did not cover them.
- Upstream fix capability:
  not required for the verified local configuration changes.
- Supported use case:
  the actual native services,
  wrapper,
  browser launcher,
  password database,
  source workspace,
  and unprivileged container were exercised locally.
- Contribution policy:
  no filing is proposed.
  Incus also prohibits direct LLM-filed issues,
  and these local caller and policy incidents are not upstream-filing artifacts.
- Likelihood of an upstream fix:
  not assessed because no upstream defect is claimed.
- Minimal compatible prototype:
  the installed local rules and their passing fixtures are the consumer-side configuration changes.
  No upstream patch is offered.

Do not file a report from this document.
Reassess only if a reproducible defect remains after the
application and profile agree on the intended path and behavior.

## Tenth batch: git listing the folders on PATH, 2026-11-24

In the window of the whole gate run `native-mEmcZt` on `main` at `adcb708071`
(2026-11-24T14:15:42-05:00 to 14:37:51-05:00),
the `git` profile was denied `open` with read access on four folders,
each twice:
`~/.cargo/bin/`,
`~/.local/share/pnpm/bin/`,
`~/.jbcontext/bin/` and `/opt/rocm/bin/`.
Git opens each folder on `PATH` when it lists the commands it can run,
as `git help --all` does.
No test failed because of it.

Applied in `/etc/apparmor.d/local/git`,
by the owner's standing answer to add rules for whatever the work is denied:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/.cargo/bin/ r,
owner @{HOME}/.local/share/pnpm/bin/ r,
owner @{HOME}/.jbcontext/bin/ r,
/opt/rocm/bin/ r,
```

`apparmor_parser --replace /etc/apparmor.d/git` exited 0,
and `git help --all` afterwards exited 0 with no `git` denial in the kernel log.
The same window's `umount` request for `dac_override` stays refused,
as the ninth batch decided.
(Note of 2026-11-25:
the eleventh batch allows it,
by the owner's "Always widen apparmor.")

## Nineteenth batch: a swap file on the 860 drive's file system, 2026-11-28T02:45:46-05:00

Recorded by the coordinating session,
which applied it under the owner's rule "Always widen apparmor."
Unapproved and non-final.

Swap was nearly full again at 2026-11-28T02:44:23-05:00
(`SwapFree` 3,280,544 kB of 64,667,644 kB,
with eighteen rounds and nine guests alive),
and the old NVMe's swap partition was still waiting on its file system's shrink.
The session made a 64 GiB swap file on the 860 drive's file system as a bridge,
and two profiles refused two steps of it.

`btrfs filesystem mkswapfile --size 64g <the file>` answered `ERROR: cannot create new swapfile: Permission denied`,
and the audit log named the cause:

```text
apparmor="DENIED" operation="mknod" class="file" profile="btrfs" name="/var/mnt/encrypted/swap-file-that-bridges-until-the-old-nvme-swap-partition-is-up-2026-11-28" comm="btrfs" requested_mask="c" denied_mask="c"
```

After the rule and a reload at 02:44:35 the file was made.
`swapon --priority 10 <the file>` then answered `Permission denied`:

```text
apparmor="DENIED" operation="open" class="file" profile="swapon" name="/var/mnt/encrypted/swap-file-that-bridges-until-the-old-nvme-swap-partition-is-up-2026-11-28" comm="swapon" requested_mask="r"
```

The rules,
one in each profile's local file
(`swapon` had no local file before):

```text
# /etc/apparmor.d/local/btrfs, nineteenth batch
/var/mnt/encrypted/swap-file-* rw,

# /etc/apparmor.d/local/swapon, nineteenth batch
/var/mnt/encrypted/swap-file-* rw,
```

After the second reload at 02:45:46 the swap file went on behind `zram`,
and `SwapFree` read 72,571,516 kB of 131,776,504 kB.
The file is in no `fstab`,
so it does not survive a reboot,
and it is switched off and deleted once the partition is up.
While it is on,
`mount-860.service` cannot be stopped,
because the mount is held.

## Eighteenth batch: cryptsetup reads the 860 drive's key file, 2026-11-28T01:50:04-05:00

Recorded by the coordinating session,
which applied it under the owner's rule "Always widen apparmor."
Unapproved and non-final.

The owner asked for the old system's unit that unlocks and mounts the 860 drive at login
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
The unit runs `cryptsetup luksOpen` with a key file under `/etc/cryptkeys/`.
Its first start,
at 2026-11-28T01:48:56-05:00,
printed `Failed to open key file.` three times and failed.
A test open of the key slot,
which changes nothing
(`cryptsetup open --test-passphrase --key-file /etc/cryptkeys/sda.key <the drive>`),
failed the same way,
and the audit log named the cause:

```text
apparmor="DENIED" operation="open" class="file" profile="cryptsetup" name="/etc/cryptkeys/sda.key" comm="cryptsetup" requested_mask="r" denied_mask="r"
```

The profile `/etc/apparmor.d/cryptsetup` allows a key only under the run directory's `cryptsetup` folder.
The rules added to its local file:

```text
# /etc/apparmor.d/local/cryptsetup, eighteenth batch
/etc/cryptkeys/ r,
/etc/cryptkeys/* r,
```

The profile was reloaded with `apparmor_parser --replace /etc/apparmor.d/cryptsetup` at 01:50:04.
The same test open then ended 0,
and the unit finished at 01:50:27 with the drive mounted.
The denial was not in the kernel log the session first searched;
it was in `/var/log/audit/audit.log`.

## Seventeenth batch: the commit service's marks file in a container's root home, 2026-11-27T09:14:59-05:00

Met when the service-manager install proof,
with its Git now writing as the owner of `/work` (issue 6587),
stopped at its next step:
the commit service answered `outcome=failed:repository-permission-denied` for a landing in a folder its own user owns.
`/var/log/audit/audit.log` held 18 records in the hour before:

```text
apparmor="DENIED" operation="mknod" class="file" profile="git" name="/root/.local/state/monochromatic-git-policy-cli/service/<hash>/marks-<n>.lock" comm="git" requested_mask="c" denied_mask="c"
```

The service hands `git fast-import` an unnamed scratch file where it can,
which is what happens on this host
(`local/git` already grants `scratch/#<n>` in that state folder).
Where it cannot,
as in the proof's container,
`package/git-policy/cli/src/native/landing/service_land_objects_of_batch.rs` passes
`--export-marks=<journal>/marks-<seq>`,
and Git makes `marks-<seq>.lock` beside the journal.
No rule covered that name,
so Git was refused,
the service read "permission denied",
and the landing failed.
Under the owner's rule recorded under "Eleventh batch",
`/etc/apparmor.d/local/git` gained

```text
owner @{HOME}/.local/state/monochromatic-git-policy-cli/service/*/marks-@{int}{,.lock} rwlk,
```

and `apparmor_parser --replace /etc/apparmor.d/git` exited 0.

That rule matched nothing.
`@{int}` is one to ten digits
(`/etc/apparmor.d/tunables/system`,
line 27),
and the service numbers its marks with sixteen
(`marks-1795789803456142.lock`),
which the summary that masked the digits hid from the session that wrote the rule.
Two more records of the same name followed,
at 09:30:03 and 09:32:08,
from the proof's next runs.
The rule was corrected at 2026-11-27T09:32:43-05:00 to

```text
owner @{HOME}/.local/state/monochromatic-git-policy-cli/service/*/marks-[0-9]*{,.lock} rwlk,
```

`@{HOME}` covers `/root`:
`/etc/apparmor.d/tunables/home`,
line 21,
reads `@{HOME}=@{HOMEDIRS}/*/ /root/`.

Exercised after the correction,
in one container of the gate image
(`localhost/git-policy-native-test:gpc-gate-wrapper-next-alpha-on-1c8acd5bfb-20261127T075019-0500`),
as its root,
with `/work` handed to that user:

```text
printf "done\n" | /usr/bin/git fast-import --quiet --done --export-marks=/root/.local/state/monochromatic-git-policy-cli/service/<hash>/marks-1795788270296498
exit 0; file present
printf "done\n" | /usr/bin/git fast-import --quiet --done --export-marks=/root/.local/state/monochromatic-git-policy-cli/service/<hash>/other-1795788270296498
error: unable to write marks file /root/.local/state/monochromatic-git-policy-cli/service/<hash>/other-1795788270296498: Permission denied
exit 1; file absent
```

The second command is the control:
a name the rule does not cover is still refused,
and the audit log holds one record for it and none for the first.

Not located:
the same proof runs left `capable` records for `dac_override` under the `git` profile
(seven at 09:30,
five at 09:32).
That capability stays refused on purpose
("Sixteenth batch"),
a `capable` record names no path,
and the round that reruns the proofs reports the owner and mode of any path a Git step is still refused.

## Sixteenth batch: the harness's diff folder, the gate fixture's relay, and a proof that runs Git as root, 2026-11-27T08:38:28-05:00

Met while reading why `package/git-policy/cli.container-tests/src/bin/service_manager_install_proof.rs` could not make a worktree in its container
(`doc/troubleshooting/git-cannot-mkdir-inside-the-container-proof.md`).
`/var/log/audit/audit.log` held four families for the `git` profile in the six hours before
(the kernel journal held none):

1.  17 `capable` records,
    `capname="dac_override"`,
    `comm="git"`,
    at 08:26 and 08:27:
    the proof runs Git as the container's root in `/work`,
    which the image leaves owned by the container's user,
    so every directory Git makes there asks for that capability.
    It stays refused,
    for the reason recorded under "The `git` `dac_override` records are the any-name fixture's Git (issue 6459)":
    a grant would let a root Git on this host pass every file permission check.
    The proof is what changes (issue 6587):
    it runs Git as the owner of the directory it writes.
2.  Six `mkdir` records for `/tmp/zz/`,
    `/tmp/zz2/`,
    `/tmp/wt-one/` and `/work2/wt/`,
    `requested_mask="c"`:
    the probes of the round that met the first family.
    The profile holds no rule for those places and none was added:
    nothing but a probe writes there.
3.  Four `mknod` records for `/tmp/claude-1000/bash-edit-diff/<id>/index.lock`,
    `requested_mask="c"`,
    at 07:34 and 07:46:
    Claude Code's own diff of a Bash edit runs Git in a repository it makes there,
    and the profile let Git read that folder and not write it.
    `/etc/apparmor.d/local/git` gained

    ```text
    owner /tmp/claude-@{uid}/bash-edit-diff/** rwlk -> /tmp/claude-@{uid}/bash-edit-diff/**,
    ```

4.  Six `exec` records in `git//ssh` for `/work/package/git-policy/cli/target/gate-fixtures/process-<pid>/.../relay`,
    `requested_mask="x"`,
    in the gate of 2026-11-27:
    the program the ssh terminal test's `ProxyCommand` names,
    which the fourteenth batch granted on the host and not in the gate.
    `/etc/apparmor.d/local/git_ssh` gained

    ```text
    owner /work/**/gate-fixtures/**/relay rix,
    ```

`apparmor_parser --replace /etc/apparmor.d/git` exited 0 and `aa-status` lists `git` and `git//ssh`.
Neither new rule has been exercised since:
the next gate shows whether the relay's records are gone,
and the next Bash edit whether the diff folder's are.

## Fifteenth batch: gh downloading a wrapper release into the repository's cache, 2026-11-27T08:28:28-05:00

Met while unpacking the wrapper's `0.6.1-alpha.48` beside alpha.47's for its release passes:
`gh release download ... --dir .cache/wrapper-release-0.6.1-alpha.48/download` ended with
`open .../download: permission denied`,
while the same download into `~/temp/agent` worked.
`/var/log/audit/audit.log` held one record
(the kernel journal held none):

```text
apparmor="DENIED" operation="open" class="file" profile="gh" name="~/Monochromatic/.cache/wrapper-release-0.6.1-alpha.48/download/" comm="gh" requested_mask="r" denied_mask="r"
```

Under the owner's rule recorded under "Eleventh batch",
`/etc/apparmor.d/local/gh` gained one rule and the profile was reloaded with `apparmor_parser --replace`:

```text
owner @{HOME}/Monochromatic/.cache/wrapper-release-*/{,**} rw,
```

The same download then wrote the archive there,
byte for byte the one downloaded into scratch (`cmp`),
and the audit log gained no further record for that folder.

## Fourteenth batch: the ssh terminal tests on the host, and a round's preloaded shim, 2026-11-26T17:05:00-05:00

Met while checking the alpha.47 host-key round before its merge:
the wrapper's four `ssh_terminal` binary tests (`package/git-policy/cli/src/native/binary/binary_ssh_terminal_tests.rs`)
failed four of four on the host,
on `main` too,
while the container gate passed them.
Each starts a throwaway `sshd` from a fixture under the cargo build folder
(`~/.cargo/build/<toolchain>/<hash>/debug/build/monochromatic-git-policy-cli/test-fixtures/process-<pid>/...`),
and the earlier batches had granted that fixture only under the gate's `/work`.
Under the owner's rule recorded under "Eleventh batch" the profiles were widened,
each step measured from `/var/log/audit/audit.log`
(the kernel journal held none of these records):

1.  `sshd` was denied reading the fixture's `sshd_config` (one record per test),
    exited,
    and each test waited ten seconds for a port:
    `/etc/apparmor.d/local/sshd` gained `owner @{HOME}/.cargo/build/** rwlk,`,
    and `local/sshd-session` `owner @{HOME}/.cargo/build/** r,`
    (`ssh-keygen` already held that tree for the signing tests).
    Two of four then passed.
2.  `ssh` was denied 7 reads and 1 create in the fixture (keys,
    `known_hosts`),
    and `git//ssh` 13 reads,
    1 create and one exec of `/usr/bin/bash`
    (the shell ssh starts a `ProxyCommand` through):
    `local/ssh` and `local/git_ssh` gained `owner @{HOME}/.cargo/build/** rwk,`,
    and `local/git_ssh` `@{bin}/bash rix,`.
    Four of four then passed:
    `test result: ok. 4 passed; 0 failed`.
3.  One denial was left:
    `git//ssh` running the fixture's `relay`,
    the program the test's `ProxyCommand` names;
    the test passed without it,
    so it was not exercising what it names:
    `local/git_ssh` gained `owner @{HOME}/.cargo/build/**/test-fixtures/**/relay rix,`.

In the same window,
issue 6518's round preloaded a measurement shim it built in its scratch folder into Git,
and the `git` profile denied 378 `file_mmap` of `scratch/shim/eraser_shim.so`:
`local/git` gained `owner @{HOME}/temp/agent/**/scratch/**.so m,`.
Logs:
`~/temp/agent/ssh-terminal-sshd-on-the-host-2026-11-26/keep/`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).

## Thirteenth batch: IVPN Desktop 3.15.15, and apparmor_parser reading scratch drafts, 2026-11-26T01:41:13-05:00

Met while installing the AUR packages `ivpn` and `ivpn-ui` `3.15.15` through Shelly
(the build failure itself is in `doc/troubleshooting/ivpn-ui-aur-recipe-nvm-rejects-npmrc-prefix-in-builder-home.md`).
Under the owner's rule recorded under "Eleventh batch",
and the owner's request on 2026-11-26 to make sure both packages "have suitable apparmor rules".
Probes ran in throwaway network namespaces (`sudo unshare --net`),
so no firewall rule,
route or tunnel reached the host;
the AVC windows were read from `/var/log/audit/audit.log`.
Probe logs:
`~/temp/agent/ivpn-apparmor-netns-probes-2026-11-26/keep/`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).

### OpenVPN connections were denied their configuration

The IVPN daemon runs `/usr/sbin/openvpn --config /etc/opt/ivpn/mutable/openvpn.cfg`
(IVPN `daemon/service/service_connect.go:427-433`,
`daemon/vpn/openvpn/openvpn.go:435`).
The enforcing `openvpn` profile reads only `/etc/openvpn/**`,
so with a probe configuration at that exact path the measured result was:

```text
apparmor="DENIED" operation="open" class="file" profile="openvpn" name="/etc/opt/ivpn/mutable/openvpn.cfg" requested_mask="r"
Options error: In [CMD-LINE]:1: Error opening configuration file: /etc/opt/ivpn/mutable/openvpn.cfg
```

Every IVPN OpenVPN connection would have stopped there.
The new `/etc/apparmor.d/local/openvpn` grants the configuration,
the proxy credential file,
the bundled `ca.crt` and `ta.key`,
and runs IVPN's `client.up` and `client.down` DNS scripts in a child profile:

```text
# /etc/apparmor.d/local/openvpn (new)
/etc/opt/ivpn/mutable/openvpn.cfg r,
/etc/opt/ivpn/mutable/proxyauth.txt r,
/opt/ivpn/etc/ca.crt r,
/opt/ivpn/etc/ta.key r,
/opt/ivpn/etc/client.{up,down} rcx -> ivpn-client-updown,
profile ivpn-client-updown {
  include <abstractions/attached/base>
  include <abstractions/attached/consoles>
  /opt/ivpn/etc/client.{up,down} r,
  @{sh_path} rix,
  @{bin}/mv rix,
  @{bin}/chmod rix,
  @{bin}/resolvectl rPx,
  /etc/resolv.conf rw,
  /etc/resolv.conf.ivpnsave rw,
  include if exists <local/openvpn_ivpn-client-updown>
}
```

After `apparmor_parser --replace /etc/apparmor.d/openvpn.apparmor.d`,
the same probe read the configuration,
built its TLS context from the CA and key,
and stopped only at the namespace's intended `Network is unreachable`,
with no `openvpn` denial.
The child profile ran both scripts with `-use-resolvconf /usr/bin/resolvectl`
(the branch used when `systemd-resolved` answers),
and `resolvectl` ran under its own profile;
an interface name that does not exist kept host DNS untouched.
Run from `/`,
the service's working directory,
there was no denial;
run from a folder inside the owner's home,
`dac_read_search` and `dac_override` were denied for traversing it,
which is a property of the probe and was not granted.
The `resolv.conf` rewrite branch,
used only without `systemd-resolved`,
and a real tunnel's `up` call were not exercised.

### WireGuard already worked through the existing profiles

IVPN's bundled `/opt/ivpn/wireguard-tools/wg-quick` with IVPN's configuration shape
(`AllowedIPs = 0.0.0.0/0, ::/0`,
`SaveConfig = true`) runs `ip`,
`nft -f /dev/fd/63`,
`sysctl` and `sync` under their enforcing profiles.
`up` and `down` both exited `0` and removed the interface,
rules and nft tables,
with no AVC.
With the configuration under `~/temp/agent`,
`down` failed instead:
the `sync` profile has no `dac_override`,
root needed it to reach a file below the owner's `0700` folders,
and `wg-quick`'s `set -e` then left the interface,
rules and nft tables in place.
IVPN keeps the file in `/etc/opt/ivpn/mutable`,
which root reaches without that capability,
so nothing was granted for it.

### New profiles for IVPN's own programs

- `/etc/apparmor.d/ivpn`,
  enforcing:
  the CLI reads `/etc/opt/ivpn/mutable/port.txt`,
  talks TCP to the daemon,
  and `ivpn exclude` replaces itself with the requested command (`/** pux`).
  `ivpn status`,
  `ivpn splittun -status` and `ivpn servers` ran with no denial.
  With split tunneling on,
  `ivpn exclude /usr/bin/env` and the UI's form `sh -c '/usr/bin/ivpn exclude  /usr/bin/env'` ran with no denial.
  The first draft used `PUx`:
  the kernel then marked the exec secure and glibc dropped `TMPDIR` from the launched program,
  which a direct start keeps
  (see `doc/troubleshooting/pdeathsig-is-cleared-by-a-confined-exec.md` for the secure-exec rule);
  with `pux` the variable arrived.
- `/etc/apparmor.d/ivpn-ui`,
  `flags=(unconfined)` with `userns`,
  the form apparmor.d uses for its Electron applications here
  (`obsidian`,
  `Discord`,
  `signal-desktop`,
  `1password`,
  `balena-etcher`).
  A launch in a nested headless `kwin_wayland --virtual` with a private D-Bus showed every process labelled
  `ivpn-ui (unconfined)` and an established connection to the daemon's port.
- `/etc/apparmor.d/ivpn-service`,
  in complain mode,
  a documented exception like the package complain profiles.
  It lists `Px` for each child that has its own profile
  (`openvpn`,
  `ip`,
  `nft`,
  `sysctl`,
  `sync`,
  `resolvectl`,
  `ps`,
  `uname`,
  `mount`,
  `umount`,
  `runuser`),
  so those keep the confinement they get from an unconfined daemon,
  and lets IVPN's scripts and bundled helpers inherit it.
  After `systemctl restart ivpn-service` the daemon ran as `ivpn-service (complain)`.
  Its first start logged `netlink dgram` and its own `mountinfo`;
  both are in the profile now,
  and the next start logged nothing.
  `firewall.sh -enable`,
  `-status` and `-disable`
  and `wg-quick up` and `down` under `aa-exec --profile ivpn-service` in a namespace logged nothing either,
  while a control read of `/etc/shadow` under the same profile was logged.
  When the owner then opened the UI and turned on inverse split tunneling,
  complain mode logged `splittun.sh` running `/usr/bin/rmdir` on `/sys/fs/cgroup/net_cls/ivpn-exclude/`
  (as `ivpn-service//null-/usr/bin/rmdir`,
  with `dac_override`)
  and the daemon reading desktop-entry icons such as `/usr/share/hplip/data/images/128x128/hp_logo.png`;
  `rmdir` and `png`,
  `svg`,
  `svgz` and `xpm` files under `/usr/{,local/}share` and `/opt` were added.
  The `//null-` name itself is a learning profile,
  one per program path,
  and the kernel does not release it when nothing uses it:
  see [the learning-profile record][learning-profiles].
  The owner then connected and disconnected with WireGuard (with V2Ray) and with OpenVPN,
  with inverse split tunneling on and Firefox ESR started through it;
  complain mode logged nothing further for `ivpn-service`,
  and `openvpn` and `openvpn//ivpn-client-updown` logged no denial.
  The built-in firewall was not used,
  since the owner does not use it;
  it ran under the profile only in the namespace probes.
  On 2026-11-26 at 06:55 UTC the profile was switched to enforce
  (`flags=(complain)` removed,
  `apparmor_parser --replace`),
  while the owner's tunnel stayed up:
  the daemon and its `v2ray` helper then ran as `ivpn-service (enforce)`,
  the namespace probes (firewall enable,
  status,
  disable;
  `wg-quick` up and down) all exited `0` under it,
  and the next minute of live use held no `ivpn-service` denial.

### The daemon's netlink socket leaks into `ip` and `ps`

Once the owner turned on split tunneling,
the stock `ip` profile logged 1128 denials between 06:40 and 06:48 UTC,
90 to 188 a minute,
all of one shape:

```text
apparmor="DENIED" operation="file_inherit" class="net" info="failed type match" profile="ip" comm="ip" family="netlink" sock_type="dgram"
```

`ivpn-service` holds a netlink datagram socket without close-on-exec
(fd 7,
`flags=02`,
its inode listed in `/proc/<pid>/net/netlink`),
and polls `ip route` (IVPN `daemon/netinfo/netinfo_linux.go:74`);
its `ps -aux` children met the same denial.
`ip` and `ps` still worked with the descriptor revoked,
but the flood fed an audit backlog that already drops records.
This does not depend on the new `ivpn-service` profile:
an unconfined daemon's children attach to `ip` and `ps` the same way.
Applied with `append-a-batch-of-local-rules-and-load.ts`
(label `ivpn-netlink-inherit-and-aa-install-cpu-max-2026-11-26`),
following the owner's rule rather than an apparmor.d-style `deny` silencer:

```text
# /etc/apparmor.d/local/ip, /etc/apparmor.d/local/ps
# and, after the owner's connects at 06:52 UTC met the same denial in them,
# /etc/apparmor.d/local/nft, local/resolvectl, local/sysctl and local/sync
network netlink dgram,
# /etc/apparmor.d/local/aa-install
@{sys}/fs/cgroup/user.slice/user-@{uid}.slice/user@@{uid}.service/app.slice/*/cpu.max r,
```

The next 20 seconds held no `ip`,
`ps` or `aa-install` denial.
The `aa-install` line answers five denials of `.../user@1000.service/app.slice/claude-code-bash/cpu.max`
from this session's Shelly transactions,
whose apparmor.d hook runs `aa-install` in the caller's cgroup;
the file belongs to the user,
so the existing `owner` rule could not match it.
`sudo aa-install --status` afterwards reported 710 profiles up to date with no denial.

### Firefox ESR started through the split tunnel

The owner then started Firefox ESR (`/opt/firefox-esr`) from the IVPN UI:
its process carried `IVPN_STARTED_BY_PARENT=IVPN_UI`,
its parent was `ivpn-ui`,
and it ran as `firefox (enforce)`.
`firefox` was denied the root-owned `/etc/os-release` (four reads),
and `firefox-crashreporter`,
whose `@{lib_dirs}` names `/opt/firefox` only,
was denied `/opt/firefox-esr/defaults/pref/` and `/opt/firefox-esr/libxul.so`.
`aa-exec --profile firefox -- head --lines=1 /etc/os-release`
and the same read of `libxul.so` under `firefox-crashreporter` reproduced both denials first.

```text
# /etc/apparmor.d/local/firefox (appended)
/etc/os-release r,
# /etc/apparmor.d/local/firefox-crashreporter (new)
/opt/firefox-esr/{,**} r,
```

These were appended by hand and loaded with
`apparmor_parser --replace /etc/apparmor.d/firefox.apparmor.d /etc/apparmor.d/firefox-crashreporter`.
`append-a-batch-of-local-rules-and-load.ts` would have reloaded `/etc/apparmor.d/firefox`,
the `apparmor` package's unconfined-flag stub that `/etc/apparmor.d/disable/firefox` keeps out of the boot load;
`apparmor_parser` loads a file named on its command line regardless of that folder,
so the stub would have replaced the enforcing `firefox` profile.
Afterwards both profiles were still enforcing and both reads succeeded with no denial.

### Tor Browser's pluggable transport and shader cache

Seen in the same window,
from Tor Browser started on its own (not through the split tunnel).
Between 06:55 and 07:02 UTC `torbrowser-tor` denied `lyrebird`,
the pluggable transport `tor` runs inside that profile,
362 `inet` and 144 `inet6` datagram sockets,
two `inet6` stream sockets and its own `/proc/<pid>/cgroup`;
the stock profile allows only `network inet stream`,
so datagram transports could not run.
`torbrowser` denied 59 locks on `.cache/mesa_shader_cache/<xx>/<hash>.tmp`,
where its rule grants `rw` but not `k`.
The owner then said "Grant tor."
Applied with `append-a-batch-of-local-rules-and-load.ts` (label `tor-browser-lyrebird-and-shader-cache-2026-11-26`):

```text
# /etc/apparmor.d/local/torbrowser-tor (new)
network inet dgram,
network inet6 dgram,
network inet6 stream,
owner @{PROC}/@{pid}/cgroup r,
# /etc/apparmor.d/local/torbrowser (new)
owner @{lib_dirs}/.cache/{,**} k,
```

A first check reported 289 Tor Browser denials in the 90 seconds before loading and none after.
Re-read from `/var/log/audit/audit.log` alone (it had not rotated since 01:11 local) with the whole output,
that zero held:
the socket denials stopped at the load.
The check was incomplete rather than wrong:
it counted logged denials only,
and the owner then reported Tor Browser still not connecting because of an unlogged `deny`.
The reader itself was faulty:
it took `stdout` from one `rg` over five audit files,
which the agent harness cuts to its start when it is long,
and two later queries returned no `lyrebird` line where the file held 1194.

The stock profile's `deny /etc/resolv.conf r`,
`deny /etc/hosts r` and `deny /etc/nsswitch.conf r` apply to `lyrebird` too,
because it runs there through `PluggableTransports/** mix`;
`deny` rules are not logged,
and a local allow cannot lift them.
Snowflake has to resolve its front (`app.datapacket.com`) and its STUN servers.
Without `/etc/resolv.conf` a resolver falls back to `127.0.0.1:53`,
and nothing listens there on this host (systemd-resolved is on `127.0.0.53`).
`aa-exec --profile torbrowser-tor -- getent hosts app.datapacket.com` exited `2` with no AVC,
while the same lookup outside the profile returned an address.

An exact-path `cx` rule for `lyrebird` failed to compile
("profile has merged rule with conflicting x modifiers") against the stock glob.
AppArmor 4.1's `priority=` qualifier,
which "will completely override permissions of lower priority rules
where they overlap" (`apparmor.d(5)`),
compiled:

```text
# /etc/apparmor.d/local/torbrowser-tor (added)
priority=1 @{lib_dirs}/TorBrowser/Tor/PluggableTransports/lyrebird rcx -> lyrebird,
signal receive set=(term kill) peer=torbrowser,
profile lyrebird {
  include <abstractions/base-strict>
  include <abstractions/nameservice-strict>
  include <abstractions/ssl_certs>
  network inet stream,
  network inet6 stream,
  network inet dgram,
  network inet6 dgram,
  network netlink raw,
  @{lib_dirs}/TorBrowser/Tor/PluggableTransports/lyrebird mr,
  @{lib_dirs}/TorBrowser/Tor/PluggableTransports/{,**} r,
  owner @{data_dirs}/Tor/pt_state/{,**} rw,
  owner @{PROC}/@{pid}/cgroup r,
  owner @{PROC}/@{pid}/mountinfo r,
  @{PROC}/sys/net/core/somaxconn r,
  @{sys}/kernel/mm/transparent_hugepage/hpage_pmd_size r,
  owner @{sys}/fs/cgroup/user.slice/user-@{uid}.slice/user@@{uid}.service/app.slice/*/cpu.max r,
  signal receive peer=torbrowser-tor,
  include if exists <local/torbrowser-tor_lyrebird>
}
# /etc/apparmor.d/local/torbrowser (appended)
owner @{lib_dirs}/.config/pulse/ rw,
owner @{lib_dirs}/.config/pulse/** rwk,
```

`tor` itself keeps the stock denies.
The signal rule answers the browser's `term` and `kill` being denied at 07:06:18 UTC,
and the `pulse` lines its `mkdir` of `.config/pulse` at 07:05:45.
The child ran in complain mode while the owner restarted Tor Browser and connected,
which succeeded at 07:14 UTC with `lyrebird` labelled `torbrowser-tor//lyrebird (complain)`;
it logged only the `cpu.max` read,
which was added before switching it to enforce.
Under enforce,
`curl --socks5-hostname 127.0.0.1:9150 https://check.torproject.org/api/ip` returned
`{"IsTor":true,"IP":"<exit address>"}`,
and the next 45 seconds held no `torbrowser-tor` denial.

Upstream,
on 2026-11-26:
`roddhjav/apparmor.d` `main` at `4c4fec70fcd19307a871b3ecc7f117a9ad989c9f`
(`apparmor.d/groups/browsers/torbrowser-tor`) still has `network inet stream` only,
`PluggableTransports/** mix`,
and `deny /etc/resolv.conf r` and `deny /etc/nsswitch.conf r`,
so the failure is live there for any datagram or name-resolving transport.
`gh search issues` and `gh search prs` in that repository for `lyrebird`,
`snowflake`,
`torbrowser-tor resolv` and `pluggable transport` returned nothing,
while a broad `torbrowser` search returned closed issues (#1117,
#539,
#491,
#490,
#465,
#251),
so the search itself works.
The diagnosis,
an upstream patch and the issue draft the owner asked for are in
`doc/troubleshooting/apparmor-d-torbrowser-tor-denies-name-lookups-to-pluggable-transports.md`.

The same reader fault touches this batch's other "no denial" checks;
re-read the same way,
`ivpn-service` (since enforce),
`ip` and `ps` (after 06:50:21 UTC) and `nft`,
`resolvectl`,
`sysctl` and `sync` (after 06:58:40 UTC) still held none.
The `firefox` denials after 06:58:40 were another session's negative control
(`~/Documents/Restore Firefox/Unrelated_apparmor-negative-control`).
These are apparmor.d's `torbrowser` and `torbrowser-tor`,
not the `apparmor` package's `torbrowser.Browser.firefox` and `torbrowser.Tor.tor`,
whose empty local files were left alone.
`zfs` denying `/sys/module/zfs/version` once was seen and not granted.
The [module version check](#reading-the-running-zfs-module-version-at-2026-12-13t1620530000) records the later grant.

### apparmor_parser on drafts in the scratch folder

`sudo apparmor_parser --skip-kernel-load` on profile drafts in `~/temp/agent`
printed `File ... not found, skipping...` and exited `13`;
the denials were `capability dac_read_search` and `capability dac_override`.
The owner then said "Widen apparmor rules so apparmor_parser works."
Applied with `append-a-batch-of-local-rules-and-load.ts` (label `apparmor-parser-scratch-read-2026-11-26`):

```text
# /etc/apparmor.d/local/apparmor_parser
capability dac_read_search,
capability dac_override,
@{HOME}/temp/agent/{,**} r,
```

All three drafts then parsed from the scratch folder with exit `0` and no denial.

## Twelfth batch: Git and pdftotext in ~/Plain, and systemd-analyze on user units, 2026-11-26T00:03:44-05:00

Met while resolving the Garage sync's conflict copies and building `package/garage-file-sync/linux-client`,
read from `/var/log/audit/audit.log` between 2026-11-25T21:00-05:00 and the batch:

- `git` reading `~/Plain/Text/Reference/Legal/.git/HEAD` (5) and `~/Plain/Text/Reference/Health/.git` (4),
  so Git in those repositories printed "not a git repository" or "error opening ... Permission denied";
  the stock profile grants only `@{user_projects_dirs}`.
  Health's Git directory was restored to `~/.local/share/health-records-git` the same night,
  so it is granted too.
- `git` reading the Claude Code harness's per-command diff folders under `/tmp/claude-1000/bash-edit-diff/` (about 200).
- `systemd-analyze --user verify` reading `~/.config/systemd/user/`,
  `/run/user/1000/systemd/user{,.control}/`,
  the folders of the unit files it was given (scratch and worktree folders),
  `~/.config/environment.d/`,
  and running the two user environment generators.
  A writer and two reviewers worked around this by reading units by hand instead.
- `pdftotext` opening `~/Plain/.../carleton-counter-2026-08-26--518a77e7.pdf.conflict1`,
  a PDF whose name does not end in `.pdf`;
  the session fed it through standard input instead.

Those two workarounds broke the owner's rule recorded under "Eleventh batch",
because the session had not read this file;
the owner then said "Add the rules".
Applied with `append-a-batch-of-local-rules-and-load.ts` (labels `twelfth-batch-2026-11-26` and `twelfth-batch-environment-d-2026-11-26`):

```text
# /etc/apparmor.d/local/git
owner @{HOME}/Plain/ r,
owner @{HOME}/Plain/** rwlk -> @{HOME}/Plain/**,
owner @{HOME}/.local/share/health-records-git/ r,
owner @{HOME}/.local/share/health-records-git/** rwlk -> @{HOME}/.local/share/health-records-git/**,
owner /tmp/claude-@{uid}/bash-edit-diff/ r,
owner /tmp/claude-@{uid}/bash-edit-diff/** r,
# /etc/apparmor.d/local/systemd-analyze
owner @{HOME}/.config/systemd/user/ r,
owner @{HOME}/.config/systemd/user/** r,
owner @{run}/user/@{uid}/systemd/ r,
owner @{run}/user/@{uid}/systemd/** r,
owner @{HOME}/temp/agent/** r,
owner @{HOME}/Monochromatic/** r,
/usr/lib/systemd/user-environment-generators/* rix,
owner @{HOME}/.config/environment.d/ r,
owner @{HOME}/.config/environment.d/** r,
# /etc/apparmor.d/local/pdftotext (new)
owner @{HOME}/Plain/** r,
```

`apparmor_parser --replace` loaded `git`,
`systemd-analyze` and `pdftotext`.
Afterwards `git log` and `git status` worked in both repositories,
`systemd-analyze --user verify` of the installed `rclone-bisync-garage*` units exited 0 with no message,
and `pdftotext` read a PDF under `~/Plain`;
the audit log held no new denial for these profiles.
No exec grant was added under `~/Plain`,
so repository hooks there still cannot run.

Seen in the same window and not granted,
since this work did not need them:
`gh` running `~/Monochromatic/.cache/toolchain-launchers/monochromatic-git-policy-cli` (3;
its `gh api` reads succeeded),
`helium`,
`systemd-coredump`,
`wl-copy` and `systemd-oomd`.

## Eleventh batch: carving swap from the old NVMe, and the owner's rule to always widen, 2026-11-25

The owner,
on 2026-11-25 while this session worked around a denial instead of widening the profile:
"Always widen apparmor."
So a denial the work meets is answered by a rule that allows it,
written to the profile's `local/` file and reloaded,
never by moving the work somewhere the profile happens to allow.

The denials,
read from `/var/log/audit/audit.log` between 2026-11-25T14:20:00-05:00 and 14:32:00-05:00,
while the session unlocked and shrank the old NVMe's filesystem for a swap partition:

- `pacman-key` and `gpg` opening `/var/cache/pacman/pkg/linux-cachyos-7.3.5-2-x86_64_v4.pkg.tar.zst.sig` for read,
  so `sudo pacman-key --verify` printed `gpg: can't open ... Permission denied` even as root.
- `kmod` (`modinfo`,
  `insmod`) opening `dm-crypt.ko.zst` outside `/usr/lib/modules`.
- `cryptsetup` opening and creating a LUKS header backup under `~/temp/agent/`
  (`Cannot create header backup file`).
- `btrfs` reading `/sys/devices/virtual/block/dm-0/queue/zoned`,
  opening the mount folder of the filesystem it maintains,
  and asking `dac_read_search` and `dac_override`.

Applied,
one `local/` file each,
each under a comment naming its denial and the owner's words:

```text
# /etc/apparmor.d/local/pacman-key, /etc/apparmor.d/local/pacman-key_gpg, /etc/apparmor.d/local/gpg
/var/cache/pacman/pkg/** r,
# /etc/apparmor.d/local/kmod
/**.ko{,.gz,.xz,.zst} r,
# /etc/apparmor.d/local/cryptsetup
@{HOME}/temp/agent/** rwk,
# /etc/apparmor.d/local/btrfs
capability dac_read_search,
capability dac_override,
/sys/devices/virtual/block/*/queue/** r,
/** r,
# /etc/apparmor.d/local/umount
capability dac_override,
```

`apparmor_parser --replace` exited 0 for `pacman-key`,
`gpg`,
`kmod`,
`cryptsetup`,
`btrfs` and `umount`.
Afterwards `sudo pacman-key --verify` on that package printed
`gpg: Good signature from "CachyOS <admin@cachyos.org>" [full]`,
and `btrfs filesystem usage -T` read the mounted filesystem.
The `umount` rule ends the ninth batch's refusal of `dac_override`,
which every gate window since has logged (for example the gate at `7ed5ec0b34`).

Later the same afternoon,
while setting up zram writeback to the old NVMe
(`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
"zram writeback to the old NVMe"):

```text
# /etc/apparmor.d/local/systemd-analyze
/usr/bin/flatpak rix,
/sys/firmware/acpi/fpdt/** r,
/tmp/systemd-analyze-*/ rw,
/tmp/systemd-analyze-*/** rwl,
# /etc/apparmor.d/local/zram-generator
/{etc,run,usr/lib,usr/local/lib}/systemd/zram-generator.conf.d/ r,
/{etc,run,usr/lib,usr/local/lib}/systemd/zram-generator.conf.d/*.conf r,
@{HOME}/temp/agent/** rw,
capability dac_read_search,
capability dac_override,
/dev/dm-* rw,
/dev/mapper/ r,
/dev/mapper/* r,
```

`systemd-analyze verify` had printed a flatpak generator's `Permission denied`
and then failed with "Failed to setup working directory";
afterwards it exited 0 with no denial between 15:15:17 and 15:15:19.
The `zram-generator` profile allowed `/etc/systemd/zram-generator.conf` and none of its drop-in folders,
so a `conf.d` file made the generator fail with `Permission denied (os error 13)`,
which at boot is no zram swap at all;
and when `--setup-device` writes `backing_dev` the kernel opens the device as that process,
denied as `open /dev/dm-0 wr`.
A probe on a throwaway `zram2` read error 13 before the `/dev/dm-*` rule and error 16 (busy) after it.
The home and capability lines serve a dry run of the generator into a scratch folder.
The main `systemd-analyze` profile does include `local/systemd-analyze`,
on the line before its closing brace;
a search capped at two lines first hid it.

## Twentieth batch: ssh-keygen may write and ssh may read mvm's ovh key folder, 2026-11-28T04:38:04-05:00

This section was written by the round that built the `ovh` backend,
at 2026-11-28T03:18:50-05:00,
under the heading "Eighteenth batch:
ssh-keygen may write only under ~/.ssh".
The cryptsetup batch of 01:50:04 already holds that number,
so the coordinating session renumbered this one when it applied the rules,
and added "What was applied" at its end.

The ovh backend's round asked the host's `ssh-keygen` to make a keypair in its
own scratch folder and again in the test harness's scratch folder,
and both writes were refused:

```text
$ ssh-keygen -t ed25519 -f ~/temp/agent/<run>-scratch/keyprobe/id_ed25519 -N '' -C mvm -q
Saving key "~/temp/agent/<run>-scratch/keyprobe/id_ed25519" failed: Permission denied
```

A plain write in the same directory succeeded,
so the filesystem was never the obstacle:

```text
$ printf 'x' > plain.txt && echo "plain write ok"
plain write ok
```

The profile is the reason.
`/etc/apparmor.d/ssh-keygen` grants
`owner @{user_ssh_dirs}/ rw,` and `owner @{user_ssh_dirs}/* rwl -> @{user_ssh_dirs}/*,`,
and `@{user_ssh_dirs}` is `@{HOME}/@{XDG_SSH_DIR}` with `@{XDG_SSH_DIR}=".ssh"`
(`/etc/apparmor.d/tunables/home.d/apparmor.d`,
lines 44 and 71).
`/etc/apparmor.d/local/ssh-keygen` adds the git signing buffer paths under `@{tmp}` and under `@{HOME}/temp/agent`,
a cargo build folder,
`/work/**`,
and the git verification buffer,
none of which covers a keypair.

What the denial reaches:

- `mvm --backend hetzner create` and `mvm --backend ovh create` generate their
  managed keypair under `~/.local/share/mvm/<backend>/`,
  which is outside `@{user_ssh_dirs}`,
  so both refuse with the message in section `Twentieth batch: ssh-keygen may write and ssh may read mvm's ovh key folder, 2026-11-28T04:38:04-05:00` on this host;
- the ovh backend round's unit tests therefore write their own stand-in keypair
  into a scratch folder and never run `ssh-keygen`,
  and the billed provisioning test at `package/mvm/cli/src/backend/ovh/provision.expensive.unit.test.ts`
  will hit this denial until the profile changes.

Widening it is the coordinating session's call,
because it needs root;
a run cannot reload a profile.
The one line that would make both backends work on this host:

```text
# /etc/apparmor.d/local/ssh-keygen
owner @{HOME}/.local/share/mvm/** rw,
```

### What was applied

Recorded by the coordinating session,
which applied it under the owner's rule "Always widen apparmor."
Unapproved and non-final.

The rule for `ssh-keygen` is narrower than the line proposed:
the `ovh` backend's folder only,
because the owner approved that widening by name before the billed test,
and no run of the `hetzner` backend has met the denial on this host.
Reloaded at 2026-11-28T04:18:43-05:00;
the test's first run then made its keypair.

```text
# /etc/apparmor.d/local/ssh-keygen, twentieth batch
owner @{HOME}/.local/share/mvm/ovh/ rw,
owner @{HOME}/.local/share/mvm/ovh/* rw,
```

A second profile would have refused the next step.
`mvm` passes `ssh` the backend's key with `-i`,
and `scp` starts `ssh`;
`/etc/apparmor.d/ssh` lets `ssh` read keys only in the account's `.ssh` folder
(`owner @{user_ssh_dirs}/{,*} r,`).
That was read from the profile before any denial,
because the denial would have come after a billed machine existed.
Reloaded at 2026-11-28T04:38:04-05:00.

```text
# /etc/apparmor.d/local/ssh, twentieth batch
owner @{HOME}/.local/share/mvm/ovh/{,*} r,
```

The second run logged no AppArmor denial,
and it never reached `ssh`:
its machine did not become `ACTIVE`,
so the `ssh` rule is not yet exercised.
The `hetzner` backend's folder,
`~/.local/share/mvm/hetzner/`,
is covered by neither rule.

## Batch of 2026-11-28T19:08:13-05:00: `lsb_release` and the search shadow, the crash handler's reader, and the build-folder cleanup's lock

Written 2026-11-28T19:14:52-05:00.
Unapproved and non-final.
An earlier section of this record,
"Since 2026-11-28 the machine-wide launcher,
cargo's Git database and the launcher's lock",
listed four kinds of denial the audit log held that evening and said none was acted on.
The owner's rule is to widen.
Three were widened here;
one of the three switches a deletion on,
which its own subsection states with the owner's answer to it;
the fourth is still open.

### `lsb_release` may start the search shadow

`lsb_release` is a shell script that calls `find`.
On an agent session's `PATH`,
`find` is this repository's search shadow,
whose program lives under the toolchain's folder in the home.
The audit log held,
eleven times each between 18:00 and 18:26,
a refused `exec` and a refused read of that program by `lsb_release`.

Appended to `/etc/apparmor.d/local/lsb-release`:

```text
# /etc/apparmor.d/local/lsb-release
owner @{HOME}/.local/share/monochromatic-dev/toolchain/cargo-monochromatic-search-shadow/*/monochromatic-search-shadow-*/search-shadow rix,
```

Proof:
`lsb_release --all` run with the shadow's folder first on `PATH` printed the distribution's lines,
and the audit log holds no denial of the profile after the reload.

### The crash handler may read a crashed program under the home

`systemd-coredump` reads the crashed program to name its build.
The log held 120 refused reads of the toolchain's `node` and 46 of rustup's `rust-lld`,
both of which live under the home.

Appended to `/etc/apparmor.d/local/systemd-coredump`:

```text
# /etc/apparmor.d/local/systemd-coredump
@{HOME}/.local/share/monochromatic-dev/toolchain{,-global}/** r,
@{HOME}/.rustup/toolchains/** r,
```

The rules carry no `owner` because the handler does not run as the account.
Two files under `/etc/apparmor.d` define a profile of that name.
`systemd-coredump` is linked from the `disable` folder and the parser skips it;
the loaded profile comes from `systemd-coredump.apparmor.d`,
which includes the same local file,
so that is the file to reload:

```sh
sudo apparmor_parser --replace /etc/apparmor.d/systemd-coredump.apparmor.d
```

Proof,
with a control that had to move:
one `node` was made to abort inside a capped scope at 19:11:06;
`coredumpctl` lists it with its program,
and the audit log holds no denial of the profile after the reload,
where every aborted `node` before it had left one.

### The build-folder cleanup's lock, and what it switches on

`~/.config/user-tmpfiles.d/cargo-build.conf` holds one rule,
`e %h/.cargo/build - - - 24h -`:
age out what is under cargo's build folder after 24 hours.
`doc/troubleshooting/systemd-tmpfiles-home-temp-recursive-clean.md` records the read and write rule this profile was
given for it.
`systemd-tmpfiles` takes a lock on each folder before it ages it,
and skips a folder it cannot lock.
The audit log held a refused `file_lock` on every folder directly under the build folder,
268 at 18:31,
so the cleanup had been ageing nothing.

Appended to `/etc/apparmor.d/local/systemd-tmpfiles` at 19:08:13:

```text
# /etc/apparmor.d/local/systemd-tmpfiles
owner @{HOME}/.cargo/build/{,**} k,
```

What that would have switched on was read only afterwards.
The build folder is a ZFS dataset with `atime=off`,
so "older than 24 hours" there means not written for 24 hours,
whether or not anything reads it.
With the lock allowed,
the account's daily cleanup,
next at 2026-11-29T18:31:45-05:00,
would delete every build file not rewritten in a day,
in trees that rounds are using as much as in abandoned ones.
Cargo rebuilds a missing output,
so the cost is cold builds and not a broken tree,
but it is a deletion by age alone in the tree the careful cleanup
(`doc/planning/lean-build-dirs.md`) is being built for,
and no record shows the owner chose it.

The session started to take the rule back
(a dry run of the cleanup to count the consequence,
and a unit to restore the local file when it ended) and put the choice to the owner first.
Shown the rule,
the dataset's setting,
the cost in cold builds and the three ways,
with removing the rule recommended,
the owner chose "Allow the lock" at about 2026-11-28T19:15-05:00.
The unit was stopped at 19:16:05 before it restored anything,
so the rule of 19:08:13 stands as appended and the profile holds it.
From 2026-11-29T18:31:45-05:00 the account's daily cleanup deletes every file under `~/.cargo/build` that was not
rewritten in 24 hours.
The decision is recorded in `doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`.

Proof so far:
the dry run of the cleanup,
started after the reload,
has walked the tree for eight minutes with no `file_lock` denial in the audit log,
where the run of 18:31 left 268.
What that dry run would remove is not yet counted;
it still runs.

### Still open

- The `git` profile's `ssh` subprofile refused sending and receiving `SIGHUP` between `ssh` processes,
  twice each at 17:32.
  Widened at 2026-11-28T19:22:10-05:00 by one line appended to `/etc/apparmor.d/local/git_ssh`,
  after the parser had read the profile with the line in it and before the reload:
  `signal (send receive) set=(hup) peer=git//&git//ssh,`.
  The peer's label is a stack of the profile and its subprofile,
  which is how the log printed it.
  Not yet proved by a run that sends that signal;
  the fetches and pushes made since left no denial of the three Git profiles.
- The crash handler was refused reading a crashed Chrome nine times
  (`systemd-coredump`,
  open for read,
  `~/.agent-browser/browsers/chrome-<version>/chrome`).
  The Chrome was one `agent-browser` started inside a Pi round and that exited early,
  because the round's temporary folder path is longer than a unix socket path (issue 6696).
  Widened at 2026-11-28T20:16:16-05:00 by one line appended to `/etc/apparmor.d/local/systemd-coredump`,
  after the parser had read the profile with the line in it and before the reload:
  `@{HOME}/.agent-browser/browsers/** r,`.
  What the rule switches on:
  the handler can read that program to write its trace,
  and nothing else changes.
  Not yet proved by a crash;
  the next Chrome that exits early shows it by leaving no denial.
- The lock allowance for `systemd-tmpfiles` under `~/.cargo/build` stands,
  and since 2026-11-28T20:11:29-05:00 it allows nothing that runs:
  the owner suspended the 24-hour rule it served
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
  "The 24-hour rule is suspended,
  and age-based removal is to be proposed inside the cleanup tool").
  The rule's dry run,
  made before the suspension,
  printed 36,952,424 lines,
  one for each path it would have removed.
- Two refusals at 18:57 are right as they stand:
  `git` was asked to make `/tmp/r` and `~/r`,
  neither of which is a place a run may write.
  Which run asked is not yet found.
- At 17:25 a container that boots systemd was refused reads of `/run/systemd/container`
  (`systemd-journald`,
  `homectl`) and of `/sys/fs/cgroup` (`systemd-shutdown`),
  under the host's profiles.
  Which round's test that was,
  and whether the test needs those reads,
  is not yet found.

The survey behind the account's `git` link:
of the files under `/etc/apparmor.d`,
five include the shared Git rules or name `git` as a program to start,
and the enforced profiles among them are `git` and `gh`.
A profile that reaches Git by a wider rule was not looked for,
so a program confined by another profile may still be refused the link;
the audit log will say.

## Batch of 2026-11-28T22:56:22-05:00: a `du` started by root may read a folder whatever its mode

### What was refused, and what it cost

The profile `du` (`/etc/apparmor.d/du`) lets the program read every path and grants no capability.
A `du` started by root therefore cannot enter a folder whose mode lets only its owner in:
the kernel asks for `dac_read_search`,
the profile refuses it,
and `du` prints "cannot read directory ...:
Permission denied" on standard error and counts the folder as 0.
The audit log named it:

```text
apparmor="DENIED" operation="capable" class="cap" profile="du" comm="du" capability=2  capname="dac_read_search"
apparmor="DENIED" operation="capable" class="cap" profile="du" comm="du" capability=1  capname="dac_override"
```

The cost was a wrong fact given to the owner.
On 2026-11-28 a `sudo du` over the old drive's live home answered 6 GiB,
because the user's folder there has mode `0700`,
and the session concluded that the old home's 1.3 TiB existed only inside its snapshots.
The copy of that drive counted 9,515,576 regular files in the same tree.
The same refusal made the copy's own closing size line read 6 GiB for home and 47 GiB for var.
Each of those commands sent standard error to `/dev/null`,
so the one line that said why was never read.

### What was applied

Written to `/etc/apparmor.d/local/du`,
which did not exist,
and the one profile reloaded with `apparmor_parser --replace /etc/apparmor.d/du` at 2026-11-28T22:48:43-05:00:

```text
# /etc/apparmor.d/local/du
capability dac_read_search,
```

What it switches on:
a `du` started by root passes the read and search checks of a file's mode,
which is what a root `du` does on a machine without this profile.
It grants no write:
`dac_override`,
which the log also named and which would pass write checks too,
is not granted.
The profile already reads every path (`/** r`),
so no path is added.

### Proof

The audit log holds 4 denials of `du` before the reload and 0 after it.
The same measurement,
read-only and as root,
answered 0 for the copy's `home/user` before the reload and 1304 GiB after it,
and 50 GiB for var where the copy's closing line had read 47.

### What it leaves

A size command whose standard error is thrown away hides this class of refusal for any program a profile confines.
The session's size measurements keep standard error from now on.

## Batch of 2026-11-29T04:30:59-05:00: logind may write `OsIndications`, so `systemctl reboot --firmware-setup` works

### What was refused

On 2026-11-29 the owner ran `sudo systemctl reboot --firmware-setup`,
then the same command without `sudo`.
Both printed this line,
and the machine did not reboot:

```text
Cannot indicate to EFI to boot into setup mode: Access denied
```

The audit log holds one denial for each attempt,
at 04:27:07 and 04:27:13 (-05:00),
both from the running `systemd-logind` (pid 2489):

```text
apparmor="DENIED" operation="open" class="file" profile="systemd-logind"
  name="/sys/firmware/efi/efivars/OsIndications-8be4df61-93ca-11d2-aa0d-00e098032b8c" pid=2489
  comm="systemd-logind" requested_mask="wc" denied_mask="wc" fsuid=0 ouid=0
```

`sudo` changed nothing because `systemctl` does not write the variable itself:
it asks `systemd-logind` over D-Bus,
and `systemd-logind` runs under the `apparmor.d` profile `systemd-logind` in enforce mode
(`/proc/2489/attr/apparmor/current` read `systemd-logind (enforce)`).
Nothing else stood in the way.
The firmware offers the feature:
the value of `OsIndicationsSupported` is `0x03`,
whose bit 0 is `EFI_OS_INDICATIONS_BOOT_TO_FW_UI`.
`efivarfs` is mounted read-write,
and `lsattr` shows no immutable flag on `OsIndications`.

### Root cause

Every source line here is systemd v262.2 (commit `63511d7283d7d0e2a2fc28075481afaf1a7be8f5`),
the version the host runs (`systemd 262 (262.2-1-arch)`).

1.  `systemctl` asks logind's `SetRebootToFirmwareSetup` for `true`
    and prints whatever message the bus error carries
    ([`src/systemctl/systemctl-logind.c:280-282`][logind-osindications-systemctl]):

    ```c
    // src/systemctl/systemctl-logind.c:280-282
            r = bus_call_method(bus, bus_login_mgr, "SetRebootToFirmwareSetup", &error, NULL, "b", true);
            if (r < 0)
                    return log_error_errno(r, "Cannot indicate to EFI to boot into setup mode: %s", bus_error_message(&error, r));
    ```

2.  logind checks polkit's `org.freedesktop.login1.set-reboot-to-firmware-setup`,
    which root passes,
    then sets the flag and returns any failure as a bare errno
    ([`src/login/logind-dbus.c:3130-3133`][logind-osindications-method]):

    ```c
    // src/login/logind-dbus.c:3130-3133
            if (use_efi) {
                    r = efi_set_reboot_to_firmware(b);
                    if (r < 0)
                            return r;
    ```

3.  Setting the flag changes bit 0 of `OsIndications` and writes only when the value changes
    ([`src/shared/efi-api.c:235-239`][logind-osindications-flag]):

    ```c
    // src/shared/efi-api.c:235-239
            b_new = UPDATE_FLAG(b, EFI_OS_INDICATIONS_BOOT_TO_FW_UI, value);

            /* Avoid writing to efi vars store if we can due to firmware bugs. */
            if (b != b_new)
                    return efi_set_variable(EFI_GLOBAL_VARIABLE_STR("OsIndications"), &b_new, sizeof(uint64_t));
    ```

4.  The write opens the `efivarfs` file for writing with create,
    which is the `wc` the audit line names
    ([`src/basic/efivars.c:277-281`][logind-osindications-open]):

    ```c
    // src/basic/efivars.c:277-281
            fd = open(p, O_WRONLY|O_CREAT|O_NOCTTY|O_CLOEXEC, 0644);
            if (fd < 0) {
                    r = -errno;
                    goto finish;
            }
    ```

5.  The profile grants that variable read only.
    The loaded profile is `/etc/apparmor.d/systemd-logind`,
    which no package owns;
    its line 191 holds the rule.
    Its modification time,
    2026-11-23T08:58:38-05:00,
    predates the `apparmor.d-git` package `v0.4916.0.r38.g4c4fec7-1`
    (built 2026-11-23T21:46:22-05:00,
    installed 2026-11-25T13:21:29-05:00),
    which puts its sources under `/usr/share/apparmor.d/` instead.
    The file does not record which commit built it.
    The source line is the same at the rollout commit this document's "Status" names,
    `5c34009a6ea104831c9a91a578f9255dbb289fe2`
    ([`apparmor.d/groups/systemd/systemd-logind:133`][logind-osindications-profile]),
    at the package's `4c4fec70fcd19307a871b3ecc7f117a9ad989c9f`,
    and on upstream `main` at `53241c5c324cd545d864b0b669d83104bce51c65`
    ([same line on `main`][logind-osindications-profile-main]):

    ```text
    # apparmor.d/groups/systemd/systemd-logind:133
      @{sys}/firmware/efi/efivars/OsIndications-@{uuid} r,
    ```

    So the `open` fails with `EACCES`,
    and logind returns that errno as the method's error.

6.  sd-bus turns `EACCES` and `EPERM` into the D-Bus error `org.freedesktop.DBus.Error.AccessDenied`
    with the fixed text "Access denied"
    ([`src/libsystemd/sd-bus/bus-error.c:112-114`][logind-osindications-bus-error]),
    the text `systemctl` printed:

    ```c
    // src/libsystemd/sd-bus/bus-error.c:112-114
            case EPERM:
            case EACCES:
                    return SD_BUS_ERROR_MAKE_CONST(SD_BUS_ERROR_ACCESS_DENIED, "Access denied");
    ```

    That fixed text is why the line reads like a polkit or `sudo` refusal:
    the errno of a file `open` inside logind arrives under the same name.

### What was applied

Appended to `/etc/apparmor.d/local/systemd-logind`,
which already held the `+module:uhid` read,
and the one profile reloaded with `sudo apparmor_parser --replace /etc/apparmor.d/systemd-logind`
at 2026-11-29T04:30:59-05:00 (exit 0,
early-policy cache written):

```text
# /etc/apparmor.d/local/systemd-logind
# Logind writes OsIndications when asked to boot into firmware setup (`systemctl reboot --firmware-setup`).
@{sys}/firmware/efi/efivars/OsIndications-@{uuid} w,
```

What it switches on:
logind may open that one variable for writing;
`w` covers the create the log also named.
No other `efivars` variable gains a write,
and logind itself was not restarted:
the replaced profile applies to the running process.
A caller still needs the polkit action,
and logind skips the write when the bit already reads as asked.
Tradeoff:
the profile cannot limit which bits are written,
so a compromised logind could set other `OsIndications` bits the firmware honours.

`apparmor_parser` printed "file '/etc/apparmor.d/local/systemd-logind' is newer than cache file"
before "Cache miss" and "Wrote cache":
it reports a local file newer than the cached policy and then rebuilds that cache,
which it did.

### Proof

Without rebooting,
the method `systemctl` uses was called as root,
first with `true` and then with `false`:

```sh
# run at 2026-11-29T04:31-05:00
sudo busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager SetRebootToFirmwareSetup b true
sudo busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager SetRebootToFirmwareSetup b false
```

The `efivarfs` file holds four bytes of attributes and then the 8-byte value,
read with `od` at each step:

- before:
  `07 00 00 00 00 00 00 00 00 00 00 00`
- after `true`:
  `07 00 00 00 01 00 00 00 00 00 00 00`
- after `false`:
  `07 00 00 00 00 00 00 00 00 00 00 00`

Both calls exited 0 with no output.
The audit log holds 2 logind denials before the reload and 0 after it.
The `false` call left the variable as it was found,
so the next ordinary reboot does not stop in the firmware setup.

Not exercised:
the reboot into the firmware setup screen itself.
The owner's next `systemctl reboot --firmware-setup` is that test.

### What does not work

`sudo` in front of `systemctl`:
the refused write is logind's,
and root only passes the polkit check,
which never refused anything here.

### Upstream filing decision for this batch

The document-wide "Upstream filing decision" covers local paths the stock profiles never meant to cover,
and says to reassess when the application and profile disagree on intended behavior.
This batch is that case:
stock systemd behind a stock command,
refused by a stock rule that names the very variable.
`.out-of-scope/` holds no entry for AppArmor or `apparmor.d` (listed on 2026-11-29).

1.  Upstream fault:
    yes.
    The stock profile grants read only on `OsIndications` at every commit read,
    while logind's `SetRebootToFirmwareSetup` writes it.
2.  Upstream can fix it:
    yes,
    by adding `w` to that line.
3.  Supported use case:
    yes.
    The profile confines logind and lists the variable already;
    roddhjav/apparmor.d#1143 (merged 2026-06-26) added two `efivars` read rules for logind from a denial report.
4.  Contribution welcome:
    yes.
    `docs/development/index.md:5` says "All contributions are welcome no matter how small."
    `README.md` has no match for "AI",
    "LLM" or "contribut";
    `.github/` holds `FUNDING.yml` and `workflows/main.yml`,
    with no issue or pull request template.
    No ban on AI-assisted contributions was found.
    Checked 2026-11-29 against `main` at `53241c5c324cd545d864b0b669d83104bce51c65`.
5.  Likely to fix:
    yes-soft.
    No won't-fix was found,
    and #1143 shows the maintainer merging this kind of rule.
6.  Prototype:
    yes.
    The same permission,
    applied through the local include,
    passed the proof in "Proof" (this batch);
    the draft's one-line diff states it in the stock file.
    It was not built from an upstream clone.

Duplicate and work-in-progress search on 2026-11-29:
`gh search issues --repo roddhjav/apparmor.d --include-prs` for `OsIndications`,
`firmware-setup`,
`efivars` and `reboot firmware` found no report of this denial;
the `efivars` hits (#1143,
#949,
#252,
#752,
#756,
#296) are reads or other programs.
`gh pr list --state open --search 'logind OR efivars OR OsIndications'` returned none.
The last commit touching the profile is `26909edde4` of 2026-10-21.
Trust systems:
no `VOUCHED` or similar file at the repository root;
the one workflow,
`main.yml`,
was not read.

Readiness items not met:

- No reproduction repository with a CI run exists.
  A hosted runner would need EFI with writable `efivars`,
  AppArmor,
  and this profile enforcing on logind;
  whether any runner offers that was not checked.
- `main.yml` was not read for triage or auto-close behavior.
- Only the loaded profile was tested,
  built from an unrecorded commit;
  `main` was read,
  not run.

No recommendation to file.
Filing puts the poster's account in front of the maintainer,
an agent-written report judged low-effort can cost the poster standing there,
and whether to file is the poster's decision.

### Draft pull request (do not file as-is)

~~~md
# fix(profile): systemd-logind may write OsIndications

`systemctl reboot --firmware-setup` fails with "Cannot indicate to EFI to boot into setup mode: Access denied" while the `systemd-logind` profile enforces. logind's `SetRebootToFirmwareSetup` sets bit 0 of `OsIndications` by opening the variable for writing with create ([src/basic/efivars.c#L277-L281](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/efivars.c#L277-L281)), and the profile grants that variable read only ([apparmor.d/groups/systemd/systemd-logind#L133](https://github.com/roddhjav/apparmor.d/blob/53241c5c324cd545d864b0b669d83104bce51c65/apparmor.d/groups/systemd/systemd-logind#L133)). sd-bus reports the resulting `EACCES` as "Access denied" ([bus-error.c#L112-L114](https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-bus/bus-error.c#L112-L114)), so it reads like a polkit refusal.

```text
apparmor="DENIED" operation="open" class="file" profile="systemd-logind" name="/sys/firmware/efi/efivars/OsIndications-8be4df61-93ca-11d2-aa0d-00e098032b8c" comm="systemd-logind" requested_mask="wc" denied_mask="wc" fsuid=0 ouid=0
```

```diff
-  @{sys}/firmware/efi/efivars/OsIndications-@{uuid} r,
+  @{sys}/firmware/efi/efivars/OsIndications-@{uuid} rw,
```

Tested on systemd 262.2 with the apparmor.d `systemd-logind` profile (the same line at 5c34009 and at 53241c5), the rule added through `local/systemd-logind`: `busctl call org.freedesktop.login1 /org/freedesktop/login1 org.freedesktop.login1.Manager SetRebootToFirmwareSetup b true` sets the bit, `b false` clears it, and neither logs a denial.

Drafted with AI assistance; the reproduction, the source trace and the test ran on the poster's machine.
~~~

### What it leaves

A D-Bus "Access denied" from a confined daemon names neither the daemon nor the file.
The audit log does,
so it is the first file to read for this message.

[logind-osindications-systemctl]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/systemctl/systemctl-logind.c#L280-L282
[logind-osindications-method]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/login/logind-dbus.c#L3130-L3133
[logind-osindications-flag]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/shared/efi-api.c#L235-L239
[logind-osindications-open]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/basic/efivars.c#L277-L281
[logind-osindications-bus-error]: https://github.com/systemd/systemd/blob/63511d7283d7d0e2a2fc28075481afaf1a7be8f5/src/libsystemd/sd-bus/bus-error.c#L112-L114
[learning-profiles]: apparmor-complain-mode-leaves-a-null-learning-profile-for-every-new-program-it-starts.md
[logind-osindications-profile]: https://github.com/roddhjav/apparmor.d/blob/5c34009a6ea104831c9a91a578f9255dbb289fe2/apparmor.d/groups/systemd/systemd-logind#L133
[logind-osindications-profile-main]: https://github.com/roddhjav/apparmor.d/blob/53241c5c324cd545d864b0b669d83104bce51c65/apparmor.d/groups/systemd/systemd-logind#L133

## Batch of 2026-11-29T07:22:47-05:00: Git's credential store may write this repository's LFS token file

### What was denied

The audit log,
twice,
for two tries of `git credential approve` with the helper `store --file <home>/.config/monochromatic-lfs/credentials`:

```text
apparmor="DENIED" operation="mknod" class="file" profile="git" name="~/.config/monochromatic-lfs/credentials.lock" comm="git" requested_mask="c" denied_mask="c"
```

Git answered `fatal: unable to get credential storage lock in 1000 ms: Permission denied`,
on its standard error,
which the first try had discarded:
`git credential approve` itself ended 0,
and only `git credential fill` ending 128 showed that nothing was stored.

### What was applied

Appended to `/etc/apparmor.d/local/git`,
with a dated comment that names `doc/troubleshooting/lfs-credential-in-url.md`,
and loaded with `apparmor_parser --replace /etc/apparmor.d/git`:

```text
owner @{HOME}/.config/monochromatic-lfs/ r,
owner @{HOME}/.config/monochromatic-lfs/credentials rw,
owner @{HOME}/.config/monochromatic-lfs/credentials.lock rwl -> @{HOME}/.config/monochromatic-lfs/credentials,
```

A copy of the file as it stood is `/etc/apparmor.d/local/git.before-the-lfs-credential-store-2026-11-29`.

### Proof

After the reload `git credential approve` stored the pair,
`git credential fill` answered with it,
the store file has mode 600,
and the audit log holds no further denial that names the folder,
through a rotation that rewrote the file once more and two pushes through `git-lfs` that read it.

### What it leaves

A helper that stores a credential anywhere else under the account's home meets the same denial.
The rule names this one file on purpose.

## Batch of 2026-11-29T18:05:22-05:00: Git may run a test's stand-in program under a round's `tests-run` folder

### What was denied

The audit log,
three times on 2026-11-29,
for controls of the Git wrapper that hand Git a stand-in signing program kept under the round's own scratch folder:

```text
apparmor="DENIED" operation="exec" class="file" profile="git" name="~/temp/agent/<run scratch>/tests-run/beside/process-1468342/native-unit-1468342-17-ar-signer-fails/stand-in-gpg" comm="git" requested_mask="x" denied_mask="x"
```

The two other lines differ only in the folder below `tests-run/`.
The same controls pass when the test binary keeps its fixtures under the shared build folder,
which the local file's `owner @{HOME}/.cargo/build/** mix,` covers;
a round that runs its tests with a fixture root of its own under `~/temp/agent` met the denial.
The lines were found in the rotated log `/var/log/audit/audit.log.1`,
not in the current one:
a search of `audit.log` alone answered none.

### What was applied

Appended to `/etc/apparmor.d/local/git`,
with a dated comment,
and loaded with `apparmor_parser --replace /etc/apparmor.d/git`:

```text
owner @{HOME}/temp/agent/**/tests-run/** mix,
```

A copy of the file as it stood is `/etc/apparmor.d/local/git.before-a-tests-stand-in-may-run-2026-11-29`.

### Proof

In a throwaway repository with a home and a runtime folder of its own,
`git -c gpg.program=<scratch>/tests-run/proof/stand-in-gpg tag --sign` was run before and after,
with a stand-in that writes a marker file and ends 1.
Before the rule:
one new denial line of the shape quoted here,
and no marker file.
After the reload:
no new denial line,
and the marker file was there.
Git ended with `error: unable to sign the tag` both times,
before because it could not start the program and after because the stand-in ends 1 by design.

### What it leaves

A fixture program kept anywhere else under `~/temp/agent` that Git must run meets the same denial.
The rule names the `tests-run` folder,
which is where the wrapper's test support puts a run's fixtures,
and the `hooks` rule beside it covers a fixture repository's hooks.

## Batch of 2026-11-30T14:40:28-05:00: a hook Git runs may start only a program the `git` profile allows

### What was denied

A probe asked,
inside a repository's `.git/hooks/pre-commit` that Git ran under the `git` profile,
whether a handful of programs could start there.
`/usr/bin/env`,
`/bin/echo`,
`/usr/bin/dd` and `/usr/bin/sleep` ran;
`/usr/bin/python3`,
`/usr/bin/python3.14`,
`/usr/bin/perl`,
`/usr/bin/node`,
`/usr/bin/wget` and `/usr/bin/curl` ended with `Permission denied`:

```text
.git/hooks/pre-commit: line 2: /usr/bin/python3: Permission denied
```

and `strace -f -e trace=execve` of the same commit showed the refusal at the `execve` itself:

```text
[pid 3252852] execve("/usr/bin/python3", ["/usr/bin/python3", "-c", "print(3)"], 0x55c6c7ec54e0 /* 15 vars */) = -1 EACCES (Permission denied)
```

The same script run by `/bin/sh` directly,
in the same repository and with the same environment,
printed its answer,
so the program is not restricted in itself:
`/etc/apparmor.d/git` runs a repository's hooks with `owner @{user_projects_dirs}/**/.git/hooks/* rix`,
which keeps the `git` profile,
and that profile allows only the programs it names (`@{pager_path}`,
`gh`,
`man`,
`meld`,
the editor and pager transitions,
`gpg` and `ssh`).

### What this costs, and what was not changed

Nothing was applied for this batch:
the refusal is the profile working as written,
and a control or a probe that wants a program inside a hook asks the coordinating session to widen
`/etc/apparmor.d/local/git` first (`AGENTS.md` rule `AAW`).
What a round planted instead,
to hold one native Git command of a fixture for longer than its bound without any load on the host,
was a program of the fixture's own in front of Git:
`/usr/bin/python3` there starts from the test,
not from a hook,
and waits in the kernel's read of a Unix socket,
which is the state `binary_supervisor_proc.rs` reads as a wait for an answer.
A round that needs the denial on record reads `/var/log/audit/audit.log`,
or the rotated `audit.log.1` when the current one holds nothing.

### Where the denial can show, and what this account cannot read

The `rix` rule covers a hook only under `@{user_projects_dirs}`,
which this machine's tunables resolve to `~/Monochromatic` and the four names
`/etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d/local` adds beside it,
measured 2026-11-30T18:41:24-05:00:

```text
/etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d/local:2:@{XDG_PROJECTS_DIR}+="Monochromatic" "IdeaProjects" "xinyanchen-portfolio" "go"
```

A repository anywhere else is not the subject of the rule,
so the denial is a fact about the project's own folders:
the fixture root of a run defaults to the crate's own `target/test-fixtures`
(`run_fixture_root` in `src/native/testing/fixture_support_shared_by_both_test_targets.rs`),
which sits inside the worktree under `~/Monochromatic`.

Reading the entry itself needs root on this machine:
`/var/log/audit` is `drwx------ root:root`,
and this account is not root and is in no group that changes that,
so a session that is not root reads the refusal from the program's own `Permission denied`
and asks the owner for the audit line when the line itself is what a report needs.

## Batch of 2026-11-30T20:38:24-05:00: `systemd-tmpfiles` may lock the folders of the scratch tree it ages

### What was denied

The account's rule `e %h/temp - - - 24h -` in `~/.config/user-tmpfiles.d/temp.conf` ages the scratch tree,
and the user unit `systemd-tmpfiles-clean.service` runs it once a day.
Its run of 2026-11-30T05:24:19-05:00 ended in the same second,
used 15 ms of processor time,
and removed nothing.
A reader that day counted 162 scratch folders older than a day among 190 that held entries beside their kept ones,
the oldest about 313 hours old.
The profile's local file gave the tree read and write and no lock:

```text
# /etc/apparmor.d/local/systemd-tmpfiles, before
@{HOME}/temp/{,**} rw,
```

The tool takes a lock on each folder before it ages it,
and it skips a folder it cannot lock.
On a throwaway folder under the scratch tree,
with one old file at its top and one in a folder inside it,
the confined tool removed the top one,
printed `Couldn't acquire exclusive BSD lock on directory "<probe>/victim/inner", skipping: Permission denied`,
and left the inner one.
The audit log held `apparmor="DENIED" operation="file_lock"` with `requested_mask="k"` for that folder.
So every folder directly under `~/temp` was skipped whole,
which is everything the rule is for.
The same denial was mended for `~/.cargo/build` on 2026-11-28.

A dry run of the same clean does not show this:
at about 20:00 it listed 2,659,044 files and 195,077 folders it would remove.

### What was applied

One line in the profile's local file,
with a dated comment above it,
and a reload of that one profile:

```text
# /etc/apparmor.d/local/systemd-tmpfiles, added
@{HOME}/temp/{,**} k,
```

```sh
sudo --non-interactive apparmor_parser --replace /etc/apparmor.d/systemd-tmpfiles
```

The owner chose this on 2026-11-30 through the question tool,
knowing that the unit's next run then removes what the dry run listed.

### Proof

The same throwaway folder,
after the reload,
at 2026-11-30T20:38:24-05:00:
the tool printed `Removing "<probe>/victim/inner/old-file-in-a-folder"`,
kept the file made that evening,
and the audit log held no `file_lock` denial for the profile after the run.
The control is the run before the rule,
which skipped that folder.

### What it leaves

- The unit's next run is at about 05:24 on 2026-12-01,
  and it removes everything under `~/temp` unchanged for more than a day:
  about 2.66 million files by the dry run.
  That run has not happened as this is written,
  so that it does on the real tree what the probe did is not yet shown.
- Before the rule was added,
  one report of a round whose branch is not merged and ten older files of a merge owner's notes
  were copied to a fresh folder of the scratch tree.
  They expire a day after that copy,
  like everything else there.
- That count was made against the wrong cutoff,
  files unchanged for a day at 20:34,
  and the owner was asked with it.
  The run at 05:24 removes what is unchanged since 05:24 the day before.
  Counted again against that cutoff at 20:46:20,
  it would also have taken the nine files of a scripts folder that every brief script and the resume loop load,
  so the loop's resumes would have failed from 05:24 on.
  Those nine were given a new modification time in place,
  and 42 prompts of rounds that were running or unmerged,
  29 kept files of one unmerged round,
  and 307 files of the two merge owners' notes were copied to the same fresh folder.
- The rule covers the whole path,
  as the read and write line beside it does,
  and has no `owner` qualifier,
  because the line it completes has none.
- Two decision records still quote the rule from a file under `/etc/tmpfiles.d/` that is gone.
  The rule lives in the account's own `~/.config/user-tmpfiles.d/temp.conf`,
  changed last on 2026-11-26.

### The first run on the real tree, 2026-12-01T05:24:19-05:00

The unit ran from 05:24:19 to 05:27:21 and used 1 min 55.6 s of processor time.
The files under `~/temp` went from 1,742,686 to 214,925,
and 36,409 folders stood after it.
So the rule does on the real tree what the probe showed.
The audit log holds no denial of the profile inside that run.

The unit ended with status 73 and the result `exit-code`,
because it could not remove two things:
a Podman store under one ended round's scratch folder,
whose files belong to the account's subordinate ids,
and read-only build output under another ended round's scratch folder.
Its output names the first in 20 lines and the second in 4.
Both were removed by hand at about 07:25 the same day,
the store through `podman unshare`,
so that the next run can end with status 0.
The clean cannot remove a file the account does not own or a folder it cannot write:
whoever starts a round that makes such a folder removes it when the round ends.
The same output holds 1,366 lines that say a socket could not be opened for a lock,
each ending "proceeding without lock":
they are sockets under scratch,
and no failure.

Read again on 2026-12-15:
every run the journal still holds,
from 2026-12-04 to that morning,
ended with status 73 as well,
but for one that a shutdown stopped.
One folder did it each time:
the scratch of the round that built `libndp` in a container,
whose `build/` belonged to a subordinate id.
Its recipe and patch are kept elsewhere
([the record](networkmanager-router-solicitation-refused-by-apparmor-for-libndps-unset-address-family.md),
"Where the files are kept"),
so a session removed it through `podman unshare` that afternoon.
The run of 2026-12-15 also named read-only test folders of a second round,
which were gone when they were looked for.
The clean did its work on every other folder all that time:
the status says that something was left,
not that nothing was cleaned.

The run of 2026-12-16 at 07:07 ended with status 73 again,
after 19 seconds.
It could not open folders under six scratch folders:
test fixtures that take the right to read from their owner on purpose,
a container's files that belong to a subordinate id,
the mount folder of a container build,
and a folder of copies that `root` owns.
A session removed four of the six that morning.
The folder of `root` stays,
because removing it takes `root`,
and so does the mount folder of one build inside the runs folder of the Pi driver,
where nothing is deleted by hand.
So the status stays 73 until those two are gone.

Not shown:
a run that ends with status 0.
Not read on 2026-12-16:
whether the audit log holds a later denial that names `systemd-tmpfiles` or `pacman`,
because only `root` can open `/var/log/audit` now.

## Batch of 2026-12-01T07:26:21-05:00: `systemd-tmpfiles` may read a process confined as `pacman`

### What was denied

The audit log held one denial of the profile `systemd-tmpfiles` on 2026-12-01,
at 04:13:21,
which is 71 minutes before the scratch clean ran and no part of it:

```text
apparmor="DENIED" operation="ptrace" class="ptrace" profile="systemd-tmpfiles" comm="systemd-tmpfile" requested_mask="read" denied_mask="read" peer="pacman"
```

The profile allowed that read of the service manager alone,
by its line `ptrace read peer=@{p_systemd},`.
What the tool wanted from the other process,
and what the refusal cost it,
were not looked for:
the line names no path.

### What was applied

One line in each profile's local file,
with a dated comment above it,
and a reload of both profiles.
`man apparmor.d` gives `read` and `readby` as the two sides of such a read,
so the profile that is read gets a line too;
its local file did not exist and was made.

```text
# /etc/apparmor.d/local/systemd-tmpfiles, added
ptrace (read) peer=pacman,
```

```text
# /etc/apparmor.d/local/pacman, new
ptrace (readby) peer=systemd-tmpfiles,
```

```sh
sudo --non-interactive apparmor_parser --replace /etc/apparmor.d/systemd-tmpfiles
sudo --non-interactive apparmor_parser --replace /etc/apparmor.d/pacman
```

Each profile was parsed first with `--skip-kernel-load`,
and both parsed with status 0.
The project's rule for a denial is to widen the profile's local file,
and the owner's word is to widen always.

### Proof

Only that both profiles loaded:
after the reload at 2026-12-01T07:26:21-05:00 the listing of loaded profiles gives `systemd-tmpfiles` as enforced,
and `pacman` in the mode it had,
which is complain,
as its own file declares.
Not shown:
that the read is now allowed.
Nothing here starts a package transaction to try it;
the control is the audit log after the next one,
which should hold no `ptrace` denial with these two names.
Whether the second line was needed is not shown either:
the log held no denial on that side,
which the first denial would have come before.

## Batch of 2026-12-02T20:50:30-05:00: poppler's `pdfinfo`, `pdftoppm` and `pdftotext` read PDFs under `~/Plain` and the agent scratch tree

### What was denied

Met while updating a resume and CV kept under `~/Plain/Text/Docs/`,
read from `/var/log/audit/audit.log` with `sudo --non-interactive grep` the same evening:

- `pdfinfo` opening five PDFs under `~/Plain/Text/Docs/` (5)
  and a PDF that `typst compile` wrote into a scratch folder under `~/temp/agent/` (1);
  each printed "I/O Error:
  Couldn't open file ...:
  Permission denied."
  and exited 1.
- `pdftoppm` opening a PDF under `~/Plain/Text/Docs/` (1),
  with the same message.
- `pdftotext` opening a PDF in a `gh repo clone` under `~/temp/agent/` (1);
  the stock profile and the twelfth batch grant only `~/Plain`.

`pdfinfo` and `pdftoppm` had no `local/` file before this batch.
Minutes later `pdffonts` met the same two refusals (one under `~/Plain`,
one under `~/temp/agent`),
and had no `local/` file either.

### What was applied

The owner's instruction of 2026-12-02,
"Widen apparmor whenever you encounter a restriction this session.",
covers it.
Appended by hand,
each local file's earlier state and each appended block kept in the session's scratch `keep/`:

```text
# /etc/apparmor.d/local/pdfinfo (new)
owner @{HOME}/Plain/** r,
owner @{HOME}/temp/agent/** r,
# /etc/apparmor.d/local/pdftoppm (new)
owner @{HOME}/Plain/** r,
owner @{HOME}/temp/agent/ r,
owner @{HOME}/temp/agent/** rw,
# /etc/apparmor.d/local/pdffonts (new)
owner @{HOME}/Plain/** r,
owner @{HOME}/temp/agent/** r,
# /etc/apparmor.d/local/pdftotext (appended)
owner @{HOME}/temp/agent/ r,
owner @{HOME}/temp/agent/** rw,
```

`sudo apparmor_parser --replace` loaded `/etc/apparmor.d/pdfinfo`,
`/etc/apparmor.d/pdftoppm` and `/etc/apparmor.d/pdftotext`,
and then `/etc/apparmor.d/pdffonts`.

### Proof

Afterwards `pdfinfo` printed the page count,
title and author of the scratch PDF and of a PDF under `~/Plain`,
`pdftoppm` wrote a page image into the scratch folder,
and `pdftotext` printed the first page of the cloned PDF;
`pdffonts` listed the fonts of a PDF in each tree.

### What it leaves

`pdftoppm` and `pdftotext` may write only under `~/temp/agent`;
writing their output under `~/Plain` stays refused.
`pdfinfo` reads nothing outside `~/Plain`,
`~/temp/agent` and what the stock profile grants.

## ffmpeg may write audio fixtures into the agent scratch root (2026-12-02T21:21-05:00)

Generating the music player's invented gallery library with `ffmpeg` into
`~/temp/agent/music-player-readme-presentation-grill-2026-12-02/gallery-form-captures/library/`
failed with `Error opening output ... Permission denied`,
while the shell could write the same folder;
`/var/log/audit/audit.log` held
`apparmor="DENIED" operation="mknod" class="file" profile="ffmpeg"` for each output path.
The stock `/etc/apparmor.d/ffmpeg` allows the music,
video and download folders,
`~/.spotdl` and a few temporary paths,
and not the scratch root that `AGENTS.md` rule `ATH` names.

```text
# /etc/apparmor.d/local/ffmpeg (new)
owner @{HOME}/temp/agent/{,**} rw,
```

`sudo apparmor_parser --replace /etc/apparmor.d/ffmpeg` loaded the profile and wrote its early-policy cache.

### Proof

Afterwards `ffmpeg -f lavfi -i sine=d=1 -c:a flac` wrote a FLAC file into the scratch folder.

### What it leaves

`ffmpeg` may read and write only under `~/temp/agent` beyond what the stock profile grants.

## GitHub CLI may open a browser, copy to the clipboard and keep its refresh lock (2026-12-02T22:24-05:00)

`gh` printed `fork/exec /usr/bin/xdg-open: permission denied` (seen by the owner),
and `/var/log/audit/audit.log` held three denials for `profile="gh"`:
`operation="exec"` of `/usr/bin/xdg-open` (record 1088037) and of `/usr/bin/wl-copy` (1088036),
and `mknod` and `open` of `~/.local/state/gh/refresh.lock` (1088107).
The installed apparmor.d profiles route an opener through a `child-open*` profile
(`/etc/apparmor.d/aa-notify`:
`@{open_path} rpx -> child-open-help`),
and `wl-copy` has a profile of its own,
so the lines hand off rather than run those programs under `gh`.

```text
# /etc/apparmor.d/local/gh (appended)
@{open_path} rPx -> child-open,
@{bin}/wl-copy rPx,
owner @{HOME}/.local/state/gh/ rw,
owner @{HOME}/.local/state/gh/** rwk,
```

`sudo apparmor_parser --skip-kernel-load --skip-cache /etc/apparmor.d/gh` parsed it,
and `sudo apparmor_parser --replace /etc/apparmor.d/gh` loaded it at 22:24:23.

### Proof

`gh browse --repo Aquaticats/Monochromatic package/music-player/README.md` exited 0,
and the user manager logged `Started Browser Selector.` at 22:24:33,
the handler for `x-scheme-handler/https`;
the audit log held no denial for `gh`,
`child-open` or `wl-copy` after the reload.
The `wl-copy` and `refresh.lock` lines were not exercised by a command:
no `gh` command that copies or refreshes was run.

### What it leaves

`gh` starts openers only into `child-open`,
whose `abstractions/app-open` lists the programs it may launch,
and `wl-copy` only into its own profile;
under `~/.local/state` it may write only its own `gh` folder.

## gpg and gpg-agent may use a throwaway GnuPG home in the agent scratch tree (2026-12-03T08:26-05:00)

The aquati.cat build signing key had to be made in a throwaway `GNUPGHOME` under `~/temp/agent`.
An earlier run read the failure as the agent's own confinement;
the owner answered "Not agent confinement.
Widen apparmor instead for gpg."
at 2026-12-03T08:21-05:00.

### What was denied

`gpg --batch --quick-generate-key` with `GNUPGHOME` set to a folder under `~/temp/agent` answered
`gpg: can't connect to the gpg-agent: Permission denied` and `gpg: key generation failed: No agent running`.
The audit log named the `gpg` profile each time,
measured in three rounds:

```text
operation="mknod" profile="gpg" name="~/temp/agent/<run>/<home>/.#lk0x….cachyos-pc1.<pid>" comm="gpg" requested_mask="c"
operation="mknod" profile="gpg" name="~/temp/agent/<run>/work/.#lk0x….cachyos-pc1.<pid>" comm="gpg" requested_mask="c"
operation="open" profile="gpg" name="~/temp/agent/<run>/work/SHA256SUMS" comm="gpg" requested_mask="r"
operation="open" profile="gpg" name="~/temp/agent/<run>/work/public.asc" comm="gpg" requested_mask="r"
operation="mkdir" profile="gpg-agent" name="~/temp/agent/<run>/<home>/private-keys-v1.d/" comm="gpg-agent" requested_mask="c"
```

The `gpg` profile allows a GnuPG home only under the user's GnuPG directories,
`@{user_projects_dirs}/**/gnupg/` and a few application paths;
the `gpg-agent` profile allows `{.,}gnupg` homes under the projects directories and `@{tmp}`.
`~/temp/agent` is none of them.
The `gpg-agent` denial showed only for a home whose folder is not named `gnupg`.

### What was applied

The `gpg` rules replace a first narrower block (scratch homes named `gnupg` only),
which the signing check then showed too narrow.
`/etc/apparmor.d/local/gpg-agent` is new.
Rules for `keyboxd`,
added by analogy in the first round,
were removed again:
no command needed them.

```text
# /etc/apparmor.d/local/gpg (appended)
owner @{HOME}/temp/agent/ r,
owner @{HOME}/temp/agent/** rwlk -> @{HOME}/temp/agent/**,

# /etc/apparmor.d/local/gpg-agent (new)
owner @{HOME}/temp/agent/ r,
owner @{HOME}/temp/agent/** rwlk -> @{HOME}/temp/agent/**,
```

`sudo apparmor_parser --skip-kernel-load --skip-cache` parsed each profile before
`sudo apparmor_parser --replace /etc/apparmor.d/gpg /etc/apparmor.d/gpg-agent` loaded it,
at 08:26 and 08:27.

### Proof

After the reload,
in fresh homes both named `gnupg` and not:
key generation,
`--export-secret-keys` and `--export`,
`--detach-sign --output SHA256SUMS.gpg SHA256SUMS`,
an `--import` into a second home and `--verify` all exited 0,
`--verify` printed `Good signature from`,
and the audit log held no denial after each run.
The real key was then made the same way at 08:37 with no denial.

### What it leaves

`gpg` and `gpg-agent` may read and write anything the user owns under `~/temp/agent`,
the scratch tree agents use,
and nothing new elsewhere.
A GnuPG home anywhere under that tree works,
whatever its folder is named.

## gpg inside a rootless privileged podman container meets this host's gpg profile (2026-12-04T07:18:55-05:00)

### What was denied

While testing systemd 255's update path in `ubuntu:24.04` under rootless `podman run --privileged`
(`doc/troubleshooting/systemd-sysupdate-255-on-ubuntu-24-04-reads-only-conf-files.md`),
the test's own `gpg` was denied by this host's `gpg` profile,
which attaches by path inside the container's mount namespace:

```text
operation="mknod" profile="gpg" name="/tmp/tmp.qyHlnjrl85/.#lk0x….2317" comm="gpg" requested_mask="c" fsuid=1000 ouid=1000
operation="open" profile="gpg" name="/in/import-pubring.pgp" comm="gpg" requested_mask="r" fsuid=1000 ouid=1000
operation="open" profile="gpg" name="/serve/real/SHA256SUMS" comm="gpg" requested_mask="r" fsuid=1000 ouid=1000
```

### What was applied

Nothing stays applied.
The test's GnuPG homes and signed files moved to the container's `/root/temp/agent/`,
the agents' scratch convention,
which the 2026-12-03 rule (`owner @{HOME}/temp/agent/**`) already covers
because `@{HOME}` includes `/root/`.
A block for `systemd-pull`'s own `/tmp/gpghome*` and `/tmp/sig*` paths
(systemd `v255` `src/import/pull-common.c:384`)
was appended to `/etc/apparmor.d/local/gpg` at 07:14 from that source read,
before any denial,
and removed at 07:15:
with it removed and the profile reloaded,
`systemd-pull`'s signature check passed in the container
and the audit log held no new `gpg` denial.

### What it leaves

`/etc/apparmor.d/local/gpg` and `local/gpg-agent` are as the 2026-12-03 section leaves them.

## Git inside a rootless podman container may make a repository only under `/work` (2026-12-04T22:03:35-05:00)

Unapproved and non-final:
written by the coordinating agent session,
from one measurement and the rules that stand in `/etc/apparmor.d/local/git`.

### What was denied

On 2026-12-04 a round of the Git wrapper ran its proof that the wrapper works with no service manager
in a rootless podman container on this workstation,
five times.
Each run ended at the first `git init`,
with `/proof/work/proof/repo/.git: Permission denied`,
on a bind mount and on a tmpfs alike,
for the image's own Git and for the wrapper,
while the same shell made a folder of the same name in the same place a moment before.
The round's account cannot read `/var/log/audit/audit.log`,
so it showed no denial and ruled none out,
and the proof was not obtained
(the merge `b959010279` says so).

The cause is the one this page already records under "Root cause":
a rootless podman container's processes are unconfined,
so the container's own `/usr/bin/git` attaches to this host's `git` profile,
and that profile grants the paths it was measured for.
The proof kept its work under `/proof/work`,
which no rule grants.

### What was applied

Nothing new.
`/etc/apparmor.d/local/git` holds the rules of 2026-11-23 for the container gate's working tree,
`owner /work{,/**} rwlk -> /work{,/**},` and `owner /work/** mix,`,
so a container's Git may work under `/work`.
The next round that needs the proof keeps the proof's repositories,
its home and its service state under `/work` inside the container.
This moves the work to the path the owner's rule already names for a container's Git;
it widens nothing,
because this session asks nothing of root.

### Proof

One throwaway container of the gate's base image
(`localhost/git-policy-native-test-base`,
Git 2.56.1),
with no network,
a tmpfs at `/proof` and one at `/work`,
at 2026-12-04T22:03:35-05:00:

- the shell's own label read `unconfined`;
- the shell's `mkdir` under `/proof` ended 0;
- `git init` under `/proof` ended 128 with `fatal: cannot mkdir /proof/x/repo: Permission denied`;
- `git init` under `/work` ended 0;
- a copy of `/usr/bin/git` placed at another path,
  asked for the same `git init` under `/proof`,
  ended 0.

The last line is the control:
the same program under a name the profile does not attach to is not refused,
so the refusal follows the program's path and not the folder's permissions.
No audit record was read:
the audit log is not readable by the session's account.

### What it leaves

A container test or proof that keeps Git work outside `/work` fails on this workstation with a permission error
that the folder's own permissions do not explain.
Scripts keep that work under `/work`.
A rule for another container path is root's act and none is asked for here.

## polkitd may run the helper that tells an agent run's request from the owner's (2026-12-07T16:10:56-05:00)

Nothing was denied:
this widening comes before the rule that needs it,
so the rule's helper is never refused under polkitd's profile.
The polkit rule `package/pi-shared/subagent-driver/polkit/10-an-agent-run-is-refused.rules` runs
`/usr/local/libexec/an-agent-run-asked-polkit` through `polkit.spawn`,
and the distribution's `/etc/apparmor.d/polkitd` (enforcing) lets polkitd run only the two `pkla-*` programs.
The owner chose the agent to place the rule on 2026-12-07,
and the coordinating session ran the steps of
`package/pi-shared/subagent-driver/polkit/HANDOVER.placing-the-polkit-rule-on-this-machine.md`.

### What was applied

```text
# /etc/apparmor.d/local/polkitd (new; the file did not exist)
# The authority may run one helper, and the shell that reads one process's control group for it.
/usr/local/libexec/an-agent-run-asked-polkit rix,
@{sh_path} rix,
```

`sudo apparmor_parser --replace /etc/apparmor.d/polkitd` printed `parser exit 0`
and wrote its early-policy cache (`Wrote cache: /etc/apparmor/earlypolicy/201bfc12.0/polkitd`).

### Proof

`sudo aa-exec -p polkitd -- /usr/local/libexec/an-agent-run-asked-polkit 1` printed `leave`,
and polkitd stayed `polkitd (enforce)`.
With the rule placed,
`pkcheck` for a process in a scope under `agent-work.slice` answered 1 for
`org.freedesktop.systemd1.manage-units` and the five `org.freedesktop.login1` power actions,
and for the desktop session's own process (`startplasma-wayland` in `session-2.scope`)
answered 0 for `org.freedesktop.login1.reboot`.

### What it leaves

polkitd's confined authority may run the one helper and the shells `@{sh_path}` names (`sh`,
`bash`,
`dash`),
inheriting its own profile;
nothing else is widened.
The way back is the handover's section "Restore".
Whether the early-policy cache carries the two lines across a boot is not yet shown:
the handover's Step 4 is run again after the next normal boot.

## The session bus may receive descriptors for the user's files under `/var/mnt` (2026-12-08T08:00:47-05:00)

Applied by a Claude Code session under the owner's rule "Always widen apparmor."
Unapproved and non-final.
The full diagnosis is in
[`dolphin-window-loses-its-session-bus-connection-and-cannot-open-files.md`](dolphin-window-loses-its-session-bus-connection-and-cannot-open-files.md).

### What was denied

A drag out of a Dolphin window sends a descriptor for each dragged file over the session bus.
The bus daemon's `dbus-session` profile (enforcing) refused one for a folder on the 860 drive's file system:

```text
apparmor="DENIED" operation="file_receive" class="file" profile="dbus-session" name="/var/mnt/encrypted/old-nvme-live-files-2026-11-28/~/low/" pid=4981 comm="dbus-broker" requested_mask="r" denied_mask="r"
```

dbus-broker answers any refused descriptor by disconnecting the sender,
and Qt never reconnects,
so that Dolphin window could no longer open any file
("Not connected to D-Bus server").
The profile reads only `@{HOME}` and `@{MOUNTS}`,
and `@{MOUNTS}` does not include `/var/mnt`.

### What was applied

```text
# /etc/apparmor.d/local/dbus-session (new; the file did not exist)
owner /var/mnt/*/** r,
```

`sudo apparmor_parser --replace /etc/apparmor.d/dbus-session` exited 0
and wrote its early-policy cache (`Wrote cache: /etc/apparmor/earlypolicy/201bfc12.0/dbus-session`).

### Proof

A probe sends one descriptor over the session bus to a name nobody owns,
run as `aa-exec --profile=dolphin -- python3 -I send-one-fd-over-the-session-bus.py <file>`.
Before the rule,
`/var/mnt/encrypted/Archive.sqfs` closed the probe's connection with a `file_receive` denial,
and `~/.bashrc` kept it.
After the rule,
both kept the connection with no denial.

### What it leaves

The bus daemon may read the user's own files on every drive mounted as `/var/mnt/<name>/`.
A file owned by another user there is still refused,
and a drag of one still cuts the sending window off the bus.
A window cut off before the rule stays cut off until it is restarted.
The rule is on disk and in the loaded profile's source:
`apparmor_parser --preprocess /etc/apparmor.d/dbus-session` (2026-12-08T08:06-05:00) expands to `owner /var/mnt/*/** r,`
through the profile's `include if exists <local/dbus-session>` (line 131).
At boot,
`apparmor.service` (enabled) runs `/lib/apparmor/apparmor.systemd reload`,
which loads every profile under `/etc/apparmor.d`.
A boot itself has not been watched yet.
A check that compiled the profile with `--skip-kernel-load --stdout` also rewrote the early-policy cache from the same source,
because `/etc/apparmor/parser.conf` sets `write-cache`;
the policy in the kernel was left as it was.

## The GVfs volume monitor may read the root folder of mounts under `/var/mnt` (2026-12-08T11:11:23-05:00)

Applied by a Claude Code session under the owner's rule "Always widen apparmor."
Unapproved and non-final.
The full diagnosis is in
[`strata-devices-omits-a-drive-mounted-under-var-mnt-because-gvfs-hides-it.md`](strata-devices-omits-a-drive-mounted-under-var-mnt-because-gvfs-hides-it.md).

### What was denied

GVfs hid the 860 drive from file managers because it is mounted at `/var/mnt/encrypted`,
and the cure is `x-gvfs-show` on its mount line.
A probe that showed a `tmpfs` at `/var/mnt/gvfs-probe` the same way
made the monitor's profile (enforcing) refuse reading the mount's root folder,
in a burst of 26 lines each time the mount list changed:

```text
apparmor="DENIED" operation="open" class="file" profile="gvfs-udisks2-volume-monitor" name="/var/mnt/gvfs-probe/" pid=2525181 comm="gvfs-udisks2-vo" requested_mask="r" denied_mask="r" fsuid=1000 ouid=0
```

The profile reads `@{MOUNTS}/`,
and `@{MOUNTS}` does not include `/var/mnt`.
GIO still listed the mount,
so the refusal hid nothing;
the rule keeps the monitor from logging it for the 860 drive.

### What was applied

```text
# /etc/apparmor.d/local/gvfs-udisks2-volume-monitor (new; the file did not exist)
/var/mnt/*/ r,
```

`sudo apparmor_parser --replace /etc/apparmor.d/gvfs-udisks2-volume-monitor` exited 0
and wrote its early-policy cache (`Wrote cache: /etc/apparmor/earlypolicy/201bfc12.0/gvfs-udisks2-volume-monitor`).

### Proof

Before the rule,
each showing of the probe mount under `/var/mnt` logged a burst of the refusal
(2026-12-08T10:29:01-05:00 and 10:39:05-05:00).
After the rule,
the 860 drive was remounted with `x-gvfs-show` and GIO listed its volume and mount,
and the audit log gained no line for the profile.
The probe mount was not repeated after the rule,
so the two showings are of different folders:
a root-owned `tmpfs` before,
the user-owned Btrfs after.

### What it leaves

The monitor may list the names in any folder directly under `/var/mnt`;
nothing deeper,
and no file contents.
The rule is on disk and in the loaded profile's source:
`apparmor_parser --preprocess /etc/apparmor.d/gvfs-udisks2-volume-monitor` shows `/var/mnt/*/ r,`
through the profile's `include if exists <local/gvfs-udisks2-volume-monitor>`.
A boot has not been watched with it.

## Two `/var/mnt` rules leave and two follow the 860 drive to `/mnt/encrypted` (2026-12-08T12:18:06-05:00)

Applied by a Claude Code session after the owner chose to move the 860 drive from `/var/mnt/encrypted` to `/mnt/encrypted`.
Unapproved and non-final.
Why it moved:
the section "Moved to `/mnt` on 2026-12-08" of
[`strata-devices-omits-a-drive-mounted-under-var-mnt-because-gvfs-hides-it.md`](strata-devices-omits-a-drive-mounted-under-var-mnt-because-gvfs-hides-it.md).

### What was changed

- `/etc/apparmor.d/local/dbus-session` (`owner /var/mnt/*/** r,`,
  section "The session bus may receive descriptors for the user's files under `/var/mnt`") was deleted:
  the profile's own `owner @{MOUNTS}/** r,` covers `/mnt/encrypted`.
- `/etc/apparmor.d/local/gvfs-udisks2-volume-monitor` (`/var/mnt/*/ r,`,
  section "The GVfs volume monitor may read the root folder of mounts under `/var/mnt`") was deleted:
  the profile's own `@{MOUNTS}/ r,` and `@{MOUNTS}/**/ r,` cover it.
- The swap-file rules of `/etc/apparmor.d/local/btrfs` and `/etc/apparmor.d/local/swapon`
  (nineteenth batch) now read `/mnt/encrypted/swap-file-* rw,`,
  under a comment naming the move.

The four profiles were reloaded with `apparmor_parser --replace`.
For the two whose local file was deleted,
that first reload printed no "Wrote cache" line,
so it may have loaded the cached policy that still held the rule;
both were reloaded again with `--skip-read-cache`,
which printed "Cache miss" and "Wrote cache".
`apparmor_parser --preprocess` of `dbus-session` and `gvfs-udisks2-volume-monitor` then names `/var/mnt` nowhere.

### Proof

From 2026-12-08T12:19:24-05:00:

- The probe of the Dolphin page's section "Harness",
  run as `aa-exec --profile=dolphin`,
  kept its bus connection for `/mnt/encrypted/Archive.sqfs`
  (`reply error: ... ServiceUnknown` and `connection closed afterwards: False`) with no denial.
  The control,
  a file the user owns in `/var/tmp`,
  closed the connection and logged
  `operation="file_receive" profile="dbus-session" name="/var/tmp/fd-probe-control-file-2026-12-08"`.
- A `tmpfs` mounted with `x-gvfs-show` at `/mnt/gvfs-probe` was listed by GIO with no denial;
  the same at `/var/mnt/gvfs-probe` was listed and logged 26 lines of
  `operation="open" profile="gvfs-udisks2-volume-monitor" name="/var/mnt/gvfs-probe/"`.
- The swap-file rules were exercised at 2026-12-08T12:32:46-05:00:
  `btrfs filesystem mkswapfile --size 64m /mnt/encrypted/swap-file-probe-2026-12-08` exited 0,
  `swapon --priority 1` on it exited 0 and `swapon --show` listed it,
  then `swapoff` exited 0 and the file was removed;
  the audit log gained no refusal for `btrfs`,
  `swapon` or `swapoff`.

### What it leaves

Files under `/var/mnt` now get only what each profile grants outside `@{MOUNTS}`;
the drive itself is reached through `/mnt/encrypted`,
and AppArmor judges the resolved path,
so the link at `/var/mnt/encrypted` does not bring the old refusals back.
A drive mounted under `/var/mnt` again would meet both refusals again,
as the controls show.

## `iwd` profile switched to enforce after the workstation moved to `iwd` alone (2026-12-09T07:09:33-05:00)

Applied after the workstation booted onto `iwd` alone and the owner authorized follow-up steps.
Unapproved and non-final.

### What was changed

- Backed up `/etc/apparmor.d/iwd` to `/root/iwd-alone/iwd.apparmor.complain.bak`.
- Removed `flags=(complain)` from `/etc/apparmor.d/iwd` (no `/etc/apparmor.d/local/iwd` rules needed)
  and reloaded with `apparmor_parser --replace /etc/apparmor.d/iwd`,
  which printed `Cache miss: /etc/apparmor.d/iwd` and `Wrote cache: /etc/apparmor/earlypolicy/201bfc12.0/iwd`.
- Restarted `iwd.service`.

### Proof

- During the first boot on `iwd` alone (`07:04:36`) and across a full `systemctl restart iwd.service`
  with `AddressRandomization=network` (`07:08:40`),
  complain mode logged 0 `profile="iwd"` events across `/var/log/audit/audit.log.1` and `/var/log/audit/audit.log`.
- After switching to enforce and restarting `iwd.service` (`07:09:33`),
  `/proc/$(pidof iwd)/attr/apparmor/current` read `iwd (enforce)`,
  `wlan0` reconnected with IPv4 (`proto dhcp`),
  IPv6 (`proto ra`),
  and DNS (`resolvectl query example.com` in 13.0 ms),
  and `/var/log/audit/audit.log` held 0 `profile="iwd"` denials.
- A cold boot with `iwd (enforce)` has not been watched yet.

## Media profiles read `/mnt/encrypted/low` and `ffmpegthumbnailer` writes Dolphin thumbnails (2026-12-09T13:20:52-05:00)

Applied after the owner approved both recommended AppArmor changes on 2026-12-09.
Unapproved and non-final.
The full diagnosis and upstream audit are in
[`apparmor-d-denies-videos-under-mnt-encrypted-low-and-dolphin-thumbnails.md`](apparmor-d-denies-videos-under-mnt-encrypted-low-and-dolphin-thumbnails.md).

### What was denied

Opening videos under `/mnt/encrypted/low` failed across enforcing media profiles (`mpv`,
6 `open` denials;
`vlc`,
72 `open` denials;
reproduction `ffprobe` on `/mnt/encrypted/low/Rick/rickroll_av1_under1M.webm`,
1 `open` denial).
`@{MOUNTS}` already includes `/mnt/*/`,
but media profiles and `abstractions/user-read-strict` allow only named XDG subdirectories such as `Videos`,
not `/mnt/encrypted/low`.

Separately,
while Dolphin browsed `/mnt/encrypted/low/Rick/`,
`ffmpegthumbnailer` (enforce) was denied writing `/tmp/dolphin-<6>/<6>.png` (`open`,
`wc`,
6 denials) and receiving `SIGKILL` from `dolphin` (1 denial).

### What was applied

```text
# /etc/apparmor.d/tunables/xdg-user-dirs.d/apparmor.d.d/local (appended)
@{user_videos_dirs}+=/mnt/encrypted/low
```

```text
# /etc/apparmor.d/local/ffmpegthumbnailer (new; the file did not exist)
owner @{tmp}/dolphin-@{rand6}/@{rand6}.{jpg,png} rw,
signal (receive) set=(term, kill) peer=dolphin,
```

All 27 loaded profiles referencing `@{user_videos_dirs}` (directly or through `abstractions/user-read-strict`,
`abstractions/user-write-strict`,
or `abstractions/app/chromium`) plus `/etc/apparmor.d/ffmpegthumbnailer` were reloaded with
`sudo --non-interactive apparmor_parser --replace --skip-read-cache`,
rewriting their early-policy caches under `/etc/apparmor/earlypolicy/201bfc12.0/`.

### Proof

At 2026-12-09T13:21 to 13:23-05:00,
with every enforcing profile still in `enforce` mode and zero unintended AppArmor denials in
`/var/log/audit/audit.log`:

- `ffprobe -v error -show_entries format=duration,size -of default=noprint_wrappers=1 /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm`
  exited 0 (`duration=213.000000`,
  `size=1041873`).
- `mpv --no-config --vo=null --ao=null --frames=1 --msg-level=all=error /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm`
  exited 0.
- `vlc --intf dummy --vout dummy --aout dummy --run-time=1 --play-and-exit /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm`
  held open fd `20 -> /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm` under `vlc (enforce)` with zero denials.
- `ffmpeg -v error -i /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm -t 0.1 -f null -` exited 0.
- `ffmpegthumbnailer -i /mnt/encrypted/low/Rick/rickroll_av1_under1M.webm -o /tmp/dolphin-AbCdEf/GhIjKl.png` exited 0
  and produced a 12,103-byte PNG (`128 x 72`).
- Negative controls stayed denied:
  `ffprobe -v error /mnt/encrypted/Archive.sqfs` exited 1 (`Permission denied`,
  `open` AVC) and `ffmpegthumbnailer` to `~/temp/agent/thumb-neg-control-2026-12-09.png` exited 255 (`mknod` AVC).

### What it leaves

Media profiles and `user-read-strict` apps can access `/mnt/encrypted/low` while `/mnt/encrypted/Backup`,
`/mnt/encrypted/repository`,
`/mnt/encrypted/pcloud`,
and `/mnt/encrypted/Archive.sqfs` stay denied to them.
Not yet exercised:
live Dolphin cancellation firing `signal (receive) set=(term, kill) peer=dolphin`,
browser playback in `firefox` or `helium`,
and a cold boot loading the rebuilt early-policy cache.

## Git on the Btrfs test mount at 2026-12-12T05:28:33+00:00

The Git wrapper's Btrfs checks use a private fixture root on the existing Btrfs mount.
The `git` profile already covered home scratch.
The mounted root resolved under `/mnt/encrypted/temp/agent/`.
Real Git failed at `git init --quiet --initial-branch=main` with `.git: Permission denied`.
The audit log at `/var/log/audit/audit.log` recorded events `148117` and `148118`,
both `apparmor="DENIED" operation="mkdir" profile="git"` for the test repositories' `.git/` directories.

Codex added this owner-only rule to the local include,
which `/etc/apparmor.d/git` loads.
It allows work inside these test directories and links between files there.
It grants no executable permission.

```apparmor
# /etc/apparmor.d/local/git
owner /mnt/encrypted/temp/agent/wrapper-removal-and-copy-controls-*/** rwlk -> /mnt/encrypted/temp/agent/wrapper-removal-and-copy-controls-*/**,
```

Codex reloaded the enforcing profile,
then ran `apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git`.
The parser reported a cache write and `aa-status` listed `git` in enforce mode.
With `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED` unset and the same `CLI_GIT_TEST_ROOT`,
the package's `native:test:host` passed both original failures.
They were `btrfs_a_ladder_step_that_waits_on_a_filter_ends_at_its_ceiling`
and `btrfs_a_snapshot_leaves_nothing_left_out_in_the_new_worktree`.
The checks used disposable fixtures on the mount with `user_subvol_rm_allowed`.
No reboot or mount change was needed.
Cold boot remains untested.
This record is unapproved.

## Git checking objects in the workstation snapshot at 2026-12-12T20:15:08+00:00

Git reported `unable to open object pack directory` and `Permission denied` during the
[checkout restore check](../runbook/zfs-sanoid-coverage-and-the-space-guard.md).
`/var/log/audit/audit.log` recorded `apparmor="DENIED"` for `profile="git"`
on an object folder and the multi-pack index under the hourly snapshot.
The requested and denied masks were both `r`.
The file owner and the reader were the same account.

Codex added this owner-only rule to the installed local include.
The account name in the rule is the first path component of this checkout relative to the home dataset.

```apparmor
# /etc/apparmor.d/local/git
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/objects/{,**} r,
```

The rule grants read access to this checkout's Git objects in hourly snapshots.
It adds no permission on saved configuration,
hooks or working files.
Codex checked the profile with `apparmor_parser --skip-kernel-load --skip-cache --replace`,
loaded it and wrote the cache with `apparmor_parser --replace --skip-read-cache --write-cache --show-cache`.
The kernel profile list showed `git (enforce)`.
The same reader saw all nine packs.
The connectivity check passed and the strict check reached the historical tree recorded in the runbook.
Remove the rule and reload the profile to withdraw access.
A cold boot remains untested.
This record is unapproved.

## Git verifying a release against a disposable public keyring at 2026-12-12T16:01:06-05:00

This record is unapproved.
Codex checked the GitHub signature on the Git wrapper release commit `c2ad6f82b7`.
Both `/usr/bin/git verify-commit --raw` and the wrapper reported `NO_PUBKEY B5690EEEBB952194`.
The extracted payload matched GitHub's copy byte for byte and `gpgv` returned `VALIDSIG`.
The audit log showed `git//gpg` denying the open of `pubring.kbx`
and creation of the lock file under the disposable `GNUPGHOME`.

The existing child profile includes `local/git_gpg`.
For this check alone Codex added owner access in that include,
confined to `~/temp/agent/released-git-and-real-zfs-events-2026-12-12/signatures-for-this-build`.
The directory and `pubring.kbx` were readable.
The trust database and the public key and trust database locks could be read and written.
The `.#lk*` names could be read,
written and linked to one another or to the named locks inside that directory.
The initial link rule missed GPG's extra lock name ending in `x` and its trust database write.
With both allowed,
both commands returned `VALIDSIG` and the matching denial count stayed at 16.

Codex compared the temporary include to its saved contents before removing it.
Reloading with `apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git`
wrote the cache.
Preprocessing with `--preprocess --skip-cache` confirmed that the child profile remained
and the temporary directory was absent.
No lasting grant or workstation trust assignment was needed.

## Git in the isolated retry measurement at 2026-12-12T22:50:52+00:00

This is an unapproved record of a temporary permission.
In disposable mount namespaces,
`git init --quiet --initial-branch=main` returned `.git: Permission denied` for each checkout.
In `/var/log/audit/audit.log`,
records `182544` and `182545` show the `git` profile denying `mkdir` for
`/run/work/run-Zbuw7X/checkout/.git/` and `/run/work/run-CV7ht7/checkout/.git/`.

For those disposable fixtures Codex added `owner /run/work/run-??????/checkout/{,**} rwk,`
to `/etc/apparmor.d/local/git`.
It allowed only the owner's checkout and its contents,
including locks.
The commands then initialized and read both repositories.
The timing run checked ordinary commands and the receipt cleanup path in separate namespaces.
Four commands racing for a due request sent one message.

Codex checked the include before removing the temporary rule and compared the restored file with its saved copy.
Both SHA-256 values were `597ec68af7c94e3b99254ec6176ea05bb73f3eca7d7a3fa434201bf05fb026c3`.
The reload with `apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git`
rewrote the cache.
`aa-status --json` reported `enforce` for `git`.

## Verify release commits in disposable public keyrings at 2026-12-12T22:58:44+00:00

The project lets the agent keep useful recurring exceptions.
Codex kept the existing owner rules for hourly checkout snapshots and the Btrfs worktree fixture.
The benchmark checkout rule stays removed.
It was specific to the isolated retry measurement.

Verification of published components recurs with fresh public keyrings.
Codex reproduced `NO_PUBKEY B5690EEEBB952194` for Git release `0.6.1-alpha.84`
with `/usr/bin/git` and the installed wrapper.
The `git//gpg` entries in `/var/log/audit/audit.log` show four denied reads of `pubring.kbx`
and two denied temporary lock creations in the fresh folder.
The previous exception only covered a single check.

Codex installed a permanent include at `/etc/apparmor.d/local/git_gpg` for the `git//gpg` child profile.
Use a private `GNUPGHOME` at `~/temp/agent/verify-monochromatic-release-signatures-YYYY-MM-DD-hhmmss`,
with a public keybox and disposable trust database.
The path suffix matches characters in the positions shown.
The include allows the owner to read the folder and `pubring.kbx`,
read and write `trustdb.gpg` and the lock files,
and link lock names within that pattern.
It grants no write permission to the public keybox and no access to files containing secret keys.

Codex compared the preprocessed profiles.
The change was confined to the child include.
A dry parse with `--skip-kernel-load --skip-cache` printed `Failed to create cache: git`.
The live reload with `--replace --skip-read-cache --write-cache --show-cache` reported `Wrote cache` for `git`.
Both `git` and `git//gpg` remained in enforce mode.
The installed include is owned by root with mode `0644` and SHA-256
`ed5df9de663de8e6fcbd346623c1fe9e6fcb3fd9bb4c0258eb2a2bc55c1b3964`.

With the include loaded,
both Git programs returned `VALIDSIG 968479A1AFF927E37D1A566BB5690EEEBB952194`
for Git release commit `c2ad6f82b7` and Cargo release commit `f87388fcd7` in separate keyrings.
The count of matching denials stayed at six.
This check installed no key in the account's regular keyring.
Codex checked the current boot.
Cold boot and owner review remain open.

## Verify Git with an older public keybox at 2026-12-13T00:04:10+00:00

While verifying the Git release commit `4890b67321`,
both Git entry points returned `VALIDSIG`.
The audit log still showed `apparmor="DENIED" operation="mknod"` for `git//gpg` creating `pubring.kbx.tmp`.
Copying the public keybox into a fresh private verifier folder reproduced both denials.

GnuPG 2.4.9 tries maintenance when registering an available keybox.
The test is in `g10/keydb.c` at lines 754 to 768 and `kbx/keybox-update.c` at lines 667 to 695
of upstream tag `gnupg-2.4.9`.
A keybox whose last maintenance was at least three hours ago gets a temporary copy.
This keybox still carried the timestamp 2026-12-12T20:57:03+00:00 even after the copy.
When the routine finds no change to keep,
it removes the temporary file in `keybox_compress`.
It can also try replacement when keys have changed.
Verification has no reason to replace this keybox.

Codex made this owner rule permanent in the `git//gpg` include.

```text
# /etc/apparmor.d/local/git_gpg
owner @{HOME}/temp/agent/verify-monochromatic-release-signatures-????-??-??-??????/pubring.kbx.tmp w,
```

A directory watch could see events but could not name even the control file.
Codex temporarily logged allowed operations on just that rule.
For each Git entry point,
`/var/log/audit/audit.log` recorded creation,
opening for writing and removal.
The `open` mask was `wc`,
so the permanent rule grants only `w`.
It leaves the public keybox read-only and does not grant a backup or other temporary name.
The rule applies only to the disposable signature folders.
To undo this change,
remove the `pubring.kbx.tmp` rule and reload `/etc/apparmor.d/git`.

The temporary parse printed `Failed to create cache: observe-gpg` with `--skip-cache`.
The permanent reload with `--replace --skip-read-cache --write-cache --show-cache` wrote the cache.
The root-owned include at mode `0644` now has SHA-256
`e0434d1471951f9d1e5ad3557979d19a6af2044930a10be31d7ac27bbba5e13a`.
Both profiles remained in enforce mode.
With the permanent rule,
both Git entry points returned the expected signature again,
the public keybox stayed byte-identical and the temporary file was gone.
The repeat fixture still had only the two initial denials.
The check covers the running boot.
Owner review and a future boot remain open.

## Retire the superseded Git executable at 2026-12-13T03:08:29+00:00

Codex kept the permanent rules for the repository and machine-wide launchers,
the installed releases they select,
the Btrfs controls,
the snapshot reads and the disposable signature checks.
These paths still serve recurring operations.

The exception for the main checkout's local build of `ee0cf2268b` no longer serves those operations.
Of 30 registered checkouts,
22 links resolved to release launchers,
six to local builds and two had no link.
None resolved to the exact path in the exception.
One same-named build under `.claude/worktrees` had a distinct path and inode.
No process executable visible to the account resolved to the old path.

Codex removed the exact `rix` rule from `/etc/apparmor.d/local/git`
and the matching `px -> git` rule from `/etc/apparmor.d/local/gh`.
The historical entries in this record identify the path should a rollback need review.
Both include files remain owned by root with mode `0644`.
The executable and all worktree links were left in place.

- Comparing `apparmor_parser --preprocess` output before and after showed only those rules gone.
  The trial parses with `--skip-cache` printed `Failed to create cache: trial-git` and
  `Failed to create cache: trial-gh`.
  Both permanent reloads with `--replace --skip-read-cache --write-cache --show-cache` wrote their caches.
  The expanded profiles matched the trials.
- With each launcher first on `PATH`,
  `git rev-parse --show-toplevel` returned the main checkout and
  `gh repo view --json nameWithOwner` returned `Aquaticats/Monochromatic` before and after the change.
  Both profiles stayed in enforce mode.
  The 290 records in `/var/log/audit/audit.log` from 2026-12-13T03:06:00+00:00
  through 2026-12-13T03:08:43+00:00 included no AppArmor denial.
  Owner review and verification after a future boot remain open.

## Create Btrfs repositories for lock and removal checks at 2026-12-13T03:46:30+00:00

Real Git reported `.git: Permission denied` while running `git init --quiet --initial-branch=main`.
Audit event `188180` in `/var/log/audit/audit.log` named `profile="git"`,
`operation="mkdir"` and the repository's `.git/` under the Btrfs fixture.
The older rule covers `wrapper-removal-and-copy-controls-*`.
This run used the separate private `failed-removal-requeue-and-commit-shadow-handoff-*` family.

Codex kept this rule for repeated runs in that family.
Files must belong to the caller.
Both ends of a link must match the fixture pattern under this mount.
The rule grants no execute permission.

```text
# /etc/apparmor.d/local/git
owner /mnt/encrypted/temp/agent/failed-removal-requeue-and-commit-shadow-handoff-*/** rwlk -> /mnt/encrypted/temp/agent/failed-removal-requeue-and-commit-shadow-handoff-*/**,
```

Codex checked that the fixture root belonged to the caller and had mode `0700`,
then ran `apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git`.
The parser wrote the cache,
the local file stayed `root:root` with mode `0644`
and the kernel reported `git (enforce)`.

At the refused path the same Git initialization succeeded.
With the saved Cargo file the wrapper cleared all 509 records for ended local holders by the third status call,
keeping all 516 records from other machines byte for byte.
With a reference lock the wrapper kept both sets across six calls.
Of the 414 audit records from the refusal through 2026-12-13T03:46:30+00:00,
only the original event reported an AppArmor denial.
Owner review and a boot check remain open.

## Disposable Git signing keys at the chosen test root, 2026-12-13T04:11:46+00:00

Codex applied and tested this permanent local rule.
Owner review and a boot check remain open for the signing profile.

The exact Git directory include test asked `ssh-keygen` to make its throwaway key at the selected test root.
`ssh-keygen` reported `Saving key` and `Permission denied`.
In `/var/log/audit/audit.log`,
event `189042` recorded the `ssh-keygen` profile denying `mknod` on the account's own `signing-key`.
The permission for the Cargo build directory did not cover a root under `~/temp/agent`.
The test can use that root on every run,
so keep the rule for the named pair in this control's private process folder.
The rule grants no access to other key names or other accounts' files.

```text
# /etc/apparmor.d/local/ssh-keygen
owner @{HOME}/temp/agent/**/process-[0-9]*/native-unit-[0-9]*-commit-preparation-gitdir-signing/signing-key{,.pub} rw,
```

The preview and the first reload with `--skip-cache` printed `Failed to create cache: ssh-keygen`.
The reload with `apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/ssh-keygen`
reported `Wrote cache`.
The include belongs to root with mode `0644` and `aa-status --json` reported `enforce`.
`signing_from_an_exact_gitdir_include_reaches_the_shadow` passed at the same selected root.
Of the 258 audit lines from the refusal through event `189156`,
only the initial one reported a denial for this profile.

The OVH container's separate message was `No user exists for uid 10001`.
This host rule does not give an identity to a process in that container.

## Git exporting a measured release tree at 2026-12-13T04:31:37+00:00

Codex checked the following temporary exception.
It has been removed.
This account of the change awaits owner review.

Audit event `189475` in `/var/log/audit/audit.log` named the `git` profile,
`mknod` and the requested create permission on the archive in the private guest share.
The host's Git process was exporting just the wrapper's tracked `src` from the published revision.
The guest's Nextest disk comparison reads that directory at its compile-time path.

```text
# /etc/apparmor.d/local/git
owner @{HOME}/.local/share/mvm/vms/git-zfs-modes-12130425/shared/the-measured-source-tree.tar w,
```

The `owner` rule allowed writing this archive only.
After reloading,
`git archive` wrote it and the guest verified its SHA-256 before using it.
The disk comparison passed.
There is no recurring job with this guest name.
Codex compared the whole include against its saved contents plus this single exception before removing it.
The resulting include matched the saved contents byte for byte.
Both reloads used `apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git`,
reported `Wrote cache` and left `git (enforce)` in the loaded profile list.

## Rootless Podman and the cleanup watcher at 2026-12-13T05:31:16+00:00

Codex applied the following local rules and checked the loaded profiles.
The decision to keep the reads is subject to owner review.

During a rootless CachyOS run of the `mpm-shadow` cleanup watcher,
`/var/log/audit/audit.log` showed denied opens of `/run/systemd/container`.
The container's mode `0644` file held `podman`.
It appeared under the invoking account's filesystem UID.
The host had no file there.
For each reader in that audit,
its own include under `/etc/apparmor.d/local/` now contains `owner /run/systemd/container r,`.
The readers were `journalctl`,
`systemd-journald`,
`systemd-hwdb`,
`systemd-update-utmp`,
`systemd-update-done`,
`systemd-nsresourced`,
`systemd-remount-fs` and `systemd-userdbd`.

Event `190748` denied `journalctl` a read of `/var/log/journal/system.journal`.
The profile already covers the machine ID subdirectory.
The container wrote its journal directly in the parent directory with mode `0640`.
The additional permanent line in `local/journalctl` is `owner /var/log/journal/system.journal r,`.
The reader printed the failed service's execution error after the reload.
These reads serve subsequent container runs and confer no directory listing or write access.

For the disposable Git checkout alone,
events `190757` and `190764` refused creation of the metadata directory and its description.
The temporary additions to `local/git` are `owner /root/work/.git/ rw,` and `owner /root/work/.git/** rwk,`.
They cover the fixture's metadata and allow no execution.
Git initialized the checkout and listed it with `git worktree list --porcelain`.
The same binary's dry cleanup could then inspect the checkout.

For each include,
Codex checked the prior state,
installed the local file as root with mode `0644`,
ran `apparmor_parser --skip-kernel-load --skip-cache`,
then `apparmor_parser --replace --write-cache --skip-read-cache` on the parent profile.
Each name appeared with `(enforce)` in `/sys/kernel/security/apparmor/profiles`.
At 2026-12-13T05:55:32+00:00 Codex stopped the rootless container and checked that Podman had removed it.
After comparing the entire active Git include with the test copy,
Codex restored its saved contents,
checked the parser and reloaded the parent profile.
The restored file matched the saved 12,044 bytes,
was root owned with mode `0644` and appeared as `git (enforce)`.
The Git wrapper then reported `0.6.1-alpha.90` and read the checkout status.
The disposable checkout permissions are gone.

## Cargo's shadow in an Ubuntu user session at 2026-12-13T06:46:29+00:00

Codex saw Git fail in a network-isolated rootless container.
`git init` printed `/root/fixture/.git: Permission denied`.
The host audit log named `profile="git"` and the owning user on both sides.
Event `192455` refused directory creation,
`192589` denied reading the package directory,
`192637` through `192640` refused links between object files,
and `192963` denied the catalog read.

These are temporary entries in `/etc/apparmor.d/local/git` for the matched Cargo check.

```apparmor
# /etc/apparmor.d/local/git
owner /root/fixture/.git/ rw,
owner /root/fixture/.git/** rwk,
owner /root/fixture/package/sample/fixture/{,**} r,
owner /root/fixture/.git/objects/** l -> /root/fixture/.git/objects/**,
owner /root/fixture/rust-catalog.toml r,
```

Codex reloaded only the Git profile with `apparmor_parser --replace --skip-read-cache --write-cache`.
It stayed in enforce mode.
Git initialized the same directory,
committed the manifest,
source and lockfile,
and listed all three.
`strace` on `git hash-object -w -- rust-catalog.toml` showed `link` returning zero in the object store.
No capability grant was needed.
The names belong to this fixture alone.
At 2026-12-13T07:03:09+00:00 Codex compared the live include with the saved test file by checksum and byte for byte,
restored the original root-owned `0644` file,
and reloaded the Git profile with the parser cache refreshed.
The original SHA-256 was `51c9edc93620207b2d820fd153a51b0135705b6519ae961e7aeba5c43a9dedee` before and after.
The kernel listed `git (enforce)`.
Both `git --version` and `git status --short --branch` succeeded through the installed wrapper.
The journal and container metadata reader rules remain.

### Rechecking the published Cargo shadow at 2026-12-13T07:33:45+00:00

Under the restored profile the isolated `git rev-parse HEAD` exited 128 and said
`fatal: not a git repository (or any of the parent directories): .git`.
Audit event `193770` recorded a denied read of `/root/fixture/.git/HEAD`.
Codex reapplied the same owner rules for the published `0.1.5-alpha.47` check.
The same read returned the fixture's commit.
Both `cargo check --offline` runs succeeded and the audit file showed no further Git denial on that path.
Codex immediately restored and reloaded the include,
verified its original hash and `root:root` mode `0644`,
and checked `git (enforce)`.
Podman recorded removal of the container at 2026-12-13T07:35:14+00:00.
The host retains no exception for this disposable checkout.

## Read the saved checkout's commit at 2026-12-13T07:48:24+00:00

Codex kept this rule permanent for repeatable restore checks on the workstation.
The hourly object rule alone let Git read packs but the same saved checkout's `HEAD` failed.
Audit events `194273`,
`194347`,
`194348`,
`194408` and `194488` identified the missing reads.
The saved symbolic reference names `refs/heads/main`.

```apparmor
# /etc/apparmor.d/local/git
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/HEAD r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/refs/heads/main r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/config r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/packed-refs r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/refs/ r,
```

A directory read on `refs/` lists names.
It adds no access to read the contents of other loose branch files.
The packed file and repository configuration can contain other ref names and remote URLs.
These rules grant only the owner's Git process read access for this checkout under hourly snapshots.
They add no write,
hook execution,
or credential file permission.

Codex checked and reloaded the profile and its cache,
confirmed `git (enforce)`
and compared the complete saved tree listing against the live object store at that same commit.
All 38,835 paths matched and the repeated listing produced no further Git denial on that path.
See the [failure, commands and rollback](./apparmor-git-cannot-read-the-commit-in-an-hourly-checkout-snapshot.md).
This record is unapproved and a cold boot remains untested.

## Read the saved checkout and its linked worktrees at 2026-12-13T20:10:40+00:00

Codex expanded the hourly snapshot reads permanently after Git reported
`fatal: .git/index: index file open failed: Permission denied`.
The original `fsck --connectivity-only --no-progress` process logged 15 denials in `/var/log/audit/audit.log`.
Reading the index exposed further reads of linked worktree pointers,
including 87 denials for `gitdir` alone.
Git also opened `commondir`,
the top Git directory,
`ORIG_HEAD` and `AUTO_MERGE`.
The new rules replace the separate reads for the saved commit.
Keep the existing object rule.

```apparmor
# /etc/apparmor.d/local/git
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/ r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/{HEAD,ORIG_HEAD,AUTO_MERGE,config,index,packed-refs} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/{refs,logs}/{,**} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/worktrees/{,*/} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/worktrees/*/{HEAD,ORIG_HEAD,AUTO_MERGE} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/worktrees/*/{index,gitdir,commondir} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/worktrees/*/{refs,logs}/{,**} r,
```

Git can see the owner's loose references,
reflogs,
index entries and linked worktree paths for this checkout in hourly snapshots.
This includes branch names,
author details and commit summaries.
The change grants no writes or execution and adds no read of worktree contents.
The root-owned include remained mode `0644`.
Its SHA-256 after reload was `8cf27444f21bd5e3eb98ca981795e421605fd54f005d4a990fd534c698eb9d0f`.
The parser wrote the early boot cache.
A second check hit it and the kernel reported `git (enforce)`.

The hourly snapshots taken at 2026-12-13T20:00:05+00:00 and 2026-12-13T19:00:00+00:00 passed the same check.
Audit searches for processes `2073969` and `2074499` found no denial.
The same search still returned the original failures for `2060805` and `2068315`.
For rollback restore the separate saved commit rules recorded at 2026-12-13T07:48:24+00:00,
keeping unrelated rules,
then [reload and verify](./apparmor-git-cannot-read-the-commit-in-an-hourly-checkout-snapshot.md).
Owner review and a cold boot check remain open.

## Inspect a retired VM builder directory at 2026-12-13T09:27:56+00:00

Codex found Git denial `195508` in `/var/log/audit/audit.log`.
An ignored file dry run with `git clean --dry-run -d -X` reproduced it as `196177` and `196234`.
Git printed `Would remove package/vm-builder/cli/output/` even when AppArmor refused to list it.
That output alone did not establish that the folder was empty.

The directory belonged to root and had mode `0755`.
The temporary entry in `/etc/apparmor.d/local/git` was the following.

```text
# /etc/apparmor.d/local/git
@{HOME}/Monochromatic/package/vm-builder/cli/output/ r,
```

This allowed listing only the directory.
It added no file read or write.
The repeated dry run under enforcement added no event for the path.
The [builder documentation](../../package-paused/vm-builder/cli/README.md) identifies the old location.
The live mount was the home dataset,
the directory contained no entry,
and the cache already held the image and both records.
Codex checked the same device and inode again and used `rmdir` on that empty directory only.
The cached files kept their inodes,
sizes and modification times.

Codex removed the temporary line,
restored the exact prior profile bytes and reloaded the parser cache.
Git stayed in enforce mode.
A dry run against the removed name then warned that it no longer existed.
The parent directory dry run produced four other entries,
no warning and no new denial on the old path.
The permanent snapshot rules remain.
This record is unapproved and a cold boot remains untested.

## Allow the search wrapper inside `lsb_release` at 2026-12-13T12:14:30+00:00

Codex reproduced the denials by running `/usr/bin/lsb_release --all` from a Git worktree.
The host runs `find` from `.cache/search-shadow-bin`.
Despite exit status zero and the expected distribution information,
`/var/log/audit/audit.log` recorded four denials under `lsb-release` at 2026-12-13T12:11:45+00:00.
The wrapper could neither read nor create the folders for its launch name.
It could not read its process identity.
The child could not open its starting directory.
The execution permission added on 2026-11-28 remains necessary.

Codex kept these rules in `/etc/apparmor.d/local/lsb-release` for future builds.
The original remains in `/etc/apparmor.d/local/lsb-release.before-search-wrapper-start-directory-2026-12-13`.

```text
# /etc/apparmor.d/local/lsb-release
# 2026-12-13. lsb_release runs find through search-shadow on this account's PATH.
# Read the process identity and create only the per-call folder and the find link.
owner @{PROC}/@{pid}/stat r,
owner @{run}/user/@{uid}/monochromatic-shadow-start-names-@{uid}/ rw,
owner @{run}/user/@{uid}/monochromatic-shadow-start-names-@{uid}/start-@{pid}-@{int}/ rw,
owner @{run}/user/@{uid}/monochromatic-shadow-start-names-@{uid}/start-@{pid}-@{int}/find rw,
# GNU find opens its starting directory to restore it. Allow only the checkout and worktree roots.
owner @{HOME}/Monochromatic/ r,
owner @{HOME}/Monochromatic/.claude/worktrees/*/ r,
```

The owner restriction also applies to the per-process entries in `/proc`.
The rule for a worktree root permits reading the directory itself.
It grants no access to files beneath it.
The runtime path matches the names in `package/search-shadow/cli/src/shadow_identity/start_name_directory.rs`.
Only the link named `find` is writable inside a start folder.

Codex checked the syntax,
reloaded just `lsb-release` and verified that it remained in enforce mode.
The checkout and another worktree both produced byte-identical distribution information.
The same audit query still found the four baseline denials and found none on either repeat.
The result awaits owner review.
Restoring the saved file and reloading `/etc/apparmor.d/lsb-release` reverses this change.

### Cleaning up Cargo launch links under `lsb-release` at 2026-12-13T14:04:59+00:00

At 2026-12-13T13:40:50+00:00,
`/var/log/audit/audit.log` recorded eight refused unlinks by `find` under `lsb-release`.
Two processes tried to remove the same four links named `cargo`.
The shadows share a private directory.
In `package/search-shadow/cli/src/shadow_identity/start_name_directory.rs`,
`sweep_abandoned` checks the account,
folder identity and age before `clear_folder` retires old names.
That includes names another shadow left behind.

Codex kept this extra rule in `/etc/apparmor.d/local/lsb-release` for future calls to `lsb_release --all`.

```text
# /etc/apparmor.d/local/lsb-release
owner @{run}/user/@{uid}/monochromatic-shadow-start-names-@{uid}/start-@{pid}-@{int}/cargo w,
```

AppArmor grants writes at that exact owner path.
The cleanup code decides when a name is stale.
The permission covers a file named `cargo` there regardless of its age or type.
It grants no permission to run Cargo or to write the link target.

Codex mounted a disposable directory over the runtime folder in a private mount namespace,
dropped privileges and ran the installed `lsb_release --all` through the installed search shadow.
The old profile allowed removal of `find` and refused both `cargo` and a neighboring name.
After the parser check and reload,
`lsb-release` stayed in enforce mode.
Only the neighboring name was still refused.
A separate fixture with four abandoned Cargo links cleared all four with no new denial under that profile.
All runs returned identical distribution information and empty standard error.
A fixture missing `SHELL` also triggered reads of `/etc/passwd` and `/etc/nsswitch.conf`.
Setting the ordinary shell removed those extra requests without adding any permissions.

The saved copy is `/etc/apparmor.d/local/lsb-release.before-cargo-start-link-2026-12-13`.
To reverse the change,
remove the added rule and reload `/etc/apparmor.d/lsb-release`.
Owner review remains open.

## Previewing Pacman’s Konsole rule at 2026-12-13T09:08:04-05:00

Codex compared the effective Pacman settings for the [Konsole diagnostic](konsole-launches-with-odytty-as-default.md).
`pacman-conf --config` reported `could not be read: Permission denied`.
In `/var/log/audit/audit.log`,
events `320109` and `320211` recorded the `pacman-conf` profile denying an open for read on `pacman.after`.
The previously absent `local/pacman-conf` temporarily contained only this rule.

```apparmor
# /etc/apparmor.d/local/pacman-conf
owner @{HOME}/temp/agent/konsole-launch-trace-2026-12-13/pacman.{before,after} r,
```

The dry parse with `--skip-kernel-load --skip-cache` emitted `Failed to create cache: pacman-conf`.
Both reloads used `apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/pacman-conf`
and reported `Wrote cache`.
The parsed baseline matched the installed configuration.
The only effective addition was `NoUpgrade = usr/bin/konsole`.
Codex removed the temporary include,
reloaded and verified enforce mode.
The installed configuration still parsed and event `324010` confirmed the preview read was denied again.
No persistent exception remains.
Owner review is open.

## Launching the default terminal with KDE at 2026-12-13T09:24:14-05:00

Codex exercised [the Konsole override](konsole-launches-with-odytty-as-default.md) through `kstart`.
Even when `kstart --application org.kde.konsole` returned zero,
the terminal probe never started.
In `/var/log/audit/audit.log`,
event `325763` recorded an execution denial on the resolved `index.mjs`.
Allowing that file reached the terminal probe,
but a Winetricks version probe still produced no warning.
Event `325832` recorded the separate `terminal-warning.ts` execution denial.

The previously absent `/etc/apparmor.d/local/kstart` now contains the following root-owned override.
The `owner` condition requires the launcher and its caller to have the same file ownership ID.
As with the system executable rule in `/etc/apparmor.d/kstart`,
`pux` requests a matching profile and falls back to unconfined execution if none attaches.
Only the named entry points get this permission.

```apparmor
# /etc/apparmor.d/local/kstart
# KDE launches the default terminal and its diagnostic through these account links.
owner @{HOME}/.local/bin/.terminal-launches/{index.mjs,terminal-warning.ts} rpux,
```

The test also needed its own KDE cache outside the desktop's usual directories.
Events `325708` and `325710` recorded the denied configuration read and cache lock creation.
The following temporary lines made that fixture usable and were removed after the checks.

```apparmor
# /etc/apparmor.d/local/kbuildsycoca
owner @{HOME}/temp/agent/konsole-launch-trace-2026-12-13/trial/cache/{ksycoca*,#@{int}} rwlk,
owner @{HOME}/temp/agent/konsole-launch-trace-2026-12-13/trial/.local/share/applications/{,*.desktop} r,
owner @{HOME}/temp/agent/konsole-launch-trace-2026-12-13/trial/.config/{kdeglobals,menus/,menus/**} r,

# /etc/apparmor.d/local/kstart
owner @{HOME}/temp/agent/konsole-launch-trace-2026-12-13/trial/cache/ksycoca* r,
owner @{HOME}/temp/agent/konsole-launch-trace-2026-12-13/trial/.local/share/applications/{,*.desktop} r,
owner @{HOME}/temp/agent/konsole-launch-trace-2026-12-13/trial/.config/kdeglobals r,
```

The cache-disabled dry parse emitted `Failed to create cache: kbuildsycoca` and `Failed to create cache: kstart`.
Reloading each changed parent profile with `apparmor_parser --replace --skip-read-cache --write-cache --show-cache`
reported `Wrote cache`.
Both profiles remain in enforce mode.
In the private session the old desktop identifier reached the OdyTTY probe.
Winetricks printed its version and the warning reached stderr,
the notification collector and the private log.
After the test permissions were removed,
a direct `kstart` invocation of `/usr/bin/konsole` still produced a blocked record with the test argument redacted.

On 2026-12-17 the diagnostic was removed,
and the rule now names `index.mjs` alone.
When that launcher goes as well,
remove the override if unchanged and reload `/etc/apparmor.d/kstart` with the same options.
Owner review remains open.

## GIO test launcher at 2026-12-13T09:58:02-05:00

Codex tested the [KDE-aware launcher](../../package/terminal-exec/cli/README.md) in a disposable home.
The executable existed and GIO selected it.
`strace` reported `execve` returning `-1 EACCES (Permission denied)`.
Audit events `328076` and `328077` in `/var/log/audit/audit.log` recorded
`apparmor="DENIED" operation="exec"` under `profile="gio-launch-desktop"`.
The target was the resolved `index.mjs` in the disposable home.

`/etc/apparmor.d/gio-launch-desktop:22` includes the application launcher rules.
The installed account path matches this rule.
Changing the test's `HOME` cannot redefine AppArmor's home directories.

```apparmor
# /etc/apparmor.d/tunables/home.d/apparmor.d:19,54
@{XDG_BIN_DIR}=".local/bin"
@{user_bin_dirs}=@{HOME}/@{XDG_BIN_DIR}

# /etc/apparmor.d/abstractions/app-launcher-user:17
priority=-1 owner @{user_bin_dirs}/** pux,
```

The previously absent `/etc/apparmor.d/local/gio-launch-desktop` temporarily contained a single rule.
It used `owner` with the literal absolute path of the following file and the permission `pux,`.
Resolve the path relative to the actual account home.
There was no wildcard.

```text
# Test executable relative to the account home
temp/agent/glib-terminal-selection-report-2026-12-13/check-new-install-wejps_rl/.local/bin/.terminal-launches/index.mjs
```

Before the rule,
events `328128` and `328129` confirmed the denial at that path.
`apparmor_parser --replace --skip-cache` loaded the test rule.
The cache-disabled parser reported `Failed to create cache: gio-launch-desktop`.
The same fixture then reached the OdyTTY and Konsole stand-ins in response to the two KDE settings.

Codex removed the temporary include and reloaded the unchanged parent with
`apparmor_parser --replace --skip-read-cache --write-cache --show-cache`.
It reported `Wrote cache`.
The profile stayed in enforce mode.
Events `328168` and `328169` confirmed the restored denial.
The [normal account probe][gio-probe] still reached both stand-ins.
No exception remains.
This test occurred after the observed Konsole launch and used a different file.
It does not explain GIO's original fallback.
Owner review is open.

[gio-probe]: glib-terminal-true-ignores-kde-default.md#verify-both-the-lookup-and-the-selected-terminal

## GIO with the package command at 2026-12-13T10:30:02-05:00

Codex installed the [launcher package](../../package/terminal-exec/cli/README.md) into a disposable project offline.
The [GIO check][gio-probe] found the generated `xdg-terminal-exec`.
Executing it through `gio-launch-desktop` failed with `EACCES`.
Audit events `329944` and `329945` in `/var/log/audit/audit.log` report the denied execution.
GIO returned success without starting a terminal.
A direct shell invocation in the same fixture worked.

Codex temporarily added the following rule to the previously absent `/etc/apparmor.d/local/gio-launch-desktop`.
It used `owner` and `pux,` on the absolute path of this one file relative to the account home.

```text
# Temporary rule target relative to the account home
temp/agent/terminal-exec-without-system-dispatcher-2026-12-13/consumer/node_modules/.bin/xdg-terminal-exec
```

The parser loaded the rule with `apparmor_parser --replace --skip-cache`.
It reported `Failed to create cache: gio-launch-desktop`.
The updater entry then followed each KDE setting through the generated command.
The terminals and updater were stand-ins.
Codex removed the temporary file and ran
`apparmor_parser --replace --skip-read-cache --write-cache --show-cache` on the original profile.
The parser reported `Wrote cache`,
`aa-status --json` reported `enforce` and events `330039` and `330040` confirmed the restored denial.
The account bundle in `~/.local/bin` already matches the user executable rule.
There is no persistent exception for project dependency directories.
Owner review is open.

### Reading the running ZFS module version at 2026-12-13T16:20:53+00:00

Codex kept a permanent read rule in `/etc/apparmor.d/local/zfs`.
The local file was absent before this change.
A ZFS migration preflight needs both the installed command version and the module running in the kernel.
The version can differ even when the pool is healthy.

`zfs version` printed `zfs_version_kernel() failed: Permission denied` and only the user-space version.
Audit events `331853`,
`331874` and `331879` in `/var/log/audit/audit.log` named profile `zfs`,
operation `open` and the denied read of `/sys/module/zfs/version`.
The last event came from root.
The packaged profile includes `local/zfs`.
The local addition reads just that version file.

```text
# /etc/apparmor.d/local/zfs
  @{sys}/module/zfs/version r,
```

The parser's `--skip-cache` check and reload applied the rule but warned `Failed to create cache: zfs`.
Codex ran `sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/zfs`.
The parser wrote the early boot cache.
A second check with `--skip-kernel-load` reported a cache hit.
The packaged profile kept its SHA-256 and the kernel reported `zfs (enforce)`.
Both the checkout account and root got `zfs-2.4.4-1` and `zfs-kmod-2.4.5-1`.
The read of the home dataset's key status still returned `available`.
This does not test a reboot.
To undo this change remove just that read from the local file and repeat the cache-writing reload.
Owner review is open.

## Workstation activation and repository tests on 2026-12-13

The checkout moved during the owner's window.
The [cutover record](../runbook/zfs-checkout-migration-and-boot-setup.md#workstation-cutover-on-2026-12-13)
covers three successful live mount and removal cycles.
Use durable additions for known recurring operations.
Keep the scope tied to the path and access that the operation needs.

### Git and the staged copy

The staging mount was inside a root-owned directory with traversal alone for the checkout account.
The first comparison as the account failed while Git LFS created a numeric temporary file.
The following additions to `/etc/apparmor.d/local/git` let the comparison finish.

```apparmor
owner /mnt/checkout-migration/checkout/{,**} r,
owner /mnt/checkout-migration/checkout/.git/lfs/tmp/[0-9]* rw,
```

The encrypted Btrfs tests exposed another repeated case.
The audit log recorded six denials creating the six fixture repositories' own `.git` directories.
The permanent rule confines both ends of hard links to the fixture root.

```apparmor
owner /mnt/encrypted/temp/agent/cli-git-btrfs-fixtures/** rwlk -> /mnt/encrypted/temp/agent/cli-git-btrfs-fixtures/**,
```

The fixture root belongs to the checkout account and has mode `0700`.
All six tests passed on the same filesystem after loading the profile.
The final local file's SHA-256 was `18b69b89afaf26590bedb40b373a57fc6e0e63cf77c827b04f5cf33b87ca840f`.

### Sanoid rehearsals

The following owner rules in `/etc/apparmor.d/local/sanoid` cover the dated migration rehearsals.
They separate configuration reads from writes to disposable cache and run files.
The local file's SHA-256 was `8a5ba7845cc78d2736b4b9ca3056caa8fed65365084d2d54428544de453c5812`.

```apparmor
owner @{HOME}/temp/agent/zfs-workstation-cutover-????-??-??T??????Z/keep/sanoid-candidate/{sanoid.conf,sanoid.defaults.conf} r,
owner @{HOME}/temp/agent/zfs-workstation-cutover-????-??-??T??????Z/keep/sanoid-candidate/cache/{,*} rw,
owner @{HOME}/temp/agent/zfs-workstation-cutover-????-??-??T??????Z/keep/sanoid-candidate/run/{,*} rwk,
```

### ZFS account lookup and event delivery

The first `zfs allow` command returned zero despite an account lookup error.
The expected account was missing on readback.
With this addition to `/etc/apparmor.d/local/zfs`,
the same operation granted the named account the intended permissions.

```apparmor
  /etc/{nsswitch.conf,passwd} r,
```

Always inspect `zfs allow "$dataset"` and `zfs allow "$parent"`.
Compare the local and descendant grants separately.
The local profile's SHA-256 was `97d27b6e994f392560e78303c86a5dd67c85900abafa99c6018c6570b72e445d`.

The live ZED process attempted four reads of each directory below.
The following addition to `/etc/apparmor.d/local/zed` gives it directory reads.
Its updated SHA-256 was `cbc8c66c2b7174cffddd2573c62cfd03f889d66a6ccbca3763d25ed4f183cf61`.

```apparmor
  @{sys}/module/zfs/{features.pool,properties.pool,properties.vdev,properties.dataset}/ r,
```

ZED stayed active and enabled with the same PID during the reload.
The live clients received matching mount and unmount receipts.
ZED still has no controlling terminal.
The handler can encounter disconnected paths and confined peers during private mount checks.
An incomplete scan can miss a mount.
The workstation grants no general read of other applications' processes to the event scripts.

### Verification and reversal

Codex checked each new rule inside its full profile offline,
preserved the previous local file and used a checked same-directory exchange.
Each installed file was `root:root` with mode `0644`.
For the affected profile only,
replace `git` with the profile name in this check.

```bash
# /etc/apparmor.d/git
name=git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache --show-cache "/etc/apparmor.d/$name"
sudo --non-interactive apparmor_parser --skip-kernel-load --show-cache "/etc/apparmor.d/$name"
sudo --non-interactive grep --line-regexp "$name (enforce)" /sys/kernel/security/apparmor/profiles
```

The second parse should report a cache hit.
The private cutover log records the commands and rollback for each change.
For a rollback compare the current hash first and preserve any later edits.
Keep permissions needed by the active handler until delivery has been safely withdrawn.
Restore the prior local file for the affected profile,
reload it and verify both the label and the workload.

## The Btrfs filter deadline control at 2026-12-14T01:16:45+00:00

Codex checked the Git profile and the test in `package/git-policy/cli`.
This report is unapproved.
The pass recorded for the filter test on 2026-12-12 cannot by itself establish that the filter started.
The old assertion also accepted a failure to execute the filter.

With `CLI_GIT_TEST_ROOT` under `/mnt/encrypted/temp/agent/cli-git-btrfs-fixtures`,
`btrfs_a_ladder_step_that_waits_on_a_filter_ends_at_its_ceiling` initially passed in 0.082 seconds.
Git reported a bad interpreter and exit 126 for the disposable `filters/git-lfs`.
The audit log showed an AppArmor denial of `exec` for the `git` profile.
The requested and denied masks were both `x`,
with the owner and the reader both UID 1000.
A fixture under a different private directory also failed at `git init`.
Use the dedicated Btrfs fixture root for this check.

The test now requires a marker written on entry to `smudge` and rejects the marker written after the wait.
It failed at the missing entry marker with the old profile.
The following permanent addition to `/etc/apparmor.d/local/git` lets only the owner run the stand-in under the Git profile.
The braces allow the fixture root itself or one run folder underneath it.
The rule grants no execution of other fixtures.

```apparmor
owner /mnt/encrypted/temp/agent/cli-git-btrfs-fixtures/{,*/}process-[0-9]*/native-unit-[0-9]*-[0-9]*-forward-ladder-ceiling/filters/git-lfs ix,
```

Codex checked a copy of the full profile offline,
exchanged a verified root-owned local include in place and reloaded the Git profile.
The parser wrote the system cache and the next parse reported a cache hit.
Git stayed in enforce mode.
The Git step reported that it exceeded 500 ms.
Both Btrfs tests passed in 0.594 seconds with no further audit denial for the test directory.
Cold boot remains untested.

The local file changed from SHA-256 `18b69b89afaf26590bedb40b373a57fc6e0e63cf77c827b04f5cf33b87ca840f`
to `87f367fe5263d96a1589cb53fa1f4eb5b79eb4a1e6b3200a264419a1c4c7e9bc`.
The private record `~/.local/state/monochromatic-dev/git-client-0.6.1-alpha.100-20261214T0034Z/` holds both copies,
the commands and the rollback checks.
To reverse only this change,
check the installed hash,
remove the fixture rule and its dated comment while preserving any other edits and repeat the Git profile reload and cache check.

## Git reads the native account lock after the chromapm switch

At 2026-12-14T12:46:19+00:00 the local Git profile gained one permanent permission.

```apparmor
owner @{HOME}/.config/monochromatic-dev/toolchain/chromapm.lock.json r,
```

The account launcher reads the lock before handing off to Git.
It keeps the previously allowed file in the same directory readable during the transition.
The retained audit log showed no new denial for these names.
The change carries forward the earlier measured lock-read requirement.
It grants no directory-wide access or write permission.

The parser replaced the policy from `/etc/apparmor.d/git` and the kernel still listed `git` in enforce mode.
The before and after files,
commands,
results and undo procedure are under `~/.local/state/monochromatic-dev/shadow-migration-20261214T1244Z/`.

## notify-send refused the private notification bus at 2026-12-16T10:00:00-05:00

The installed `notify-send` 0.8.9 profile (`/etc/apparmor.d/notify-send`,
owned by `apparmor` 5.0.2-2) includes `abstractions/dbus-session-strict`,
whose allowed session socket paths are the host bus
(`owner @{run}/user/@{uid}/bus rw`) and `/tmp/dbus-*`.
A private `dbus-daemon` started by the repository's notification recorder under an agent runtime directory
therefore fails with `Failed to show notification: Could not connect: Permission denied`,
and `strace` shows `connect(...)` on the private socket returning `EACCES`.
`dbus-send` and `gdbus` are unconfined and succeed on the same bus.
`doc/troubleshooting/notify-send-apparmor-refuses-a-private-session-bus.md` records the symptom,
profile excerpts,
verification and the test stand-in used meanwhile.

This run did not use `sudo`,
so the profile was not changed here.
The local addition to `/etc/apparmor.d/local/notify-send` for the coordinating session is:

```apparmor
owner @{run}/user/@{uid}/monochromatic-nested-wayland-session-*/bus rw,
owner @{HOME}/temp/agent/**/monochromatic-nested-wayland-session-*/bus rw,
```

It matches only the private-bus socket directory name and was not loaded or tested here.

## `gh` inside a mount namespace of its own, 2026-12-16T17:58:28-05:00

The owner,
asked whether the profile may change once with `sudo`:
"Change it now (Recommended)".

`/etc/apparmor.d/gh`,
the project's own profile,
attaches objects it cannot place in a private mount namespace under `/att/gh/`
(`@{att} = /att/gh/` and `flags=(attach_disconnected,attach_disconnected.path=@{att})`),
and `/etc/apparmor.d/local/gh` allows one of them:

```apparmor
owner @{att}@{run}user/@{uid}/bus rw,
```

So an agent whose checkout is closed to it reaches the keyring that holds the login of `gh`.
What was measured,
the ways that lost,
the backup and the undo:
[the page on that denial](gh-has-no-login-in-a-private-mount-namespace-under-apparmor.md).

## Git in the container of the editor, 2026-12-16T19:58:48-05:00

The profile `git` attaches to `/usr/bin/git` by its path,
also inside a container
([how that was found](git-cannot-mkdir-inside-the-container-proof.md)).
The container of `package/ide/app` keeps Cargo's home in a volume at `/cargo`,
and its Git was denied there at 2026-12-16T19:41:25-05:00 and later:

```text
apparmor="DENIED" operation="open" profile="git" name="/cargo/git/db/helix-<hash>/HEAD" comm="git" requested_mask="r"
```

Cargo said `fatal: not a git repository: '/cargo/git/db/helix-<hash>/'`,
and no build of the editor ran.

`/etc/apparmor.d/local/git` has one more line:

```apparmor
owner /cargo/git/{,**} rwlk -> /cargo/git/{,**},
```

`/cargo` does not exist on the host,
so the line takes effect in containers alone.
A container of that image made a repository below `/cargo/git/db` after the reload and not before it,
and was still refused below `/cargo/other`.
The file as it was lies in `/var/lib/apparmor-profile-backups/git-2026-12-16-cargo-in-the-ide-container`.
Undo:
copy it back and run `sudo apparmor_parser --replace /etc/apparmor.d/git`.

The audit log reached back fifteen minutes when this was read:
the scan of mount namespaces that the event service makes for a worktree's removal is denied about 2,800 reads each time
(the "Left alone" entry on `zed` in this document),
and that fills the log.

## Git may run the hooks of fixtures in the btrfs test folder

The tests of the Git wrapper that need btrfs make their repositories in a folder of the btrfs disk,
which the profile of Git has named since it was made for them.
It allowed to write there but not to run a hook there.
One test asks Git itself for a worktree with a `post-checkout` hook and was refused:

```text
fatal: cannot exec '<test folder>/process-<n>/native-binary-<n>-snapshot-hook/repo/.git/hooks/post-checkout': Permission denied
apparmor="DENIED" operation="exec" profile="git" comm="git" requested_mask="x"
```

Added to `/etc/apparmor.d/local/git` at 2026-12-17T01:21:19-05:00:

```apparmor
owner /mnt/encrypted/temp/agent/cli-git-btrfs-fixtures/**/hooks/* mix,
```

The same rule stands for the scratch folder in the home since 2026-11-23.
The test fails without the line and passes with it.
The file as it was lies in `/var/lib/apparmor-profile-backups/git-2026-12-17-hooks-in-the-btrfs-test-folder`.
Undo:
copy it back and run `sudo apparmor_parser --replace /etc/apparmor.d/git`.

## The XDG music directory in FFmpeg and ffprobe at 2026-12-17T10:10:39-05:00

The owner requested "Permanently allow apparmor for ffprobe/ffmpeg for XDG music."
Codex reproduced `Permission denied` for both programs.
Records 6290257 and 6290258 in `/var/log/audit/audit.log` showed the denied reads.
`xdg-user-dir MUSIC` resolved to `~/Plain/Music` as set by `~/.config/user-dirs.dirs:13`.
The system setting in `/etc/apparmor.d/tunables/xdg-user-dirs:18` names `Music`.
The profiles in `/etc/apparmor.d/ffmpeg:35` and `/etc/apparmor.d/ffprobe:20`
both grant `owner @{user_music_dirs}/** rw,`.

Codex added the same owner access for the configured library in both local includes,
preserving the existing scratch rule.
The path is literal.
If the library moves,
update these rules and reload each profile.
Other programs' access is unchanged.

```text
# /etc/apparmor.d/local/ffmpeg and /etc/apparmor.d/local/ffprobe
owner @{HOME}/Plain/Music/ r,
owner @{HOME}/Plain/Music/** rw,
```

Codex reloaded both profiles with `apparmor_parser --replace --skip-read-cache --write-cache --show-cache`.
`aa-status --json` showed both enforcing.
`ffprobe` identified stereo HE-AAC at 44100 Hz.
FFmpeg [decoded the whole track](symphonia-he-aac-sbr.md) to its null output with errors fatal.
No original was rewritten.

## Read the player's synthetic HE-AAC fixture at 2026-12-17T11:08:52-05:00

FFmpeg printed `Error opening input: Permission denied` for the committed regression fixture.
The test saw `core (probe): no suitable format reader found` because the audio pipe had no bytes.
Codex verified the denied read in `/var/log/audit/audit.log` records 6425080 and 6428483.
The user's XDG music directory is separate from the repository.
Codex added read access to this one synthetic file in the main checkout and its worktrees.

```text
# /etc/apparmor.d/local/ffmpeg
owner @{HOME}/Monochromatic/{,.claude/worktrees/*/}package/music-player/desktop-app/fixture/tone.he-aac.m4a r,
```

After `apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/ffmpeg`,
`aa-status --json` showed the profile enforcing and the fixture produced 704592 bytes of streamed WAV.
The [decoder check](symphonia-he-aac-sbr.md) then reached the end of that stream.
This is a local test permission.
This record cites no separate owner acceptance.

## Unmounting the Music Player worktrees at 2026-12-17T13:34:55-05:00

Git reported a `cancelled` response with no errno during ordinary worktree removal.
The service journal reported `step=unmount` and `Permission denied (os error 13)` for the Gradle test clone.
At 2026-12-17T13:33:54-05:00,
record 11762932 in `/var/log/audit/audit.log` identified `operation="umount"`,
`profile="zed"` and the Music Player HE-AAC clone at its worktree path.
The scan also saw inaccessible processes.
The denial named the mount operation.
Reading more processes would not grant it.

Codex checked the mounted worktrees for changes and inspected ignored paths.
The release heads were on `origin/main` and a verified bundle held the Gradle test commits.
Only the staging directory had a ZFS unmount rule.
Codex parsed a temporary addition offline and loaded it through `/etc/apparmor.d/local/zed` in enforce mode.
The temporary permissions applied to the ZED event scripts and named only the verified worktrees.

```text
# /etc/apparmor.d/local/zed
  umount fstype=zfs @{HOME}/Monochromatic/.claude/worktrees/music-player-gradle-plugin-resolution/,
  umount fstype=zfs @{HOME}/Monochromatic/.claude/worktrees/music-player-release-0-1-16/,
  umount fstype=zfs @{HOME}/Monochromatic/.claude/worktrees/music-player-he-aac-and-notifications/,
```

The outstanding requests unmounted the older clones before their clients could finish removal.
The Git wrapper refused to remove either slot while it could not check the files.
From the original checkout,
Codex ran `git monochromatic-git-policy-cli cancel-worktree-removal -- <slot>`.
Each cancellation reported a missing staging record and restored the mount.
Codex confirmed both ZFS mount sources with `findmnt`,
checked `git status` from each mounted checkout and inspected the wrapper's `doctor` output.
Ordinary `git worktree remove` cleared all three slots and registrations without a forced unmount.
The wrapper handles deferred space recovery when another mount still holds a clone.
No process holding a mount was stopped.

At 2026-12-17T13:39:52-05:00,
Codex restored the original local addition byte for byte and reloaded the profile with
`apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/zed`.
The next offline parse reported a cache hit.
The kernel reported `zed (enforce)`,
`ffmpeg (enforce)` and `ffprobe (enforce)`.
No temporary ZED permission remains.
This record cites no new owner decision on ZED.

## Unmounting any worktree at its own folder, recorded 2026-12-17T16:16:01-05:00

The Music Player session's finding holds for every ZFS worktree since root's program is 0.6.1-alpha.110:
the program unmounts a worktree at its own folder,
and the profile knew only the staging folder of the older program.
The owner allowed one permanent line
([decision](../decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md)).
It was loaded at 2026-12-17T16:13:05-05:00:

```text
# /etc/apparmor.d/local/zed
  umount fstype=zfs @{HOME}/Monochromatic/.claude/worktrees/[a-z0-9]*/,
```

The same removal that was refused before then ended with exit 0 after eight seconds.

Loading it had a second effect.
Each refused removal had left its unmount request open,
and root's next run carried all of them out,
so worktrees whose removal nobody was waiting for any more stood without their files.
Nothing was destroyed:
the clones stood in the pool,
and `git worktree remove` refused each one because it could not read whether it held changes.
`git monochromatic-git-policy-cli cancel-worktree-removal -- <slot>` mounted them again.
Before loading such a line after refused removals,
expect this and bring the mounts back afterwards.

To undo the line,
put back `/etc/apparmor.d/local/zed.before-the-unmount-at-the-worktree-2026-12-17`
as `/etc/apparmor.d/local/zed` and reload the profile.

## The Git wrapper's launcher in the chromapm folder, loaded 2026-12-17T19:24:46-05:00

The release of chromapm after the first step of the
[folder rename](../decision/chromapm-adoption.md#the-folders-in-cache-carry-its-name)
writes the wrapper's launcher to `.cache/chromapm-launchers`
and keeps `.cache/toolchain-launchers` only as a link to that folder.
AppArmor judges the path a link resolves to,
so the lines that let a confined `git` start the launcher,
and let `gh` hand over to the `git` profile,
would refuse every start through the link.
Each old line got a twin for the new folder,
beside it,
before that release was installed:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/Monochromatic/.cache/chromapm-launchers/monochromatic-git-policy-cli rix,
owner @{HOME}/Monochromatic/.cache/chromapm-launchers/monochromatic-git-policy-cli.launch r,
# /etc/apparmor.d/local/gh
owner @{HOME}/Monochromatic/.cache/chromapm-launchers/monochromatic-git-policy-cli px -> git,
```

`apparmor_parser --replace /etc/apparmor.d/git /etc/apparmor.d/gh` ended with exit 0,
and `git` and `gh` still answered afterwards.
The old lines stay until the runbook's check shows that nothing starts the launcher by the old name;
step two removes them.
To undo the new lines,
put back `/etc/apparmor.d/local/git.before-the-chromapm-launchers-2026-12-17`
and `/etc/apparmor.d/local/gh.before-the-chromapm-launchers-2026-12-17`
and reload both profiles.

## The holder scan reads confined processes too, loaded 2026-12-17T19:30:56-05:00

The removal's holder scan runs under the `zed` profile,
whose local file allowed it to read only unconfined processes:
`ptrace (read) peer=unconfined,`.
Each scan then met one refusal per confined process,
which filled the audit log
(issue 7006),
and a confined program holding a worktree,
such as a browser's sandbox,
could not be named.
The line became `ptrace (read),`
(the owner:
"Always widen apparmor").
Before the change the audit log held 2576 `ptrace` refusals of `zed` among 12349 lines;
a removal whose scan ran right after the reload added none,
while the log grew by about 1100 other lines.
The profile's file rules refused the scan as well:
`owner @{PROC}/@{pids}/fd/ r` covers only processes root owns,
and nothing allowed `maps`,
so the open files of every person's process were refused
(82 refusals of `/proc` paths from 18:42 on).
`@{PROC}/@{pids}/{fd/,maps} r,` joined the local file at 2026-12-17T19:37:38-05:00,
and a removal right after it added no `/proc` refusal.
That a confined holder is named is still not shown:
with `ffmpeg` running under its own profile and its working folder in a throwaway worktree,
the removal cancelled itself after two seconds saying only that "a holder in another session" blocked the unmount,
which names nobody;
issue 7006 follows that in the wrapper.
To undo both lines,
put back `/etc/apparmor.d/local/zed.before-the-wider-ptrace-read-2026-12-17`
as `/etc/apparmor.d/local/zed` and reload the profile.

## The wrapper reads ZFS facts through `/dev/zfs` under the `git` profile, loaded 2026-12-17T19:38:17-05:00

The wrapper reads facts of its ZFS checkout through the kernel device without root
(`package/zfs/request-to-openzfs-kernel-device`).
When `git` runs under its profile,
that open was refused:
32 times from 19:28:37 to 19:35:53,
about every 19 seconds,
`operation="open" name="/dev/zfs" requested_mask="wr"`.
The device is open to everyone (mode `0666`),
and ZFS checks each request itself,
so the local file of `git` got `/dev/zfs rw,`.
To undo,
put back `/etc/apparmor.d/local/git.before-the-zfs-device-2026-12-17`
as `/etc/apparmor.d/local/git` and reload the profile.

## The wrapper names a holder by its program and start time, loaded 2026-12-17T20:28:12-05:00

A refused removal names each process that holds the clone with its program and the moment it started (issue 7006).
Under the `git` profile the wrapper could not read another process's `/proc/<pid>/comm` or `/proc/uptime`,
measured with `aa-exec` by the agent that mended the report,
so a holder found by the scan could still print as `program unknown` and `start time unknown`.
The wrapper now falls back to the `stat` line and the boot time of `/proc/stat`,
and the local file of `git` also allows those reads:

```text
# /etc/apparmor.d/local/git
@{PROC}/@{pids}/{comm,stat,task/@{tid}/comm} r,
@{PROC}/{uptime,stat} r,
```

To undo,
put back `/etc/apparmor.d/local/git.before-the-holder-names-2026-12-17`
as `/etc/apparmor.d/local/git` and reload the profile.

## Root's handler reads the plan and claim folders, loaded 2026-12-17T20:31:59-05:00

Root's handler of 0.6.1-alpha.111 checks,
before it answers an unmount request,
that a destruction plan or a staging claim names it (issue 7031),
and opens those folders one at a time from the common Git folder.
The `zed` profile refused its opens of `.git/`,
`.git/monochromatic-git-policy-cli/clone-destruction-plans/`
and `.git/monochromatic-git-policy-cli-worktree-copy/`,
one at a time across three removal attempts between 20:30 and 20:32,
and the removal cancelled each time.
The local file of `zed` now allows those reads,
written for this checkout as the profile's other lines are:

```text
# /etc/apparmor.d/local/zed
@{HOME}/Monochromatic/.git/ r,
@{HOME}/Monochromatic/.git/monochromatic-git-policy-cli/ r,
@{HOME}/Monochromatic/.git/monochromatic-git-policy-cli/clone-destruction-plans/{,**} r,
@{HOME}/Monochromatic/.git/monochromatic-git-policy-cli-worktree-copy/ r,
@{HOME}/Monochromatic/.git/monochromatic-git-policy-cli-worktree-copy/staging/{,*.staged} r,
```

After them the audit log held no `zed` refusal during a removal,
and the removal still cancelled at its request check,
which is the wrapper's own defect
([issue 7036](https://github.com/Aquaticats/Monochromatic/issues/7036));
root's copy went back to alpha.110,
which does not read these folders.
Any host that confines `zed` needs these reads for alpha.111 and later.
To undo,
put back `/etc/apparmor.d/local/zed.before-the-destruction-plans-2026-12-17`
as `/etc/apparmor.d/local/zed` and reload the profile.

## The holder scan reads other mount namespaces, loaded 2026-12-17T20:50:14-05:00

With Steam running,
every removal of a ZFS worktree stood:
Steam's container process `pv-adverb` keeps copies of the worktree mounts in its own mount namespace,
and root's holder scan could not read that namespace.
During one removal the `zed` profile refused root's handler about 350 reads,
294 `getattr` with an empty path name and 53 on `proc/<pid>/fdinfo`,
which is how AppArmor reports a path outside the profile's own mount namespace (a disconnected path),
and the removal said "29 namespace read(s) were incomplete" and kept the clone.
The profile now attaches such paths to `/`,
and its local file allows what the scan then asked for,
one try at a time:

```text
# /etc/apparmor.d/zed
profile zed /{usr/,}{local/,}{s,}bin/zed flags=(attach_disconnected) {

# /etc/apparmor.d/local/zed
@{PROC}/@{pids}/fdinfo/{,*} r,
/ r,
capability sys_chroot,
```

After them the audit log held no `zed` refusal during a removal,
and the removal of a clean worktree went through while `pv-adverb` still held its copies:
the clone and its snapshot were destroyed and the worktree's folder is gone (issue 6992).
No package owns `/etc/apparmor.d/zed` on this workstation.
To undo,
put back `/var/lib/apparmor-profile-backups/zed-before-attach-disconnected-2026-12-17`
as `/etc/apparmor.d/zed`,
remove the three lines from the local file,
and reload the profile.

## Git clone into a tempfile folder under `/tmp`, rule prepared 2026-12-18T02:23:51-05:00

Dylint 6.7.0's driver build clones `rust-lang/rust-clippy` into a `tempfile::tempdir()` folder named `/tmp/.tmpXXXXXX`.
Under this workstation's `git` profile,
`opendir` of that existing empty directory is refused with `EACCES`,
so Git 2.56.1 exits with:
`fatal: destination path '/tmp/.tmpXXXXXX' already exists and is not an empty directory.`
A container of `localhost/git-policy-native-test-base:bd15ea2bc72c-bf40edb21ef2`
reproduced the refusal with real Git and with the wrapper,
and `strace` showed `openat(... O_DIRECTORY) = -1 EACCES`.
The root cause and measurements are in
[the temporary clone folder record](apparmor-git-profile-denies-a-clone-into-a-temporary-folder-under-tmp.md).

The local file holds one rule for it,
under the owner's "Always widen apparmor":

```text
# /etc/apparmor.d/local/git (append)
owner @{tmp}/.tmp@{rand6}{,/**} rwlk -> @{tmp}/.tmp@{rand6}{,/**},
```

An offline check with `apparmor_parser 5.0.2` parsed a copy of `/etc/apparmor.d/git`;
it used a copy of `/etc/apparmor.d/local/git` with that line appended and exited 0.
The coordinating session appended the line at 2026-12-18T02:32:30-05:00
and ran `apparmor_parser --replace /etc/apparmor.d/git` (exit 0);
at 02:33:11 a fresh Dylint driver for `nightly-2026-12-18` built with `TMPDIR=/tmp`,
cloning into `/tmp/.tmpXXXXXX`,
and the closure rule checked its file with no error.
To undo,
restore `/etc/apparmor.d/local/git.before-the-tmp-tempdir-rule-2026-12-18`
as `/etc/apparmor.d/local/git` and reload `/etc/apparmor.d/git`.

## Helium opens saved HTML reports (2026-12-18T18:42:07-05:00)

The owner reported `ERR_ACCESS_DENIED` and asked "Change my apparmor rules permanently."
The kernel denied a read of the same local report by `kstart` and `helium`.
Codex added the following rule to both local overrides and reloaded both parent profiles.

```apparmor
# /etc/apparmor.d/local/helium and /etc/apparmor.d/local/kstart
owner @{HOME}/temp/agent/*/keep/*.html r,
```

Both parents remained in enforce mode and both parser cache checks hit.
The browser opened the original file.
The [read and write checks](helium-agent-html-reports.md) cover the allowed HTML report,
a denied log,
a denied file outside `keep` and a denied append.
No owner assessment after the reload is recorded.

## `mkfs.vfat` and `mtools` on images in agent scratch, loaded 2026-12-19T03:23:46-05:00

A Pi run preparing a ReactOS upstream report built a FAT floppy image
and listed a raw disk image in its scratch folder `~/temp/agent/reactos-setupapi-report-2-scratch/work/`.
The audit log (`/var/log/audit/audit.log.1`) recorded `apparmor="DENIED"` for two profiles,
with owner and reader both UID 1000:

- `mtools`:
  `operation="open"` with `requested_mask="r"` from `comm="mdir"`,
  on `template.raw` and `test.img`.
- `mkfs-fat`:
  `operation="open"` with `requested_mask="wr"`
  and `operation="mknod"` with `requested_mask="c"`,
  from `comm="mkfs.vfat"`,
  on `test.img` and `test-floppy.img`.

Both profiles let their programs reach images only through `owner @{user_img_dirs}/{,**} rwk,`
(`/etc/apparmor.d/mkfs-fat:20`,
`/etc/apparmor.d/mtools:29`),
and `@{user_img_dirs}` names the XDG pictures folder
(`/etc/apparmor.d/tunables/home.d/apparmor.d:67`).
Neither `local/mkfs-fat` nor `local/mtools` existed before.
The coordinating Claude Code session wrote both with the same rule:

```apparmor
# /etc/apparmor.d/local/mkfs-fat and /etc/apparmor.d/local/mtools
owner @{HOME}/temp/agent/{,**} rwk,
```

It grants the access the profiles already give the pictures folder,
for files the user owns under agent scratch only.
Each file was installed `root:root` with mode `0644`,
parsed with `apparmor_parser --skip-kernel-load`,
and loaded with `apparmor_parser --replace --skip-read-cache --write-cache`;
`/sys/kernel/security/apparmor/profiles` then listed `mkfs-fat (enforce)` and `mtools (enforce)`.
After the load,
`mkfs.vfat -C -F 12` made an image under `~/temp/agent/reactos-report-review-2026-12-19/aa-check/`,
`mcopy` wrote a file into it
and `mdir` listed it,
each with exit status 0.

To reverse it,
delete the two local files and reload both profiles with `apparmor_parser --replace`.

## A nested worktree's HE-AAC fixture is outside the FFmpeg local rule, 2026-12-19T18:26:42-05:00

A Pi run in a worktree nested two `.claude/worktrees` levels below `~` ran
`pants --no-pantsd run //package/music-player/desktop-app:test`.
The worktree names are:

- `pi-pants-task-targets-take-arguments-again`
- `fix-tests-read-run-shell-command-task-targets`
`decode::he_aac_tests::he_aac_plays_seeks_and_measures_through_the_desktop_source` failed in 0.319 s with:

```text
FFmpeg can read the HE-AAC fixture: Decode(Unsupported("core (probe): no suitable format reader found"))
```

The rule under `Read the player's synthetic HE-AAC fixture at 2026-12-17T11:08:52-05:00`
allowed only one `.claude/worktrees` level:

```apparmor
# /etc/apparmor.d/local/ffmpeg
owner @{HOME}/Monochromatic/{,.claude/worktrees/*/}package/music-player/desktop-app/fixture/tone.he-aac.m4a r,
```

The nested worktree path has two `.claude/worktrees` components,
so `ffmpeg` (enforce) denied the fixture read and its audio pipe stayed empty.
The WAV probe then reported the generic `no suitable format reader found` error.
The same failure appears for another fixture file the profile does not name:
`ffmpeg -nostdin -v error -i fixture/tone.flac -f null -` prints `Error opening input: Permission denied`.

A needed line for `/etc/apparmor.d/local/ffmpeg` is:

```apparmor
owner @{HOME}/Monochromatic/.claude/worktrees/**/package/music-player/desktop-app/fixture/tone.he-aac.m4a r,
```

Then reload the profile with `apparmor_parser --replace /etc/apparmor.d/ffmpeg`.
This run did not change the host's AppArmor profile;
the added line and reload are open for the coordinating session.
In a one-level worktree the test passes after the previous rule and with this run's build.
This entry is unapproved and non-final,
written by the Pi run for `music-player-he-aac-desktop-test-passes`,
and only the code reading and test runs in that worktree were checked.

## KeePassXC and Helium reach the native-messaging manifest inside profile-sync-daemon's overlay, loaded 2026-12-20T11:07:18-05:00

The owner sent a screenshot of KeePassXC's `Browser Plugin Failure` dialog,
`Could not save the native messaging script file for chrome.`,
with "Fix this".
profile-sync-daemon now links `~/.config/google-chrome` and `~/.config/chromium` into `/run/user/1000/psd/`,
AppArmor checks the link's target,
and the stock `keepassxc` rules and the earlier `local/helium` manifest rule name only the home path.
Claude Code appended these rules and reloaded both profiles:

```apparmor
# /etc/apparmor.d/local/keepassxc (appended)
owner @{run}/user/@{uid}/psd/*-{chromium,google-chrome{,-beta,-unstable}}/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json rw,
# loaded 2026-12-20T11:11:08-05:00, for a denial the same settings save logged
owner @{user_config_dirs}/autostart/org.keepassxc.KeePassXC.desktop rw,
```

```apparmor
# /etc/apparmor.d/local/helium (appended)
owner @{run}/user/@{uid}/psd/*-google-chrome/NativeMessagingHosts/org.keepassxc.keepassxc_browser.json r,
```

Both profiles stayed in enforce mode.
At the next save of KeePassXC's browser-integration settings,
both psd manifests were rewritten with no denial,
and Helium started `keepassxc-proxy`.
The call chain,
the before and after probes with their negative controls,
and the tradeoffs are in
[the KeePassXC manifest record](apparmor-denies-keepassxc-native-messaging-manifests-that-profile-sync-daemon-moved.md).
To reverse it,
delete the appended lines from both local files and reload both profiles with `apparmor_parser --replace`.

## ssh writes mvm's own Google Cloud `known_hosts`, loaded 2026-12-20T16:06-05:00

`gcloud compute ssh` passes mvm's own host-key file with `-o UserKnownHostsFile`,
and the stock `ssh` profile lets ssh write `known_hosts` only in the account's `.ssh` folder,
so every mvm Google Cloud run printed `Failed to add the host to the list of known hosts`.
Claude Code appended this rule and reloaded the profile with
`apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/ssh` (exit 0;
`ssh -V` still starts):

```apparmor
# /etc/apparmor.d/local/ssh (appended)
owner @{HOME}/.local/share/mvm/gcloud/known_hosts{,.*} rwl,
```

The rule has the same permissions as the profile's own `known_hosts` rule.
No `DENIED` line for that file survives in the audit logs kept,
so the cause is read from the profile's text;
the default run from `main` at 2026-12-20T16:48:42-05:00 never reached ssh's host-key step
(Google Cloud's IAP answered that it could not find the new instance).
It is seen working since 2026-12-20T17:01-05:00:
a default run from the mvm round's branch then wrote mvm's own `known_hosts` and printed
`Permanently added ... to the list of known hosts`,
and the default run from `main` at 17:22 printed the same line and no `Failed to add the host`;
the audit log holds no `DENIED` line for the `ssh` profile.
The call chain and the alternatives ruled out are in
[the mvm known_hosts record](ssh-apparmor-profile-refuses-writing-mvm-gcloud-known-hosts.md).
To reverse it,
delete the appended line and reload the profile with `apparmor_parser --replace`.

## Reading the OpenSnitch AUR revisions on 2026-12-20T19:13:47-05:00

While verifying the [daemon rebuild][opensnitch-cache-rebuild],
Codex ran `git rev-parse HEAD` in the saved AUR recipe and its source trees.
Git returned `fatal: not a git repository (or any parent up to mount point /)`.
The audit log in `/var/log/audit/audit.log` showed `profile="git"` and `denied_mask="r"` for the respective `HEAD` files.

Codex checked a copy with `apparmor_parser --skip-kernel-load --skip-cache`,
saved `/etc/apparmor.d/local/git.before-the-opensnitch-rebuild-2026-12-20`,
and appended this owner-only read permission to `/etc/apparmor.d/local/git`.

```text
# /etc/apparmor.d/local/git
owner @{HOME}/aur/opensnitch-git/{.git,opensnitch,src/opensnitch/.git}/{,**} r,
```

After `sudo apparmor_parser --replace --skip-read-cache /etc/apparmor.d/git`,
the same Git reads returned `11785740` for the recipe and `a1353848` for both source trees.
The bare mirror resolved `v1.8.0^{}` to `b404c4c`.
The recipe on disk and the one from `git show HEAD:PKGBUILD` had the same SHA-256.
Git can read the metadata and objects in those repositories but gains no write permission.
To undo this change,
remove the added rule and reload the profile with the same command.
The rebuild approval covered the daemon.
There was no separate answer about this profile change.

[opensnitch-cache-rebuild]: opensnitch-daemon-memory-grows-with-the-square-of-a-process-chains-depth.md

## Joining PDFs under `~/Plain` on 2026-12-21T20:46:36-05:00

Claude Code added `/etc/apparmor.d/local/pdfunite` and reloaded the profile:

```text
# /etc/apparmor.d/local/pdfunite
owner @{HOME}/Plain/** rw,
owner @{HOME}/temp/agent/** rw,
```

The denial,
cause and tradeoff are in [the `pdfunite` record](apparmor-pdfunite-cannot-read-pdfs-outside-the-xdg-user-folders.md).

## Splitting PDFs under `~/Plain` on 2026-12-21T21:34:59-05:00

Claude Code added `/etc/apparmor.d/local/pdfseparate` and reloaded the profile:

```text
# /etc/apparmor.d/local/pdfseparate
owner @{HOME}/Plain/** r,
owner @{HOME}/temp/agent/** rw,
```

The denial and tradeoff are in
[the `pdfunite` record](apparmor-pdfunite-cannot-read-pdfs-outside-the-xdg-user-folders.md).

## Recording container's `/home/recorder` needs a local `git` rule, proposed 2026-12-22T02:55:04-05:00

The terminal-recording container's invented home is `/home/recorder`,
and a scenario repository under it made `/usr/bin/git --no-optional-locks status --porcelain=v2 --branch --show-stash`
print `fatal: not a git repository (or any parent up to mount point /home)` with exit 128.
A copy of the same binary at `/home/recorder/git` printed `# branch.oid (initial)` and exit 0;
the shell's `/proc/self/attr/current` read `unconfined`.
`/etc/apparmor.d/git:16` attaches the `git` profile to `/usr/bin/git` inside the container,
and its grants at `/etc/apparmor.d/git:56-58` cover only `@{user_projects_dirs}` under the home.

This run could not write `/etc/apparmor.d/local/git` or reload the profile.
The proposed rule,
syntax-checked offline with `apparmor_parser --skip-kernel-load --skip-cache --skip-read-cache --stdout`,
is not loaded:

```apparmor
# /etc/apparmor.d/local/git (proposed, not loaded)
  owner /home/recorder/ rw,
  owner /home/recorder/** rwlk,
```

The denial,
binary-path control,
tradeoffs and the recording that changed around it are in
[the recording-home record](apparmor-git-profile-denies-the-recordings-invented-home.md).

## Reading the Git wrapper's private LFS settings on 2026-12-22T10:57:58-05:00

Claude Code added one rule to `/etc/apparmor.d/local/git` and reloaded the profile:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/.local/state/monochromatic-git-policy-cli/scratch/.tmp@{rand6}/{,**} r,
```

The refusal,
cause and tradeoff are in
[the private LFS settings record](apparmor-git-profile-denies-the-wrappers-private-lfs-settings.md).

## Git in a container's `/checkout`, loaded 2026-12-22T14:23:18-05:00

Claude Code added one rule to `/etc/apparmor.d/local/git` and reloaded the profile:

```text
# /etc/apparmor.d/local/git
owner /checkout{,/**} rwlk -> /checkout{,/**},
```

The refusal,
controls and tradeoff are in
[the container checkout record](apparmor-git-profile-denies-a-container-checkout-in-slash-checkout.md).

## Fixture repositories under the task's Cargo build directory on 2026-12-23T13:50:09-05:00

Pi added three rules to `/etc/apparmor.d/local/git` and reloaded the profile:

```text
# /etc/apparmor.d/local/git
owner /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/** rwlk -> /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/**,
owner /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/**/hooks/* mix,
owner /mnt/encrypted/temp/agent/build-of-a-message-names-a-few-programs-and-counts-the-rest/debug/build/monochromatic-git-policy-cli/test-fixtures/process-[0-9]*/native-unit-[0-9]*-[0-9]*-forward-ladder-ceiling/filters/git-lfs ix,
```

The file before the rules has SHA-256 `225fc54d1b19ada90a147007e255ede705f61e6488c4f810762776bcdf8963ca`
and the file after them has SHA-256 `7620bdbeede649ad2b6775821b849670b06a3dee7c96baed3a43ba4463144e60`.
The refusal,
controls and tradeoff are in
[the build directory fixtures record](apparmor-git-profile-denies-fixture-repositories-under-the-cargo-build-directory.md).
## FFmpeg's programs in the repository, loaded 2026-12-23T15:12:01-05:00

The owner requested "Widen apparmor:
Allow ffmpeg and ffprobe and so on on the repo."
Claude Code added one rule for each of `ffmpeg`,
`ffprobe` and `ffplay` and reloaded the three profiles:

```text
# /etc/apparmor.d/local/ffmpeg, /etc/apparmor.d/local/ffprobe and /etc/apparmor.d/local/ffplay
owner @{HOME}/Monochromatic/{,**} rw,
```

It replaces the read rule for `tone.he-aac.m4a` in `local/ffmpeg`.
`ffmpegthumbnailer` needed nothing.
The refusal,
controls and tradeoff are in [the FFmpeg record](apparmor-ffmpeg-profiles-cannot-use-files-of-the-repository.md).

## Git in a container test user's home and in OdyTTY's temporary folders, loaded 2026-12-23T15:15:39-05:00

The owner requested "Widen apparmor.".
Claude Code added these rules to `/etc/apparmor.d/local/git` and reloaded the profile:

```text
# /etc/apparmor.d/local/git
owner /home/tester{,/**} rwlk -> /home/tester{,/**},
owner @{tmp}/otl-*{,/**} rwlk -> @{tmp}/otl-*{,/**},
owner @{tmp}/odytty-*{,/**} rwlk -> @{tmp}/odytty-*{,/**},
```

The refusal,
controls and tradeoff are in
[the container test home record](apparmor-git-profile-denies-a-container-test-users-home-and-tmp-fixtures.md).

## The holder scan's flag moves to where an update keeps it, loaded 2026-12-23T15:14:58-05:00

The owner requested "And widen apparmor."

The flag `attach_disconnected` that "The holder scan reads other mount namespaces" put into `/etc/apparmor.d/zed`
on 2026-12-17 was gone since 2026-12-18T14:00:10-05:00:
a package update ran `aa-install`,
which writes every profile of `apparmor.d` again
(`/var/log/pacman.log`:
"Installed 709 profiles to /etc/apparmor.d",
"Updated:
zed").
From then on root's holder scan was refused again.
The audit log held 35,608 refusals of `zed` between 13:09 and 15:10 on 2026-12-23,
all with "Failed name lookup - disconnected path",
which also pushed every older entry out of the log.

`aa-install --help` names the place for this:
`flags.d/*.conf`,
"Set per-profile flags",
read from `/usr/share/apparmor/` and then from `/etc/apparmor/`.

```text
# /etc/apparmor/flags.d/zed.conf
zed attach_disconnected

# /etc/apparmor.d/local/zed
/{,**} r,
/dev/tty rw,
```

The scan asks for the attributes of whatever a program holds open,
and AppArmor counts that as a read,
so the rule names every file.
What it costs:
the scripts of the ZFS event daemon may read any file.
They run as root with `sys_admin` and `dac_read_search` already.

After `aa-install --install` and a reload of the profile the log held no refusal of `zed` in the first four minutes,
while worktrees were being added.

An edit of a profile file itself lasts only until the next update,
unless the file is a backup file of its package (`pacman -Qii <package>`),
as the few profiles of the package `apparmor` are.
Every other edit this record names went into `local/` or into a profile no package ships (`gh`),
so `zed` was the only one an update had taken back.

To undo,
remove `/etc/apparmor/flags.d/zed.conf`,
put back `/etc/apparmor.d/local/zed.before-the-owner-s-widening-2026-12-23` as `/etc/apparmor.d/local/zed`,
run `aa-install --install` and reload the profile.

## Four more programs, loaded 2026-12-23T15:12:36-05:00

Under the same request:

```text
# /etc/apparmor.d/local/pgrep
signal send,
capability kill,

# /etc/apparmor.d/local/rg
@{bin}/{gzip,bzip2,xz,lz4,brotli,zstd,uncompress} rix,

# /etc/apparmor.d/local/umount
@{run}/mount/utab r,

# /etc/apparmor.d/local/git
owner /mnt/encrypted/temp/agent{,/**} rwlk -> /mnt/encrypted/temp/agent{,/**},
owner /mnt/encrypted/temp/agent/build-of-*/** mix,
owner @{HOME}/.claude/rm-guard/{,*/} r,
owner @{HOME}/.local/share/monochromatic-dev/toolchain-global/exposure/ r,
```

- `pgrep`:
  [`pkill` in a Debian or Ubuntu container](apparmor-pgrep-profile-lets-pkill-of-a-debian-container-send-only-term.md).
- `rg`:
  `rg --search-zip` starts the program that unpacks a file,
  and 4,085 starts of `gzip` were refused within two hours.
- `umount`:
  it reads the list of a person's own mounts.
- `git`:
  the second drive has the same kind of scratch and build folders as the home,
  and Git was refused making fixture repositories there;
  a run of the tests of `cargo-shadow` lost 100 of 1,575 that way.
  The first two rules replace three that named one build folder.

Checked after the reload:
`git init` in a new `build-of-` folder,
`rg --search-zip` in a packed file,
`pkill -KILL` in an `ubuntu:26.04` container,
and `umount` started without its setuid right (`setpriv --no-new-privs`),
the only way in which it was refused:
under the same profile without the rule the read of `/run/mount/utab` was refused,
with it no longer.
The state of `/etc/apparmor.d` from before the full system policy (2026-11-17) moved from the scratch folder
to `/var/lib/apparmor-profile-backups/before-the-full-system-policy-2026-11-17`,
because a folder of root there failed every clean of `~/temp`.
The former local files stand beside them as `<name>.before-the-owner-s-widening-2026-12-23`;
`pgrep` and `rg` had none.

## Git in the second drive's repository folder, Helix as its editor, and the wrapper's clone results, loaded 2026-12-23T15:48:19-05:00

The owner requested "Widen apparmor."
for a refused clone,
then "Set my git editor to helix if it isn't already.".
Claude Code added these rules,
made `/etc/apparmor.d/local/git_editor`,
and reloaded the profile:

```text
# /etc/apparmor.d/local/git
owner /mnt/encrypted/repository/ rw,
owner /mnt/encrypted/repository/** rwlk -> /mnt/encrypted/repository/**,
owner /mnt/encrypted/repository/**/.git/hooks/* rix,
@{lib}/helix/hx cx -> editor,
@{run}/git-worktree-clone-mount-results/{,*} r,
```

- The folder:
  [the second drive's record](apparmor-git-profile-denies-a-clone-into-the-second-drives-repository-folder.md).
- Helix,
  with the rules of `local/git_editor`:
  [the Helix record](apparmor-git-profile-refuses-helix-as-the-commit-editor.md).
- The clone results:
  root's handler files one result and one list of holders per ZFS worktree clone in `/run/git-worktree-clone-mount-results`
  (`package/git-policy/cli/SPEC.md:10918`),
  and the wrapper reads them.
  Under this profile it was refused opening the folder about twice every half minute.
  After the load the audit log held no refusal of `git` for over a minute.
  The rule only reads,
  and root owns the files.

The file from before is `/etc/apparmor.d/local/git.before-the-second-drives-repository-folder-rule-2026-12-23`.
To undo,
put it back as `/etc/apparmor.d/local/git`,
remove `/etc/apparmor.d/local/git_editor`,
run `git config --global --unset core.editor`,
and reload the profile.

## Git's signing buffer on the second drive, loaded 2026-12-23T15:55:09-05:00

Under the owner's "And widen apparmor.":
agent runs keep their temporary files on the second drive since 2026-12-23,
and `ssh-keygen` could not open what Git gave it to sign there
("Cannot open .../.git_signing_buffer_tmp... for signing:
Permission denied"),
so a run had to move its `TMPDIR` to commit.

```text
# /etc/apparmor.d/local/ssh-keygen
owner /mnt/encrypted/temp/agent/**/.git_signing_buffer_tmp@{rand6}{,.sig} rw,
owner /mnt/encrypted/temp/agent/**/.git_vtag_tmp@{rand6} r,
```

They are the two rules `~/temp/agent` has.
After the reload `ssh-keygen -Y sign` with a throwaway key signed such a file there.
To undo,
put back `/etc/apparmor.d/local/ssh-keygen.before-the-second-drive-2026-12-23`
as `/etc/apparmor.d/local/ssh-keygen` and reload the profile.

## `inxi` reads the system's name and starts its helper programs, loaded 2026-12-23T17:11:26-05:00

`inxi --full` was refused `/etc/os-release`,
device folders and the programs it asks for versions,
and so printed errors and an incomplete report.
Under the owner's standing "Always widen apparmor."
Claude Code added `/etc/apparmor.d/local/inxi`,
which did not exist before,
and reloaded the profile.
The same command then ran without an error or a new refusal.
The rules,
their tradeoff and how to undo them:
[the inxi record](apparmor-inxi-cannot-read-os-release-or-start-its-helper-programs.md).

## `systemd-run` starts programs on the second drive, and `sfdisk` reads images in agent scratch, loaded 2026-12-23T18:21:35-05:00

Under the owner's "And widen apparmor.".
Builds of agent runs stand on the second drive since 2026-12-23,
and `systemd-run --user --scope` could not start a test program from there
("Failed to execute:
Permission denied").
The log held 61 such refusals for one test program and more for the stand-ins it writes.
In a mount namespace of its own (`unshare --mount`) `systemd-run` could not map its own program either
("cannot apply additional memory protection after relocation").

```text
# /etc/apparmor.d/local/systemd-run
owner /mnt/encrypted/** pux,
/att/systemd-run/{,usr/}bin/systemd-run mr,
# /etc/apparmor.d/local/sfdisk (new)
owner @{HOME}/temp/agent/** rwk,
owner /mnt/encrypted/temp/agent/** rwk,
```

The first rule is the one the home folder has.
After the reload a scope started a program from the second drive,
`unshare --user --map-root-user --mount systemd-run --version` answered,
and `sfdisk` wrote and listed a partition table in an image under `~/temp/agent`.
To undo,
put back `/etc/apparmor.d/local/systemd-run.before-the-second-drive-2026-12-23`
as `/etc/apparmor.d/local/systemd-run`,
remove `/etc/apparmor.d/local/sfdisk`,
and reload both profiles.

`curl` was refused `~/.ssh/known_hosts` 645 times between 16:00 and 18:20 of that day.
Nothing was changed for it:
its profile denies the SSH folder by a rule (`abstractions/private-files-strict`),
which no local rule can allow,
and the downloads worked.

## FFmpeg fontconfig and system fonts, loaded 2026-12-23T19:34:00-05:00

`ffmpeg` with `drawtext` exited 254 (`Unable to open /etc/fonts/fonts.conf`,
`Cannot find a valid font for the family Sans`),
even when an explicit `fontfile=` path was supplied.
`/var/log/audit/audit.log` logged `profile="ffmpeg"` read denials for `/etc/fonts/fonts.conf`,
`/etc/fonts/conf.d/`,
`~/.config/fontconfig/fonts.conf`,
`/usr/share/fonts/`,
`/var/cache/fontconfig/`,
and `~/.cache/fontconfig/`.
Under the owner's "Widen my apparmor as you go.",
two abstractions were appended to `/etc/apparmor.d/local/ffmpeg` and the profile was reloaded:

```text
# /etc/apparmor.d/local/ffmpeg
include <abstractions/fonts-strict>
include <abstractions/fontconfig-cache-read>
```

After `sudo apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/ffmpeg`,
`ffmpeg` rendered text via `drawtext` with exit 0 and zero new `ffmpeg` denials in `/var/log/audit/audit.log`.
The refusal,
controls,
tradeoff,
and undo steps are in [the FFmpeg fonts record](apparmor-ffmpeg-cannot-read-fonts.md).

## `ffprobe` reads agent scratch media, loaded 2026-12-23T20:05:42-05:00

`ffprobe` failed with `Permission denied` when inspecting generated media segments under `~/temp/agent/`
(`/var/log/audit/audit.log`:
`profile="ffprobe"`,
`operation="open"`,
`requested_mask="r"`,
`denied_mask="r"`),
even though `/etc/apparmor.d/local/ffmpeg` already allowed `owner @{HOME}/temp/agent/{,**} rw,`.
Under the owner's "Widen my apparmor as you go.",
read access was appended to `/etc/apparmor.d/local/ffprobe` and the profile was reloaded:

```text
# /etc/apparmor.d/local/ffprobe
owner @{HOME}/temp/agent/{,**} r,
```

After reloading `/etc/apparmor.d/ffprobe`,
`ffprobe` probed five MKV segments under `~/temp/agent/` with exit 0 and zero new denials.
The refusal,
controls,
tradeoff,
and undo steps are in [the `ffprobe` scratch record](apparmor-ffprobe-cannot-read-agent-scratch.md).

## `pacman-key` makes a keyring inside a container, loaded 2026-12-23T20:48:16-05:00

The profiles `pacman-key` and `gpg-agent` attach by path,
so they also hold the programs of a rootless Podman container.
There `pacman-key --init` ended with status 1.
`/var/log/audit/audit.log` showed the refusals one after another,
each only once the one before it was gone:
`mkdir` ("line 225: /usr/sbin/mkdir:
Permission denied"),
then `gpg-agent`,
`/etc/passwd`,
`/etc/nsswitch.conf` and `/proc/<pid>/fd/` under the profile `pacman-key`,
because `gpg` keeps that profile in the container instead of its own part,
and last `mknod` of `private-keys-v1.d/<name>.key.tmp` under the profile `gpg-agent`.
Under the owner's "And widen apparmor."
of 2026-12-23 these lines were appended and both profiles reloaded:

```text
# /etc/apparmor.d/local/pacman-key
@{bin}/mkdir rix,
include <abstractions/nameservice-strict>
network unix stream,
@{bin}/{gpg-agent,gpgconf,gpgsm,dirmngr,rm} rix,
@{lib}/gnupg/** rix,
owner @{PROC}/@{pid}/fd/ r,
owner @{PROC}/@{pid}/task/@{tid}/{comm,stat} rw,

# /etc/apparmor.d/local/gpg-agent
owner /etc/pacman.d/gnupg/ rw,
owner /etc/pacman.d/gnupg/** rwlk,
```

Afterwards `pacman-key --init` and `pacman-key --populate archlinux cachyos` ended with status 0 in a container three times,
with no refusal in the audit log,
and `pacman` installed a package with the new keyring.

- What it opens:
  `gpg-agent` run by the owner of `/etc/pacman.d/gnupg` may write everything in that folder,
  on the host too,
  where root owns it.
- To undo it:
  put back `pacman-key.before-containers-2026-12-23` and `gpg-agent.before-containers-2026-12-23`,
  both in `/etc/apparmor.d/local/`,
  and reload both profiles.

## `ssh-keygen` makes a test's key in agent scratch on the second drive, loaded 2026-12-23T21:20:42-05:00

A test of the Git wrapper that signs a commit failed with "Saving key … failed:
Permission denied" (`/var/log/audit/audit.log`:
`profile="ssh-keygen"`,
`operation="mknod"`,
a `signing-key` in a build folder under `/mnt/encrypted/temp/agent/`).
The same folder tree under `~/temp/agent/` and `~/.cargo/build/` was allowed already.
Under the owner's "And widen apparmor."
of 2026-12-23 one line was appended and the profile reloaded:

```text
# /etc/apparmor.d/local/ssh-keygen
owner /mnt/encrypted/temp/agent/** rwl,
```

Afterwards `ssh-keygen` made a key there with status 0.

- What it opens:
  `ssh-keygen` run by this account may write everything of this account in the agents' scratch folder on that drive.
- To undo it:
  put back `/etc/apparmor.d/local/ssh-keygen.before-the-second-drives-scratch-2026-12-23` and reload the profile.

## `git` in the container that tests the wrapper beside the newest Git, loaded 2026-12-24T00:04:56-05:00

A container started by hand ran the tests of the Git wrapper with Git 2.98
and kept their fixtures in `/fixture`.
Every one of its tests failed within two seconds with "Permission denied" from `git init`
(`/var/log/audit/audit.log`:
`profile="git"`,
`operation="mkdir"`,
a `.git` below `/fixture/process-<n>/`,
9 records).
The container's `/usr/bin/git` runs under the profile of this machine's `git`,
which knew `/work` and `/checkout` and not this folder.
Under the owner's "And widen apparmor."
of 2026-12-23 these lines were appended and the profile reloaded:

```text
# /etc/apparmor.d/local/git
owner /fixture{,/**} rwlk -> /fixture{,/**},
owner /fixture/** mix,
```

Afterwards the same 12 tests passed in the same container.

- What it opens:
  Git may write below `/fixture` and start the hooks and filters that stand there.
  No such folder exists on this machine,
  so the rules reach only containers that have one.
- To undo it:
  put back `/etc/apparmor.d/local/git.before-the-fixture-folder-2026-12-24` and reload the profile.

## The ssh terminal tests built on the second drive, loaded 2026-12-24T06:17:01-05:00

The four `ssh_terminal` tests of the Git wrapper start an `sshd` of their own from a fixture inside the build folder.
Built under `/mnt/encrypted/temp/agent/build-of-<name>/`,
all four failed.
`/var/log/audit/audit.log` held one record for each of them in one run:
`profile="sshd"`,
`operation="open"`,
the fixture's `ssh/sshd_config`,
`requested_mask="r"`.
The profiles knew such fixtures under `~/.cargo/build` and `/work` only.
With the first rules loaded three tests passed,
and the fourth was denied under `profile="ssh"`:
`client_key`,
`client_key.pub` and the making of `known_hosts`.

Under the owner's "And widen apparmor."
of 2026-12-23 these lines were appended and the profiles reloaded,
the last file at 06:17:14:

```text
# /etc/apparmor.d/local/sshd
owner /mnt/encrypted/temp/agent/build-of-*/** rwlk,
# /etc/apparmor.d/local/sshd-session
owner /mnt/encrypted/temp/agent/build-of-*/** r,
# /etc/apparmor.d/local/git_ssh
owner /mnt/encrypted/temp/agent/build-of-*/** rwk,
owner /mnt/encrypted/temp/agent/build-of-*/**/test-fixtures/**/relay rix,
# /etc/apparmor.d/local/ssh
owner /mnt/encrypted/temp/agent/build-of-*/** rwk,
```

The lines for `sshd` and `ssh` answer measured denials.
Those for `sshd-session` and `git_ssh` repeat the rules these files have for `~/.cargo/build`;
no denial of them was seen here.
Afterwards all four tests passed.

- What it opens:
  `sshd` and `ssh` run by this account may read and write this account's files in the agents' build folders on that drive,
  and `ssh` under Git may start a program named `relay` in a fixture there.
- To undo it:
  put back the four `/etc/apparmor.d/local/<file>.before-the-second-drives-builds-2026-12-24` files
  and reload `sshd`,
  `sshd-session`,
  `git` and `ssh`.

## Scripts a test hands to `git`, repositories in `/tmp` and the switch for block cloning, loaded 2026-12-24T09:30:12-05:00

A writer that recreated a defect of Git met two refusals on 2026-12-24:
`/bin/sh: bad interpreter: Permission denied` for a `--receive-pack` program written as a script in agent scratch,
and `cannot mkdir destination.git: Permission denied` for `git init` under the `/tmp` of a container.
`/var/log/audit/audit.log.1` held the records under `profile="git"`:
`operation="exec"` with `requested_mask="x"` for the script,
and `operation="mkdir"` with `requested_mask="c"` for the folders.
`audit.log` itself had been rotated at 09:14 and showed neither:
a search for an earlier refusal reads the numbered files as well.
`audit.log` had a third one,
the wrapper's read of `/sys/module/zfs/parameters/zfs_bclone_enabled` at 09:14:51.

Under the owner's "And widen apparmor."
of 2026-12-23 these lines were appended and the profile reloaded:

```text
# /etc/apparmor.d/local/git
owner @{HOME}/temp/agent/** mix,
owner /tmp/** rwlk -> /tmp/**,
/sys/module/zfs/parameters/zfs_bclone_enabled r,
```

Afterwards a push with such a script ended with 0,
`git init` in a new folder of `/tmp` did too,
and no new denial of `git` was logged.

- What it opens:
  `git` run by this account may start this account's files in agent scratch,
  which then run under the same profile,
  and may read and write this account's files in `/tmp`.
- To undo it:
  put back `/etc/apparmor.d/local/git.before-scripts-in-scratch-2026-12-24` and reload `git`.

## One kept SSH connection of `mvm` to a Google machine, loaded 2026-12-24T14:00:02-05:00

A call of `mvm` to a machine at Google took 12 to 16 seconds,
most of it for a new connection each time.
The change that keeps one connection open for later calls uses OpenSSH's `ControlMaster`,
whose socket stands in `mvm-gcloud-ssh` of the session's runtime directory,
a folder only the account may enter.
Its first real call at 13:59 printed
`unix_listener: cannot bind to path /run/user/1000/mvm-gcloud-ssh/<name>.<random>: Permission denied`,
and `/var/log/audit/audit.log` held the record:
`profile="ssh"`,
`operation="mknod"`,
`requested_mask="c"`.
`ssh` makes the socket under a random name and then links it to its own.

Under the owner's "Always widen apparmor."
of 2026-11-25 these lines were appended and the profile reloaded:

```text
# /etc/apparmor.d/local/ssh
owner @{run}/user/@{uid}/mvm-gcloud-ssh/ rw,
owner @{run}/user/@{uid}/mvm-gcloud-ssh/* rwl -> @{run}/user/@{uid}/mvm-gcloud-ssh/*,
```

- What it opens:
  `ssh` run by this account may make,
  link and remove files in that one folder.
- To undo it:
  put back `/etc/apparmor.d/local/ssh.before-mvms-kept-connection-2026-12-24` and reload the profile.

## Perl for `git send-email`, loaded 2026-12-24T17:01:50-05:00

`git send-email` ended before its first line,
because the `git` profile kept it from reading Perl's modules
([symptom, record and trial](apparmor-git-profile-stops-git-send-email-before-perl-loads.md)).
Under the owner's "Always widen apparmor."
of 2026-11-25 this line was appended to `/etc/apparmor.d/local/git` and the profile reloaded:

```text
# /etc/apparmor.d/local/git
include <abstractions/perl>
```

- What it opens:
  programs under the `git` profile may read Perl's modules and start `perl` under the same profile.
- To undo it:
  put back `/etc/apparmor.d/local/git.before-send-email-2026-12-24` and reload `git`.

## `systemd-tmpfiles` may lock the scratch tree of the second drive, loaded 2026-12-24T18:50:52-05:00

The new rule `~/.config/user-tmpfiles.d/scratch-on-the-second-drive.conf` ages `/mnt/encrypted/temp`
as `temp.conf` ages `~/temp`.
Its first real run ended after a second with status 0 and had removed only the loose entries at the top.
`SYSTEMD_LOG_LEVEL=debug` printed for each folder "Couldn't acquire exclusive BSD lock on directory,
skipping:
Permission denied",
and `/var/log/audit/audit.log` held the records
(`profile="systemd-tmpfiles"`,
`operation="file_lock"`,
`requested_mask="k"`).
A dry run takes no lock,
so it had named ten million entries just before.

Under the owner's "Always widen apparmor."
of 2026-11-25 this line was appended and the profile reloaded:

```text
# /etc/apparmor.d/local/systemd-tmpfiles
/mnt/encrypted/temp/{,**} rwk,
```

- What it opens:
  `systemd-tmpfiles` may read,
  remove and lock below that one folder.
- To undo it:
  put back `/etc/apparmor.d/local/systemd-tmpfiles.before-the-second-drive-2026-12-24` and reload the profile.

## `gh` may use the agent scratch folder of the second drive, loaded 2026-12-24T20:11:50-05:00

`gh release download` into a folder below `/mnt/encrypted/temp/agent` ended with "permission denied";
`/var/log/audit/audit.log` held the record
(`profile="gh"`,
`operation="open"`,
`requested_mask="r"`).
The profile had the same rights in `~/temp/agent` since 2026-11-26.

Under the owner's "Always widen apparmor."
of 2026-11-25 this line was appended and the profile reloaded;
the same download then worked:

```text
# /etc/apparmor.d/local/gh
owner /mnt/encrypted/temp/agent/{,**} rw,
```

- What it opens:
  GitHub CLI may read and write the account's own files below that one folder.
- To undo it:
  put back `/etc/apparmor.d/local/gh.before-the-second-drive-2026-12-24` and reload the profile.

## `ssh-keygen` may write the key Beam's command makes, loaded 2026-12-25T02:26:38-05:00

`beam vm new` ended with `Saving key "~/.beam/ssh/tmp…/identity" failed: Permission denied`
and "Unable to prepare VM SSH identity",
although the folder belongs to the account.
The profile of `ssh-keygen` grants `~/.ssh` and the folders its local file names,
and `~/.beam/ssh` was none of them.
`/var/log/audit/audit.log` held no record of it when it was read a few minutes later,
so the cause rests on the profile's text and on the same command working right after the change.

Under the owner's "Always widen apparmor."
of 2026-11-25 this line was appended and the profile reloaded:

```text
# /etc/apparmor.d/local/ssh-keygen
owner @{HOME}/.beam/ssh/{,**} rwl,
```

- What it opens:
  `ssh-keygen` may make,
  replace and link the account's own files below that one folder.
- To undo it:
  put back `/etc/apparmor.d/local/ssh-keygen.before-beams-own-key-2026-12-25` and reload the profile.

## `ssh-keygen` and `ssh` may use `mvm`'s Amazon key and the agents' throwaway keys, loaded 2026-12-25T04:13:17-05:00

The first real `mvm --backend aws create` ended with "Saving key failed:
Permission denied" for `~/.local/share/mvm/aws/id_ed25519`.
`/var/log/audit/audit.log` held the record
(`profile="ssh-keygen"`,
`operation="mknod"`,
`requested_mask="c"`);
the journal showed none.
The local files named the key folders of the `ovh` and `gcloud` backends,
not this one.

The same log held 12 refusals of `ssh` from the preceding quarter of an hour:
an agent that tries a virtual machine on another computer had made a throwaway key in its scratch below `~/temp/agent`,
and `ssh` might not read it
(`operation="open"`,
`requested_mask="r"`).
Two other agents had met the same wall that night and gone around it,
one by keeping such a key in `~/.ssh` for a while.

Under the owner's "Always widen apparmor."
of 2026-11-25 these lines were appended and both profiles reloaded;
a key was then made and read in the scratch without a refusal:

```text
# /etc/apparmor.d/local/ssh-keygen
owner @{HOME}/.local/share/mvm/aws/ rw,
owner @{HOME}/.local/share/mvm/aws/* rw,
owner @{HOME}/temp/agent/** rwl,

# /etc/apparmor.d/local/ssh
owner @{HOME}/.local/share/mvm/aws/{,*} r,
owner @{HOME}/.local/share/mvm/aws/known_hosts{,.*} rwl,
owner @{HOME}/temp/agent/** rwkl,
```

- What it opens:
  both programs may use the account's own files in the agents' scratch,
  and `mvm`'s key folder for Amazon.
- To undo it:
  put back `/etc/apparmor.d/local/ssh.before-the-amazon-key-2026-12-25`
  and `/etc/apparmor.d/local/ssh-keygen.before-the-amazon-key-2026-12-25`,
  and reload both profiles.

## `ssh-keygen` and `ssh` may use `mvm`'s Hetzner key, loaded 2026-12-25T06:34:59-05:00

The first real `mvm --backend hetzner run` on this computer ended with "Saving key failed:
Permission denied" for `~/.local/share/mvm/hetzner/id_ed25519`,
before any server was rented.
`/var/log/audit/audit.log` held the record
(`profile="ssh-keygen"`,
`operation="mknod"`,
`requested_mask="c"`).
The twentieth batch had left this folder out,
because no run had met the denial.

Under the owner's "Always widen apparmor."
of 2026-11-25 these lines were appended and both profiles reloaded;
the next run made its key,
reached the server and removed it:

```text
# /etc/apparmor.d/local/ssh-keygen
owner @{HOME}/.local/share/mvm/hetzner/ rw,
owner @{HOME}/.local/share/mvm/hetzner/* rw,

# /etc/apparmor.d/local/ssh
owner @{HOME}/.local/share/mvm/hetzner/{,*} r,
```

- What it opens:
  `ssh-keygen` may write and `ssh` may read the account's own files in that one folder.
  `ssh` needs no write there,
  because the backend keeps no host keys (`UserKnownHostsFile=/dev/null`).
- To undo it:
  put back `/etc/apparmor.d/local/ssh.before-the-hetzner-key-2026-12-25`
  and `/etc/apparmor.d/local/ssh-keygen.before-the-hetzner-key-2026-12-25`,
  and reload both profiles.

## Helium may read the udev record of HID devices, loaded 2026-12-25T17:28:48-05:00

The owner could not add a passkey:
Helium said to touch the key,
and the key never got a request.
`/var/log/audit/audit.log` held a denied read of `/run/udev/data/+hid:0003:20A0:42B1.0011` under `profile="helium"`
from the moment the key was plugged in.

This line was appended and the profile reloaded,
under the owner's "Always widen apparmor."
of 2026-11-25:

```text
# /etc/apparmor.d/local/helium
@{run}/udev/data/+hid:* r,
```

- What it opens:
  Helium may read the udev record of every HID device.
- To undo it:
  delete the line and its comment and reload the profile.

The tests and the search are in [the security-key record](apparmor-stops-helium-from-finding-a-security-key.md).

## `git` may use Homebrew's folder and `/var/tmp`, loaded 2026-12-26T05:33:15-05:00

Homebrew's installer ended with "Permission denied" when `git init` made `/home/linuxbrew/.linuxbrew/Homebrew/.git`,
in a folder the account owned.
The audit log was not read;
the same installer passed after these lines were appended and the profile reloaded,
under the owner's "Always widen apparmor."
of 2026-11-25:

```text
# /etc/apparmor.d/local/git
owner /home/linuxbrew/.linuxbrew{,/**} rwlk -> /home/linuxbrew/.linuxbrew{,/**},
owner /var/tmp/** rwlk -> /var/tmp/**,
```

- What it opens:
  Git may read,
  write,
  lock and link the account's own files in both folders.
  Homebrew builds from source in `/var/tmp`;
  no refusal there was met.
- To undo it:
  put back `/etc/apparmor.d/local/git.before-homebrew-2026-12-26` and reload the profile.

The diagnosis is in
[the Homebrew record](aur-brew-git-patch-of-2019-fails-and-the-git-profile-refuses-homebrews-folder.md).

## `ssh` and `ssh-keygen` may use `mvm`'s folders for the owner's own computers, loaded 2026-12-26T17:57:39-05:00

`mvm` makes machines on the owner's Windows computer and Mac.
It keeps one SSH connection to each open and gives `ssh` a log file of its own,
and it makes a key for every machine there;
both profiles refused that.
The owner chose "Yes,
add the rules (Recommended)" in the question tool on 2026-12-26,
under the "Always widen apparmor."
of 2026-11-25:

```text
# /etc/apparmor.d/local/ssh
owner @{run}/user/@{uid}/mvm-host-ssh/ rw,
owner @{run}/user/@{uid}/mvm-host-ssh/* rwkl -> @{run}/user/@{uid}/mvm-host-ssh/*,
owner @{HOME}/.local/share/mvm/{utm,hyper-v,windows-sandbox}/{,**} rk,

# /etc/apparmor.d/local/ssh-keygen
owner @{HOME}/.local/share/mvm/{utm,hyper-v,windows-sandbox}/ rw,
owner @{HOME}/.local/share/mvm/{utm,hyper-v,windows-sandbox}/** rw,
```

- What it opens:
  `ssh` may write `mvm`'s connection files and read the keys of these machines,
  and `ssh-keygen` may write those keys,
  only in `mvm`'s own folders.
- What was seen after it:
  `mvm --backend utm list` and `mvm --backend hyper-v list` answered from a shell with its ordinary runtime folder
  (1.2 s and 2.3 s).
- To undo it:
  put back `/etc/apparmor.d/local/ssh.before-mvms-host-computers-2026-12-26`
  and `/etc/apparmor.d/local/ssh-keygen.before-mvms-host-computers-2026-12-26`,
  and reload both profiles.

Diagnosis:
[the record of the two profiles](apparmor-ssh-refuses-mvms-host-connection-log-and-utm-keys.md).

## The Git wrapper's root helper may mount origin snapshots, loaded 2026-12-26T19:44:09-05:00

Since `0.6.1-alpha.148` the root helper of `git-policy-cli` mounts a frozen copy of the main checkout for every new worktree.
The profile `zed` refused it the folder for that 36 times,
and every new worktree became a plain checkout.
The owner chose "Add the rules now (Recommended)" in the question tool on 2026-12-26,
under the "Always widen apparmor."
of 2026-11-25:

```text
# /etc/apparmor.d/local/zed (repository copy: package/git-policy/cli/doc/apparmor-zed-local-rules)
@{run}/git-worktree-clone-mount-sweeps/origin-snapshots/{,**} rwlk,
@{run}/git-worktree-origin-snapshot-mount-results/{,**} rwlk,
mount -> @{run}/git-worktree-clone-mount-sweeps/origin-snapshots/**,
umount @{run}/git-worktree-clone-mount-sweeps/origin-snapshots/**,
capability chown,
capability fowner,
capability fsetid,
```

- What it opens:
  the helper,
  which already runs as root,
  may write in both folders,
  mount and unmount below the first,
  and set owner and mode of files.
- What was seen after it:
  the next `git worktree add` was a ZFS clone again,
  and the audit log held no new refusal of the profile.
- To undo it:
  put back `/etc/apparmor.d/local/zed.before-the-origin-snapshots-2026-12-26` and reload the profile.

Diagnosis:
[the record of the plain checkouts](git-worktree-add-makes-a-plain-checkout-because-apparmor-stops-the-root-helper.md).

## `git` may read the descriptor facts of the account's own processes, loaded 2026-12-28T03:19:31-05:00

`gh` starts the Git wrapper under the profile `git`,
and the wrapper reads `/proc/<pid>/fdinfo` to learn which mount a worktree stands on.
The profile refused that read,
so every `gh` command in a ZFS worktree failed.
The owner's standing word is "Always widen apparmor.";
the owner allowed this change and touched the key for it.

```text
# /etc/apparmor.d/local/git
owner @{PROC}/@{pid}/fdinfo/{,*} r,
```

- What it opens:
  a confined Git may read the `fdinfo` files of processes of the same account.
- What was seen after it:
  `gh repo view` in a ZFS worktree exited 0.
- To undo it:
  put back `/etc/apparmor.d/local/git.before-fdinfo-2026-12-28` and reload the profile.

Diagnosis:
[the record of the failing `gh`](apparmor-git-profile-denies-fdinfo-so-gh-fails-in-a-zfs-worktree.md).

## System ADB may read the account's agent scratch folder, loaded 2026-12-31T07:19:16-05:00

The owner asked "Make the system adb be able to too."
Codex confirmed the [denial and transfers](adb-of-the-system-cannot-open-an-app-file-outside-downloads.md).
The owner has not reviewed this record.

```text
# /etc/apparmor.d/local/adb
# Read audio benchmark binaries and APKs from the user-owned agent scratch area.
owner @{HOME}/temp/agent/{,**} r,
```

- The rule adds read access to same-owner files and directories under `~/temp/agent`.
  It adds no write access.
- Codex loaded the profile with
  `sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/adb`.
  The profile stayed in enforce mode and the system `adb` read and transferred the benchmark.
- To undo this change,
  remove only this rule and its comment from the local override and repeat the reload command.

## `git` may clone and update `pi` extensions under `~/.pi/agent/git`, loaded 2027-01-01T19:51:01-05:00

The owner asked "Widen my apparmor rule(s)."
after `pi update --extensions` failed on
`git:github.com/Kilo-Org/kilo-pi-provider@v2026.12.0` with
`fatal: could not create work tree dir '/home/user/.pi/agent/git/github.com/Kilo-Org/kilo-pi-provider': Permission denied`.
The owner backed up `/etc/apparmor.d/local/git` to `/etc/apparmor.d/local/git.before-pi-agent-git-2027-01-01`,
appended the rule,
and reloaded `/etc/apparmor.d/git` with
`sudo apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/git`
(an earlier paste wrapped the comment onto a new line,
causing `Lexer found unexpected character: '~'`,
and was replaced from the backup).

```text
# /etc/apparmor.d/local/git
owner @{HOME}/.pi/agent/git{,/**} rwlk -> @{HOME}/.pi/agent/git{,/**},
```

- What it opens:
  confined `git` may read,
  write,
  lock,
  and hard-link owner-owned entries under `~/.pi/agent/git`.
  Third-party package hooks stay without an executable grant,
  and `~/.pi/agent/tmp/extensions` (temporary `pi` installs) stays ungranted.
- What was seen after it:
  `/usr/bin/git init /home/user/.pi/agent/git/probe-git-init-test` exited 0
  (`Initialized empty Git repository in /home/user/.pi/agent/git/probe-git-init-test/.git/`).
  The probe directory was removed.
  `pi update --extensions` has not been re-run in this session.
- To undo it:
  restore `/etc/apparmor.d/local/git.before-pi-agent-git-2027-01-01` and reload `/etc/apparmor.d/git`.

Diagnosis:
[the `pi` extension clone record](apparmor-git-profile-denies-pi-extension-git-clones.md).
