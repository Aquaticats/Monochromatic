# systemd 259.10 and 262.1: StartTransientUnit with a PIDs entry for an exiting process leaves the scope active (running) with an empty cgroup forever

A transient scope started through `StartTransientUnit` with a `PIDs` entry that names a process which is already
exiting (a zombie its parent has not reaped) ends up `active (running)` with an empty cgroup,
and nothing in systemd ever ends it.
A process that is reaped between the bus call and the start job fails the scope instead,
with `No PIDs left to attach to the scope's control group, refusing.`,
and that failed unit stays too.
The repo's `wg-quicker-exempt` watcher
(`package/wg/cli-quicker-exempt/src/scope_adoption.rs`,
function `adopt_arguments`) adopts short-lived processes this way and hit both outcomes at scale.
This file records the source trace,
the reproduction,
a prototype fix verified against it,
the workarounds,
and the upstream filing decision:
do not file as written,
because the target's contribution policy requires the poster to write issues in their own words.

## Scope collection on current managers at 2026-12-20T23:32:21-05:00

The [systemd backport][empty-scope] of `cf04b37fb289bd3defe9b0c15ad6da8d6b59a349`
checks for an empty control group in `scope_enter_running` in `src/core/scope.c`.
An accepted bus call can now end in collection before the caller observes an active unit.
The zombie can still exist at that point.

Codex checked Cargo shadow on `262.3-1-arch`.
The manager collected the empty scopes in the user manager tests.
The updated fixture in `c26d1eb4e5b` reports the missing state explicitly.
It still fails on an unexpected unit state.
The Pants `test` target reported status 69 with 1,735 passes across the host and container,
zero failures and 33 skips.
Only three of those skips depended on this state.

Codex ran the missing tests through nextest with the package's `test.archive` output
under the user manager of a disposable `mvm` guest running `262.2-1-arch`.
Each ran and passed.

- `a_recovery_reads_a_loaded_empty_scope_as_gone` checked membership while the unit was still active.
- `a_scope_that_never_held_a_process_is_retired` checked retirement after measuring a zero process peak.
- `a_real_scope_under_this_account_s_manager_is_stopped_by_the_recovery` checked journal recovery.

The production cleanup path still handles a manager that leaves the scope active.
This record cites no owner review of the test change.

[empty-scope]: https://github.com/systemd/systemd/commit/70c98797845cf1ab60df659354bb88612b7fba27

## Symptom

The call under test has the same shape as `adopt_arguments` builds:

```sh
# StartTransientUnit(name, mode, properties, aux): two properties, then the empty aux array "0"
busctl call org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager \
  StartTransientUnit 'ssa(sv)a(sa(sv))' repro.scope fail 2 PIDs au 1 "$pid" Description s repro 0
```

What happens depends on the state of `$pid` when the manager handles the call.

- live process:
  the scope is `active (running)`,
  `cgroup.events` reads `populated 1`,
  and the scope goes `inactive` and is collected when the process ends.
  This is the case the design expects.
- zombie,
  meaning the process has exited and its parent has not reaped it:
  the call succeeds and the scope is `ActiveState=active SubState=running Result=success`
  with `cgroup.events` reading `populated 0` and an empty `cgroup.procs`.
  The debug journal says `1 process added to scope's control group.` The scope never ends,
  not when the zombie is reaped and not after minutes.
- process already reaped before the call:
  the bus call fails and no unit is created (`LoadState=not-found`).
  Two error texts occur:
  `Call failed: Failed to set unit properties: No such process`
  and `Call failed: Process with ID 211 does not exist.`
- process reaped after the manager accepted the property and before the start job runs:
  the scope is `ActiveState=failed SubState=failed Result=resources`,
  the journal says `No PIDs left to attach to the scope's control group, refusing.`
  after an info line that names the vanished pid (the full lines are in "Verification"),
  and the failed unit stays listed until something resets or collects it.

Host evidence from the `wg-quicker-exempt` watcher (read-only,
host systemd 259.10-1.fc44,
kernel 7.2.11-ogc4.1.fc44.x86_64,
user manager).
The census program counted `wg-quicker-update-*.scope` units by `list-units` state
and read `cgroup.events` and `cgroup.procs` of each scope directory:

- measured at 2026-11-01T01:17:04-05:00:
  3696 scope units,
  2047 `active/running` (1988 with `populated 0` and an empty `cgroup.procs`,
  59 populated with a live process),
  and 1649 `failed/failed`.
  A sample,
  `wg-quicker-update-1000703-15319883.scope`,
  was `active running` since `Sun 2026-11-01 01:50:30 EDT` with `Result=success`.
- the user journal (`journalctl --user -g 'No PIDs left to attach'`) held 1650 matching lines from
  2026-10-31T22:27:54-04:00 to 2026-11-01T01:18:02-05:00,
  one per failed unit plus one that arrived after the census.
- the coordinator measured about an hour before that:
  1293 running with `populated 0`,
  18 running and populated,
  982 failed,
  980 journal lines.
  The counts grow with the watcher's adoption rate.
  Stuck to failed was 1293 to 982 in the coordinator's counts and 1988 to 1649 in the census,
  and 28 to 46 in the throwaway tally (stock binary,
  four runs,
  in "Verification"):
  the same order of magnitude,
  not the same rate.

## Root cause

Source citations are at systemd tag `v259.10`,
commit `cc6062f23cb595c172d9a007ed99d925852bfd60`
(tag object `940355dd2367d9f27de9a13fe1254d22c5c93a47`),
the build the host runs.
Kernel citations are at `gregkh/linux` tag `v7.2.11`,
commit `a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea`
(tag object `8316c24ec1b77dba19ba072ca4fe251b36dc65d3`).
Every local copy was compared byte for byte with the blob at that commit,
and every line-range link in this section was loaded in `agent-browser`
and checked to highlight exactly the quoted lines (method in "Verification").
Kernel excerpts show tabs as eight spaces.

### The manager accepts any process it can open a pidfd for

The `PIDs` handler opens a pidfd for each entry,
checks the process is not a kernel thread or the manager itself,
and starts watching it
([src/core/dbus-scope.c:116-131](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/dbus-scope.c#L116-L131)):

```c
/* src/core/dbus-scope.c:116-131 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
                                r = pidref_set_pid(&pidref, upid);
                                if (r < 0)
                                        return r;

                                p = &pidref;
                        }

                        r = unit_pid_attachable(u, p, reterr_error);
                        if (r < 0)
                                return r;

                        if (!UNIT_WRITE_FLAGS_NOOP(flags)) {
                                r = unit_watch_pidref(u, p, /* exclusive= */ false);
                                if (r < 0)
                                        return r;
                        }
```

`pidref_set_pid` calls `pidfd_open`
([src/basic/pidref.c:103](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/basic/pidref.c#L103)):

```c
/* src/basic/pidref.c:103 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        fd = pidfd_open(pid, 0);
```

A process that is already reaped fails there with `ESRCH`,
which is the `Failed to set unit properties: No such process` refusal.
The `Process with ID N does not exist.` refusal is the text `unit_pid_attachable` produces when its kernel-thread probe
returns `-ESRCH`
([src/core/unit.c:6135-6137](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/unit.c#L6135-L6137)):

```c
/* src/core/unit.c:6135-6137 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        r = pidref_is_kernel_thread(pid);
        if (r == -ESRCH)
                return sd_bus_error_setf(reterr_error, SD_BUS_ERROR_UNIX_PROCESS_ID_UNKNOWN, "Process with ID " PID_FMT " does not exist.", pid->pid);
```

The observed text matches that string;
the likely trigger is a process reaped between `pidfd_open` and that probe (the window was not isolated).
A zombie passes both checks:
`pidfd_open` accepts it and it is not a kernel thread.
Neither refusal is the `No PIDs left` message the consumer's journal is full of.

### The start job counts a successful write as an attached process

The start job runs `scope_enter_running`
([src/core/scope.c:403-422](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/scope.c#L403-L422)):

```c
/* src/core/scope.c:403-422 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        r = unit_attach_pids_to_cgroup(u, u->pids, NULL);
        if (r < 0) {
                log_unit_warning_errno(u, r, "Failed to add PIDs to scope's control group: %m");
                goto fail;
        }
        if (r == 0) {
                r = log_unit_warning_errno(u, SYNTHETIC_ERRNO(ECHILD), "No PIDs left to attach to the scope's control group, refusing.");
                goto fail;
        }
        log_unit_debug(u, "%i %s added to scope's control group.", r, r == 1 ? "process" : "processes");

        s->result = SCOPE_SUCCESS;

        scope_set_state(s, SCOPE_RUNNING);

        /* Set the maximum runtime timeout. */
        scope_arm_timer(s, /* relative= */ false, scope_running_timeout(s));

        /* Unwatch all pids we've just added to cgroup. We rely on empty notifications there. */
        unit_unwatch_all_pids(u);
```

A positive count means the scope is running,
and the last statement stops watching the pids because an empty-cgroup notification is expected to end the scope once the cgroup empties.
The count comes from `unit_attach_pids_to_cgroup`.
It verifies the pidfd,
writes the pid to `cgroup.procs`,
and counts every write that returned success
([src/core/cgroup.c:2218-2224](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/cgroup.c#L2218-L2224)
and
[src/core/cgroup.c:2252-2257](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/cgroup.c#L2252-L2257)):

```c
/* src/core/cgroup.c:2218-2224 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
                r = pidref_verify(pid);
                if (r < 0) {
                        log_unit_info_errno(u, r, "PID " PID_FMT " vanished before we could move it to target cgroup '%s', skipping: %m", pid->pid, p);
                        continue;
                }

                r = cg_attach(p, pid->pid);
```

```c
/* src/core/cgroup.c:2252-2257 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
                /* the cgroup is definitely not empty now. in case the unit was in the cgroup empty queue,
                 * drop it from there */
                unit_remove_from_cgroup_empty_queue(u);

                if (ret >= 0)
                        ret++; /* Count successful additions */
```

The comment states the assumption that fails here:
a successful write is taken to mean the cgroup is populated.
`cg_attach` is a plain write
([src/shared/cgroup-setup.c:150-152](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/shared/cgroup-setup.c#L150-L152)):

```c
/* src/shared/cgroup-setup.c:150-152 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        xsprintf(c, PID_FMT "\n", pid);

        r = write_string_file(fs, c, WRITE_STRING_FILE_DISABLE_BUFFER);
```

### The pidfd check passes for a zombie and fails only for a reaped process

`pidref_verify` returns an error only when its pidfd check does
([src/basic/pidref.c:417-424](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/basic/pidref.c#L417-L424)):

```c
/* src/basic/pidref.c:417-424 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        if (pidref->fd < 0)
                return 0; /* If we don't have a pidfd we cannot validate it, hence we assume it's all OK → return 0 */

        r = pidfd_verify_pid(pidref->fd, pidref->pid);
        if (r < 0)
                return r;

        return 1; /* We have a pidfd and it still points to the PID we have, hence all is *really* OK → return 1 */
```

and the pidfd helpers document `-ESRCH` as "already reaped"
([src/basic/pidfd-util.c:145-146](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/basic/pidfd-util.c#L145-L146),
[src/basic/pidfd-util.c:158-162](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/basic/pidfd-util.c#L158-L162),
[src/basic/pidfd-util.c:172-176](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/basic/pidfd-util.c#L172-L176)):

```c
/* src/basic/pidfd-util.c:145-146 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
         *    -EBADF   → fd invalid
         *    -ESRCH   → fd valid, but process is already reaped
```

```c
/* src/basic/pidfd-util.c:158-162 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        r = pidfd_get_pid_ioctl(fd, ret);
        if (r != -EOPNOTSUPP)
                return r;

        return pidfd_get_pid_fdinfo(fd, ret);
```

```c
/* src/basic/pidfd-util.c:172-176 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        r = pidfd_get_pid(pidfd, &current_pid);
        if (r < 0)
                return r;

        return current_pid != pid ? -ESRCH : 0;
```

A zombie still has its pid,
so the check passes;
a reaped process makes it fail,
`unit_attach_pids_to_cgroup` logs `vanished before we could move it` and `continue`s,
the count stays 0,
and `scope_enter_running` takes the `No PIDs left` branch.
That is the failed-unit outcome.
The zombie case is the one that goes on to the kernel write.

### The kernel reports success for a write that moves nothing

A task that entered `do_exit` has `PF_EXITING` set by `exit_signals`
([kernel/exit.c:929](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/exit.c#L929)
and
[kernel/signal.c:3217](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/signal.c#L3217)):

```c
/* kernel/exit.c:929 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
        exit_signals(tsk);  /* sets PF_EXITING */
```

```c
/* kernel/signal.c:3217 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
                tsk->flags |= PF_EXITING;
```

The `cgroup.procs` write still finds a zombie by pid
([kernel/cgroup/cgroup.c:3056-3061](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/cgroup/cgroup.c#L3056-L3061)):

```c
/* kernel/cgroup/cgroup.c:3056-3061 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
        if (pid) {
                tsk = find_task_by_vpid(pid);
                if (!tsk) {
                        tsk = ERR_PTR(-ESRCH);
                        goto out_unlock_rcu;
                }
```

then `cgroup_attach_task` calls `cgroup_migrate`
([kernel/cgroup/cgroup.c:3033-3035](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/cgroup/cgroup.c#L3033-L3035)),
which calls `cgroup_migrate_add_task` for the task,
and that function returns without adding an exiting task
([kernel/cgroup/cgroup.c:2594-2596](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/cgroup/cgroup.c#L2594-L2596)):

```c
/* kernel/cgroup/cgroup.c:3033-3035 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
        ret = cgroup_migrate_prepare_dst(&mgctx);
        if (!ret)
                ret = cgroup_migrate(leader, threadgroup, &mgctx);
```

```c
/* kernel/cgroup/cgroup.c:2594-2596 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
        /* @task either already exited or can't exit until the end */
        if (task->flags & PF_EXITING)
                return;
```

With no task in the taskset,
`cgroup_migrate_execute` skips the permission and attach callbacks
(both are guarded by `if (tset->nr_tasks)`) and returns 0
([kernel/cgroup/cgroup.c:2753-2754](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/cgroup/cgroup.c#L2753-L2754)):

```c
/* kernel/cgroup/cgroup.c:2753-2754 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
        ret = 0;
        goto out_release_tset;
```

The write handler passes that 0 up and returns the byte count
([kernel/cgroup/cgroup.c:5441](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/cgroup/cgroup.c#L5441)
and
[kernel/cgroup/cgroup.c:5454](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/cgroup/cgroup.c#L5454)):

```c
/* kernel/cgroup/cgroup.c:5441 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
        ret = cgroup_attach_task(dst_cgrp, task, threadgroup);
```

```c
/* kernel/cgroup/cgroup.c:5454 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
        return __cgroup_procs_write(of, buf, true) ?: nbytes;
```

So the write succeeds and the cgroup stays empty.
The zombie was not counted as populating its old cgroup either:
a dead task is unlinked from its `css_set` when it dies
([kernel/cgroup/cgroup.c:7098-7101](https://github.com/gregkh/linux/blob/a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea/kernel/cgroup/cgroup.c#L7098-L7101)):

```c
/* kernel/cgroup/cgroup.c:7098-7101 at a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea */
        WARN_ON_ONCE(list_empty(&tsk->cg_list));
        cset = task_css_set(tsk);
        css_set_move_task(tsk, cset, NULL, false);
        cset->nr_tasks--;
```

The kernel comment on the early return,
"@task either already exited or can't exit until the end",
shows the no-op is intended kernel behavior,
so the kernel is not the component to change.

### Nothing in systemd re-checks a scope that never became populated

The manager watches `cgroup.events` with inotify for `IN_MODIFY`
([src/core/cgroup.c:1972](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/cgroup.c#L1972)
and
[src/core/cgroup.c:1993](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/cgroup.c#L1993)):

```c
/* src/core/cgroup.c:1972 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        /* Watches the "cgroups.events" attribute of this unit's cgroup for "empty" events. */
```

```c
/* src/core/cgroup.c:1993 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        crt->cgroup_control_inotify_wd = inotify_add_watch(u->manager->cgroup_inotify_fd, events, IN_MODIFY);
```

The kernel modifies `cgroup.events` when `populated` changes.
A cgroup that is created empty and never receives a task never changes it,
so no event arrives.
The only way from an event to the "cgroup is empty" action is `unit_check_cgroup_events`,
which reads `populated` and queues the empty handling
([src/core/cgroup.c:3151-3165](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/cgroup.c#L3151-L3165)):

```c
/* src/core/cgroup.c:3151-3165 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        r = cg_get_keyed_attribute(
                        crt->cgroup_path,
                        "cgroup.events",
                        STRV_MAKE("populated", "frozen"),
                        values);
        if (r < 0)
                return r;

        /* The cgroup.events notifications can be merged together so act as we saw the given state for the
         * first time. The functions we call to handle given state are idempotent, which makes them
         * effectively remember the previous state. */
        if (streq(values[0], "1"))
                unit_remove_from_cgroup_empty_queue(u);
        else
                unit_add_to_cgroup_empty_queue(u);
```

A search of `src/core/*.c` and `src/core/*.h` for the callers (`rg` over `unit_add_to_cgroup_empty_queue`,
`unit_check_cgroup_events` and `unit_cgroup_catchup`) found exactly two callers of `unit_check_cgroup_events`:
the inotify handler
([src/core/cgroup.c:3209-3211](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/cgroup.c#L3209-L3211))
and `unit_cgroup_catchup`
([src/core/cgroup.c:3986-3991](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/cgroup.c#L3986-L3991)):

```c
/* src/core/cgroup.c:3209-3211 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
                        u = hashmap_get(m->cgroup_control_inotify_wd_unit, INT_TO_PTR(e->wd));
                        if (u)
                                unit_check_cgroup_events(u);
```

```c
/* src/core/cgroup.c:3986-3991 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        /* We dropped the inotify watch during reexec/reload, so we need to
         * check these as they may have changed.
         * Note that (currently) the kernel doesn't actually update cgroup
         * file modification times, so we can't just serialize and then check
         * the mtime for file(s) we are interested in. */
        (void) unit_check_cgroup_events(u);
```

`unit_cgroup_catchup` has one caller,
`unit_catchup`
([src/core/unit.c:3816-3823](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/unit.c#L3816-L3823)),
which `manager_catchup` runs for every unit when the manager becomes ready after a reload or re-execution
([src/core/manager.c:1966-1967](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/manager.c#L1966-L1967)):

```c
/* src/core/unit.c:3816-3823 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
void unit_catchup(Unit *u) {
        assert(u);

        if (UNIT_VTABLE(u)->catchup)
                UNIT_VTABLE(u)->catchup(u);

        unit_cgroup_catchup(u);
}
```

```c
/* src/core/manager.c:1966-1967 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        /* Let's finally catch up with any changes that took place while we were reloading/reexecing */
        manager_catchup(m);
```

The process-exit path that does exist for other units is gone too:
`scope_enter_running` called `unit_unwatch_all_pids`,
and the queue's own comment says why scopes depend on the empty notification
([src/core/cgroup.c:2932-2935](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/cgroup.c#L2932-L2935)):

```c
/* src/core/cgroup.c:2932-2935 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
        /* Note that cgroup empty events are dispatched in a separate queue with a lower priority than
         * the SIGCHLD handler, so that we always use SIGCHLD if we can get it first, and only use
         * the cgroup empty notifications if there's no SIGCHLD pending (which might happen if the cgroup
         * doesn't contain processes that are our own child, which is typically the case for scope units). */
```

A running scope ends only through `scope_notify_cgroup_empty_event`
([src/core/scope.c:568-575](https://github.com/systemd/systemd/blob/cc6062f23cb595c172d9a007ed99d925852bfd60/src/core/scope.c#L568-L575)):

```c
/* src/core/scope.c:568-575 at cc6062f23cb595c172d9a007ed99d925852bfd60 */
static void scope_notify_cgroup_empty_event(Unit *u) {
        Scope *s = ASSERT_PTR(SCOPE(u));

        log_unit_debug(u, "cgroup is empty");

        if (IN_SET(s->state, SCOPE_RUNNING, SCOPE_ABANDONED, SCOPE_STOP_SIGTERM, SCOPE_STOP_SIGKILL))
                scope_enter_dead(s, SCOPE_SUCCESS);
}
```

Putting it together:
the zombie write succeeds and moves nothing,
`scope_enter_running` counts it and stops watching the pid,
the cgroup never becomes populated so the kernel never notifies,
and the one function that reads `populated` on demand runs only after a reload or re-execution.
This is also why `systemctl daemon-reload` clears existing stuck scopes (see "Verified workarounds").

### The same code is in the maintained lines compared

A function-body comparison through the GitHub contents API (a scratch script run on 2026-11-01)
found `scope_enter_running`,
`scope_notify_cgroup_empty_event`,
`unit_cgroup_catchup` and `pidref_verify` text-identical in `v258.12`,
`v259.10`,
`v260.6`,
`v261.4` and `v262.1`,
and `unit_attach_pids_to_cgroup` and `unit_check_cgroup_events` identical in `v259.10`,
`v260.6`,
`v261.4` and `v262.1`
(`v258.12` differs in those two by a few lines that were not analyzed).
The comparison covered those six functions;
`cg_attach`,
the pidfd helpers and `unit_pid_attachable` were not compared across lines.
The default branch (`main`,
commit `fad40b4fb1a18925e886c8b1a93e2681591b16a8`,
read 2026-11-01) has the same statements in `scope_enter_running` and `unit_attach_pids_to_cgroup`;
the only textual difference is the `/* suffix_path= */` comment from commit `ef69c63a7b` (2026-10-30).
The `v262.1` copies
([src/core/scope.c:399-418](https://github.com/systemd/systemd/blob/73612ea502d53baf9b0df4336cfc296a7ee0d524/src/core/scope.c#L399-L418)
and
[src/core/cgroup.c:2265-2271](https://github.com/systemd/systemd/blob/73612ea502d53baf9b0df4336cfc296a7ee0d524/src/core/cgroup.c#L2265-L2271),
commit `73612ea502d53baf9b0df4336cfc296a7ee0d524`) are the ones the prototype patches.

### Readings that were wrong

- The brief expected a PID that is fully gone at call time to produce the `No PIDs left` refusal and a kept failed unit.
  It does not.
  The bus call fails (`Failed to set unit properties: No such process`) and no unit exists.
  `No PIDs left` needs a process that was alive or a zombie when the manager accepted the property and was reaped before
  the start job ran.
  The natural race window is small;
  the reproduction widens it deterministically with a start job that waits for another unit
  (case "reaped before the start job").
- The kernel "commit" `8316c24ec1b77dba19ba072ca4fe251b36dc65d3` for `v7.2.11` is the annotated tag object.
  `gh api repos/gregkh/linux/git/ref/tags/v7.2.11` returns type `tag` with that sha,
  and `gh api repos/gregkh/linux/git/tags/<that sha>` dereferences it to commit
  `a2de78ee6ed8bf8cd99d177c74865a6e8c3cb6ea`.
  The same applies to systemd `v259.10`
  (tag object `940355dd...` to commit `cc6062f23cb595c172d9a007ed99d925852bfd60`).
  Permalinks use the commits.
- Open questions from the brief,
  answered:
  `cgroup_procs_write` does return success for an exiting task (the chain in "The kernel reports success"),
  and `pidref_verify` accepts a zombie (reproduced:
  the debug journal says `1 process added`).

## Verification

### Environment

- host,
  read-only census only:
  systemd 259.10-1.fc44 (`rpm -q systemd`),
  kernel 7.2.11-ogc4.1.fc44.x86_64,
  user manager.
  No transient unit was created in the host's managers.
- throwaway probe:
  rootless podman 5.8.9 on that host kernel,
  image `docker.io/cachyos/cachyos-v4:latest` (the repo's default base image) with systemd `262 (262.1-1-arch)` as
  PID 1,
  so the system manager runs as root inside the container's cgroup namespace.
  The container ran with `--memory=2g`,
  `--cpus=2`,
  `--pids-limit=1024`,
  `--network=none`,
  `--systemd=always`
  and `--security-opt label=disable`.
  The kernel is the host's 7.2.11,
  so the kernel citations apply to the observed runs.
- the 259.10 line itself was not reproduced in a throwaway.
  The Fedora 44 base image has no `systemd` package,
  and `dnf install` stalled on a mirror reset (`Curl error (56)` on `updates-released-f44`) and was stopped.
  The 259.10 coverage is the host census,
  plus the function-body comparison that shows its code equals `v262.1`'s for the six functions compared.
- why not the VM the brief asked for:
  the `mvm` MCP server failed on the one call tried (`list_vms`)
  (`Cannot find module '.../package/mcp/mvm/dist/final/node/libvirt-C2IRPclg.mjs'`;
  the directory holds `libvirt-B8wDpRpJ.mjs`,
  so the running server predates a rebuild).
  The `mvm` CLI worked,
  and a Fedora 43 VM booted (systemd 258-1.fc43,
  kernel 6.17.1-300.fc43.x86_64),
  but its guest agent runs as SELinux domain `virt_qemu_ga_t`:
  `systemctl is-system-running` answered `unknown` and `systemctl` failed with `Access denied`,
  so no `StartTransientUnit` could be issued through `mvm exec`.
  The serial-console route returned no output.
  The VM was destroyed (`mvm list` prints `no VMs found`).
- the probe image needed one drop-in:
  `dbus-broker-launch` fails in this rootless container (`launcher_run_child ... Package not installed`),
  and `busctl` cannot use the manager's private socket because it sends a `Hello` the socket rejects
  (`Invalid request descriptor`),
  so `dbus-broker.service` is overridden to run the reference `dbus-daemon`.

### Harness

The probe image is the CachyOS image plus the `dbus-daemon` drop-in:

```dockerfile
# Containerfile.run, built with: podman build --network=none --tag localhost/systemd-scope-probe:run --file Containerfile.run .
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest
FROM ${CACHYOS_IMAGE}
RUN mkdir --parents /etc/systemd/system/dbus-broker.service.d
RUN printf '[Service]\nType=notify\nExecStart=\nExecStart=/usr/bin/dbus-daemon --system --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only\n' > /etc/systemd/system/dbus-broker.service.d/probe.conf
STOPSIGNAL SIGRTMIN+3
CMD ["/usr/lib/systemd/systemd"]
```

Start a container from it:

```sh
# host: throwaway system manager, capped
podman run --detach --name scope-stock --memory=2g --cpus=2 --pids-limit=1024 --network=none \
  --systemd=always --security-opt label=disable localhost/systemd-scope-probe:run
# inside the container, run once: debug logging so the journal shows the attach path
podman exec scope-stock systemd-analyze log-level debug
```

Each case is one `podman exec scope-stock bash -c '<commands>'` and uses a shell helper that wraps the `busctl` call
shown in "Symptom".
Background processes are started with their output redirected to `/dev/null`,
because `podman exec` otherwise waits for them.
The `adopt` helper and the cases:

```sh
# helper: adopt NAME PID [EXTRA_COUNT EXTRA_ARGS...] calls StartTransientUnit with PIDs and a Description
adopt() {
  local unit="$1" pid="$2"; shift 2
  local extra_count=0
  if [ $# -gt 0 ]; then extra_count="$1"; shift; fi
  busctl call org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager \
    StartTransientUnit 'ssa(sv)a(sa(sv))' "$unit" fail "$((2 + extra_count))" PIDs au 1 "$pid" Description s repro "$@" 0
}

# control: a live process, then its death
sleep 30 >/dev/null 2>&1 & P=$!
adopt c1-control.scope $P
systemctl show c1-control.scope -p ActiveState -p SubState; cat /sys/fs/cgroup/system.slice/c1-control.scope/cgroup.events
kill $P; sleep 1.5; systemctl show c1-control.scope -p ActiveState -p LoadState

# zombie: the child of an exec'd sleep is a zombie because the new sleep never waits for it
sh -c 'sleep 0.1 & exec sleep 60' >/dev/null 2>&1 & PARENT=$!
sleep 0.5; ZOMBIE=$(ps --ppid "$PARENT" -o pid= | tr -d ' ')
adopt c2-zombie.scope "$ZOMBIE"
kill "$PARENT"; sleep 1.5      # the zombie is reparented to PID 1 and reaped
systemctl show c2-zombie.scope -p ActiveState -p SubState; cat /sys/fs/cgroup/system.slice/c2-zombie.scope/cgroup.events

# gone: reaped before the call
sleep 0.1 >/dev/null 2>&1 & P=$!; wait "$P"
adopt c3a-gone.scope "$P"

# reaped before the start job: hold the scope's start job behind a 4 s oneshot, let the process die and be reaped
systemd-run --no-block --unit=gate-a --service-type=oneshot sleep 4
sleep 0.3 >/dev/null 2>&1 & P=$!
adopt c3b-gated.scope "$P" 2 After as 1 gate-a.service Wants as 1 gate-a.service
sleep 6; systemctl show c3b-gated.scope -p ActiveState -p Result
```

### Results on systemd 262.1-1-arch, kernel 7.2.11-ogc4.1.fc44.x86_64

Control,
live process:

```text
-- after start (live sleep 122):
LoadState=loaded ActiveState=active SubState=running Result=success
  cgroup.events: populated 1 frozen 0  cgroup.procs: [122]
-- after killing the sleep:
LoadState=not-found ActiveState=inactive SubState=dead Result=success
  cgroup dir: absent
c1-control.scope: cgroup is empty
c1-control.scope: Deactivated successfully.
```

Zombie (stuck running):

```text
-- parent (exec'd sleep 60) 134, child 136:
    PID    PPID STAT COMMAND
    134     133 S    sleep
    136     134 Z    sleep <defunct>
-- after start (zombie 136 adopted):
LoadState=loaded ActiveState=active SubState=running Result=success
  cgroup.events: populated 0 frozen 0  cgroup.procs: []
-- after the parent died and the zombie was reaped:
LoadState=loaded ActiveState=active SubState=running Result=success
  cgroup.events: populated 0 frozen 0  cgroup.procs: []
c2-zombie.scope: 1 process added to scope's control group.
c2-zombie.scope: Changed dead -> running
```

Reaped before the call:

```text
Call failed: Failed to set unit properties: No such process
exit=1
LoadState=not-found ActiveState=inactive
```

Reaped before the start job (failed,
stays without `CollectMode`,
collected with it):

```text
-- after the gate released the scope:
LoadState=loaded ActiveState=failed SubState=failed Result=resources
c3b-gated.scope: PID 162 vanished before we could move it to target cgroup '/system.slice/c3b-gated.scope', skipping: No such process
c3b-gated.scope: No PIDs left to attach to the scope's control group, refusing.
c3b-gated.scope: Failed with result 'resources'.
-- still listed, without CollectMode:
● c3b-gated.scope loaded failed failed repro
-- with CollectMode=inactive-or-failed:
(empty above means collected)
c3c-gated-collect.scope: Collecting.
```

Natural race tally,
bounded:
64 adoptions per run,
sequential,
each of a `sleep` whose lifetime is one of 1,
2,
3,
5,
8,
12,
20 or 40 ms (8 repetitions each),
counted per run as refused at call time,
stuck running with `populated 0`,
and failed with `No PIDs left`.
The remainder of the accepted calls completed normally and were collected.

```text
binary                          run  refused  stuck running  failed (No PIDs left)
stock 262.1-1-arch (container 1)  1       20              6                     16
stock 262.1-1-arch                2       21              5                     11
stock 262.1-1-arch                3       24              9                     13
stock 262.1-1-arch                4       22              8                      6
v262.1 tag, unpatched build       1       14              2                     10
v262.1 tag, patched build         1       18              0                     12
v262.1 tag, patched build         2       23              0                     18
v262.1 tag, patched build         3       26              0                     12
```

Container 1 was a hand-configured container from the same image and drop-in;
the other stock runs used the baked image.
The stock binary left 28 of 256 adoptions stuck and the patched build 0 of 192.
The tally shows the shape of the host's census (stuck and failed in the same order of magnitude),
not its rate:
the watcher's timing differs,
and the run-to-run spread is wide (stuck 5 to 9 on the stock binary).

### Catalogs

Works cleanly:

- a live process:
  running,
  `populated 1`,
  ends when the process ends (control).
- a process reaped before the call:
  a bus error,
  no unit,
  nothing to clean up.
- `CollectMode=inactive-or-failed` collects a scope that failed with `No PIDs left`.
- `systemctl stop NAME.scope` ends a stuck scope (exit 0).
- `systemctl daemon-reload` ends every stuck scope (see "Verified workarounds").

Fails,
by variant:

- stuck running:
  a zombie at attach time gives `active (running)`,
  `populated 0`,
  empty `cgroup.procs`,
  no end.
- failed `resources`:
  a process reaped between the property being accepted and the start job gives `No PIDs left`,
  and the failed unit stays without `CollectMode`.
- bus refusal:
  `Failed to set unit properties: No such process` or `Process with ID N does not exist.` Not a leak,
  but a caller that adopts without handling the error loses the adoption.

### The 2026-11-27 census: cargo-shadow's own scopes on this host

The round of issue 6576 first saw this state in `cargo-shadow`'s test scopes,
and issue 6578 asked for a census,
a reproduction and a count.
Census taken at 2026-11-27T07:43:26-05:00:

```sh
systemctl --user list-units 'cargo-shadow-*.scope'
```

listed 12 units,
all `LoadState=loaded`,
`ActiveState=active`,
`SubState=running`,
`Result=success`,
`TasksCurrent=0`,
`CollectMode=inactive-or-failed`,
activated between 03:03:54 and 07:31:23 the same day.
Each one's `cgroup.events` read `populated 0` and its `cgroup.procs` was empty,
and each one's only journal line was `Started [systemd-run] <command>.` Eleven of them ran `/usr/bin/true`;
one ran `/usr/bin/sh -c "sleep 30 & echo $$! > .../pid; sleep 30"` under a test scratch folder.
None of them is a unit the issue's other two journal lines name:
the nine `Failed with result 'resources'` lines (02:22:59 to 04:44:50)
and the six `PID <n> vanished before we could move it` lines (03:30:54 to 04:44:50)
name units that are not in the loaded list.
That is the "reaped before the start job" case in section `The 2026-11-27 census: cargo-shadow's own scopes on this host`:
the launcher was gone when the manager ran the start job,
the scope failed,
and `CollectMode=inactive-or-failed` freed it.
So those lines are a different matter,
not this leak.

The count comes from the same journal:
between 2026-11-27T00:00 and 07:45 the user manager started 11360 distinct `cargo-shadow-*.scope` units
(`journalctl --user --output=json` over that window,
`jq` selecting `USER_UNIT`),
so 12 of 11360 starts were left loaded and empty,
about one in a thousand.

#### The adopted process here is the launcher, not the program

`cargo-shadow` starts every external command as `systemd-run --user --scope --unit=<name> ... -- <program>`,
and the process the manager attaches is the `systemd-run` launcher,
which waits for the start job to complete before it execs the program.
So a program that ends at once does not reach the race by itself:
2000 starts of `/usr/bin/true` through the real bounded runner with a 120 second bound left
0 units before the caller-side fix,
because the launcher was alive when the manager wrote its id.
What reaches it is the runner killing that launcher while the start job is still running
(a bound that passes,
or a test that kills its wrapper):
the launcher is a zombie at the manager's write,
`cg_attach` returns success without moving it,
the group never becomes populated,
and the empty notification never comes.
Most of the 12 were `/usr/bin/true` for exactly that reason:
the test's bound passed while the launcher was still asking the manager.

The user manager on this host accepts that adoption directly,
which is how the controls plant the state without waiting for the race.
On 2026-11-27,
systemd 262.2-1-arch and kernel 7.3.5-2-cachyos,
a process that was a zombie when its parent had not reaped it was adopted with:

```sh
busctl --user call org.freedesktop.systemd1 /org/freedesktop/systemd1 \
  org.freedesktop.systemd1.Manager StartTransientUnit 'ssa(sv)a(sa(sv))' \
  <name>.scope fail 3 PIDs au 1 <zombie pid> Description s probe \
  CollectMode s inactive-or-failed 0
```

The unit answered `LoadState=loaded`,
`ActiveState=active`,
`SubState=running`,
`Result=success`,
`TasksCurrent=0`,
`CollectMode=inactive-or-failed`,
and its `cgroup.events` read `populated 0`:
the same state as the 12,
made on purpose in a unit of the test's own.

#### The shape that makes the race common, and the count before and after

300 starts through the real bounded runner of `/usr/bin/true`,
8 worker threads,
a bound of 40 ms (the run kills its launcher while the manager is starting the scope),
counted by asking the manager whether each unit the run's own trace named is still loaded 500 ms after the last start:

```text
before the caller-side fix (the retire step removed):  34 of 300 left
after it (two runs, alternating around the before run):  0 of 300, 0 of 300
```

At 25 ms the same shape left 4 of 300 before the fix;
at 15 ms and below it left 0 of 300,
because the kill lands before the launcher has asked the manager for the scope,
and at 120 seconds it left 0 of 2000,
because the launcher is then never killed.
A stop of one unit that stayed loaded and empty like that took 4 to 5 ms.

#### What cargo-shadow does now

The run makes one last look at the unit it started,
on every path that ends a run:
a normal end,
a bound that passes,
a refusal after the program started,
and a launcher that is gone
(`retire` in `package/cargo-shadow/cli/src/control_group_retire.rs`,
called from `stop_everything` in `bounded_run_end.rs`).
The look asks the manager to stop the unit only when the group never held a process;
a group that held one has already told the manager it emptied,
and a group that still has a member keeps its unit and the run says why.
The look is answered from the kernel and it is what keeps the ordinary run free of a program start:

- A `populated 1` line keeps the unit,
  and the run says so:
  the member may still write,
  the refusal's report names it,
  and a manager stop would kill it;
  a member that joins after the look is killed by such a stop with nothing printed.
- An absence counts only when `absence_is_verified` holds,
  the same check the stop accepts,
  so that unit was collected and nothing is asked.
  An absence that cannot be verified keeps the unit,
  and the run says so.
  A `populated` read that failed is reported.
  The two errors an absence answers are read differently:
  `ENODEV` is the kernel taking the group's own files away,
  which it does only for a group that holds no task,
  so that unit is the manager's to free;
  `ENOENT` is a name that is not there,
  and it is the group's absence only when the group's directory is gone as well
  ("Which absence means what",
  measured on 2026-11-27).
- A `populated 0` line is the proof that no member is left,
  and `pids.peak` then says whether any process was ever counted in the group.
  A group that held one changed its `populated` line,
  which is the change the manager watches (`unit_watch_cgroup` at `src/core/cgroup.c:2011` of systemd 262.2)
  and ends the unit on (`scope_notify_cgroup_empty_event` at `src/core/scope.c:566`),
  so that run asks nothing.
  That notification can be lost,
  and then a scope that has held a process stays loaded with no member and no warning.
  The three paths that lose it are in systemd 262.2,
  the manager this host runs:
  an inotify queue overflow is skipped without a rescan (`src/core/cgroup.c:3234` to `3236`);
  a watch that could not be added is logged (`src/core/cgroup.c:2038` to `2045`)
  and the caller ignores the failure (`(void) unit_watch_cgroup(u)` at `src/core/cgroup.c:2161`);
  and a re-execution or reload drops the watches,
  reads `cgroup.events` once when it catches up (`manager_catchup` at `src/core/manager.c:1905`,
  called at `src/core/manager.c:2128`,
  which calls `unit_catchup` at `src/core/unit.c:3850` to `3857`,
  reading through `unit_cgroup_catchup` at `src/core/cgroup.c:4020` to `4033`),
  and adds the watch back only when the unit is realized again,
  from a queue the event loop dispatches after that read (`src/core/manager.c:3667`),
  through `unit_realize_cgroup_now` and `unit_update_cgroup` at `src/core/cgroup.c:2594`
  and `(void) unit_watch_cgroup(u)` at `src/core/cgroup.c:2161`
  (`unit_invalidate_cgroup` at `src/core/cgroup.c:3981` to `3999`,
  queued from `src/core/unit-serialize.c:367` to `380`).
  So a scope whose catch-up read saw it populated,
  and that empties before its watch is added again,
  changes its `populated` line with no event queued for it,
  and this path never ends that unit.
  None of the three has been reproduced here,
  and what the step buys is the ordinary case,
  never a promise that the manager always ends an empty scope.
  A group that never held one is the leftover this step exists for,
  and only that run asks:

```sh
systemctl --user --no-ask-password stop <name>.scope
```

A unit the manager had already collected is not a refusal:
`systemctl` answers exit status 5 (`EXIT_NOTINSTALLED`) for a unit it does not load,
and that is read as the collected unit it is,
so one question settles both cases
(the twelve stops of collected units measured on 2026-11-27 all answered 5).
A stop the manager refuses for another reason is a warning naming the exact command that ran,
with the flags it carried,
and the manager's own first line,
because the run already proved that no writer is left;
the unit is housekeeping after the proof,
not part of it.
The question keeps one bound (`RETIRE_BOUND`,
five seconds),
and a request the bound kills is given a measured grace (100 ms) to be reaped before the note is built:
the wait asks `try_wait` once every `DISCOVERY_POLL` (5 ms),
so a killed `systemctl` was reaped 5.069852 ms after the kill at the median and 5.079702 ms at the longest over five kills
in a scope capped at one core on 2026-11-27,
and 5.079712 ms and 5.145821 ms with the same scope throttled to a `CPUQuota` of 2%,
which is twenty polls in 100 ms.
The control that holds that bound allows the run around it one second more,
and no more:
the helper process it starts,
run on its own with a scope of its own around it,
took 5068 to 5079 ms from start to exit on 2026-11-27,
which is the five seconds,
the grace the reap actually used (about 5 ms) and 63 to 74 ms of process start and one scoped run.
Five seconds of slack let a bound raised by three seconds at the call site pass;
one second of slack does not.

The cost,
measured 2026-11-27 through builds of this branch and alpha.11's release binary,
interleaved in the same rounds with a byte-identical copy of alpha.11 as the control,
four arms,
six rounds,
on a trivial shadow call of four scoped runs:

```text
before this change:  ratio to alpha.11 2.431 (1.912 to 3.597), +36.8 ms per scoped run
                     control          0.993 (0.916 to 1.271)
after it:            ratio to alpha.11 0.874 (0.518 to 2.115)
                     control          0.993 (0.916 to 1.271)
```

That is four stop questions and up to one `LoadState` question per trivial call before,
and none after
(counted through a `systemctl` that logs every call and then runs the real one).
A waited `systemctl --user stop` of a collected unit cost 5.4 ms median (twelve calls on 2026-11-27,
started and waited for with nothing in front of the real `systemctl`;
range 4.4 to 11.1 ms) and a spawned one 2.1 ms median (range 1.5 to 2.8 ms,
timed to the moment the child exists),
which is why nothing of the sort is left on the ordinary path.

The directory the manager removes on collection would be the most direct fact,
but it arrives too late to gate anything:
measured 2026-11-27,
the directory was still present when the run looked,
and it went 0.7 ms to 307 ms after the `populated 0` the run had just read.
The manager removes it when the unit becomes inactive (`unit_prune_cgroup` at `src/core/cgroup.c:2828`,
called from `unit_notify` at `src/core/unit.c:2787`),
which is after the empty event,
which the run has already seen.

A recovery reads such a unit as what it is:
`query` (`src/control_group_records.rs`) finds the scope's directory present and its `cgroup.events` at `populated 0`,
and answers `Membership::Gone`.
The manager's active state does not enter that answer,
so a unit it left `active (running)` is still an ended run for the journal.
The controls `a_recovery_reads_a_loaded_empty_scope_as_gone`,
`a_scope_that_never_held_a_process_is_retired`,
`a_scope_that_held_a_process_is_left_to_the_manager`,
`a_scope_that_holds_a_member_keeps_its_unit_and_the_run_says_so`,
`an_absence_that_cannot_be_verified_keeps_the_unit_and_the_run_says_so`,
`a_populated_read_that_fails_is_reported`,
`a_group_without_a_pids_peak_file_is_asked_about_once`,
`a_member_is_read_before_the_peak_and_its_unit_is_kept`,
`a_group_whose_directory_is_gone_is_not_asked_about`,
`a_peak_read_failure_tells_a_missing_file_from_a_group_that_went_away`,
`a_removed_group_reads_as_gone_with_either_error`,
`the_one_question_is_bounded_and_its_killed_program_is_reaped`,
`the_question_keeps_the_bound_it_promises`,
`a_killed_program_is_reaped_within_the_grace_at_the_polls_the_code_makes`,
`a_retire_the_manager_refuses_is_reported_with_the_command_that_ran`
and one per run-ending path
(`a_run_that_ends_by_itself_retires_its_scope_unit`,
`a_run_whose_bound_passes_retires_its_scope_unit`,
`a_refused_run_retires_its_scope_unit`,
`a_run_whose_launcher_is_gone_retires_its_scope_unit`,
`a_run_whose_stop_is_not_shown_empty_still_asks_for_its_unit`) hold this,
and `an_ordinary_run_asks_the_manager_nothing` holds the cost.
`a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error`
reads the warning from the real standard error of a fresh process that makes the run,
so a change that removed the printing and kept the words would fail there.
Each was run with its guard taken out and each failed:
the look answered `EmptiedWithoutAProcess` whatever the kernel said,
and the reap grace was zero,
which failed `a_scope_that_held_a_process_is_left_to_the_manager`,
`an_ordinary_run_asks_the_manager_nothing`,
`an_absence_that_cannot_be_verified_keeps_the_unit_and_the_run_says_so`,
`a_populated_read_that_fails_is_reported`
and `the_one_question_is_bounded_and_its_killed_program_is_reaped`.
The stop itself removed leaves the planted unit `loaded`.
The controls that keep a live writer still see their writer in the scope and leave its unit alone.

On 2026-11-27 the seven edits a release read of `0.1.5-alpha.13` listed as ones no control would catch
were each applied once,
run,
and restored
(the read argued them from `git grep` and applied none).
Each turned its control red:

- `Ok(_) | Err(_)` in the `pids.peak` arm to `Ok(_) => EmptiedWithoutAProcess, Err(_) => EmptiedAfterAProcess`:
  `a_group_without_a_pids_peak_file_is_asked_about_once`.
- reading `pids.peak` before `populated` and asking on its failure:
  `a_member_is_read_before_the_peak_and_its_unit_is_kept`.
- calling the retirement only when the stop's outcome is `Ok`:
  `a_run_whose_stop_is_not_shown_empty_still_asks_for_its_unit`.
- removing the `eprintln!` of the warning:
  `a_run_whose_retire_is_refused_prints_the_warning_on_its_own_standard_error`.
- raising `RETIRE_BOUND`:
  `the_question_keeps_the_bound_it_promises`.
- making `Collected` ask:
  `a_group_whose_directory_is_gone_is_not_asked_about`.
- dropping the `NODEV` half of `is_the_group_being_gone`:
  `a_removed_group_reads_as_gone_with_either_error`.

#### Which absence means what, measured on 2026-11-27

A read of `cgroup.events` can fail because the group is not there,
and the kernel has two answers for that.
The round that closed the alpha.15 window read the kernel's source and concluded
that no lookup ever sees a group's directory without its control files in it;
the release that was merged read the same source and concluded the opposite.
Neither had observed it,
so this round measured it on this host (kernel 7.3.5-2-cachyos,
systemd 262.2),
inside a delegated scope of its own,
with a program of two threads that makes and removes child groups of that scope and nothing else:
one thread reads a child's `cgroup.events` through a new open,
the way the look does,
and the other makes the group,
or removes it.
Each iteration records what the read answered and whether the child's directory was there before it and after it,
because only one of those two orders can answer the question:
a directory that is made during a read cannot be un-made by it,
so "there before" is the strict side for a creation,
and a directory that is removed during a read cannot come back,
so "there after" is the strict side for a removal.

```text
creation, 300 iterations, 3090 reads:
  `ENOENT` with the directory there before the read     0
  `ENOENT` with the directory there after the read     73   (the group appeared during the read: a stale answer)
  `ENODEV`                                              0
  first sight of the new directory held `cgroup.events`   300 of 300
        (a listing of the directory in 88 iterations, the successful read itself in the other 212)

removal, one read of an open `cgroup.events` per attempt, 300 iterations, 3655 reads:
  read before the removal                               `populated 0` every time
  `ENODEV`, directory there before the read            293
  `ENODEV`, directory gone before the read              76
  read of the same open file after the removal answered  `ENODEV` in 300 of 300

removal, a new open for every read (the look's own read), 300 iterations:
  `ENODEV`                                              77
  `ENOENT`                                             325

removal, a new open for every read and the directory check the look makes right after it, 300 iterations, 3525 reads
(the same arm run a second time gave the same four counts):
  reads that answered `ENODEV`                          24
  of those, the directory check found the directory there  20
  of those, the directory check found it gone                4
  reads that answered `ENOENT`                         299
  of those, the directory check found the directory there    0
```

A control for the counting itself:
the same creation arm against a plain directory and a file written after it,
which is the state the release assumed the kernel makes,
counted `ENOENT` with the directory there 1640 times in 7946 reads over 300 iterations,
so an arm that counts nothing sees nothing because the kernel does not do it,
not because the count is blind.

What the counts settle:

- The creation row is not produced.
  A new group's directory and files become visible together
  (the control group root is created deactivated,
  `KERNFS_ROOT_CREATE_DEACTIVATED` at `kernel/cgroup/cgroup.c:2184` at v7.3.5,
  and `cgroup_mkdir` activates the whole subtree under one write lock,
  `kernfs_activate` at `:6157` after `css_populate_dir` at `:6146`;
  `kernfs_iop_lookup` answers nothing for a node that is not active,
  `fs/kernfs/dir.c:1266`).
  The answer the release gave that row is kept for a kernel that shows it,
  and this host is not one.
- The removal row is produced,
  and it is the row the kernel answers for a group it is removing.
  The files go before the directory in one removal (`css_clear_dir` at `kernel/cgroup/cgroup.c:6361`,
  `kernfs_remove` at `:6362`),
  and a file opened before that and read after it answers `ENODEV` (`kernfs_seq_start` at `fs/kernfs/file.c:166`).
  The kernel removes a group only when it holds no task (`:6333` of the same file),
  so a unit behind that read is one the manager is freeing:
  the answer is the collected unit alpha.14 gave,
  and the directory check is not made for it,
  because the directory is measured to be there while the group is already going away,
  and a check that asked would print that the unit may be left loaded while the manager is removing it in 20 of 24 samples.
- `ENOENT` on the look's read is the group's absence:
  the directory check found the directory there in 0 of 299 samples.
  The same check is what the peak read needs,
  and there it is live:
  a group whose parent does not enable the pids controller has no `pids.peak` file at all.

#### A directory that was never made reads as a collected scope

A launcher that exits before the manager has made the scope's group leaves a third state beside
"populated" and "collected":
a unit that is loaded while the directory the run would read is not there.
The look reads `populated_at(group.directory())` and takes `ENOENT` for a group the manager removed
(`collected_or_unproven` in `package/cargo-shadow/cli/src/control_group_retire.rs`),
and `absence_is_verified` asks only whether this process still sees the same cgroup namespace and the same
parent directory.
Both hold in that state,
so the look answers `Collected`,
which asks the manager nothing and prints nothing,
and whatever the unit was is left loaded.

The read is what a control settles,
on 2026-11-27:
`control_group_retire_scope_not_made_yet_tests` in `package/cargo-shadow/cli/src/`
starts a real scope with a real member in it,
reads its own directory first (the warning says the unit keeps its member),
then points the same look at a path in the same slice that nothing made.
That look answers no warning,
logs no `systemctl` call,
and the unit reads `ActiveState=active` afterwards.
The control was shown red once:
with `Ok(()) => Emptiness::Collected` replaced by an `Unproven` answer it failed on
`a scope whose directory was never made is reported as a unit that may be left loaded`.

The run-level occurrence is not measured here.
A stand-in `systemd-run` that exits before the manager makes the scope showed it once in a release read of
`0.1.5-alpha.13` and again in one of `0.1.5-alpha.14`:
of two scoped runs of one call,
one asked and warned and one asked nothing and said nothing,
and both units were left loaded and empty.
That harness is a stand-in and its transcript is scratch,
so it says the state is reachable and not how often;
the directory it read as absent was there when the units were inspected afterwards,
and that is the window this state lives in.

What a fix needs:
a fact that tells "the group was never made" from "the manager removed it",
since the directory's absence is the same answer for both.
Two exist:
asking the manager whether the unit is still loaded
(`systemctl --user show <unit> --property=LoadState --value`),
which the alpha.12 release asked and a later release removed because it cost a scoped run a program start
(see the cost paragraph of "What cargo-shadow does now"),
or a record the run makes of the group it made,
so that an absent directory afterwards is a group the manager collected
and an absent directory with no such record is one that was never made.
The second keeps the ordinary path free of program starts,
and it needs that record to reach the look,
which lives in `src/bounded_run_end.rs` and `src/control_group_retire.rs`;
the first is a change of that step's cost,
not of its correctness.
Until one of them is chosen,
the sentence in `README.md` that a group which is gone was collected
holds for a group the manager removed and not for one that was never made.

#### The test that left one, found and closed (2026-11-27)

The reopen of issue 6578 owed the name of a test:
its round's last run of the whole suite,
threaded,
left one unit,
and no single module and no single test reproduced it.
The description says which command made the scope.
`systemd-run` builds `Description` from its own name and the command line it was given
(`src/run/run.c` at `v262.1`,
the `strjoin` at line 3012),
and the program is the one `find_executable` resolved,
so `[systemd-run] /usr/bin/true` is a launcher whose program was the bare name `true`.
No ordinary run of the shadow starts `true`:
the user's command is `cargo`,
the install step's calls are `cargo update` and `cargo metadata`,
and the `cargo-shadow-` prefix of a scope unit name is made only by `ControlGroup::plan`
(the lean service and timer units take the same prefix from `lean_service_units.rs`).
`true` is what the package's own tests start.

The test is
`round_thirteen_tests::a_wrapper_killed_between_the_launcher_spawn_and_its_record_is_recovered_conservatively`
(`package/cargo-shadow/cli/src/round_thirteen_tests.rs`).
Its fixture runs `output_within(Command::new("true"))` and is held in `after_launch_for_test`,
so the journal holds the scope record and no launcher record.
The test then kills the wrapper,
so no process of the run is left to call `stop_everything`,
and it kills the launcher itself.
When that kill lands before the manager writes the launcher's id into `cgroup.procs`,
the manager attaches a process that is already exiting,
and the unit is the state this file is about.
It lands often:
two runs of that one test on 2026-11-27 each left
`cargo-shadow-*.scope loaded active running [systemd-run] /usr/bin/true`,
`TasksCurrent=0`,
`populated 0`,
an empty `cgroup.procs`,
and one journal line,
`Started [systemd-run] /usr/bin/true.`

The test no longer kills the launcher.
A wrapper killed in that window leaves its launcher running,
which is what a signal to a wrapper leaves,
so the launcher is alive when the manager attaches it,
its control group is populated,
and the program's exit is the empty transition the manager ends and collects the unit on.
The test waits,
bounded,
until the recorded launcher process is gone,
so the recovery is still asked only after no member is left,
and it lists the `cargo-shadow-*.scope` units before and after,
failing naming the unit its own journal recorded where one is left.
Measured:
two runs of that test with the kill still in place each left one such unit,
the second of them caught by that control,
and three runs after the change passed and left none.

What a killed wrapper still leaves when the launcher dies with it,
no process of the run can end;
the options for that are `doc/planning/cargo-shadow-a-scope-unit-a-killed-shadow-leaves.md`.

This branch closes the test's path.
A unit a killed wrapper leaves is still nobody's to retire when the wrapper's launcher dies with it,
and the options for that are the proposal above.
The test support's own guard (`TestScope::drop` in `src/cgroup_test_support.rs`) stops a scope's
control group and retires no unit,
so a test that fails while its launcher is still entering the scope can leave the same state,
and it stands as it is because no control was found that makes that way out happen on purpose.

#### What was tried and did not work, or was not chosen

- Leaving the scope to the manager:
  this file's root cause is that the manager never gets an event for it,
  and nothing else re-checks a running scope.
- `CollectMode=inactive-or-failed` alone:
  it frees a unit only once it becomes inactive or failed,
  and a stuck scope never does.
- `systemctl --user daemon-reload`:
  it ends every stuck scope (see "Verified workarounds"),
  but it re-reads every unit file of the manager,
  and a run must not clear other sessions' scopes.
- `RuntimeMaxSec` on the scope:
  it bounds how long the stuck unit lives and then fails it,
  which still leaves a unit for the whole bound and changes its result.
- Writing `1` to `cgroup.freeze` of the empty scope:
  it did work (the manager re-read `populated` on the `cgroup.events` change and collected the unit),
  and it needs no process,
  but it depends on the inotify watch a missed notification does not prove is there,
  so the code asks the manager to stop the unit instead.
  That probe ran on 2026-11-27 and the unit was `not-found` before the write could be undone.

What a run cannot do is fix the manager:
the prototype patch in this file is the manager's side,
and the caller-side step in section `What was tried and did not work, or was not chosen` removes the unit the manager left behind.
### Link verification method

`verify-links` (scratch,
not in the repo) opened each commit-pinned line-range link in `agent-browser`
(dedicated session) and checked that the highlighted rows' `data-line-number` values were exactly the cited range
and that each row's text equalled the same line of the local file the excerpt was copied from.
All 35 line-range links in the scripts passed in one full run on 2026-11-01
(systemd `cc6062f2` and `73612ea5`,
kernel `a2de78ee`,
`docs/CONTRIBUTING.md` and the bug form at `fad40b4f`).
Issue and pull-request links were loaded the same way and checked for the quoted text on the page
(and inside the anchored comment for the three comment permalinks).
All seven of those page checks passed in the same run.
The text-fragment links could not be confirmed to scroll to the quote in the headless browser
(GitHub renders those pages client-side and the fragment did not scroll),
so for them only the presence of the exact quoted text on the loaded page is confirmed.

## Prototype fix

Constraints 1 to 5 hold or soft-hold (see "Upstream filing decision"),
so constraint 6 was prototyped.

### Setup

- disposable clone:
  `gh repo clone systemd/systemd <fresh mktemp directory> -- --depth 1 --branch v262.1`;
  the clone's `origin` is `https://github.com/systemd/systemd.git` and `HEAD` is
  `73612ea502d53baf9b0df4336cfc296a7ee0d524`,
  the commit the `v262.1` tag dereferences to.
- build image:
  the repo's default CachyOS image plus the build tools (recipe in the fenced block after this list).
- build,
  a stated real job in a capped container with no network (commands in the fenced block after this list).
  The bare target name `systemd` is ambiguous between an executable and a library,
  so the target is `./systemd:executable`.
  The unpatched build ran 644 ninja steps;
  the patched rebuild recompiled only `scope.c` and relinked `libsystemd-core-262.so`.
- run:
  a container from the probe image whose PID 1 is the built binary
  (`--volume <clone>/build:/probe-build:ro ... /probe-build/systemd`),
  which resolves its own `libsystemd-core-262.so` and `libsystemd-shared-262.so` through `$ORIGIN`
  (the image's tools keep using the packaged `...-262.1-1.so` libraries).
  `readlink /proc/1/exe` printed `/probe-build/systemd` and `/proc/1/maps` listed the built `libsystemd-core-262.so`.
- the unpatched build is the control for the build and mount method:
  it reproduces the stuck scope exactly like the packaged binary.

```dockerfile
# Containerfile.build, built with: podman build --memory=2g --cpu-quota=200000 --tag localhost/systemd-scope-probe:build --file Containerfile.build .
ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos-v4:latest
FROM ${CACHYOS_IMAGE}
RUN pacman -Sy --noconfirm --needed meson ninja gperf python-jinja python-pyelftools
```

```sh
# host: configure and compile the unpatched v262.1 manager, capped at 8 GiB and 4 CPUs, no network
podman run --rm --memory=8g --cpus=4 --network=none --security-opt label=disable \
  --volume <clone>:/src:rw --workdir /src localhost/systemd-scope-probe:build \
  meson setup build -Dprefix=/usr -Dmode=release -Dman=disabled -Dhtml=disabled -Dtranslations=false \
  -Dtests=false -Dfuzz-tests=false -Defi=false -Dbootloader=disabled -Dukify=disabled -Dkernel-install=false
podman run --rm --memory=8g --cpus=4 --network=none --security-opt label=disable \
  --volume <clone>:/src:rw --workdir /src localhost/systemd-scope-probe:build \
  meson compile -C build -j 4 ./systemd:executable
# host: run the built manager as PID 1 of a probe container
podman run --detach --name scope-patched --memory=2g --cpus=2 --pids-limit=1024 --network=none --systemd=always \
  --security-opt label=disable --volume <clone>/build:/probe-build:ro \
  localhost/systemd-scope-probe:run /probe-build/systemd
```

### The patch

One call,
inside `scope_enter_running` after the pids are unwatched,
reusing the existing `unit_cgroup_catchup` that the reload path uses
(it is declared in `src/core/cgroup.h`,
so the change touches one file):

```diff
--- a/src/core/scope.c
+++ b/src/core/scope.c
@@ -417,6 +417,11 @@
         /* Unwatch all pids we've just added to cgroup. We rely on empty notifications there. */
         unit_unwatch_all_pids(u);
 
+        /* Writing a PID to cgroup.procs succeeds without moving anything if the process is already
+         * exiting (a zombie nobody reaped yet), so the cgroup might be empty by now and then the kernel
+         * will never send an empty notification for it. Check explicitly once. */
+        unit_cgroup_catchup(u);
+
         return 1;
 
 fail:
```

Why it is sound:
the kernel updates `populated` synchronously inside the migration that the write performs,
so after a write that moved a live task `populated` is already 1 and the check removes the scope from the empty queue;
after a write that moved nothing it is 0 and the check queues the normal empty handling,
which ends the scope through `scope_notify_cgroup_empty_event` exactly as when a process exits right after attaching.
The queue is dispatched from the event loop,
so the start job still completes and the scope then stops.
`unit_cgroup_catchup` also queues an out-of-memory check
(`unit_add_to_cgroup_oom_queue`,
harmless but broader than needed);
a narrower alternative is to export `unit_check_cgroup_events` and call that,
at the cost of touching `cgroup.c` and `cgroup.h` as well.

### Results, before and after

- zombie case,
  unpatched build:
  stuck,
  identical to the packaged binary.
- zombie case,
  patched build:

```text
-- after start (zombie 120 adopted):
LoadState=not-found ActiveState=inactive SubState=dead Result=success
  cgroup dir: absent
Started repro.
c2-zombie.scope: cgroup is empty
c2-zombie.scope: Deactivated successfully.
c2-zombie.scope: Changed running -> dead
c2-zombie.scope: Collecting.
```

- control,
  patched build:
  a live process still gives `populated 1` and the scope ends when the process ends.
- natural tally,
  patched build:
  stuck running 0 in all three runs (the table in "Results on systemd 262.1-1-arch"),
  and the `No PIDs left` failures are unchanged in kind,
  as expected:
  that is the reaped-before-start path,
  which this patch does not touch and which fails the scope correctly.
- reaped-before-start case,
  patched build:
  still `failed`,
  `Result=resources`,
  `No PIDs left`.

Limits of this prototype:
upstream's own test suite was not run (its integration tests need `mkosi` virtual machines);
only the system manager as root was exercised,
not the user manager the host uses (the code path is the same function);
scopes with `User=` (the `SCOPE_START_CHOWN` route into the same function) and `Delegate=yes` were not exercised;
one distribution build and one kernel were used.

## Verified workarounds

The first four were run in the stock `262.1-1-arch` container (system manager) on 2026-11-01;
the fifth is caller-side handling of the errors the "gone" case printed.
None was run against the host's real user manager.

- `systemctl daemon-reload` ends every stuck scope.
  After adopting a zombie,
  `daemon-reload` left the scope `inactive`,
  `LoadState=not-found`,
  with `Collecting.` in the journal.
  Mechanism:
  the reload path runs `unit_cgroup_catchup` for every unit (see "Nothing in systemd re-checks").
  Tradeoffs:
  it is a cleanup,
  not prevention,
  and stuck scopes come back at the adoption rate;
  a reload re-reads every unit file of that manager
  (for the user manager,
  use `systemctl --user daemon-reload`),
  and its cost on the host's manager with thousands of stuck scopes was not measured;
  it does not clear failed `No PIDs left` units (those stay `failed`).
  A first probe that ran `daemon-reload` before the `stop` and `RuntimeMaxUSec` probes collected all three test scopes at
  once and invalidated the other two;
  each probe now uses its own scope.
- `systemctl stop NAME.scope` on a scope whose `cgroup.events` says `populated 0` ends it (exit 0,
  `inactive`).
  Tradeoffs:
  the consumer must check `populated` after the start job completes (a live adoption has `populated 1`),
  and a check-then-stop pair races with a process that is being moved in;
  re-read `populated` immediately before the stop.
- `CollectMode=inactive-or-failed` as a property of the adopted scope
  (`CollectMode s inactive-or-failed` in the property array;
  the property count rises by one)
  makes the failed `No PIDs left` units disappear on their own (`Collecting.` in the journal).
  Tradeoffs:
  it does not help the stuck-running scopes,
  and it removes the failed record that is otherwise the only per-process evidence besides the journal.
- `RuntimeMaxUSec t 4000000` bounds the stuck state:
  after 4 s the scope was `failed`,
  `Result=timeout`.
  Tradeoffs:
  the bound applies to legitimate adoptions as well,
  so a long-lived adopted process is stopped at the limit (the manager stops the scope's processes),
  the stuck scope still lives for the whole bound,
  and the result is a `failed` unit that needs `CollectMode` to disappear.
- `RuntimeMaxSec=` on the launcher's own command line was run against this host's user manager and against a
  guest's on 2026-11-30,
  which is the user-manager arm the probe in section `Verified workarounds` did not have.
  A scope whose control group had emptied stayed `loaded active running` with no member
  (the manager's watch on it was missing,
  so no empty notification reached it),
  and the manager ended it at the deadline it was given:
  `Scope reached runtime time limit. Stopping.` and `Failed with result 'timeout'.`,
  then the unit was unloaded,
  because `cargo-shadow` passes `--collect` on every scope (`CollectMode=inactive-or-failed`),
  so no `failed` unit is left to tidy.
  The deadline is armed when the scope starts and reads no control-group event,
  which is why it reaches this state at all.
  What it costs is the property's own tradeoff above:
  a program left in the scope is stopped at the deadline,
  and the unit lives for the whole deadline before it.
  `cargo-shadow` composes the value from the call's bound and the two waits its own stop spends,
  through `Bound::scope_runtime_max`.
  The guest record for it is the one the package keeps:
  `package/cargo-shadow/cli/doc/the-scope-deadline-shown-in-a-guest-under-a-user-manager.md`.
- handle the bus refusals (`No such process` and `Process with ID N does not exist.`) as "the process is gone" and
  skip the adoption.
  Tradeoff:
  that loses nothing,
  but it does not address stuck or failed scopes.

## What does not work

- The `mvm` MCP tools and the Fedora VM,
  for the reasons in "Environment".
- `busctl` against `/run/systemd/private`:
  the private socket rejects `Hello`.
- `dbus-broker` in this rootless container.
- Checking that the process is not a zombie (`/proc/<pid>/stat` state `Z`) immediately before adopting
  narrows the window but cannot close it:
  the process can exit between the check and the kernel write.
  It was not measured here and is not a verified workaround.
- Expecting the scope to end when the zombie is reaped:
  the pid watch was dropped at `unit_unwatch_all_pids`,
  and the reaping produces no cgroup event.
- Expecting `RuntimeMaxUSec` or `CollectMode` to prevent the stuck state:
  they only bound or tidy it.

## Upstream filing decision

Default policy is do not file.
The six-constraint walk:

1.  Is it really upstream's fault?
    Partly,
    which is a soft yes.
    The kernel behavior is intentional and documented by its own comment (see "The kernel reports success").
    systemd's contribution is the assumption that a successful `cgroup.procs` write means a populated cgroup,
    and the lack of any path that ends a running scope whose cgroup is empty and never changes.
    A maintainer could answer that the caller handed PID 1 a process that was already exiting,
    and a maintainer stated a related principle:
    "clients need to wait for the "Job" object returned by StartUnit() to signal completion before they can assume the
    processes that shall be part of the scope are actually part of it"
    ([pull request 42910, comment](https://github.com/systemd/systemd/pull/42910#issuecomment-4913164922),
    on a different bug:
    a stop request during `SCOPE_START_CHOWN`).
    That statement does not cover a scope left running forever after the job completed.
2.  Can upstream fix it?
    Yes.
    The prototype is one call and the code path is not architecturally constrained.
3.  Are they supporting this use case?
    Soft yes.
    The implemented `PIDs` setting is used by systemd's own components:
    a pull request in this area describes libvirt,
    machined and PID 1 creating a scope for a leader process
    ([pull request 20577](https://github.com/systemd/systemd/pull/20577#:~:text=now%20the%20scope%20and%20machine%20is%20in%20active%20but%20no%20leader%20process%20exist)),
    and a logind session scope hit the refusal in a test
    ([issue 24040](https://github.com/systemd/systemd/issues/24040#:~:text=No%20PIDs%20left%20to%20attach%20to%20the%20scope)).
    The maintainer's stated rule for the same symptom class was "this should be fixed in pid1,
    not worked around in machined"
    ([pull request 20577, comment](https://github.com/systemd/systemd/pull/20577#issuecomment-930276498)).
    Against that,
    `PIDs` is not listed for scopes in `man/org.freedesktop.systemd1.xml` ("Scope Unit Objects") or in
    `docs/TRANSIENT-SETTINGS.md` ("Scope Unit Settings") at `v259.10`,
    so a maintainer could call it internal API
    (`rg` for the word `PIDs` in both files found only an unrelated sentence).
4.  Would the repo welcome the contribution?
    Not as an agent-written filing,
    so this constraint fails for the draft in "Draft".
    `docs/CONTRIBUTING.md` at `fad40b4fb1a18925e886c8b1a93e2681591b16a8` allows AI help but says
    ([lines 69-71](https://github.com/systemd/systemd/blob/fad40b4fb1a18925e886c8b1a93e2681591b16a8/docs/CONTRIBUTING.md?plain=1#L69-L71)):
    "You must speak for yourself.
    Do not let an AI agent open pull requests or post for you.
    Write issues,
    review comments,
    and posts to the systemd-devel mailing list yourself."
    and
    ([lines 82-84](https://github.com/systemd/systemd/blob/fad40b4fb1a18925e886c8b1a93e2681591b16a8/docs/CONTRIBUTING.md?plain=1#L82-L84)):
    "The first time maintainers find that you let AI communicate for you,
    or that you posted AI-written text without reviewing it,
    you get a warning.
    The second time,
    you are banned from the project."
    So an agent must not open the issue or the pull request,
    and a human who files must write the text in their own words;
    the draft is a fact sheet for that human,
    not text to paste.
    Other intake facts:
    blank issues are enabled;
    the bug form asks for the systemd version (required),
    distribution,
    kernel,
    architecture,
    component,
    and the expected,
    unexpected and reproduction texts;
    bugs are tracked only for the two most recently released major versions
    ([`docs/CONTRIBUTING.md` lines 16-17](https://github.com/systemd/systemd/blob/fad40b4fb1a18925e886c8b1a93e2681591b16a8/docs/CONTRIBUTING.md?plain=1#L16-L17)
    and the form's
    [line 15](https://github.com/systemd/systemd/blob/fad40b4fb1a18925e886c8b1a93e2681591b16a8/.github/ISSUE_TEMPLATE/bug_report.yml?plain=1#L15)),
    which on 2026-11-01 are 262 and 261
    (`v262.1` was published 2026-10-16;
    `v261.4`,
    `v260.6`,
    `v259.10` and `v258.12` on 2026-10-17).
    The host's 259.10 is outside that window,
    so a filing would cite 262.1.
5.  Will they likely fix it?
    Soft yes.
    The maintainers added the `No PIDs left` refusal for the sibling symptom
    ([pull request 21163](https://github.com/systemd/systemd/pull/21163),
    commit `8d3e4ac7cd37200d1431411a4b98925a24b7d9b3`)
    after the lead maintainer wrote that a scope left active with no leader process
    ([comment](https://github.com/systemd/systemd/pull/20577#issuecomment-929481551))
    "looks like a bug in PID1's scope unit management".
    The follow-up fix for the refusal's regression recorded the limitation that a process which is gone after a delegated
    attach cannot be told apart
    ([pull request 21298](https://github.com/systemd/systemd/pull/21298#:~:text=all%20processes%20to%20attach%20are%20gone%20in%20the%20meantime)).
    No documented won't-fix or stated non-goal was found,
    and no maintainer declined this specific request.
6.  Has a minimal fix been prototyped?
    Yes (section "Prototype fix"):
    one call,
    verified against the zombie reproduction before and after
    (stuck running before,
    ended and collected after) and against a natural-race tally (28 of 256 stuck on the stock binary,
    0 of 192 patched).
    Not run:
    upstream's test suite.

Decision:
do not file as written.
Constraint 4 blocks an agent-authored issue or pull request under the project's written policy,
and filing is the poster's decision either way.
If the owner chooses to report it,
they would write the issue themselves from the facts in this file,
cite `v262.1`,
and consider attaching the prototype as a patch they have read and can explain
(the policy requires that they understand and own it).

### Duplicate and prior-art searches

All run on 2026-11-01 with `gh search issues` and `gh search prs`,
`--repo systemd/systemd --limit 15`,
open and closed state,
through a script that printed number,
state,
update date and title per result.

- issues:
  `No PIDs left to attach to the scope's control group` (2 results,
  both closed:
  #24040 and #21297);
  `unit_attach_pids_to_cgroup` (3 closed results:
  #21297,
  #6045 and #6875);
  no results for `scope zombie PIDs StartTransientUnit`,
  `StartTransientUnit exiting process scope`,
  `scope running populated 0`,
  `transient scope never garbage collected`,
  `scope stays active no processes empty cgroup`,
  `scope_enter_running`,
  `AttachProcessesToUnit zombie`,
  `scope empty cgroup notification missed`,
  `cgroup.procs write exiting task success` and `PIDs property scope already exited process`.
- pull requests,
  the same twelve queries:
  #24039 (merged,
  a stray `%m` in the refusal message),
  #21309 (closed),
  #42910 (closed),
  #29232 (merged),
  #23639 (merged),
  #21298 (merged),
  #20577 (closed),
  #6932,
  #8125 and #12419 (merged).
  The other queries returned no results.
- read in full:
  pull request #21163 (adds the `No PIDs left` refusal;
  its only comment asks a reporter to test),
  #20577 (the machined symptom and the maintainer's "fix it in pid1" comments),
  #21298 (a regression of the refusal for delegated user-manager attaches),
  #42910 (a stop request during the chown helper),
  and issues #24040 (a logind test that hit the refusal in a race with a `getty` restart,
  closed 2022-07-30 after two comments about the test),
  #21297 (the regression #21298 fixed),
  #6045 and #6875 (2017 reports about processes migrating to a PAM session scope).
  None describes a scope left running by a zombie,
  and none proposes a post-attach `populated` check.
  Nothing there adds to a report beyond this file's reproduction,
  source trace and prototype.
- the exact symptom (a scope `active (running)` with `populated 0` after a successful attach) has no existing issue,
  so a human filing would open a new one.

### Work in progress

Run on 2026-11-01:

- open pull requests matching `scope`,
  `cgroup empty`,
  `transient scope`,
  `StartTransientUnit`,
  `zombie` or `PIDs scope`:
  104 distinct candidates
  (the `scope` search is capped at 100 results,
  so it can miss some);
  seven touch the files named in the root cause
  (#44504,
  #43844,
  #43885,
  #43866,
  #43461,
  #43692,
  #37180);
  their diffs mention the root-cause functions only in unrelated ways
  (#43885 uses `pidref_verify` in a new component,
  #43866 calls `cg_attach` in tests),
  and none changes `scope_enter_running`,
  `unit_attach_pids_to_cgroup` or the empty-cgroup path.
- commits since 2026-10-01 through `gh api repos/systemd/systemd/commits?path=<file>&since=...`:
  on `src/core/scope.c`,
  `ef69c63a7b` (comment style) only;
  on `src/core/cgroup.c`,
  `ef69c63a7b` and `e530bd0368` (an invocation-id helper);
  on `src/basic/pidref.c`,
  `8fed4ce43f` (an array free helper);
  on `src/core/dbus-scope.c`,
  `ef69c63a7b`;
  on `src/basic/pidfd-util.c`,
  none.
  There is recent maintainer activity in `src/core/cgroup.c`,
  but not on this path.
- branches on `systemd/systemd`:
  9,
  none matching `scope|cgroup|zombie|empty|pidref|transient`.
  Forks were not searched.
- claims of work:
  none in the issues and pull requests read;
  #24040 is closed.

### Out-of-scope check

`.out-of-scope/` held 11 files on 2026-11-01
(`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`);
`rg --ignore-case --count 'systemd|cgroup'` over the directory printed nothing,
so no exemption applies.

### Risk to the poster

This file makes no recommendation to file.
Filing is the poster's decision,
and the written policy makes it a personal one:
a first violation (text an AI wrote,
or an unreviewed AI post) is a warning,
a second is a ban from the project,
and the account is the poster's.
A reproduction,
a source trace and a prototype lower the risk of a low-effort judgment and do not remove it.

Trust and blocklist search,
repository `systemd/systemd`,
default branch commit `fad40b4fb1a18925e886c8b1a93e2681591b16a8`,
2026-11-01:

- the repository tree (8503 entries) has no path matching `vouch`,
  `denounce`,
  `blocklist`,
  `allowlist` or `trusted-list`.
  It does have `.github/workflows/*`,
  `.github/CODEOWNERS`,
  `docs/CODE_OF_CONDUCT.md`,
  `AGENTS.md` and `CLAUDE.md`.
- `rg` over all 16 workflow YAML files and `CODEOWNERS` for
  `vouch|denounce|blocklist|blacklist|banned|lock-threads|stale|close-issue|auto-close`
  matched only label-handling variable names in `labeler.yml`.
- the only workflow triggered by `issues:` is `issue-labeler.yml`,
  which labels by the form's Component field;
  `claude-review.yml` triggers on pull request events,
  not on issues.
- not searched:
  organization-level lists outside the repository,
  and forks.

The filer must check the live repository again on the day of posting.

### Readiness check

Run on 2026-11-01 against the commits named in each item.
An item that did not run says so.

1.  Latest release and other maintained lines:
    reproduced on `262.1-1-arch` (release `v262.1`,
    published 2026-10-16) and on a build of the `v262.1` tag;
    `v259.10` only through the host census (no throwaway run);
    `v261.4`,
    `v260.6` and `v258.12` were not run.
    For `v261.4`,
    `v260.6` and `v259.10` the six functions compared are text-identical to `v262.1`'s
    (the function-body comparison in "Root cause"),
    which is code evidence,
    not a reproduction.
2.  Prior art in the touched code:
    done (see "Duplicate and prior-art searches").
    The stated reason for the current refusal is that a scope must not be activated when its PIDs are gone
    (pull request 21163);
    this report extends that principle to a process that is gone but still has a pid.
3.  Intake:
    read the bug form,
    the template configuration,
    `docs/CONTRIBUTING.md` and its AI policy (constraint 4).
    Fields only the poster can answer:
    none are invented here.
    There is no "I am working on a fix" checkbox in the bug form.
    No pull request template exists (`.github/pull_request_template.md` returned 404 and the tree search found none);
    the policy requires a human to open any pull request.
4.  Automation on a new filing:
    `issue-labeler.yml` labels by component;
    no trust,
    auto-close or lock workflow was found (search recorded in "Risk to the poster").
5.  Day-of re-runs:
    the duplicate search,
    the work-in-progress check and the trust search were run on 2026-11-01
    and must be run again on the day of any posting.
    The cited code exists on the default branch (`fad40b4f`,
    2026-11-01).
6.  The draft's reproduction was run as written:
    the block was extracted from this file by a script (which also checks that the fact sheet in "Draft" contains the
    identical block) and run unmodified in a fresh container;
    the output is recorded in "Draft".
7.  Runnable by others (a minimal repository with a CI workflow):
    not run.
    Blocker:
    the target's policy forbids an agent posting,
    and the repository would carry the poster's account name and need GitHub Actions under the owner's account;
    it is the follow-on step only if the owner decides to report.
8.  Verdict:
    not ready to file as written,
    and no recommendation to file.
    The blocking item is constraint 4 (the policy requires the poster to write the report),
    which an agent cannot clear.
    What clears it:
    the owner writes the issue.

### Draft

Kept as a record and a fact sheet;
marked do not file as-is.
The reproduction block was extracted from this file and run unmodified in a fresh container.

```sh
# draft-reproduction: as root on a booted systemd system (tested: 262.1, system manager, kernel 7.2.11)
sh -c 'sleep 0.1 & exec sleep 60' >/dev/null 2>&1 & parent=$!
sleep 0.5
zombie=$(ps --ppid "$parent" -o pid= | tr -d ' ')
ps -o pid,ppid,stat,comm -p "$zombie"
busctl call org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager \
  StartTransientUnit 'ssa(sv)a(sa(sv))' repro.scope fail 2 PIDs au 1 "$zombie" Description s repro 0
kill "$parent"; sleep 1.5
systemctl show repro.scope -p ActiveState -p SubState -p Result
cat /sys/fs/cgroup/system.slice/repro.scope/cgroup.events
```

Output of that block in a fresh `localhost/systemd-scope-probe:run` container (2026-11-01):

```text
    PID    PPID STAT COMMAND
     99      97 Z    sleep <defunct>
o "/org/freedesktop/systemd1/job/262"
ActiveState=active
SubState=running
Result=success
populated 0
frozen 0
```

~~~md
Do not file as-is: an AI agent wrote this fact sheet, and the project's policy requires the poster to write the issue.

Title: A transient scope started with PIDs naming an exiting process stays active (running) forever with an empty cgroup

Labels: set by the bug form

systemd version: 262.1 (the host runs 259.10-1.fc44; the six functions compared are identical in 259.10, 260.6,
261.4 and 262.1)
Distribution and kernel: CachyOS container with systemd 262.1-1 as PID 1 on kernel 7.2.11-ogc4.1.fc44.x86_64
Architecture: x86_64
Component: systemd

Expected: the scope ends when its processes are gone, as it does when a process exits right after being attached.

Seen: StartTransientUnit with PIDs naming a process that is already a zombie succeeds. The scope is
active (running), cgroup.events says "populated 0", cgroup.procs is empty, and the scope never ends. The debug
journal says "1 process added to scope's control group."

Cause: cg_attach() writes the pid to cgroup.procs. The kernel returns success without moving a task that has
PF_EXITING set (kernel/cgroup/cgroup.c, cgroup_migrate_add_task). unit_attach_pids_to_cgroup() counts the write as
an attached process, and scope_enter_running() sets SCOPE_RUNNING and calls unit_unwatch_all_pids() ("We rely on
empty notifications there."). The cgroup never becomes populated, so cgroup.events never changes and the inotify
watch never fires. unit_check_cgroup_events() is the only reader of "populated" and runs only from the inotify
handler and from unit_cgroup_catchup() (reload and re-execution), so "systemctl daemon-reload" ends such scopes.

Reproduction (root, system manager):

```sh
# draft-reproduction: as root on a booted systemd system (tested: 262.1, system manager, kernel 7.2.11)
sh -c 'sleep 0.1 & exec sleep 60' >/dev/null 2>&1 & parent=$!
sleep 0.5
zombie=$(ps --ppid "$parent" -o pid= | tr -d ' ')
ps -o pid,ppid,stat,comm -p "$zombie"
busctl call org.freedesktop.systemd1 /org/freedesktop/systemd1 org.freedesktop.systemd1.Manager \
  StartTransientUnit 'ssa(sv)a(sa(sv))' repro.scope fail 2 PIDs au 1 "$zombie" Description s repro 0
kill "$parent"; sleep 1.5
systemctl show repro.scope -p ActiveState -p SubState -p Result
cat /sys/fs/cgroup/system.slice/repro.scope/cgroup.events
```

Observed: ActiveState=active, SubState=running, Result=success, populated 0.

Suggested fix: after unit_unwatch_all_pids() in scope_enter_running() (src/core/scope.c), check once whether the
cgroup is populated and queue the empty handling if it is not, for example by calling unit_cgroup_catchup(u). Tested
on a v262.1 build: the reproduction then shows the scope ended and collected, a live process still keeps it
running, and the "No PIDs left" path for a process reaped before the start job is unchanged.

Related: a process reaped between StartTransientUnit and the start job fails the scope with "No PIDs left to attach
to the scope's control group, refusing." (added by commit 8d3e4ac7cd37, pull request 21163). That is correct and
unchanged.
~~~
