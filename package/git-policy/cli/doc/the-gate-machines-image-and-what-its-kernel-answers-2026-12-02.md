# The gate machine's image, what each image's kernel answers, and what one whole gate cost on `Ubuntu 26.04`, 2026-12-02

Unapproved and non-final:
 the owner declares completion.
What stands here is what one round measured on rented machines,
 for issue 6855,
 and the four controls a gate machine still cannot run.

## The choice and its reason

A gate's suite runs in containers on the machine's own kernel,
 so the machine's image decides what a control can ask of a kernel at all.
Six controls read three things of it:

- `NS_GET_ID` on a namespace's own entry,
  which the taskless walk reads;
- a procfs of a PID namespace's own,
  which the forced act's two pin controls,
  the stale reference lock's writer control and the service commit's control mount;
- `statmount(2)`'s source of a mount,
  which the standing-mount sweep reads.

The gate's machine is therefore made from the provider's catalogue image `Ubuntu 26.04`
 (`bin/native-rented-gate-machine-image.ts`,
 `RENTED_GATE_GUEST_IMAGE`),
 which the recipe's `create` step is given as `--guest-image`:
 a cloud backend's catalogue name,
 not the custom template `--image` names.
The four everyday rented actions keep the recipe's own default image,
 whose kernel is the one they were measured on and whose controls read none of the three calls.

## What each image's kernel answers

One small machine per image,
 made and destroyed one at a time,
 each read with one script of three calls
 (`three-kernel-reads.py`),
 and each on 2026-12-02.
The size was `d2-4`,
 2 vCPUs and 4000 MiB.

- `Ubuntu 22.04` answered `Ubuntu 22.04.5 LTS` and kernel `5.15.0-186-generic`:
  `ioctl(NS_GET_ID)` on `/proc/self/ns/mnt` answered `ENOTTY (25)`,
  and `statx(2)` reported no unique mount number at all,
  so `statmount(2)` could not even be asked.
- `Ubuntu 24.04` answered `Ubuntu 24.04.4 LTS` and `6.8.0-136-generic`:
  `NS_GET_ID` answered `ENOTTY (25)`,
  and `statmount(2)` answered without the source field,
  with mask `0x8` and an empty source,
  which is a kernel before 6.13.
- `Ubuntu 26.04` answered `Ubuntu 26.04 LTS` and `7.0.0-28-generic`:
  `NS_GET_ID` answered the id `0`,
  and `statmount(2)` answered mask `0x208`,
  the mount's root,
  and its source.

So the release the issue relays from the `cargo-shadow` measurement of 2026-12-01
 (`7.0.0-28`) is the one the catalogue's `Ubuntu 26.04` still boots on 2026-12-02,
 and the recipe's own image is the kernel of the six failures the issue lists.

## The procfs read, in a container of the gate's own bounds

A container of a slim Debian image,
 started with the gate's bounds and `--security-opt apparmor=unconfined`,
 answered:

- a full procfs of a PID namespace of its own:
  `unshare: mount /proc failed: Operation not permitted`,
  and exit 1;
- the restricted view:
  `fsmount() failed: VFS: Mount too revealing.`,
  and exit 32;
- a tmpfs in a user and mount namespace of the process's own:
  `TMPFS_MOUNTED`,
  and exit 0;
- `unshare --pid` or `unshare --mount` without a user namespace:
  `unshare failed: Operation not permitted`,
  because the engine drops `CAP_SYS_ADMIN`;
- the restricted view at a folder of the process's own:
  refused in the same words.

The cause,
 the arms,
 and what each route does and does not reach,
 are in `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`,
 under its section on a kernel without the `subset=pid` exemption.

## One whole gate on that image, and its cost

One `c3-16-flex` machine
 (0.307985 CAD an hour),
 made for a `checks` call and then given one whole gate,
 and destroyed after:

```sh
# package/git-policy/cli: the two calls this round made on the one machine
export MVM_BACKEND=ovh MVM_OVH_FLAVOR=c3-16-flex
mise run //package/git-policy/cli:native:rented:gate -- --prefix <the round's prefix> --flavor c3-16-flex checks <machine>
mise run //package/git-policy/cli:native:rented:gate -- --prefix <the round's prefix> --flavor c3-16-flex <machine>
```

What the run cost,
 as the earlier measurement gave cost:

```text
stage base image: 20.25 s, status 0
stage compile: 256.91 s, status 0
stage suite: 865.39 s, status 100
stage clippy: 151.78 s, status 0
Summary [ 864.454s] 13488 tests run: 13480 passed (6 slow), 8 failed, 64 skipped
highest memory in use: 7664 MiB, from the machine's own /proc/meminfo
check lint:types: exit 0
check lint:oxlint: exit 0
check test:unit: exit 0
```

and the call itself took 1,494 seconds,
 24 m 54 s,
 on a machine a `checks` call had already prepared.
`gate wall time` reads `not shown by this run`:
 that figure is the gate's systemd unit writing its last line,
 and a rented run has no unit.
Three of the four stages are longer than the earlier gate's,
 because the image build and the compile run on a machine that has just been made.

## The six controls, by name

Two of the six pass on that machine,
 and the four that mount a procfs of their own PID namespace do not:

- `worktree_clone_forced_removal::taskless_namespace_walk::tests::a_tasks_namespace_answers_its_id_or_this_kernel_has_none`
  passes,
  as does `a_table_with_no_task_answers_no_id` beside it,
  because the machine answers an id to `NS_GET_ID`.
- `worktree_clone_mount_handler::sweep_standing_mount_source::tests::the_kernel_names_the_source_of_one_mount_by_its_unique_number`
  passes,
  as does `the_answer_reads_its_strings_at_the_offsets_it_names`,
  because the machine answers the source of a mount.
- `worktree_clone_forced_removal::blocker_end::tests::a_signal_goes_to_the_pinned_process_and_not_to_a_task_that_took_its_number`
  and `worktree_clone_forced_removal::blocker_end::tests::the_pin_names_the_process_and_not_its_number` fail:
  their child exits 101 at `a procfs of this PID namespace is mounted at /proc: Operation not permitted (os error 1)`.
- `lock::stale_ref_locks::tests::a_writer_in_a_real_nested_namespace_is_not_judged_gone` fails at the same mount,
  in its child `testing::a_writer_a_nested_namespace_gives_its_number::tests::a_writer_of_the_number_the_control_asks_for`.
- `service_commit::a_commit_from_a_pid_namespace_lands` fails at the same mount,
  in its own child half.

## The ways to make those four run, for the project's owner

Each way is named with what it lets the container's root reach,
 and none that widens that reach was taken.

1. **`--security-opt unmask=ALL` on the gate's containers.**
   It stops the engine overmounting the masked paths,
   so the visibility check passes and all four controls run.
   What it hands the container's root:
   the machine's own `/proc/sys`,
   which is writable there,
   and `/proc/kcore`,
   `/proc/keys`,
   `/proc/timer_list`,
   `/proc/sched_debug` and `/proc/scsi`;
   and with the engine still rootful a test that wrote a sysctl would change the machine.
   Cost:
   one start option and no preparation change.
   It is the only way here that widens what the container's root can reach.
   The round on issue 6839 measured it and did not take it,
   and this round leaves it untaken.
2. **State the absence the way the crate states a btrfs or a ZFS one.**
   Each of the four could print one `CONTROL NOT RUN` line naming the refusal and pass,
   under an acknowledgement variable the gate's container sets,
   as `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED`,
   `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED` and `CLI_GIT_TEST_NO_USER_NAMESPACES` already work.
   What it lets the container's root reach:
   nothing new.
   Cost:
   the gate stops proving those four controls,
   whose proof would then be a kernel that has the exemption,
   and a green gate would mean four controls never ran,
   which the printed line is what keeps visible.
3. **A newer kernel image.**
   A kernel that carries the exemption lets all four run with the same bounds and the same reach,
   and this workstation's `7.3.6-3-cachyos` is one.
   Cost:
   the catalogue holds no such image on 2026-12-02,
   so this is a bounded wait for the next LTS or for a newer kernel in the 26.04 image,
   or a kernel built into an image of the project's own.
4. **Run the engine rootless on the gate machine.**
   The exemption is the kernel's and not the engine's mode,
   so on `7.0.0-28` a rootless container meets the same rule over the same masked paths.
   It also needs `uidmap`,
   an `io`-controller delegation and a login session before the gate's `--blkio-weight` is accepted at all.
   What it lets the container's root reach:
   less,
   in principle.
   This round did not measure it on `7.0.0-28`.
5. **A looser start option or a procfs of the control's own at another path.**
   A capability of any kind,
   `--privileged`,
   `seccomp=unconfined` and `--pid=host` all fail to help:
   the check is about the mount namespace's user namespace and the masked paths,
   and not about a capability;
   `--pid=host` refuses the start;
   a mount at a folder of the process's own is refused in the same words;
   and `--privileged` gives away far more than the question needs.

## What a reader of this record should know

The gate this round ran was made on the tree at its second commit,
 because the run had begun before the last two commits of the branch were written.
Neither of those two commits changes a Rust line,
 and the crate's own `check`,
 `clippy` and `source_guard` calls were run again on the tree after the branch's last merge of `main`.

## The issue this record answers

Issue 6855's "Done means" holds four sentences and one coordination note.
This record and the branch beside it answer each.

1. **The image is chosen for what the gate's controls ask of a kernel.**
   The guide says which image and why,
   and the choice is the catalogue's `Ubuntu 26.04`.
2. **One whole gate run is made on that image and its counts are given.**
   Each of the six controls is named with its outcome,
   and the section above gives the four stage lengths,
   the suite's counts and the highest memory in use.
3. **For any of the six that still fails the cause is measured.**
   The cause is the kernel's procfs rule over the engine's masking,
   measured here and in the troubleshooting record.
4. **The ways to make those run are laid out with what each exposes.**
   The five ways are above,
   each with what it hands the container's root.
5. **None that widens that reach is taken without being named for the owner.**
   The one that widens it is named for the owner and left untaken.
6. **The cost of a gate run on that image is given as the earlier measurement gave it.**
   The stage lengths,
   the suite's counts and the highest memory in use are in that form.
7. **The round on the gate's entry changes the same files.**
   That round merged as `18572368da` on 2026-12-01,
   and this branch rests on `main` after it,
   so the two no longer meet in the same files.
