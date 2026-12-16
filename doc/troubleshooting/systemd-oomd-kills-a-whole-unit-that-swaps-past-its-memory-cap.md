# systemd 262 with systemd-oomd: a unit capped on memory and not on swap grows to tens of gibibytes of swap, and the daemon kills the whole unit

Status:
unapproved and non-final.
A Pi round wrote this on 2026-12-08 and the owner declares completion,
and a second round of the same day gave every figure the line that printed it
and closed the door a scope a round makes had left open.
What is done:
the daemon's kept lines of an incident are quoted,
the path from this machine's own configuration to the kill is walked with systemd 262's documentation and the running kernel's source,
three arms of a unit in a throwaway guest show the two settings that stop it,
and the door a scope a round makes had left open is closed by one paragraph every brief carries.
What is checked:
each quotation below was compared with its file by a script,
the guest's lines are quoted from its kept output,
the frames' control fails on all three frames before they name the scope's swap cap,
and the repository linter and a rendered read cover this page.
What is open:
nobody has re-run the incident's own shape,
rounds of more than two hours holding tens of gibibytes of swap,
and the daemon's own act on a unit that carries `MemorySwapMax=` has not been seen,
though the setting is now what a run's unit and every scope a round makes are started with.

## Symptom

Two Pi rounds were killed whole at 13:39 on 2026-12-08,
by `systemd-oomd` rather than by the kernel's own killer.
Each unit was capped at 8 GiB of memory with no swap cap,
and the two units are,
as the manager names them:

```text
pi-git-policy-cli-the-starting-and-watching-test-files-name-no-program-file.service
pi-git-policy-cli-twenty-four-items-move-into-the-files-of-the-folders-that-need-them-and-nine-pairs-of-folders-stop-using-each-other.service
```
What each unit held is the line that printed it:
the user manager's closing line for the first says `8G memory peak, 90G memory swap peak`,
and the same line for the second says `8G memory peak, 77.4G memory swap peak`
(`journalctl --user --output=cat --since "2026-12-08 13:30" --until "2026-12-08 13:45"`,
read again for each unit alone with `--output=short-iso --no-hostname`).
The machine's own totals,
on every line the daemon printed,
are 66,219,859,968 bytes of memory,
which is 61.7 GiB,
and 203,658,616,832 bytes of swap,
which is 189.7 GiB;
the highest swap in use the daemon names is 203,645,546,496 bytes,
189.66 GiB of that total.
Each round,
a run of more than two hours,
was lost with every process in it.
Every other round on the machine ran on a host that was swapping.

A giga- and a gibibyte were mixed in the record this one replaces,
and the same mixing is what made its two figures disagree with the daemon's:
the session's brief of 2026-12-08 called 203,658,616,832 bytes of swap "203 GiB"
by dividing the daemon's bytes by a thousand million,
where the total is 203.7 GB and 189.7 GiB.
No line holds 86.2 and 88.2 as two units' figures either:
they are two of the 179 marks of the one unit that held 90G,
printed as it rose and again as it died.
Every figure on this page is now the line's own,
and each says which line printed it.

The daemon's kept lines cover 13:30 to 13:41 and mark one unit 179 times (`journalctl --unit=systemd-oomd.service --output=cat --no-pager`;
`grep -c '^Marked '` on the kept file read 179).
The first mark is quoted here whole,
and then one of the last:
its `87.6G` is the same unit already being killed,
not a second unit's figure.
Every line of them is the daemon's own:

```text
Considered 228 cgroups for killing, top candidates were:
	Path: /user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-git-policy-cli-the-starting-and-watching-test-files-name-no-program-file.service
		Swap Usage: 86.2G
Marked /user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-git-policy-cli-the-starting-and-watching-test-files-name-no-program-file.service for killing due to memory used (59699806208) / total (66219859968) and swap used (193338363904) / total (203658616832) being more than 90.00%
```

```text
Considered 226 cgroups for killing, top candidates were:
	Path: /user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-git-policy-cli-the-starting-and-watching-test-files-name-no-program-file.service
		Swap Usage: 87.6G
Marked /user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/pi-git-policy-cli-the-starting-and-watching-test-files-name-no-program-file.service for killing due to memory used (61267554304) / total (66219859968) and swap used (198475259904) / total (203658616832) being more than 90.00%
```

The unit ended whole,
and what ended with it is everything the round had:
the driver's `node`,
Pi,
and every command the agent had started.
The daemon's own marks are what shows the end happening:
the last four of the 179 print `90G`,
`87.6G`,
`84.5G` and `81.6G` for the unit as its processes went,
and the manager's closing line for it then names the peak it reached,
`90G memory swap peak`.
A run folder without `summary.json` then refused a resume with `SessionFileUnreadableError`,
cause `ENOENT`,
so even the record of what the lost run had done was gone.

This is a standing state and not a rare one.
At 13:41 the session read sixteen running rounds' units:
fifteen held between 0.0 and 0.3 GiB of `MemorySwapCurrent`,
one sat at `MemoryCurrent` 8.0 GiB,
its cap,
with 2.9 GiB of swap,
and every one of the sixteen read `MemorySwapMax: infinity`.

## Root cause

Four facts put together produce the kill,
and each is documented on its own.

### A memory cap does not cap swap

`MemoryMax=` bounds resident memory,
and a unit that reaches it may still swap ([systemd.resource-control(5),
`MemoryMax=`](https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#:~:text=If%20memory%20usage%20cannot%20be%20contained%20under%20the%20limit%2C%20out%2Dof%2Dmemory%20killer%20is%20invoked%20inside%20the%20unit.),
of 262):

```text
Specify the absolute limit on memory usage of the executed processes in this unit. If memory usage cannot be contained under the limit, out-of-memory killer is invoked inside the unit.
```

Swap has a setting of its own,
and with none given the cgroup's swap is unlimited ([systemd.resource-control(5),
`MemorySwapMax=`](https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#:~:text=Specify%20the%20absolute%20limit%20on%20swap%20usage%20of%20the%20executed%20processes%20in%20this%20unit.)):

```text
Specify the absolute limit on swap usage of the executed processes in this unit.
```

The kernel's own record of the two files says the same ([cgroup-v2,
`memory.max`](https://docs.kernel.org/admin-guide/cgroup-v2.html#:~:text=If%20a%20cgroup%E2%80%99s%20memory%20usage%20reaches%20this%20limit%20and%20can%E2%80%99t%20be%20reduced%2C%20the%20OOM%20killer%20is%20invoked%20in%20the%20cgroup.),
and [cgroup-v2,
`memory.swap.max`](https://docs.kernel.org/admin-guide/cgroup-v2.html#:~:text=anonymous%20memory%20of%20the%20cgroup%20will%20not%20be%20swapped%20out)):

```text
Memory usage hard limit.  This is the main mechanism to limit
memory usage of a cgroup.  If a cgroup’s memory usage reaches
this limit and can’t be reduced, the OOM killer is invoked in
the cgroup.
```

```text
memory.swap.max ... The default is “max”.
Swap usage hard limit.  If a cgroup’s swap usage reaches this
limit, anonymous memory of the cgroup will not be swapped out.
```

With no `MemorySwapMax=`,
the cgroup's `memory.swap.max` is `max`,
so a child that allocates past `MemoryMax` has its anonymous pages written to swap for as long as the machine's swap holds out.
That is how a unit capped at 8 GiB came to hold the `90G memory swap peak` its manager printed for it.

### Every slice of this account's user manager is a candidate for the daemon's kill

`systemd-oomd` acts only on cgroups whose unit,
or one of whose ancestors,
sets `ManagedOOMSwap=` or `ManagedOOMMemoryPressure=` to `kill` ([systemd.resource-control(5),
`ManagedOOMSwap=`](https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#:~:text=When%20set%20to%20kill%2C%20the%20unit%20becomes%20a%20candidate%20for%20monitoring%20by%20systemd%2Doomd.),
and [systemd-oomd.service(8)](https://www.freedesktop.org/software/systemd/man/262/systemd-oomd.service.html#:~:text=Cgroups%20of%20units%20with%20ManagedOOMSwap%3D%20or%20ManagedOOMMemoryPressure%3D%20set%20to%20kill%20will%20be%20monitored.)).
On this machine a user generator marks every slice of the user manager so:

```text
# /usr/lib/systemd/user-generators/cachyos-oomd-generator
# Mark all slices of the user manager as systemd-oomd kill candidates.
cat > "$1/slice.d/10-oomd-per-slice-defaults.conf" <<CONF
# Automatically generated by cachyos-oomd-generator
[Slice]
ManagedOOMSwap=kill
ManagedOOMMemoryPressure=kill
ManagedOOMMemoryPressureLimit=80%
CONF
```

```text
$ cat /run/user/1000/systemd/generator/slice.d/10-oomd-per-slice-defaults.conf
# Automatically generated by cachyos-oomd-generator
[Slice]
ManagedOOMSwap=kill
ManagedOOMMemoryPressure=kill
ManagedOOMMemoryPressureLimit=80%
```

The same marking ships for `system.slice` (`/usr/lib/systemd/system/system.slice.d/10-oomd-per-slice-defaults.conf`),
so this is the distribution's choice and not a setting a round made.

### The daemon picks the descendant cgroup holding the most swap and kills all of it

`oomd.conf(5)` gives the swap rule,
its default and the order of its candidates ([oomd.conf(5),
`SwapUsedLimit=`](https://www.freedesktop.org/software/systemd/man/262/oomd.conf.html#:~:text=starting%20from%20the%20ones%20with%20the%20highest%20swap%20usage)):

```text
Sets the limit for memory and swap usage on the system before systemd-oomd will take action. If the fraction of memory used and the fraction of swap used on the system are both more than what is defined here, systemd-oomd will act on eligible descendant control groups with swap usage greater than 5% of total swap, starting from the ones with the highest swap usage. Which control groups are monitored and what action gets taken depends on what the unit has configured for ManagedOOMSwap=. ... Defaults to 90%.
```

`Defaults to 90%` is the number in the daemon's own line in section `The daemon picks the descendant cgroup holding the most swap and kills all of it`,
`being more than 90.00%`,
and the candidate order is the `top candidates` list,
whose first row is the marked unit.

What the action does to the chosen cgroup is not a per-process kill ([systemd-oomd.service(8)](https://www.freedesktop.org/software/systemd/man/262/systemd-oomd.service.html#:~:text=will%20select%20a%20cgroup%20to%20terminate%2C%20and%20send%20SIGKILL%20to%20all%20processes%20in%20it)):

```text
If the configured limits are exceeded, systemd-oomd will select a cgroup to terminate, and send SIGKILL to all processes in it. Note that only descendant cgroups are eligible candidates for killing; the unit with its property set to kill is not a candidate (unless one of its ancestors set their property to kill). Also only leaf cgroups and cgroups with memory.oom.group set to 1 are eligible candidates; see OOMPolicy= in systemd.service(5).
```

So a round's unit is a leaf cgroup under the slice that carries the marking,
it was chosen for holding the most swap of 226 to 228 candidates,
and it was terminated as a cgroup.

### The kernel's own kill of one process ends the unit too, because the default policy is `stop`

The incident never reached the kernel's killer,
because a swap that is unbounded lets the daemon act first.
A unit that does reach both caps has the second half of the same defect ([systemd.service(5),
`OOMPolicy=`](https://www.freedesktop.org/software/systemd/man/262/systemd.service.html#:~:text=If%20set%20to%20continue%20and%20a%20process%20in%20the%20unit%20is%20killed%20by%20the%20OOM%20killer%2C%20this%20is%20logged%20but%20the%20unit%20continues%20running.),
of 262):

```text
This setting takes one of continue, stop or kill. If set to continue and a process in the unit is killed by the OOM killer, this is logged but the unit continues running. If set to stop the event is logged and the unit’s processes are terminated cleanly by the service manager. If set to kill and one of the unit’s processes is killed by the OOM killer the kernel is instructed to kill all remaining processes of the unit too, by setting the memory.oom.group attribute to 1; also see kernel page Control Group v2. In case of both stop and kill, the service ultimately ends up in the oom-kill failed state after which Restart= may apply. ... Defaults to the setting DefaultOOMPolicy= in systemd-system.conf(5) is set to, except for units where Delegate= is turned on, where it defaults to continue.
```

`stop` is the default.
A kernel kill of the one process that ran past both caps would therefore still cleanly terminate the driver and Pi with it,
and the run would be lost with nothing left in its folder.
`kill` is worse:
it sets `memory.oom.group` to 1,
which the kernel documents as "all tasks belonging to the cgroup or to its descendants (if the memory cgroup is not a leaf cgroup) are killed together or not at all" ([cgroup-v2,
`memory.oom.group`](https://docs.kernel.org/admin-guide/cgroup-v2.html#:~:text=all%20tasks%20belonging%20to%20the%20cgroup%20or%20to%20its%20descendants)).

### Which process the kernel kills inside a cgroup at both caps

The kernel picks one process by its badness,
whose baseline is the memory the process holds,
resident and swapped,
plus its page tables ([`mm/oom_kill.c` at tag `v7.3`,
lines 225 to 229](https://github.com/torvalds/linux/blob/v7.3/mm/oom_kill.c#L225-L229);
the source was read at that tag,
which is the line this machine's `7.3.6-3-cachyos` comes from):

```text
	 * The baseline for the badness score is the proportion of RAM that each
	 * task's rss, pagetable and swap space use.
	 */
	points = get_mm_rss_sum(p->mm) + get_mm_counter_sum(p->mm, MM_SWAPENTS) +
		mm_pgtables_bytes(p->mm) / PAGE_SIZE;
```

The score that becomes the badness is a proportion of the process's memory,
as userspace sees it ([proc_pid_oom_score_adj(5)](https://man7.org/linux/man-pages/man5/proc_pid_oom_score_adj.5.html#:~:text=The%20units%20are%20roughly%20a%20proportion%20along%20that%20range%20of)):

```text
The badness heuristic assigns a value to each candidate task ranging from 0
(never kill) to 1000 (always kill) to determine which process is targeted.
The units are roughly a proportion along that range of
allowed memory the process may allocate from,
based on an estimation of its current memory and swap use.
```

So the victim is the biggest process in the cgroup,
and `oom_score_adj` is only added to that.
On 2026-12-08 the sizes were not close (the session's reading,
at 13:41,
of the unit that was marked but not yet killed):

```text
13:41 in that unit: memory.stat anon 7564 MiB, file 0, shmem 0; one process 'python3 -' (an inline script started by the round's agent through bash, age 196 s) VmRSS 7437 MiB and VmSwap 2789 MiB; Pi 220 MiB; the driver's node 201 MiB.
13:41:40 the session sent SIGTERM to that one process by its PID after checking its command line and control group; the unit read 164 MiB of memory and 199 MiB of swap after it, and stayed active.
```

An adjustment of the unit's `oom_score_adj` would not separate the driver from its agent's commands:
systemd sets it on every process the unit executes,
children inherit it,
and the kernel adds it to a baseline the driver cannot change.
Lowering it far enough to protect the driver would protect the runaway child too,
and `OOMScoreAdjust=-1000` would make the whole unit unkillable by the kernel's killer,
which moves the kill to another unit rather than to the command.
This machine's user manager already runs a user unit's processes at `oom_score_adj` 200 (`systemd-run --user --scope -- cat /proc/self/oom_score_adj` printed `200` on 2026-12-08),
so a round's unit is already a likelier victim than a system service,
and no further adjustment is wanted.

## Verification

Host:
`systemd 262 (262.2-1-arch)`,
kernel `7.3.6-3-cachyos`.
The arms below ran in a throwaway `mvm` libvirt guest,
Ubuntu 24.04,
`systemd 255 (255.4-1ubuntu8.18)`,
two vCPUs,
2048 MiB,
with a 512 MiB swap file of the guest's own,
because a probe that needs a service manager runs in a guest and never against this machine's manager.
`MemorySwapMax=` arrived in systemd 232 and `OOMPolicy=` in 247,
so 255 carries both words,
though it is not the version the incident met.

The unit is started with the driver's own resource words and small caps,
so the proof allocates a few tens of mebibytes:

```sh
# in the guest, as root
systemd-run --system --unit=pi-oom-proof-a --expand-environment=no \
  --property=RuntimeMaxSec=120 --property=MemoryMax=48M --property=MemorySwapMax=48M \
  --property=CPUQuota=100% --property=TasksMax=64 --property=IOWeight=1 \
  --property=OOMPolicy=continue \
  -- /bin/bash /root/arm-unit.sh 400
```

Three of the words are not the driver's,
and each difference is deliberate:
`--system` for `--user`,
because the guest's root manager has no user session a command can reach,
no `--slice=agent-work.slice`,
which this machine's slice does not exist for in the guest,
and no `--wait`,
because the arm has to be read while it runs.
`/root/arm-unit.sh` is the unit's main process:
it starts `python3` as one child,
waits for it,
prints the status it read,
and sleeps twelve seconds before ending.
The child allocates 8 MiB at a time and stops at 400 MiB if nothing kills it.

The arm that works,
`MemorySwapMax=48M` with `OOMPolicy=continue`:

```text
--- while the unit runs ---
active
MainPID=1296
OOMPolicy=continue
MemoryCurrent=651264
MemorySwapCurrent=229376
MemoryMax=50331648
MemorySwapMax=50331648
--- waiting for the unit to end ---
left the active state at round 10 with inactive
Result=success
--- the unit journal ---
Started pi-oom-proof-a.service - /bin/bash /root/arm-unit.sh 400.
CHILD_PID=1297
pi-oom-proof-a.service: A process of this unit has been killed by the OOM killer.
/root/arm-unit.sh: line 6:  1297 Killed                  python3 /root/arm-child.py "$1" > /root/arm-child.log 2>&1
CHILD_EXIT_STATUS=137
MAIN_STILL_RUNNING=yes
CHILD_LOG_TAIL:
child holds 72 MiB
child holds 80 MiB
child holds 88 MiB
MAIN_REACHED_THE_END=yes
pi-oom-proof-a.service: Deactivated successfully.
```

The child died between 88 and 96 MiB held,
which is the 48 MiB of memory plus the 48 MiB of swap.
The memory cap alone would have let it swap for hundreds of mebibytes more,
as the control arm shows.
The unit read `active` while it ran and `Result=success` at its end,
so the kernel's kill cost the command and not the run,
and the main process read `137` from its own `wait`.

The control arm,
the same words without either property:

```text
arm B2: the same unit words without MemorySwapMax and without OOMPolicy, in a unit of its own so the journal is clean
sample 2: MemoryCurrent=46477312 MemorySwapCurrent=0
sample 3: MemoryCurrent=50139136 MemorySwapCurrent=38797312
sample 6: MemoryCurrent=50257920 MemorySwapCurrent=157454336
sample 9: MemoryCurrent=50331648 MemorySwapCurrent=277217280
sample 12: MemoryCurrent=50016256 MemorySwapCurrent=387903488
sample 22: MemoryCurrent=659456 MemorySwapCurrent=454656
PEAK MemoryCurrent=50331648 bytes, PEAK MemorySwapCurrent=387903488 bytes
OOMPolicy=stop
MemorySwapMax=infinity
Result=success
CHILD_EXIT_STATUS=0
child reached its own ceiling of 400 MiB without being killed
pi-oom-proof-b2.service: Deactivated successfully.
```

The child was never killed.
It sat at the 48 MiB memory cap and 387,903,488 bytes,
about 370 MiB,
of swap,
which is the incident's own shape at the size of a guest,
and the unit ended on its own terms with the child's success.
On a machine whose swap total is 203,658,616,832 bytes,
which is 189.7 GiB,
that shape is what a round held before the daemon killed it.

A third arm gives the swap cap of the first arm without `OOMPolicy=`,
so the manager's default applies:

```text
arm C: the swap cap of arm A without OOMPolicy, so the manager default stop applies
--- while the unit runs ---
failed
Result=oom-kill
OOMPolicy=stop
MemoryMax=50331648
MemorySwapMax=50331648
--- the unit journal ---
Started pi-oom-proof-c1.service - /bin/bash /root/arm-unit.sh 400 0.05.
CHILD_PID=1571
pi-oom-proof-c1.service: A process of this unit has been killed by the OOM killer.
pi-oom-proof-c1.service: Failed with result 'oom-kill'.
```

`CHILD_EXIT_STATUS` never appears:
the manager terminated the main process as well,
which is exactly what a run lost to this looks like from inside its own unit.

What a run's agent reads when a command is killed this way is the shell's line and a status.
The guest printed `Killed` and the main process read `137`:
a process killed by `SIGKILL` has no exit code,
so a caller resolves the standard `128 + signal`.
Pi's own bash tool does the same and marks the result an error (`dist/core/tools/bash.js:133` and `:337` of `@earendil-works/pi-coding-agent` 1.8.0,
which prints `Command exited with code 137`).
A round therefore reads a killed command rather than a lost run,
and the package's frames now tell it so.

What was not verified:

- the same arms under systemd 262;
  only 255 ran them,
  and 262 is the version the host and the incident met;
- a command killed by the kernel inside a unit or a scope that carries the new words:
  the words are taken by a unit and by a scope on this machine,
  but no kill has been seen under them;
- the daemon's own act on a unit that carries `MemorySwapMax=`,
  which the arm makes unreachable,
  because the kernel kills inside the cgroup long before the machine's swap reaches 90%.

## Verified workarounds

### The unit's own words: cap the swap at the memory value and keep the unit alive

```sh
--property=MemoryMax=8G \
--property=MemorySwapMax=8G \
--property=OOMPolicy=continue
```

`MemorySwapMax=` takes the same string as `MemoryMax=`,
so the unit's whole allowance is twice the value its request already carries,
and no second number exists to keep in step.
A run given more memory gets more swap with it.
The measurement beside the choice is the incident's own:
fifteen healthy units held 0.0 to 0.3 GiB of swap at an 8 GiB cap,
the two runaways' units reached a swap peak of `90G` and `77.4G`,
which is what each unit's own closing line in the user manager's journal prints for it,
and the control arm above shows an unbounded unit sitting at 370 MiB of swap in a 2 GiB guest.

Tradeoffs,
each stated:

- A unit at both caps has one process killed.
  `OOMPolicy=continue` keeps the unit running and the driver reads a killed child,
  which is the wanted behaviour for a command an agent wrote.
  The same policy on a unit whose whole answer is a measurement would let it report a number taken beside a dead arm,
  so the probe unit of the search keeps the default and ends rather than writing that number.
- A command that needs more than the unit's memory value of swap is now killed.
  No run measured here came near that:
  the largest healthy reading was 0.3 GiB at an 8 GiB cap.
- A unit whose main process the kernel picks still ends,
  because its main process is gone.
  The driver is 201 MiB and Pi 220 MiB against a runaway child's 7.4 GiB resident,
  so the kernel's choice by size protects them,
  and this page records the sizes.
- Already-running units keep the words they were started with.
  An installed unit file (`pi-plugins-refresh.service`) takes the new words only when its install step runs again:
  `mise run //package/pi-shared/subagent-driver:pi-plugins-rebuild-unit -- --install`.

A unit started after the merge takes them,
read here rather than taken from a report:
the round that wrote this section read its own unit at 2026-12-08T14:53:01-05:00,
where `memory.max` and `memory.swap.max` both answered `8589934592`
and `systemctl --user --no-ask-password show` answered `MemoryMax=8589934592`,
`MemorySwapMax=8589934592` and `OOMPolicy=continue`.

### A scope a round makes caps its swap too

A scope is a control group of its own beside the run's unit,
so nothing the unit carries reaches it:
`MemoryMax` on the scope bounded its memory and left its swap at `max`,
and a script that ran away inside one was the incident again by another door.

The setting a scope needs is the unit's own,
and systemd 262 gives it to a scope:
the resource control options are written in the unit type's section,
which includes the `[Scope]` section ([systemd.resource-control(5),
the sections the options are configured in](https://www.freedesktop.org/software/systemd/man/262/systemd.resource-control.html#:~:text=configured%20in%20the%20%5BSlice%5D%2C%20%5BScope%5D%2C%20%5BService%5D%2C%20%5BSocket%5D%2C%20%5BMount%5D%2C%20or%20%5BSwap%5D%20sections),
of 262):

```text
The resource control configuration options are configured in the [Slice], [Scope], [Service], [Socket], [Mount], or [Swap] sections, depending on the unit type.
```

Read on this machine,
a transient scope takes the setting.
Started as
`systemd-run --user --scope --slice=agent-work.slice --property=MemoryMax=512M --property=MemorySwapMax=256M ...`,
its own cgroup answered `memory.max=536870912` and `memory.swap.max=268435456`,
and `systemctl --user show` answered `MemoryMax=536870912` and `MemorySwapMax=268435456`
(read at 2026-12-08T14:52:58-05:00).

The three frames every brief is written from now say it:

```text
Run each build, lint, test and container in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`, `MemorySwapMax` set to the same value as `MemoryMax`, `CPUQuota`, `TasksMax`, `IOWeight=1` and `RuntimeMaxSec`.
```

The control is the frames' unit test case `names MemorySwapMax at the MemoryMax value`,
which reads every frame's paragraph,
and fails on all three frames before they carried it.

What a kill does inside a scope is the scope's own question rather than a service's,
and systemd 262 answers it in the scope's page ([systemd.scope(5),
`OOMPolicy=`](https://www.freedesktop.org/software/systemd/man/262/systemd.scope.html#:~:text=This%20setting%20takes%20one%20of%20continue%2C%20stop%20or%20kill.),
of 262):

```text
This setting takes one of continue, stop or kill. If set to continue and a process in the unit is killed by the OOM killer, this is logged but the unit continues running. If set to stop the event is logged and the unit's processes are terminated cleanly by the service manager.
```

```text
Defaults to the setting DefaultOOMPolicy= in systemd-system.conf(5) is set to, except for units where Delegate= is turned on, where it defaults to continue.
```

This machine's transient scope read `OOMPolicy=stop` and `Delegate=no`,
and its `memory.oom.group` was `0`,
so a kernel kill inside a scope ends that scope and its processes cleanly:
the command dies,
and no second process of it runs on.
The run is what the scope was started beside rather than part of,
so the round keeps its conversation and writes a smaller command,
which is the behaviour the frames ask for.
No `OOMPolicy=` is added to the frames:
the swap cap is what this incident needs,
and a command's own scope ending is not a lost run.

### Until every round runs with those words

The stopgap the coordinating session used on 2026-12-08,
and the one that costs nothing:

- Read each running unit's `MemorySwapCurrent` and find the process holding the most memory in it (`systemctl --user show <unit> --property=MemorySwapCurrent`,
  then the unit's `memory.stat` and its processes' `VmRSS` and `VmSwap`).
  End that process by the PID a command of the session got back,
  after checking its command line and its control group.
  At 13:41:40 that read the unit down from a full 8 GiB of memory and 2.9 GiB of swap to 164 MiB and 199 MiB,
  and the unit stayed active.
- Tell each round that every script and search it starts must be bounded,
  which is the sentence the package's frames now carry (`EVERY_SCRIPT_AND_SEARCH_IS_BOUNDED` in `package/pi-shared/subagent-driver/src/rules-every-pi-brief-carries.ts`).

The tradeoff of the stopgap is that it needs a person or a session to notice in time:
the daemon names the unit it will kill but no process within it,
and by the time a unit holds tens of gibibytes the machine has been swapping for minutes.

## What does not work

- A swap cap of zero (`MemorySwapMax=0`).
  The kernel then refuses any swap-out of the cgroup's anonymous memory,
  and a unit whose usage cannot be reduced under `memory.max` has the OOM killer invoked in it.
  Every healthy round on this machine held some swap,
  so an idle round whose pages the kernel wants to reclaim would be killed for doing nothing.
- Raising the machine's swap,
  or lowering `SwapUsedLimit=`.
  Both move the number at which the daemon acts,
  and neither caps a unit:
  the daemon still picks the descendant holding the most swap,
  so the largest unit still dies whole,
  later and after more of the machine has been swapped.
  The incident's 90 percent line was met with the machine's swap total at 203,658,616,832 bytes,
  as every line the daemon printed holds it.
- `MemoryHigh=` in place of either setting.
  It throttles and reclaims;
  `MemoryMax=`'s own documentation is the reason it is not a cap,
  and a unit under it can still swap.
- `systemd-oomd --dry-run`,
  added in systemd 253.
  It prints the kill it would make instead of making it,
  which is a way to watch this behaviour and not a way to stop it.
- An `OOMScoreAdjust=` on the unit.
  systemd sets it on every process the unit executes and children inherit it,
  so it does not separate the driver from the command.
- Editing `oomd.conf` or the generator's drop-in.
  That is a change to this machine,
  which belongs to the owner of the machine,
  and it disarms the daemon for every unit rather than bounding one.

## Upstream filing decision

Nothing to file:
the daemon and the manager did what their documentation says.

1.
Is it upstream's fault?
No.
`systemd-oomd` kills the cgroup holding the most swap,
which `oomd.conf(5)` states;
the default `OOMPolicy=stop` terminates a unit's processes,
which `systemd.service(5)` states;
and the unbounded swap was the unit's own configuration,
which this repository wrote.
2.
Can upstream fix it?
There is nothing broken to fix.
A unit that must survive one process's kill sets `OOMPolicy=continue`,
which exists for exactly that,
and a unit that needs a swap bound sets `MemorySwapMax=`.
3.
Are they supporting this use case?
Yes:
both settings are documented for service units,
and `OOMScoreAdjust=` is described beside `OOMPolicy=` in `systemd.exec(5)`.
4.
Would the repo welcome our contribution?
No contribution exists to make.
5.
Will they likely fix it?
There is nothing to fix.
6.
Have we prototyped a minimal fix?
The fix is the consumer's own unit words,
verified in the guest above,
and it is committed to this repository rather than offered upstream.

`.out-of-scope/` holds no exemption for systemd:
`ls .out-of-scope` names `bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codeberg.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md` and `typescript-project-references.md`.
The tracker search was not run,
because nothing was to be filed or commented.

## The same daemon, a different incident

[systemd-oomd reaps a terminal scope with the agent in it](./systemd-oomd-reaps-terminal-scope-with-the-agent-in-it.md) is the same daemon killing by memory pressure rather than by swap,
on a scope that held a whole terminal.
That page's record of 2026-11-27,
where `mvm-libvirt-session.service` held about 50 GB of swap,
is this missing swap cap seen on a second unit:
the guests' service carried no `MemorySwapMax=` either.
