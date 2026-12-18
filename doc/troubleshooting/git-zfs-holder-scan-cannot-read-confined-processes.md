# Git wrapper 0.6.1-alpha.110 cannot name a confined ZFS holder and its scan fills the audit log

Status:
unapproved and non-final.
The owner declares completion.
Evidence dates are 2026-12-17 and 2026-12-18.
This record changes no host AppArmor profile,
firewall,
ZFS dataset,
service or account.

## Symptom

A ZFS worktree removal's holder scan runs under the workstation's `zed` profile.
With that profile's local file allowing only `ptrace (read) peer=unconfined,`
and only root-owned `/proc` file reads,
each scan met a refusal for every confined process and filled the audit log.
The before and after counts,
the profile lines and their undo copies are in
[the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md)
under "The holder scan reads confined processes too"
and "The wrapper names a holder by its program and start time".
That record measures 2576 `ptrace` refusals of `zed` among 12349 audit-log
lines before the widening,
and 82 `/proc` path refusals from 18:42 before
the `/proc` file rule was added.

A confined program holding a throwaway worktree was not named.
On 2026-12-17 at 19:37,
with `ffmpeg` running under its own enforced AppArmor profile and its working
folder in a throwaway worktree,
`git worktree remove` cancelled itself after two seconds with:

```text
# issue #7006 comment, 2026-12-17T19:37:38-05:00
the clone's unmount was blocked by a holder in another session
```

It named nobody.
With the same host profile and wrapper `0.6.1-alpha.112`,
the removal on 2026-12-17 at 23:01 cancelled itself and named the confined
process:

```text
# issue #7006 comment, 2026-12-17T23:01-05:00 (values in angle brackets are the comment's placeholders)
namespace mnt:[...] holds it at <the worktree> (mount 641, ...): process <pid> (ffmpeg), which has run since 2026-12-18T04:01:34.991Z
```

It also named the copies Steam's `pv-adverb` held in its own namespace.
The AppArmor profile changes and their measured audit-log results are in the
tuning record's sections named in the first paragraph.
The host's `git` profile also refused a confined process's `/proc/<pid>/comm`
and `/proc/uptime`,
so a holder could read `program unknown` or
`start time unknown`;
that measurement and the added reads are in the same
tuning record under "The wrapper names a holder by its program and start time".

## Root cause

The failure has two separate halves:
the confined host profile cannot read confined processes,
and the wrapper's busy-unmount rollback did not name a process holding the
clone through a path in the handler's own mount namespace.

### The profile refused the scan's process reads

The root handler's all-namespace holder scan reads `/proc` and changes nothing:

```rust
// package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/scanning_for_holders_and_reading_the_answer_back/holder_scan.rs:17-19
//!  The scan never unmounts,
//!  mounts or records anything:
//!  it reads `/proc` and answers a value,
```

The scan reads each thread's namespace link and root,
and the path-holder pass
reads a process's working directory,
root,
program,
descriptors,
mappings and threads' working directories:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_path_holders_the_commands_namespace_has.rs:14-21
//!  The design names seven reads:
//!  a working directory,
//!  a root,
//!  an open file,
//!  the program it runs,
//!  a mapped file,
//!  a thread's own working directory,
//!  and a bound socket
```

Under the `zed` profile those reads of confined processes were refused,
one audit event per refused process per scan.
The exact local-file rule before the change (`ptrace (read) peer=unconfined,`),
the missing `fd` and `maps` access for other accounts' processes,
the two measured refusal counts and the widened lines are recorded in
[the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md).
The owner's standing rule quoted there is "Always widen apparmor."

The wrapper's own `git` profile had a related read refusal.
Its holder line reads another process's program from `/proc/<pid>/comm` or
`/proc/<pid>/stat`,
and its start time from `/proc/uptime` or `/proc/stat`.
The tuning record records `aa-exec` measuring the `git` profile refusing
`/proc/<pid>/comm` and `/proc/uptime`;
the local file now allows the stat
records and boot time as well as the comm files.

### The busy-unmount rollback had no holder list

A process in the handler's own mount namespace holds the clone through a path,
not through a copy of the clone's mount in another namespace.
The unmount answers `EBUSY`,
and the handler moves the clone back:

```rust
// package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/unmount_turn.rs:209-224
    match request.calls.unmount_at_slot(&parent, request.slot) {
        Ok(()) => {}
        Err(refusal) if refusal.errno == libc::EBUSY => {
            if let Some(preflight) = request.preflight {
                let at: TheSlotTheBindIsAbout<'_> = the_slot_the_bind_is_about(request);
                preflight.after_a_busy_unmount(&at);
            }
            return UnmountOutcome::Reattached {
                mount_id: request.expected.mount_id,
                slot: request.expected.canonical_slot.clone(),
                bind_gone: true,
                device: request.expected.device,
                inode: request.expected.inode,
                cause: ReattachCause::Busy,
            };
        }
```

The commit that fixed this (`168ba76012c`,
2026-12-17) records the three
gaps before the fix:
the handler filed no scan listing the path holders of its own mount namespace,
the wrapper read the scan only for the preflight refusal and not for a
rollback step,
and the cancellation received an empty holder list.
The issue's 19:37 observation is that state:
with `ffmpeg` under its own profile,
the removal cancelled with
"a holder in another session" and named no process.

The current main source fixes each gap.
After `EBUSY` the handler files a fresh scan and adds every process of its
namespace whose working directory,
root,
program,
open file,
mapping or thread working directory is under the clone:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holders_after_a_busy_unmount.rs:65-94
    fn after_a_busy_unmount(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) {
        let scan: HolderScan = match self.file_the_scan_for_the_request(at) {
            Ok(scan) => scan,
            Err(said) => {
                warn(
                    TAG,
                    format!("the holder scan after a busy unmount could not be filed: {said}")
                        .as_str(),
                );
                return;
            }
        };
        let named: HolderScan = scan_with_the_handlers_own_holders(&scan, self.proc_root.as_path());
        if named == scan {
            return;
        }
        if let Err(error) = self.scan_file.publish_the_scan_file(&named) {
            warn(
                TAG,
                format!(
                    "the holder scan naming the handler's own namespace could not be filed: {}",
                    the_scan_file_refusal_words(&error)
                )
                .as_str(),
            );
        }
    }
```

The rollback step now reads the scan filed for the failed unmount's nonce,
and the report adds both other namespaces' holders and own-namespace path
holders:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/unmount_request.rs:466-479
    return match verify_the_answer(answer, expected) {
        Err(RemovalStop::UnmountFailed {
            step,
            ..
        }) if step == RefusalWord::HolderHeld.word() || is_the_handlers_rollback(step.as_str()) => {
            let said =
                the_root_scan_for_the_receipt(files, expected.clone_guid, &expected.nonce, source);
            Err(RemovalStop::UnmountFailed {
                step,
                said,
            })
        }
        other => other,
    };
```

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/fresh_holder_scan.rs:322-335
    let mut lines = Vec::new();
    add_other_namespaces(&mut lines, &scan, Path::new(PROC_ROOT));
    add_own_namespace_path_holders(&mut lines, &scan, Path::new(PROC_ROOT));
    if lines.is_empty() {
        return Ok(None);
    }
    let report = format!(
        "At {} the root scan of `{}` reported the following holders of the clone. {} namespace read(s) were incomplete.\n{}\nEach holder names the process, with its program and the time it started. A process number can be reused after the process ends, so check what still holds the clone before stopping a job.",
        scan.time,
        scan.source,
        scan.incomplete_reads(),
        lines.join("\n")
    );
    return Ok(Some(report));
```

The own-namespace path holders are printed with the same process words as
other namespaces:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_holder_lines_a_scan_prints.rs:208-218
    for holder in &seen.holders {
        let Ok(pid) = u32::try_from(holder.proved.pid) else {
            continue;
        };
        let words: String = the_process_words_for_a_process_number(pid, records_root);
        lines.push(format!(
            "{words} holds it in {} under {} in this command's own mount namespace",
            holder.said(),
            escape_path(&holder.mount_point)
        ));
    }
```

The cancellation receives those rollback lines as its holder list:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_self_cancelling_step.rs:191-205
    // What: the holder lines of the handler's rollback, which only an `UnmountFailed` stop reaches.
    // Why: `root_report` already holds that stop's `said`, whose own binding ended with the match above.
    let rollback_holders: Vec<String> = if point == TheStopPoint::InStaging {
        root_report.lines().map(String::from).collect()
    } else {
        Vec::new()
    };
    let the: TheStopTheRemovalTakes<'_> = TheStopTheRemovalTakes {
        cancelling,
        common_dir: entry.common_dir,
        slot: entry.slot,
        plan: None,
        holders: rollback_holders.as_slice(),
        stop: point,
    };
```

Finally,
the program and start time are read from the first source the profile
allows,
so the `git` profile's refused `comm` and `uptime` files do not erase
the holder's name:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holder_words_a_report_prints.rs:206-232
    let candidates: [PathBuf; 2] = [
        process.join("comm"),
        process
            .join("task")
            .join(process_number.to_string())
            .join("comm"),
    ];
    for path in candidates {
        let Ok(text) = read_plain_text(path.as_path()) else {
            continue;
        };
        let name: &str = text.trim();
        if !name.is_empty() {
            return Some(String::from(name));
        }
    }
    let stat: String = read_plain_text(process.join("stat").as_path()).ok()?;
    let opened: usize = stat.find('(')?;
    let closed: usize = stat.rfind(')')?;
    if closed <= opened {
        return None;
    }
    let name: &str = stat.get(opened + 1..closed)?.trim();
    if name.is_empty() {
        return None;
    }
    return Some(String::from(name));
```

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holder_words_a_report_prints.rs:248-284
fn the_start_of_a_process(
    process_number: u32,
    proc_root: &Path,
) -> ProcessStart {
    let start: ProcessStart = linux_start(i64::from(process_number), proc_root, now_ms());
    if !matches!(start, ProcessStart::Unknown(_)) {
        return start;
    }
    let process: PathBuf = proc_root.join(process_number.to_string());
    let stat_path: PathBuf = process.join("stat");
    let stat: String = match read_plain_text(stat_path.as_path()) {
        Ok(text) => text,
        Err(error) if matches!(error.raw_os_error(), Some(libc::ENOENT) | Some(libc::ESRCH)) => {
            return ProcessStart::Missing;
        }
        Err(error) => {
            return ProcessStart::Unknown(format!(
                "reading {} failed: {error}",
                stat_path.display()
            ));
        }
    };
    let Some((state, ticks)) = parse_linux_stat(stat.as_str()) else {
        return ProcessStart::Unknown(String::from("Malformed Linux process stat."));
    };
    if state == "Z" || state == "X" {
        return ProcessStart::Missing;
    }
    let Some(boot_time) = the_boot_time(proc_root) else {
        return ProcessStart::Unknown(String::from("Malformed /proc/stat."));
    };
    let ticks_ms: f64 = (ticks as f64) * 1000.0 / (LINUX_USER_HZ as f64);
    return ProcessStart::Running {
        started_at_ms: boot_time * 1000.0 + ticks_ms,
        resolution_ms: LINUX_RESOLUTION_MS,
    };
}
```

## Verification

Versions under test:

- the host's `zed` and `git` AppArmor profiles on 2026-12-17,
  with the local-file changes and undo copies recorded in
  [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md);
- wrapper `0.6.1-alpha.110` for the failure at 19:37 and
  `0.6.1-alpha.112` for the shown confined holder at 23:01,
  both recorded in the issue `#7006` comments of 2026-12-17;
- wrapper source on `main` at `168ba76012c` (the busy-unmount holder fix)
  and `8732063f3c6` (the rollback test answers),
  read on 2026-12-18.

### Patterns that fail

Before `ptrace (read),` was loaded,
the scan under `zed` produced a refusal per confined process and the audit log
held 2576 `ptrace` refusals among 12349 lines.
After only the `ptrace` line was widened,
the `/proc` file rule still refused the scan:
82 refusals of `/proc` paths from
18:42,
recorded in the tuning record's "The holder scan reads confined processes
too" section.

Widening the profile alone did not name the holder.
On 2026-12-17 at 19:37,
with wrapper `0.6.1-alpha.110`,
`ffmpeg` under its own
enforced profile and its working folder in a throwaway worktree,
`git worktree remove` cancelled with
"the clone's unmount was blocked by a holder in another session" and named no
process (issue `#7006` comment).

Under the `git` profile,
reading another process's `/proc/<pid>/comm` and
`/proc/uptime` was refused;
the tuning record's "The wrapper names a holder by
its program and start time" section records that `aa-exec` measurement and the
`program unknown` and `start time unknown` outcome it could produce.

### Patterns that work

After the profile reload of 2026-12-17 19:30:56,
a removal whose scan ran right after the reload added no `ptrace` refusal,
while the audit log grew by about 1100 other lines.
After the `/proc` file rule was loaded at 19:37:38,
a removal right after it added no `/proc` refusal.
The exact lines and the audit counts are in the tuning record's
"The holder scan reads confined processes too" section.

With the host profile and wrapper `0.6.1-alpha.112`,
the 2026-12-17 23:01 removal with confined `ffmpeg` cancelled and named it:

```text
# issue #7006 comment, 2026-12-17T23:01-05:00 (placeholders as printed in the comment)
namespace mnt:[...] holds it at <the worktree> (mount 641, ...): process <pid> (ffmpeg), which has run since 2026-12-18T04:01:34.991Z
```

It named the Steam `pv-adverb` namespace holders beside it.
The source-level control for the profile-refused `comm` and `uptime` fallback is
`the_holder_words_a_report_prints_tests.rs:187-201`:

```rust
// package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_holder_words_a_report_prints_tests.rs:187-201
#[test]
fn a_process_names_its_program_and_start_without_comm_or_uptime() {
    let root: PathBuf = fixture("holder-words-fallback");
    let proc: PathBuf = root.join("proc");
    let process: PathBuf = proc.join("4242");
    std::fs::create_dir_all(process.as_path()).expect("the fixture process folder is made");
    std::fs::write(process.join("stat"), a_stat_record("ffmpeg", 987))
        .expect("the fixture stat is written");
    std::fs::write(proc.join("stat"), "cpu  1 0 1 0\nbtime 1700000000\n")
        .expect("the fixture boot time is written");
    let words: String = the_process_words_for_a_process_number(4242, proc.as_path());
    assert!(words.contains("process 4242 (ffmpeg)"), "{words}");
    assert!(words.contains("has run since"), "{words}");
    remove_tree(proc.as_path());
}
```

That control is runnable with `task-run //package/git-policy/cli:native:test:host -- a_process_names_its_program_and_start_without_comm_or_uptime`
in the package's own test task.
The issue comment also records that the wrapper fix was red first with the
rollback scan guard removed,
and green after.
This record re-read the source and the existing captures;
it did not run a new
removal or a new unit run,
because this run changed only documentation and may
not change the host's AppArmor profile or ZFS state.

## Verified workarounds

Use a wrapper release containing `168ba76012c` (`0.6.1-alpha.112` or later on
this machine) together with the widened profile lines.

For the host AppArmor side,
the applied and undoable lines are in the tuning
record's "The holder scan reads confined processes too" and "The wrapper names
a holder by its program and start time" sections:

```text
# /etc/apparmor.d/local/zed (lines applied 2026-12-17, undo copies in the tuning record)
ptrace (read),
@{PROC}/@{pids}/{fd/,maps} r,

# /etc/apparmor.d/local/git (lines applied 2026-12-17, undo copies in the tuning record)
@{PROC}/@{pids}/{comm,stat,task/@{tid}/comm} r,
@{PROC}/{uptime,stat} r,
```

Tradeoffs:
widening `ptrace (read)` lets the `zed` handler read confined processes'
`/proc` records that `peer=unconfined` refused;
the `/proc` rules let the handler read every process's descriptors,
mappings,
comm,
stat and boot time.
Those reads are what the holder scan and its report need,
and the owner's standing rule quoted in the tuning record is
"Always widen apparmor."
To undo,
restore the `.before-the-wider-ptrace-read-2026-12-17` and
`.before-the-holder-names-2026-12-17` local-file copies from the tuning record
and reload the profiles.

For the wrapper side,
the source fixes `168ba76012c` and its later test
adjustment `8732063f3c6` are on `main`.
The tradeoffs of the report are stated in its own text:
a process number can be reused after the process ends,
so the report asks the reader to check what still holds the clone;
a process that ended before the report is read says its start time is unknown;
and a profile that refuses every one of the program and start-time sources
still prints `program unknown` or `start time unknown` rather than inventing
a value.

## What does not work

- Widening only `ptrace (read)` did not name a confined holder.
  With the host profile widened and wrapper `0.6.1-alpha.110`,
  the `ffmpeg` case still cancelled with "a holder in another session" and
  named nobody,
  because the busy-unmount rollback had no own-namespace path
  holders and the wrapper did not read the scan on that rollback step.
- Widening only the wrapper did not pass the confined `ffmpeg` case either,
  because the `zed` profile still refused the scan's `ptrace` and `/proc`
  reads,
  and the `git` profile still refused `/proc/<pid>/comm` and
  `/proc/uptime`.
- Treating the failure as an unmount-namespace issue alone does not work:
  a process in the handler's own namespace holds the clone through a path,
  so it has no copy of the clone in its mount table and the all-namespace scan
  alone cannot list it.
  The own-namespace path pass is required.
- Unconfining the `zed` handler or moving the worktree was not used;
  the tuning record keeps the profile widened under the owner's rule.
  Do not delete staging or holder records to get past a refusal.

## Upstream filing decision

No upstream issue or comment is filed.
This repository's wrapper owns the missing rollback holder list and the
program and start-time fallback,
and the host profile lines are local
workstation configuration,
not an upstream tool defect.
Walking the six constraints:

1. **Is it really upstream's fault?**
   No.
   The wrapper fix is in this repository (`168ba76012c`),
   and the profile
   lines are local `/etc/apparmor.d/local/zed` and `local/git` changes.
   No kernel,
   AppArmor,
   OpenZFS or ZED defect is claimed here.
2. **Can upstream fix it?**
   Not applicable:
   no upstream defect is identified.
   The wrapper side was fixed in this repository.
3. **Are they supporting this use case?**
   Not applicable.
   The case is a local workstation profile and this repository's wrapper.
4. **Would the repo welcome our contribution?**
   Not applicable;
   no upstream repository is asked to carry a change.
5. **Will they likely fix it?**
   Not applicable.
6. **Have we prototyped a minimal fix compatible with their architecture?**
   The wrapper fix is implemented on `main` in `168ba76012c` and
   `8732063f3c6`,
   and the host profile lines are applied and measured in
   [the AppArmor tuning record](cachyos-apparmor-enforcement-workload-tuning.md).
   Nothing remains to send upstream.

`.out-of-scope/` holds no exemption naming this topic,
and no upstream tracker search or filing was done because the decision is
no filing.
The issue `#7006` is this repository's own tracker item and is closed.
