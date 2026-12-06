# Two forces at a ZFS removal: whose processes it ends, how a command that ends its own ancestor finishes, under the service manager, and the waits

Status:
a design written by an agent,
**unapproved and non-final**.
It has had one same-vendor gate read,
not an independent review:
a Claude Sonnet pass of 2026-11-28,
whose findings were six High,
seven Medium and five Low.
Every finding is answered in this revision,
either by a change or by a line in "What the gate read got wrong".
This revision's own round also took one same-vendor second pass over the answers it wrote in,
which is not an independent review either.
No release code,
no test and no configuration was changed by the round that wrote it,
nor by the round that wrote the owner's answers in.

The owner's answers of 2026-11-28T16:52:31-05:00 are written in
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"How two forces end holders,
and how the removal survives ending its own session").
Three of the ten decisions are answered,
four are taken from that record as the question's text stated them
and are unapproved beyond that text,
and three are the session's picks with the veto open.
Each decision opens with its status line,
and the first screen says the same of each.
The answers withdrew this design's one exception among holders,
a task of a system unit,
and every passage that leaned on it is rewritten:
the first screen,
the table of holder classes,
the list of refusals that survive two forces,
and the question that asked it.
What the answers' own texts left open is in
"What the answers did not decide",
as open,
for the coordinating session to adopt or ask;
this design decides none of it.
The owner declares it complete
and decides those open states.

## What is asked, what is recommended, and what rests on a measurement

The owner decided on 2026-11-28,
in these words,
"--force overrides anything and delete and destroy no matter what.",
and,
asked how far that reaches,
"Two force does everything.
One force - you pick."
The record's own reading is that
`git worktree remove --force --force <slot>` passes every refusal the removal has
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"What force does on a ZFS removal,
two refusals without it,
and the foundation pick").
That record names two things its texts did not say how to do:
how a command that ends its own ancestors still finishes its removal,
and by what act two forces get past other processes that hold the clone,
while the forced arm's waits have no value.

Ten decisions follow from those two things.
Three were put to the owner as questions and are answered;
four were stated in a question's text as taken from the record's own
"Two force does everything.",
and are unapproved beyond that text;
three were not asked,
and are the session's picks with the veto open.
Each stands in "The questions for the owner",
with its status line,
the record's path and the option's own words.
This is the set,
with where each now stands:

1. **Another account's task that holds the clone.**
   Taken from the record as stated in a question:
   ended through the installed root handler,
   `SIGTERM`,
   a wait and `SIGKILL`,
   because a person's own process cannot signal it.
2. **A task of a unit the caller cannot signal.**
   Answered,
   "End it too":
   the root handler ends that process the way it ends another account's,
   so this design's refusal for a task of a system unit is withdrawn,
   and that it can take down a machine-wide service is what the answer gives up.
3. **A locked mount namespace that is not the person's own unit.**
   Taken from the record as stated in a question:
   its processes are ended,
   which frees the copy with the namespace.
   No unmount reaches a locked copy,
   and this amends the record of 2026-11-22's sentence that a forced removal
   never falls back to ending every task of the namespace.
   The record's words also close the point this design left open,
   whether a locked namespace of another account refuses:
   "a locked mount namespace that is not the person's own service" is ended.
4. **A locked holder that is a service unit of the person's own user manager.**
   Taken from the record as stated in a question:
   stopped through that manager first,
   and its processes ended only where the stop fails
   or the service comes back.
5. **A command that must end its own session or one of its own ancestors.**
   Answered,
   "Detach first":
   after writing the destruction plan the wrapper forks;
   the child starts its own session,
   changes to a directory outside the clone,
   ignores `SIGHUP`,
   records itself as the requester and makes the act;
   the parent exits.
   No manager,
   no lingering and no second holder of the authority.
6. **A removal the service manager started.**
   Taken from the record as stated in a question:
   accepted when its control group names its unit;
   a command whose control group names no unit still refuses.
7. **Which refusals survive two forces.**
   Answered,
   "Keep all three":
   a plan that cannot be read whose clone the pool no longer answers,
   the four proof checks the forced removal still runs,
   and a control-group line that names no unit,
   each named with its reason so the owner can lift any one by name.
   The same question listed eight further states the act cannot read or cannot finish,
   which stay refusals because force has nothing to pass there,
   so eleven stand,
   decision 2's refusal being the one the answer withdrew.
8. **`T_wait`,
   the wait between `SIGTERM` and `SIGKILL`.**
   A pick with the veto open:
   2000 ms,
   step 22's proposal carried over,
   with what sizes it stated as a ratio.
9. **`T_h`,
   the handler's heartbeat period,
   and its four-period window.**
   A pick with the veto open:
   1000 ms and 4000 ms,
   step 22's proposal carried over,
   with what contradicts it past about 205 clones stated.
10. **`T_stop`,
    the wait for a locked unit's stop.**
    A pick with the veto open:
    2000 ms,
    step 22's proposal carried over,
    with the fact that a service's own `ExecStop` may take far longer stated.

What each decision rests on,
in one line:

- decisions 1 and 2 rest on a reading of this round:
  an unprivileged caller's
  pin to another account's task answers `EPERM`,
  so the mechanism is the handler's and not the person's,
  and on the accepted channel record of 2026-11-22,
  which gives those tasks to the root handler;
  the answer gives a system unit's task that one mechanism too,
  and drops the `system.slice` read the design's recommended option would have
  added to tell the two apart;
- decision 3 rests on a reading of this round and of the 2026-11-27 round:
  a locked copy answers `EINVAL` to every unmount,
  and its own task's end takes the copy with the namespace;
- decision 4 rests on the manager's own answer,
  measured this round:
  a stop ends the unit and its main task,
  a unit whose task was killed outside its manager comes back within two seconds and holds the
  clone again,
  and the locked shape the route exists for could **not** be made on this round's stack at all,
  which is stated with the reading;
- decision 5 rests on a reading of this round with a pty:
  a child in a dying session that has not detached receives `SIGHUP`,
  and one that called `setsid` in a session of its own does not;
- decision 6 rests on this machine's own control-group lines,
  read this round:
  a command this project's agents run carries a control-group line whose last component is
  `claude-code-bash`,
  which names no unit,
  and one run under `systemd-run --user --scope`
  carries a line that ends `.scope`;
- decisions 8 to 10 rest on step 22's proposals,
  with this round's own readings of a guest that
  is not the owner's stack beside them:
  2000 ms is 9.9 times this round's slowest cooperating exit,
  1000 ms is 24.9 times its slowest act stage,
  and 2000 ms is 147 times its slowest stop of a unit that holds nothing.

What is measured,
what is read from source,
and what is inferred.

- **Measured this round** (one OVHcloud guest,
  kernel `7.0.0-28-generic`,
  OpenZFS 2.4.1 from the distribution,
  systemd 259,
  as `root` and as the unprivileged account `ubuntu`):
  the four holder shapes and the destroy at the instant a holder leaves;
  the waits against interleaved controls;
  a locked unit's stop and a restarted unit;
  another account's task and an unprivileged pin's `EPERM`;
  a session leader's death with a pty,
  for a child that detaches and one that does not;
  a mount namespace no task is in.
  Each reading names its four facts in "The readings of this round".
- **Read from source** on `main`:
  the force count and the four acts it decides,
  the kind table,
  the preflight's variants,
  the constants,
  the service-manager check,
  and the taskless walk.
  Each claim names the file and what it does.
- **Inferred,
  and said so where it stands**:
  what a force count would do once the
  arm is switched on;
  what a systemd 262 user manager does (this round ran 259);
  what OpenZFS 2.4.4 does (this round ran 2.4.1 where the recipe's build is not the one measured).
- **Not measured,
  and why**:
  see "What was not measured,
  and why".
  Nothing here is called a reading of the owner's stack unless kernel,
  OpenZFS,
  systemd and account all match it,
  and this round's guest matches none of the first three.

What a person loses,
under the decisions now standing,
one line each:

- **another account's task**:
  that person's unsaved work in the task that held the clone,
  ended on the strength of a flag somebody else typed;
- **a task of a system unit**:
  a typed flag in one checkout can take down a machine-wide service,
  and the act cannot see what depends on it;
  where its unit says `Restart=`,
  the service comes back
  and may hold nothing or hold the next clone;
- **the removal's own lines and its exit status**,
  where the holder was the command's own session leader:
  they go to the receipt and the plan,
  and not to a terminal the act has just ended;
- **a locked namespace's tasks**:
  everything those tasks had not saved,
  and with them whatever the sandbox or container was doing;
- **a unit of the person's own manager**:
  the service's own work as its own stop ends it,
  or,
  where the stop fails,
  everything its tasks had not saved;
- **an ancestor of the command,
  or its session leader**:
  everything below that process,
  which for a terminal emulator is every tab's shell and every job in them,
  and for a tmux server every session it holds;
- **the clone itself**:
  its uncommitted and untracked files,
  always,
  whichever holder was ended and even where no holder was involved;
- **outside the clone**:
  whatever a holder was writing when it was killed can be left
  half written in the main repository's `.git`,
  in a package store or in a database,
  because the act does not look outside the clone.

What is built today,
in one paragraph:
the removal reads a force count of zero,
one or two,
and the four acts that count decides are a person's lock,
a destruction plan that cannot be read,
a clone the pool does not prove,
and Git's own cleanliness refusal.
Nothing ends a process under any count:
the forced arm in
`src/native/worktree_clone_forced_removal/` is built and no command reaches it,
its kind table gives two kinds an ending no round has shown,
and its waits have no value.
The withdrawal of the system-unit refusal removes a read the design's recommended
option would have added,
so nothing in the build tells a system unit's task from any other:
the `UnitTask` row of `holder_endings.rs` covers both,
and its owed-arm sentence still says this removal "may never stop" a unit of the
system manager.
"What is built today,
and what a release would change" gives the list.

What is not true of the numbers:
step 22's own second round measured 256-clone and 512-clone sweeps that
contradict the four-period window above about 205 clones,
and contradict the 5000 ms mount and unmount deadlines it proposed.
Decision 9 keeps 4000 ms anyway,
and says so.

## The readings of this round, and the stack each is from

One guest,
created and destroyed by this round through `mvm --backend ovh`,
from the catalogue's `Ubuntu 26.04`,
one machine at a time,
with a listing before the create
and after it.
Its facts,
as it answered them (`keep/arm-stack.log`):

```text
# keep/arm-stack.log
STACK osrelease=7.0.0-28-generic
STACK os=Ubuntu 26.04 LTS
STACK systemd=systemd 259 (259.9-0ubuntu0.1)
STACK zfs-module=2.4.4-1
STACK zfs-userspace=zfs-2.4.4-1
STACK out-ns=mnt:[4026531832]
STACK out-user-ns=user:[4026531837]
STACK listns=-1 errno=EINVAL
STACK ids-a-task-holds=9
```

The four facts every reading below carries are kernel,
OpenZFS,
systemd and account.
The owner's machine is kernel 7.3,
OpenZFS 2.4.4,
systemd 262 and uid 1000.
This guest matches one of the four,
the OpenZFS release,
and differs in the other three,
so **no reading below is a reading of the owner's stack**,
and each passage that needs one says what stays open.
The OpenZFS it runs is the recipe's own build at 2.4.4,
which the recipe finished in a step of 953 seconds before any arm ran.

Readings,
each with what answered it:

- **The stack itself**:
  kernel `7.0.0-28-generic`,
  OpenZFS 2.4.4 (module and userspace,
  the recipe's build at `/opt/openzfs-2.4.4`),
  systemd 259,
  accounts `root`,
  `ubuntu` and a second account.
  `keep/arm-stack.log`.
- **This machine**,
  for the control-group readings only:
  kernel `7.3.5-2-cachyos`,
  systemd 262,
  uid 1000.
  `keep/arm-cgroups.log`.
- **`listns` on this kernel**:
  the call the built taskless walk makes answers `EINVAL`
  for the request this build constructs,
  not `ENOSYS`.
  What that leaves open:
  whether the kernel lacks the call or refuses this request,
  which the built walk's own guest arm on `7.3.5-1-cachyos` settled for that kernel.
  This round did not settle it for 7.0 and does not claim to.
- The rest are quoted where they are used,
  in "Holder classes against no force,
  one force and two",
  "The values",
  and the two questions about the act.

## Holder classes against no force, one force and two forces

One row per class.
Each row's three cells say what the removal does,
what is ended,
and what a person loses.
A cell that rests on the built code names the file;
a cell that rests on a reading of this round names its log;
a cell that is a design proposal says so.

### The caller's own session or one of its ancestors

- **No force**:
  refused,
  `caller-protected-holds`,
  before any signal
  (`holder_preflight.rs`,
  `ForcedRefusal::ProtectedHolds`).
  Nothing is ended.
  The person loses nothing.
- **One force**:
  the same refusal.
  The session decision of 2026-11-28 put the limits of
  2026-11-23 behind one force,
  and that record's never-end set is the caller's session and
  every ancestor (`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
  "Which processes a forced removal never ends").
- **Two forces**:
  the same refusal from the preflight,
  and the route of decision 5 instead:
  the act detaches,
  and then the recorded session leader and ancestors are ended by a process
  that is in neither.
  What is ended:
  the session leader and everything below it.
  What a person loses:
  every job of that terminal,
  and,
  where an ancestor holds the clone,
  everything beneath that ancestor.

### A task of the same account in a session of its own

- **No force**:
  the clone stays busy,
  so the removal refuses.
  Nothing is ended.
- **One force**:
  ended,
  `SIGTERM`,
  the wait,
  `SIGKILL` through a pin
  (`holder_endings.rs`,
  `HolderKind::SessionTask`,
  `Ending::EndBlockersThenUnmount`,
  shown by this round's and the earlier round's arms).
- **Two forces**:
  the same.
  What a person loses:
  that task's unsaved work.

### A task of the same account in a mount namespace of its own

- **No force**:
  the copy stays,
  the destroy answers `dataset is busy`,
  the removal refuses.
- **One force**:
  the built order,
  unmount inside the namespace where it can be,
  end the blockers where it cannot (`arm-unmount-in-namespace.log` of the earlier round).
- **Two forces**:
  the same.
  What a person loses:
  the view of the clone the job had,
  plus,
  where way 7 is used,
  what the mount under the copy stops receiving.

### A task in a locked namespace, not the person's own unit

- **No force**:
  `holder-locked` (`holder_preflight.rs`,
  `ForcedRefusal::Locked`).
- **One force**:
  the same refusal.
- **Two forces**:
  decision 3:
  its tasks are ended,
  and the copy goes with the namespace.
  Measured this round:
  the unmount inside answers `EINVAL` to a plain unmount,
  `MNT_FORCE` and `MNT_DETACH` (`keep/arm-userns.log`),
  the destroy refuses `dataset is busy` while the copy stands,
  and it answers `gone` once the task is ended (`keep/arm-holders.log`).
  What a person loses:
  everything that sandbox or container had not saved.

### A task of another account

- **No force**:
  `dataset is busy`,
  or the guard's refusal,
  and nothing is ended.
- **One force**:
  the accepted channel record of 2026-11-22 gives another account's task,
  and a unit's task,
  to a single `--force` through the root handler
  ("By what channel a holder of another account is ended").
  Nothing in the built code does it yet:
  `holder_endings.rs` carries the ending with
  "no round shows this kind's end" beside it.
- **Two forces**:
  decision 1,
  the same mechanism.
  Measured this round:
  an unprivileged caller's pin to that task answers `EPERM`,
  and the handler's privilege ends it (`keep/arm-other-account.log`).
  What a person loses:
  the other account's unsaved work.

### A unit of the person's own user manager

- **No force**:
  refused,
  naming the unit.
- **One force**:
  the stop through the manager is the built route
  (`a_service_unit_stopped_through_the_accounts_manager.rs`),
  and `T_stop` has no value,
  so the act does not run at all today (`forced_arm_numbers.rs`).
- **Two forces**:
  decision 4,
  the stop,
  then the tasks' end where the stop failed or the unit
  returned.
  Measured this round:
  the stop ends the unit and its main task,
  and a unit whose task is killed outside its manager comes back within two seconds and holds the
  clone again (`keep/arm-unit-stops.log`).
  What this round could not measure:
  a locked unit at all.
  A `PrivateMounts=yes` unit of the unprivileged account had no mount namespace of its own on
  systemd 259 (`keep/arm-locked.log`),
  and the image forbids an unprivileged user namespace,
  so the shape this route exists for was not
  available to be stopped.
  The 2026-11-27 reading that shows the stop ending a unit's control group and namespace is root's
  manager on systemd 255 (`SPEC.md`,
  "The forced arm,
  built and reachable from no command").
  What a person loses:
  the service's own work,
  as its own stop ends it.

### A task of a system unit

- **No force**:
  the clone stays busy,
  or the guard's refusal,
  and nothing is ended.
- **One force**:
  the accepted channel record of 2026-11-22 gives a unit's task,
  of any manager,
  to a single `--force` through the root handler
  ("By what channel a holder of another account is ended").
  Nothing in the built code does it yet:
  the `UnitTask` row of `holder_endings.rs` carries that ending with
  "no arm sent a pinned signal to a unit's task" beside it.
- **Two forces**:
  decision 2,
  decision 1's mechanism with no exception read:
  `SIGTERM`,
  the wait,
  `SIGKILL` through a pin,
  and no control-group read tells a system unit from any other,
  because the answer withdrew the `system.slice` read the design's recommended option
  would have added.
  Where that unit's task holds the copy in a locked mount namespace,
  decision 3 governs and the unit's own manager is never asked,
  because decision 4's stop is the route for the person's own manager's units.
  What a person loses:
  a typed flag in one checkout can take down a machine-wide service,
  and the act cannot see what depends on it;
  where the unit says `Restart=`,
  it comes back and may hold the next clone,
  which "What the answers did not decide" leaves open.

### A scope, and the shell that launched it

- **No force**:
  refused where the scope's tasks hold the clone.
- **One force**:
  ended as a session task,
  since the scope's tasks are tasks of their own session.
- **Two forces**:
  the same,
  and one correction to the earlier revision:
  a scope's tasks are the scope's control group,
  and **the shell that launched the scope is not
  in it**.
  The earlier revision said the scope route spares that shell "because the scope is the
  session and its jobs are in the set",
  which its own log refutes:
  the scope's jobs share the caller's session but not its control group
  (`arm-scopes.log`,
  `C2 scope-jobs-before=2`,
  which counts the scope's shell and its child only).
  So under decision 6 the shell is outside the set and is ended like any other session task if
  it holds the clone.
  What a person loses:
  that shell and its jobs.

### A namespace no task is in

- **No force**:
  refused where the kernel has no `listns`.
- **One force**:
  the same.
  The built walk takes the copy out where `listns` answers
  (`taskless_namespace_walk.rs`,
  evidence on `7.3.5-1-cachyos`).
- **Two forces**:
  the same built route;
  a kernel without `listns` refuses `holder-unendable`,
  because nothing names the namespace.
  This round could not read `listns` on its own guest's kernel,
  so what is left open is that
  kernel and not the route.
  What a person loses:
  nothing,
  since no task is there to lose anything.

### A plain command of an agent session, whose control group is what it is on this machine

- **No force,
  one force,
  two forces**:
  as whatever class above its task falls in.
  What is particular to it is decision 6:
  its control-group line names no unit,
  so under decision 6 a forced removal started from it refuses to read an identity,
  and the person runs it under `systemd-run --user --scope` or from a unit.
  Nothing is ended by the refusal.
  What a person loses:
  nothing,
  one command.

### The two rules the gate read found contradicting each other

The earlier revision said at once that "the manager is never ended,
and no other unit is ever
ended" and that a unit's task and a unit are ended.
Both were wrong,
and this revision replaces them with one rule:

- the removal ends the tasks of the unit it was started in only as far as decisions 1 to 4 say,
  which is never the manager itself,
  never another unit's tasks without that decision's
  mechanism,
  and a task of a system unit only by decision 2's mechanism,
  which is decision 1's,
  because the answer withdrew this design's exception for it;
- the manager,
  pid 1 and anything above the requester's own unit are never ended by any count.

## What is built today, and what a release would change

### The force count the removal reads

Merge `7c4962988d` built it,
and it is read in four places
(`src/native/worktree_clone_removal_proof_and_plan/`):

- `removal_force.rs` is one value,
  Git's own count,
  with `is_given()` and `is_twice()`.
  `--no-force` sets the count back,
  so the value is not a count of words but of forces.
- `the_lock_a_removal_refuses.rs` deletes the person's lock when the count is two,
  and refuses `TheLocksWordsAreNotThisAdds` below that.
- `removal_entry_facts.rs` destroys a clone the pool does not prove when the count is two,
  and otherwise answers `TheCloneCannotBeProved`.
- `removal_resume.rs` goes past a destruction plan it cannot read when the count is at least one,
  through `removal_forced_start.rs`.
- `removal_entry.rs` passes the bookmark rule at two forces and refuses at none and at one,
  since the merge that closed issue 6690
  (before it,
  it waived the rule at any force),
  and `the_slots_cleanliness.rs` passes Git's own cleanliness refusal with one.

Two states refuse whatever the count:
a plan that cannot be read whose clone the pool no longer answers
(`RemovalStop::ThePlanIsUnreadableAndTheCloneIsGone`),
and a lock that could not be deleted (`RemovalStop::TheLockCouldNotGo`).
Both are in `removal_force_refusal_sentences.rs`,
and the first is the handover's own veto entry.

**No force count ends a process.**
The removal's own path has no caller into `src/native/worktree_clone_forced_removal/`:
`ending_of` has a definition,
a re-export,
its tests and its name in the source-guard list,
and no production caller (`git grep`).

### What the forced arm's own folders say, kind by kind

- `PathHolder` and `SessionTask`:
  `EndBlockersThenUnmount`,
  each with the round that showed it.
- `OtherAccountTask` and `UnitTask`:
  `EndBlockersThenUnmount` in the table's data,
  with `shown_by` reading "no round shows this kind's end;
  the schedule that ran is one
  account's own child" and "no arm sent a pinned signal to a unit's task".
  The module's own doc and `SPEC.md` say a kind the evidence does not show is refused,
  so **the prose and the data disagree**,
  and nothing in the code classifies a holder into these
  kinds.
  The earlier revision repeated the prose and called these "three rows the table refuses
  today",
  which is wrong:
  no row carries a refusal for them.
- `TasklessNamespace`:
  `EnterAndTakeTheCopyOut`,
  built by commit `539313dc0c` and measured on
  `7.3.5-1-cachyos`;
  it refuses `holder-unendable` only where `listns` answers `ENOSYS`.
  The earlier revision said it "stays refused",
  which is wrong.
- `LockedHolder`:
  `StopTheAccountsOwnUnitThenGoOn`,
  and the refusal for every other locked
  holder is in `holder_preflight.rs` (`ForcedRefusal::Locked`),
  not in the table.
  So an owner who chose "end a locked namespace's tasks" needs a new ending,
  because `ends_blockers` is false for a locked holder today and the signal stage ends only the
  blockers the matcher found.

### The delta a release would have to make

None of this is in the design's own earlier list,
and each item says where it goes:

1. A force count that reaches the forced arm:
   today the count stops at the removal's own acts.
2. The four constants set,
   and `TimeoutWindow::of_the_constants` unblocked
   (`forced_arm_numbers.rs`;
   all three periods are `None`).
3. A production caller of `ending_of`,
   and one decision for the two rows whose data carries an
   ending no round shows:
   either an arm that shows them or a `Refuse` in the table.
   The answer settles which:
   an arm shows both,
   since decision 2 gives a system unit's task decision 1's mechanism,
   and no row refuses for one.
4. `holder_preflight.rs`:
   `ProtectedHolds` and `Locked` become routes under two forces
   (decisions 5 and 3),
   and `Unendable` stays a refusal.
5. The service-manager check replaced by decision 6's control-group read,
   in `started_by_the_service_manager.rs` and its sentences.
6. Decision 5's detach:
   a child with its own session and working directory,
   `SIGHUP` ignored,
   the request written by that child,
   and the request recording the caller's session leader and
   ancestors by pid and start time so the detached child can end them without being beneath them.
7. Decision 4's fallback,
   which needs `T_stop` and a second read of the unit's state.
8. `T_release`,
   the bounded re-ask of the destroy after the last holder leaves
   (`T_release` does not exist today;
   the design proposes it in "The values").
9. The taskless route is built;
   what a release adds is nothing.
10. `SPEC.md`'s forced-arm section,
    the source-guard name list,
    and the four records listed in
    "What this amends".

What the release does **not** need,
though the earlier revision implied it:
the two kinds whose rows already carry an ending,
and the taskless route.
What it does need and the earlier revision called "three rows":
new code for decision 3's ending,
and a caller for the table.
The order these are built in,
what each round waits for,
and where each meets the four rounds open on issues 6671 to 6675,
are in "The rounds that would build the forced act".
## The act, decision by decision

### A command that must end its own session or one of its own ancestors

This is the record's first open question and decision 5.

The refusal it lifts is the never-end set's:
a holder that is the caller's own session leader,
or one of the command's ancestors,
refuses the removal under both counts today
(`holder_preflight.rs`,
`ForcedRefusal::ProtectedHolds`).
Two forces lift it,
and then the act must end a process above or beside itself and still
reach its last step.

The candidates,
each with how it works,
what it stores for good,
and what it gives up.

#### The removal detaches itself before it ends anything

How it works.
The wrapper writes the plan and the request,
then forks.
The child calls `setsid`,
changes to a working directory outside the clone,
sets `SIGHUP` to be ignored,
and leaves the person's session for good.
The **child** then writes the caller property with its own process identity,
rereads the plan,
and makes the act:
the preflight,
the structural stage,
the signal stage,
the unmount and the destroy.
The parent exits at once,
or waits for as long as its own session gives it,
whichever the terminal allows.
The child's own ancestry is no longer the caller's,
so ending the caller's session leader and
the recorded ancestors reaches nothing that is doing the removal.

What it stores for good:
nothing but the plan,
the receipt and the request it already wrote.
It adds no mount,
no unit and no file outside the removal's own records.

What makes it lawful under the rule the project accepted on 2026-11-22:
the rule is that "the handler ends processes only while the very command that asked is still
running,
checked by its process identity before every signal and every unmount"
(`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
"How long a forced request's authority lasts").
The child is the command that asked,
because it is the one that writes the request,
and it is running until the act's last step.
The parent's death is not the requester's death,
and no request is left standing after the act.

What it gives up:
the person's terminal already dies with the session it is ending,
so this candidate loses no
output the others keep;
it loses the exit status,
which has no reader once the shell is gone;
and it leaves a process whose parent has exited,
so a failure after that point is visible only in
the receipt and the plan,
and a person who wants to stop it uses the cancel command.

What it does not need:
a user manager,
lingering,
a unit,
or root.

#### The removal re-executes itself as a unit of the account's own user manager

How it works.
Before it ends anything,
the removal starts a transient service unit of the account's own user
manager (`systemd-run --user --unit=<name> --collect`) whose task runs the act.
That task has the manager as its parent,
a session and a control group of its own,
and no process of the caller's session above it.
**The unit's task writes the request**,
under the nonce the wrapper already chose,
and the caller property names that task's identity.
The wrapper waits for the receipt.

What it stores for good:
a transient unit,
gone when it ends,
and the plan and receipt.
What it gives up:
the account must have a running user manager **and lingering**;
the removal's output moves to the manager's journal;
a unit the person did not start holds the act's authority,
and the receipt is the only thing that
names the person as its cause.

Whose identity the root handler checks,
and why that keeps the rule:
the unit's own task,
because it is the writer of record.
The wrapper's identity is checked by nothing,
and that is the deliberate change:
the wrapper is the thing whose session dies.
This is **not** the root-mode candidate below,
where the request outlives its writer:
here the writer lives exactly as long as the act,
so "only while the very command that asked is
still running" holds,
with "the command" meaning the unit's task.
What would have broken the rule is a request written by the wrapper and executed by the unit:
then the writer is dead while the act runs,
`blocker_end.rs`'s `caller-gone` stops the first
signal,
and the act ends half done.
So the request must be written by the unit,
and the wrapper's
own copy,
if it wrote one,
is discarded when the unit's request does not carry its identity.

What lingering has to do with the route's trigger:
with lingering off,
the account's manager stops after `UserStopDelaySec`
(ten seconds by default,
`man logind.conf`) once the last login session ends,
which is exactly what this route does by ending that session.
A manager that is there when the route starts and gone ten seconds later stops the transient unit
mid-act,
so the trigger is "a running manager **and** lingering on",
and with either missing the route falls to the detach or the plan.

#### The removal writes its plan, ends what it must, and leaves the rest to the next run

How it works:
the plan is written first,
the endings are made,
the command stops,
and the next command adopts the plan under a fresh nonce and finishes.
This is exactly the owner's option text:
"The command can then end the shell it runs in before it
has finished,
leaving a destruction plan for the next run."
What it stores for good:
the plan,
with every name it settled.
What it gives up:
one command;
the first run's own account of what it ended;
and a slot that stays busy until someone runs the second command.

#### The removal never ends them and unmounts under them

How it works:
the copy is taken out of the caller's own namespace,
as question 1's second candidate does for
any holder's namespace.
Measured:
while the caller stands in the clone the unmount answers `EBUSY` and the destroy stays
refused,
and once the caller's working directory is elsewhere the same unmount is accepted
(`keep/arm-under-the-caller.log`).
What it gives up:
the case the refusal was about,
which is the caller standing in the clone.

#### The removal hands the act to the root mode and lets the request outlive the caller

How it works:
the installed root handler does the act after the wrapper is gone.
What it stores for good:
a standing request that can act again after a crash.
What it gives up:
the duration rule itself,
which is the one thing that makes a stale request
harmless today.
This is the candidate the design does not choose.

#### What the four fire together on

The detach and the unit both end the same processes and both finish in one command;
they differ in what they need and in what a person can read afterwards.
The plan needs a second command.
The unmount passes only a caller whose reference is not a path
into the clone.
The root mode reverses the rule.

### Under the service manager

This is decision 6.

What the refusal is today:
`--force` is refused when the command's parent is the service manager,
or when the
session leader's parent is,
with the reason that the manager "cannot be told apart from the
process that asked for it"
(`started_by_the_service_manager.rs`,
`the_refusal_text`).
The two reads are the parent's `/proc/<pid>/cgroup` and `comm`,
and the session leader's parent's.
What that protects is the never-end set and nothing else:
with the manager among the command's ancestors,
the set's upper half is the manager and pid 1,
its lower half is the command alone,
and every other unit stands between them,
neither spared nor the caller.

What two forces do there under decision 6:
the requester is named by its own unit,
read from the last component of its unified control-group line that ends `.service` or `.scope`.
That name is its identity,
the never-end set is the tasks in that unit's control group,
and a line whose last component names no unit refuses.

Read on this machine (`keep/arm-cgroups.log`):
a command this Pi run starts carries
`0::/user.slice/user-1000.slice/user@1000.service/app.slice/<the run's unit>.service`,
so its identity is the run's own unit,
and one run under `systemd-run --user --scope` carries a line that ends
`.scope` and holds only that command and its children.
The gate read of 2026-11-28 read one more shape on the same machine,
and its probe line is kept
(`keep/probe-this-bash-cgroup-line-and-the-default-stop-timeout.txt`):
a Claude Code Bash command carried `0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash`,
which names no unit at all.
So a forced removal from that harness's Bash tool refuses under decision 6,
a Pi run's command takes the run's own unit as its set,
and either way the person who wants a smaller set runs it under a scope.

What the refusal's reason still protects after the change:
the removal never ends the manager,
pid 1,
or anything above its own unit,
because none of them is in the set;
it never ends another unit's tasks except as decisions 1 to 4 name a mechanism for it;
and a removal started in a scope spares **the scope's own tasks**,
not the shell that launched it,
which is the correction to the earlier revision given in "A scope,
and the shell that launched it".

What it gives up:
the sentence that told a person to run the removal as a child of the process that wants it.
A request from a unit can act,
and its witnesses are the manager's journal and the receipt.

## Every refusal that survives two forces

Each is a state the act cannot finish,
or a state in which finishing would destroy something the
answer did not name.
Each is named with its reason,
and decision 7 keeps them all except the two
that decisions 1 and 3 replace,
and the answer withdrew a twelfth,
the refusal for a task of a system unit,
which decision 2 now ends through decision 1's mechanism.

1. **A blind read** (`ForcedRefusal::Blind`):
   a read the preflight could not make,
   or a scan that
   did not read every namespace.
   Force has nothing to pass:
   the act does not know what stands.
   Noted 2026-12-01T13:05:47-05:00,
   after the owner's answer of that day
   (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
   "One answer of 2026-12-01:
   no unfinished read of the holder scan stops a two-force removal",
   chosen as "No unfinished read stops it"):
   this refusal keeps the half that is a read the preflight itself could not make,
   and the half that is a read of the holder scan is decided the other way
   for a two-force removal whose scan named a holder:
   no such read stops it,
   at either placement,
   and the report prints how many reads were unfinished.
2. **A parent mount that is not the checkout's** (`ParentIsNotTheCheckout`):
   the act cannot tell what an unmount there would reach,
   which is another dataset's data.
3. **A mount under the copy** (`Structure`):
   destroying the clone would destroy whatever is
   mounted inside it.
4. **No destination for way 7** (`NoDestination`):
   the parent is read-only,
   or the dataset has no
   room for one directory,
   so no route names the copy.
5. **An unendable holder** (`Unendable`):
   the preflight proved the task cannot be ended.
6. **A task that outlives `SIGKILL`** (the signal stage's `Survived`):
   the act says so and stops.
7. **A taskless namespace on a kernel without `listns`** (`holder-unendable`):
   nothing names the namespace.
8. **A control-group line that names no unit** (decision 6),
   which is this project's own harness on this machine.
9. **A destruction plan that cannot be read whose clone the pool no longer answers**
   (`ThePlanIsUnreadableAndTheCloneIsGone`):
   deleting the plan would delete the only record of what
   an earlier run destroyed.
   This is the handover's own veto entry,
   and the settling command
   refuses that plan too,
   so a person has no way out of the state in this build.
10. **A lock that could not be deleted** (`TheLockCouldNotGo`):
    the lock still stands,
    so the removal stops with nothing unmounted and nothing destroyed.
11. **Four refusals the force round's own record keeps** (`doc/handover/questions-for-the-owner.md`,
    "Veto open:
    what the round that made the removal read force chose"):
    the transferred-history
    refusal,
    the origin-side hit,
    the deferred-origin checks,
    and the holder scans,
    which still run
    and still refuse what they cannot prove.

One of the design's earlier refusals is withdrawn by the owner's answer,
and two others by this round's own reading:

- a **task of a system unit** is ended by decision 2,
  through decision 1's mechanism and nothing more,
  where this design recommended a refusal
  ("Three guards stay under two forces" in the record of 2026-11-28);
- an **unenterable namespace** whose tasks the act can signal is now passed the way a locked
  namespace is,
  by ending those tasks:
  the copy goes with the namespace,
  and entering it was never
  needed for that;
- a **locked namespace that is not the person's own unit** is passed by decision 3,
  which amends the
  2026-11-22 record named in "What this amends".

## What this amends

Four accepted records,
each quoted from its own file,
and this design's own recommendation once.

1. **The lock design's sentence** that a removal must not release a lock it cannot attribute to
   this add.
   Merge `7c4962988d` already carries the change two forces make,
   in the removal's own
   report ("two forces were given,
   so this removal deleted the lock at ... that this add did not
   write"),
   and the record of 2026-11-28 amends the sentence in its own list.
2. **The answer of 2026-11-26** that named three refusals "and no more",
   which two forces go past
   in the same merge.
3. **The forced design's set of processes a forced removal never ends**,
   which decision 5 replaces
   with the detach's recorded set:
   `doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
   "Which processes a forced removal never ends",
   chose "a forced removal never ends the caller's session or any ancestor of the command up to the
   first process,
   and refuses,
   naming it,
   when one of them holds the clone".
4. **The answer of 2026-11-22 on how much a forced removal ends in another mount namespace**:
   > It never falls back to ending every task of the namespace.

   (`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
   "How much a forced removal ends in another mount namespace".)
   Decision 3 does exactly what that sentence refuses,
   for a locked namespace and for an
   unenterable one whose tasks can be signalled,
   and the reason is measured:
   no unmount reaches a
   locked copy,
   so the alternative is a refusal the owner's words did not ask for.
5. **This design's own recommendation for a task of a system unit**,
   which the owner's answer withdrew
   (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
   "Two forces end a process of a system unit too"):
   the design recommended the refusal "because a person's typed flag does not stop a
   machine-wide service",
   and ranked ending it last,
   "which no record of this project puts behind a typed flag".
   The answer is now that record and names the same cost:
   "a typed flag in one checkout can take down a machine-wide service,
   and the act cannot see what depends on it."
   No accepted record of the project said a system unit's task is never ended;
   SPEC.md's forced-arm section says only that
   "a task of another account and a unit's task take the pinned signal through the root handler",
   which the answer now reaches.

One accepted rule is **not** amended,
and the design says why:

> The project chose "A:
> only while the command lives (Recommended)":
> the handler ends processes only while the very command that asked is still running,
> checked by its process identity before every signal and every unmount.

(`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
"How long a forced request's authority lasts".)
The detach keeps it,
by making the requester of record the process that runs
the act;
the unit route would have kept it the same way,
and the root-mode candidate would break it,
which is why it ranked last.

## What was not measured, and why

- **The owner's stack**:
  kernel 7.3,
  OpenZFS 2.4.4,
  systemd 262,
  uid 1000.
  The guest this round could make ran kernel `7.0.0-28-generic`,
  OpenZFS 2.4.4 (the recipe's build) and systemd 259,
  as root,
  `ubuntu` and a second account.
  So one of the four matches,
  and each reading carries all four.
- **systemd 262**:
  no image on that backend carries it,
  so every manager reading here is 259's.
  That is what makes the locked-unit finding sharp:
  on 259 an unprivileged account's `PrivateMounts=yes` unit had no mount namespace of its own,
  so this round cannot say whether the owner's manager gives one.
  What that leaves open is stated in question 4.
- **An unprivileged user namespace**:
  the image restricts them (`kernel.apparmor_restrict_unprivileged_userns=1`),
  so `ubuntu` could not make a locked namespace at all,
  and the locked shape this round measured was made as root.
- **A holder that flushes a large file to a real disk**:
  this round's 16 MiB writer wrote to the guest's own disk and its ratio to the control spread
  threefold.
- **The wrapper's own binary and the wrapper's own removal**:
  every reading here is a kernel's or a manager's answer to the same calls the built arm makes,
  not the built binary's answer,
  and no arm needed a removal to finish.
- **`listns`** on kernel 7.0:
  the call answered `EINVAL` to the request this build constructs,
  so this round did not settle whether 7.0 has the call,
  and it did not run the taskless arm.
  The built route's own evidence is on `7.3.5-1-cachyos`,
  the owner's kernel family.
- **A removal of a real clone that finishes**:
  on `main` and in releases `0.6.1-alpha.53` and
  `0.6.1-alpha.54` it stops before its first destroy for two causes (issue 6669),
  so no arm here
  makes the wrapper's own removal finish,
  and none needed to.
- **The wrapper's own binary**:
  every reading here is a kernel's or a manager's answer to the same
  calls the built arm makes,
  not the built binary's answer.

## The values

Four numbers ship as `Option`s that answer nothing today
(`forced_arm_numbers.rs`):
`TERMINATION_WAIT` (`T_wait`),
`HEARTBEAT_PERIOD` (`T_h`),
`GIVE_UP_HEARTBEATS` (four,
a relation and not a period),
and `STOP_WAIT` (`T_stop`).
`TimeoutWindow::of_the_constants` refuses while any period is unset,
so the act does not run.
A fifth,
`T_release`,
does not exist and this design proposes it.

What each is a bound on:

- `T_wait` bounds how long a polite exit is waited for.
  It is a ceiling:
  a holder that never
  leaves costs the whole wait and is killed at its end.
- `T_h` bounds how long the wrapper may read a counter that has not moved and still call the
  handler alive.
  The built mechanism advances the counter with a timer thread
  (`the_progress_file_writes.rs`),
  so a stage's length does not bound the period by itself;
  what does is starving that thread (load and swap) and the wrapper's read cadence,
  which nothing has measured.
- `T_stop` bounds a manager's answer,
  which is another program's call and not the act's,
  so it must exceed the slowest stop measured and not the act's own stages.
- `T_release` bounds how long the act keeps asking the destroy after the last holder has left,
  because a mount's final release can be deferred to a delayed work item
  (`mntput_no_expire`,
  `fs/namespace.c` at `v7.3`).
  Without it,
  the act refuses a removal the kernel has already freed a moment later.

### What step 22 measured, and what contradicts the proposals

Step 22's figures,
from `doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`,
"The values this measurement would support":

- a cooperating holder left in "0 to 2 milliseconds",
  and 2000 ms is offered as "about a thousand
  times the measured exit";
- a 64-clone sweep is 853 ms,
  and 1000 ms with a four-period window of 4000 is offered as
  "4.7 times the largest sweep the first round measured";
- the same record's second round measured 256-clone sweeps at 3,877 to 5,939 ms and 512-clone
  sweeps at 8,167 to 12,374 ms warm,
  and says the window "is shorter than one sweep at 256 clones
  in two rounds of three and two to three times shorter than one at 512",
  so that a window of four
  periods of 1000 ms "contradicts the proposal at any parent above about 205 clones";
- the same second round contradicts the 5000 ms mount and unmount deadlines it proposed,
  for the same reason.

So of the three periods,
one (`T_wait`) rests on an exit measured in single milliseconds,
one (`T_h`) rests on a sweep this project's own parent now exceeds the window for at about 205 clones,
and one (`T_stop`) rests on a transient unit's stop that step 22 measured at 6 to 15 milliseconds,
median 7
(`doc/planning/cli-git-zfs-step-22-guest-half-measurements.md`,
"The unmount's wait and the holder scan",
restated under "The forced arm's three waits").
The earlier revision of this document wrote that the values rest on "the largest figure each
bounds" and called the window "260 times the slowest stage",
which is not a reason to ship it:
it is a ratio written after the value.

### This round's readings, arm by arm

Every arm ran on the guest described in "The readings of this round":
kernel `7.0.0-28-generic`,
OpenZFS 2.4.4,
systemd 259,
as `root` and as `ubuntu`.
The arm,
how it can fail,
and what it answered:

**`holders`**,
the four holder shapes.
Each shape has its own before-state,
which is what makes the arm able to fail:
a plain unmount refused (a path holder) or the pool's own `dataset is busy`
(a namespace holder) while the holder stands.
The destroy is then asked at the instant the exit is reported,
with no settle sleep.

```text
# keep/arm-holders.log
HOLDERS kind=namespace-private destroy-before=cannot destroy 'ztf/work/slot': dataset is busy
HOLDERS kind=namespace-private end={"term_ms": 16.574, "left_after_term": true, "kill_ms": null, "left_after_kill": null}
HOLDERS kind=namespace-private destroy-at-the-exit={"immediately": "gone", "ms_to_gone": 28.442, "tries": 1}
HOLDERS kind=cwd our-unmount-before=errno=EBUSY
HOLDERS kind=cwd end={"term_ms": 0.608, "left_after_term": true, "kill_ms": null, "left_after_kill": null}
HOLDERS kind=cwd destroy-at-the-exit={"immediately": "gone", "ms_to_gone": 33.931, "tries": 1}
```

All four shapes answered the same way:
the destroy was `gone` on its first call,
so no deferred
release of the mount appeared in these readings and the retry never fired.
The 24 to 34 milliseconds is the destroy call itself,
not a wait.

**`waits`**,
three arms and two controls,
every arm in every round so each round's own ratio can
be recomputed.
The holder that ignores the ask ran against a one-second bound.

```text
# keep/arm-waits.log
WAITS t-wait={"control-bare-sleep": [{"ms": 1.117, "term_ms": 0.941, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 0.966, "term_ms": 0.811, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 0.636, "term_ms": 0.556, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 0.799, "term_ms": 0.713, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 0.746, "term_ms": 0.639, "left_after_term": true, "kill_ms": null, "left_after_kill": null}], "holder-that-syncs-then-leaves": [{"ms": 35.209, "term_ms": 35.093, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 9.098, "term_ms": 9.002, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 30.394, "term_ms": 30.301, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 6.384, "term_ms": 6.302, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 11.821, "term_ms": 11.738, "left_after_term": true, "kill_ms": null, "left_after_kill": null}], "holder-that-writes-16m-then-leaves": [{"ms": 202.905, "term_ms": 202.769, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 52.989, "term_ms": 52.865, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 52.893, "term_ms": 52.759, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 80.235, "term_ms": 80.091, "left_after_term": true, "kill_ms": null, "left_after_kill": null}, {"ms": 67.832, "term_ms": 67.694, "left_after_term": true, "kill_ms": null, "left_after_kill": null}]}
WAITS t-wait-ignorer={"holder-that-ignores-the-ask": [{"ms": 1001.404, "term_ms": 1001.01, "left_after_term": false, "kill_ms": 0.271, "left_after_kill": true}, {"ms": 1001.408, "term_ms": 1001.073, "left_after_term": false, "kill_ms": 0.252, "left_after_kill": true}]}
WAITS act-stage={"enter-a-holders-namespace-unmount-reap-the-holder-and-unmount-at-home": [{"ms": 40.232, "inside": {"child-status": 0}, "term_ms": 0.541, "our-unmount": "accepted", "destroy": "gone"}, {"ms": 37.251, "inside": {"child-status": 0}, "term_ms": 0.579, "our-unmount": "accepted", "destroy": "gone"}, {"ms": 36.674, "inside": {"child-status": 0}, "term_ms": 0.564, "our-unmount": "accepted", "destroy": "gone"}], "enter-a-holders-namespace-and-unmount-only": [{"ms": 3.653, "child-status": 0}, {"ms": 2.948, "child-status": 0}, {"ms": 3.353, "child-status": 0}], "control-the-same-unmount-at-home": [{"ms": 79.1, "unmount": "accepted"}, {"ms": 82.769, "unmount": "accepted"}, {"ms": 79.57, "unmount": "accepted"}]}
WAITS progress-file={"publish-with-both-syncs": [{"ms": 0.224, "synced": true}, {"ms": 0.101, "synced": true}, {"ms": 0.057, "synced": true}, {"ms": 0.056, "synced": true}, {"ms": 0.082, "synced": true}], "control-publish-without-syncs": [{"ms": 0.112, "synced": false}, {"ms": 0.058, "synced": false}, {"ms": 0.047, "synced": false}, {"ms": 0.047, "synced": false}, {"ms": 0.047, "synced": false}]}
```

What these say,
with each round's own ratio:

- the bare-sleep control's median is 0.799 ms;
  a holder that runs `sync` and leaves has a median of
  11.821 ms,
  and its per-round ratios to the control are 8.0,
  9.4,
  15.9,
  31.5 and 47.8;
  a holder that writes 16 MiB and syncs it before leaving has a median of 67.832 ms,
  with per-round ratios of 54.9,
  83.2,
  90.9,
  100.4 and 181.7.
  So the ratio's spread is about sixfold for the syncing holder and about threefold for the writing
  one,
  and the slowest cooperating exit measured is 202.905 ms;
- a holder that ignores the ask did not leave inside the one-second bound in either round,
  and the `SIGKILL` through the same pin was observed 0.271 and 0.252 ms later;
- the act's stage,
  named for every call it makes,
  has a median of 37.251 ms and a slowest of
  40.232 ms;
  the enter-and-unmount alone has a median of 3.353 ms,
  so the kill,
  the reap and the
  act's own unmount are about nine tenths of the stage and the namespace call is about a tenth;
- the control written for the stage (`the same unmount at home`) **also makes the clone**,
  so its 79 to 83 ms is the fixture's creation and not an unmount's time,
  and it is not used as a ratio.
  That is the kind of arm the gate read's L2 finding named,
  and this round's own control has it;
- the progress file's publish has a median of 0.082 ms with both syncs against 0.047 ms without
  them,
  per-round ratios 1.19 to 2.0,
  so the file's own write is three orders of magnitude under
  any period considered here.

**`unit-stops`**,
run as the unprivileged account for the timings and as root for the namespace
readings.

```text
# keep/arm-unit-stops.log
INNER UNITSTOPS t-stop={"ztf-locked": [{"ms": 10.22, "gone": true, "said": "", "state": "inactive", "main-after": "0", "main": 152407, "mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152407/ns/mnt'", "user-ns-of-its-mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152407/ns/mnt'", "our-user-ns": "user:[4026531837]"}, {"ms": 10.644, "gone": true, "said": "", "state": "inactive", "main-after": "0", "main": 152426, "mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152426/ns/mnt'", "user-ns-of-its-mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152426/ns/mnt'", "our-user-ns": "user:[4026531837]"}, {"ms": 11.197, "gone": true, "said": "", "state": "inactive", "main-after": "0", "main": 152445, "mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152445/ns/mnt'", "user-ns-of-its-mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152445/ns/mnt'", "our-user-ns": "user:[4026531837]"}], "ztf-plain": [{"ms": 14.634, "gone": true, "said": "", "state": "inactive", "main-after": "0", "main": 152417, "mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152417/ns/mnt'", "user-ns-of-its-mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152417/ns/mnt'", "our-user-ns": "user:[4026531837]"}, {"ms": 13.561, "gone": true, "said": "", "state": "inactive", "main-after": "0", "main": 152436, "mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152436/ns/mnt'", "user-ns-of-its-mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152436/ns/mnt'", "our-user-ns": "user:[4026531837]"}, {"ms": 12.943, "gone": true, "said": "", "state": "inactive", "main-after": "0", "main": 152455, "mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152455/ns/mnt'", "user-ns-of-its-mnt": "unreadable:[Errno 2] No such file or directory: '/proc/152455/ns/mnt'", "our-user-ns": "user:[4026531837]"}]}
INNER RESTART after-the-task-was-killed={"state": "active", "new-main": "152479", "came-back": true, "the-new-task-holds-the-clone": "1", "the-new-task-ns": "mnt:[4026531832]"}
```

- the unit named `ztf-locked` reaches `inactive` with its main task gone,
  in 10.22 to 11.197 ms,
  and the plain unit in 12.943 to 14.634 ms:
  per-round ratios 0.70,
  0.78 and 0.87,
  so **the manager's stop shows no cost of the lock at all**,
  and the whole time is the `systemctl` call
  this arm makes;
- a unit with `Restart=always` whose main task is killed outside its manager came back inside two
  seconds with a new main task,
  and that task held the clone again (`the-new-task-holds-the-clone`
  is 1).

**`locked`**,
what the three shapes of a locked holder are on this stack.
This arm is the one that changes a claim of the earlier revision.

```text
# keep/arm-locked.log
LOCKED apparmor-restricts-unprivileged-userns=1 unprivileged-userns-clone=1
LOCKED private-mounts-unit-of-the-account mnt=mnt:[4026531832] mnt-owner=user:[4026531837] our-user-ns=user:[4026531837] ours-is-the-same-ns=True
LOCKED private-mounts-unit-of-the-account destroy-with-its-copy-standing=
LOCKED private-mounts-and-private-users-unit-of-the-account mnt=mnt:[4026531832] mnt-owner=user:[4026531837] our-user-ns=user:[4026531837] ours-is-the-same-ns=True
LOCKED private-mounts-and-private-users-unit-of-the-account destroy-with-its-copy-standing=
```

- the image restricts unprivileged user namespaces
  (`kernel.apparmor_restrict_unprivileged_userns=1`),
  so the unprivileged account cannot make one:
  `unshare --user --map-root-user` answered `write failed /proc/self/uid_map: Operation not permitted`.
  A bubblewrap sandbox or a rootless container of that account is therefore not available on this
  image at all;
- a `PrivateMounts=yes` transient unit of the account's own manager,
  with and without
  `PrivateUsers=yes`,
  **had no mount namespace of its own**:
  its `/proc/<pid>/ns/mnt` is the
  initial namespace's,
  its owner is the initial user namespace,
  and the destroy answered `gone`
  while the unit stood,
  so it held no copy.
  On systemd 259 with an unprivileged account this shape is not a locked holder.

**`userns`**,
the locked shape made as root,
which is the one the owner's stack would have to
produce:

```text
# keep/arm-userns.log
USERNS holder-mnt=mnt:[4026532417] owner=user:[4026532414] our-user-ns=user:[4026531837] same-ns=False
USERNS unmount-plain=refused errno=EINVAL
USERNS unmount-MNT_FORCE=refused errno=EINVAL
USERNS unmount-MNT_DETACH=refused errno=EINVAL
USERNS destroy-with-the-copy-standing=cannot destroy 'ztf/work/slot': dataset is busy
USERNS destroy-after-the-end=
```

So a copy in a namespace owned by another user namespace answers `EINVAL` to all three unmount
calls,
refuses the destroy while it stands,
and the dataset is `gone` once its task is ended.

**`other-account`**,
a task of the second account:

```text
# keep/arm-other-account.log
OTHER holder=pid=148853 uid=1001 ns=mnt:[4026531832] alive=True runuser-pid=148852
OTHER destroy-before=cannot unmount '/srv/ztf/work/slot': pool or dataset is busy
OTHER unprivileged=UNPRIVILEGED signal=refused errno=[Errno 1] Operation not permitted
OTHER holder-alive-after-the-unprivileged-pin=True
OTHER end-by-the-handlers-privilege={"term_ms": 0.587, "left_after_term": true, "kill_ms": null, "left_after_kill": null}
OTHER destroy-at-the-exit={"immediately": "gone", "ms_to_gone": 34.709, "tries": 1}
```

So the unprivileged caller's pin is refused and the task stays;
the same call from root ends it in
0.587 ms and the destroy follows.

**`session-death`**,
a pty,
a session leader holding the clone,
and two children:

```text
# keep/arm-session-death.log
SESSION child=in-the-session report=signals=['SIGHUP'] ticks=199 writes=199 cwd=/srv/ztf/work/slot session=148967
SESSION child=detached report=signals=[] ticks=199 writes=199 cwd=/ session=148969
SESSION destroy-after={"immediately": "gone", "ms_to_gone": 32.243, "tries": 1}
```

The child that stayed in the dying session received `SIGHUP`;
the child that called `setsid`,
changed to `/` and ignored `SIGHUP` received nothing and kept working in a session of its own.
Both wrote every tick,
because this arm keeps the pty's master open in the parent,
so the arm says
nothing about a write to a terminal that has died.

**`cgroups`**,
this machine's own control-group lines:
`0::/user.slice/user-1000.slice/user@1000.service/app.slice/<this run's unit>.service` for a
command this Pi run starts,
and `.../agent.slice/agent-work.slice/run-<token>.scope` under a scope
(`keep/arm-cgroups.log`).
The Claude Code shape,
`.../app.slice/claude-code-bash`,
is the gate read's own probe line,
kept as `keep/probe-this-bash-cgroup-line-and-the-default-stop-timeout.txt`,
and this round did not read it
itself.

### The four proposed values

- `T_wait` 2000 ms:
  step 22's proposal,
  carried over,
  and **9.9 times** the slowest cooperating exit this round
  measured (202.905 ms),
  where step 22's own basis was 0 to 2 ms and its 2000 was "about a thousand
  times" it.
  A holder that ignores the ask costs the whole of it,
  and the `SIGKILL` that follows is observed
  within 0.3 ms of the bound.
  What this does not cover:
  a holder that flushes a large file to a real disk,
  which this round
  measured only on the guest's own disk.
- `T_h` 1000 ms with `GIVE_UP_HEARTBEATS` 4,
  so a window of 4000 ms:
  step 22's proposal,
  carried over,
  and 24.9 to 27.3 times this round's act stage (36.674 to
  40.232 ms),
  with the window 99 to 109 times it.
  What contradicts the window:
  step 22's own 256-clone and 512-clone sweeps,
  above about 205
  clones.
  What that costs is a wrapper that reads a live handler as dead during a large sweep,
  which cancels the act and leaves the plan.
- `T_stop` 2000 ms:
  step 22's proposal,
  carried over,
  and **147 times** this round's slowest stop of a unit that holds
  nothing (13.561 ms),
  where step 22 measured a transient unit's stop at 6 to 15 milliseconds,
  median 7,
  and this round's own slower figure is what sizes the value.
  What it does not cover:
  a service whose own `ExecStop` takes longer than two seconds,
  which the manager's default stop timeout allows up to ninety,
  so the fallback can cut a graceful stop short.
- `T_release` 1000 ms with a pause of one millisecond between two asks,
  new:
  the kernel may release a mount's last reference from a delayed work item,
  so the act asks the
  destroy again rather than refusing at the first answer.
  The four readings of the round that wrote this passage all answered `gone` on the first call,
  so the retry never fired there and
  **no reading of that round set this bound**.
  Round 8 measured one in its own guest of 2026-11-29,
  over the six shapes the act ends,
  and its figures are in "What round 8 measured" below;
  the act says `holder-still-holds`,
  naming what the pool answered,
  when the bound passes.

Each of the last three is put to the owner as its own question,
with a tighter and a looser arm,
because they bound different things and one may move without the others.

## The questions for the owner

Ten decisions.
Each stands alone,
each option says how it works and what it leaves undecided,
and each ranking gives the reason for every adjacent pair in what the option delivers.
The option texts stand as they were put on 2026-11-28,
so an option the answer took still says "what a yes leaves undecided" in its own words;
those open points are listed together in "What the answers did not decide" and beside each
decision.
The owner answered three of them on 2026-11-28,
and each of those opens with the record's own words for it;
four were stated in a question's text as taken from the record's
"Two force does everything.",
and are unapproved beyond that text;
three were not asked,
and are this session's picks with the veto open.
Each decision opens with its status line,
and the option the answer or the pick took says so in its own label;
every other option is not taken,
and each of them stays beside it,
because a round building the act needs both the route that was taken and the ones that were not.
What the answers' texts left open is in "What the answers did not decide".

### Question 1: another account's process holds the clone

**Status:
taken from the record as stated in a question,
unapproved beyond that text.**
The record's second question of 2026-11-28 stated four mechanisms as taken from the owner's
"Two force does everything.",
and the owner answered it without a veto
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"What the question stated as taken from "Two force does everything."").
This decision is the first of the four,
in the record's own words:

> - a process of another account that holds the clone is ended through the installed root handler,
>   with `SIGTERM`,
>   a wait and `SIGKILL`;

Somebody else's command is working in the clone,
with its working directory or an open file inside
it.
Your account cannot signal that process:
this round measured that a pin from `ubuntu` to a
task of a second account answers `EPERM` (`keep/arm-other-account.log`).
The clone stays busy and the removal stops.
Option A below is that route in this design's own words.

**Option A,
recommended,
and the route the record states:
two forces end it through the root handler.**
How it works:
your command writes the request the installed root handler already reads;
root pins that task,
reads its start time again,
sends `SIGTERM`,
waits `T_wait`,
sends `SIGKILL` to a survivor,
takes the copy out of that task's namespace where it can,
and destroys the clone.
Root checks your own process identity before every signal and every unmount,
so the request dies
with your command.
What you see:
`git worktree remove --force --force <slot>` prints the clone destroyed and one line naming the
task's account and pid;
nothing else on the machine changes.
What you lose:
that person's unsaved work,
ended on the strength of a flag you typed,
and nothing tells them
afterwards except the half-written files they find.
What a yes leaves undecided:
whether your command waits for the handler's receipt or returns once the request is filed,
and whether the line names the task's command line.
The detach's own text settles one half of the first point and not the whole:
the parent exits,
so nothing reads the receipt on the terminal that dies;
what the child does about it is the question above and stays open.
The line's own content stays open too.

**Option B:
two forces refuse and name it.**
How it works:
the removal stops before any signal,
prints the task's account,
pid and command,
and says `git worktree unlock` will not help because the holder is a process.
What you see:
exit 1 with that line,
and the clone still mounted with its data intact.
What you lose:
the removal does not finish,
and you have to find a process you cannot even signal.
What a yes leaves undecided:
whether the refusal reuses the pool's `dataset is busy` or gets a word of its own.

Ranking A > B,
because A finishes the removal you asked for and B leaves you holding a process you
have no right to touch;
the cost of A,
the other person's unsaved work,
is real and is the reason
B is on the list at all.

### Question 2: a process of a unit you cannot signal holds the clone

**Status:
answered,
"End it too".**
The record's own words
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Two forces end a process of a system unit too"):

> How:
> the root handler ends the system unit's process the way it ends another account's (SIGTERM,
> 2 seconds,
> SIGKILL).
> What you see:
> the clone is gone and the service has lost a process,
> or restarts if its unit says so and then may hold nothing or hold the next clone.
> Gives up:
> a typed flag in one checkout can take down a machine-wide service,
> and the act cannot see what depends on it.

A unit of another account,
or of the system manager,
has a task working in the clone.
The same `EPERM` applies,
and the handler is the only channel.

What follows in this design's own terms:

- the route is question 1's option A unchanged:
  the request,
  the pin,
  `SIGTERM`,
  the wait,
  `SIGKILL`,
  the copy taken out of the task's namespace where it can be,
  and the destroy;
- **no read tells a system unit's task from any other**:
  the `system.slice` read this design's recommended option would have added is not built,
  and the `UnitTask` row of `holder_endings.rs` carries both;
- a system unit's task that holds the copy in a locked mount namespace takes question 3's route,
  because question 4's stop is the route for the person's own manager's units and no manager is
  asked here;
- the refusal this design recommended is gone from "Every refusal that survives two forces";
- the answer's text leaves three things open,
  which are the last three of "What the answers did not decide":
  a unit that restarts its process and holds the next clone,
  a unit the root handler itself runs under,
  and the first process of the machine.

The design ranked this option last and the answer took it.
The ranking was A > C > B for the reason it gives below;
the answer's text names the same cost and accepts it,
so the ranking stands as the record of what the choice costs and not against it.

The options,
as they were put:

**Option A,
not taken:
end it through the handler,
and refuse for a system unit.**
How it works:
as question 1's option A,
with one read added:
a task whose control-group line names a unit under
`system.slice` is a system unit's task,
and the removal refuses there by name.
What you see:
the clone destroyed with one line naming the unit,
or exit 1 naming the system unit.
What you lose:
the other account's service work where the unit is not a system unit;
nothing but the wait where
it is.
What it leaves undecided:
nothing that is still live:
the read it added is not built,
so the point it raised (whether a task a person started under a system unit counts as one)
no longer arises.

**Option B,
which is the answer:
end a system unit's task too.**
How it works and what it gives up:
the record's words quoted above,
and no more than they say.
What its text leaves open:
the three states named above,
each with its ways in "What the answers did not decide".

**Option C,
not taken:
refuse every unit's task.**
How it works:
exit 1 naming the unit and `systemctl stop`.
What you see:
the clone intact and a command to run.
What you lose:
the removal does not finish until you run that command.

Ranking as it was put,
A > C > B:
A finishes and keeps the machine's services out of a flag's reach;
C does not finish;
B finishes at the cost of a machine-wide service,
which no record of this
project put behind a typed flag.
The answer of 2026-11-28 is that record,
and the point it gives up in the same words is "a typed flag in one checkout can take down a
machine-wide service,
and the act cannot see what depends on it".

### Question 3: a locked mount namespace holds the copy

**Status:
taken from the record as stated in a question,
unapproved beyond that text.**
The record's words for this decision,
the second of the four:

> - the processes of a locked mount namespace that is not the person's own service are ended,
>   which frees the copy;

Those words also close the one point Option A left open,
because a locked namespace belonging to another account is not "the person's own service".

The holder's mount namespace is owned by a user namespace of its own,
which is what a bubblewrap sandbox,
a rootless container,
or a sandboxed unit gets.
No unmount reaches that copy:
this round measured `EINVAL` inside it as root (`keep/arm-userns.log`),
and the 2026-11-27 round measured the same.

**Option A,
recommended,
and the route the record states:
two forces end that namespace's tasks.**
How it works:
the signal stage ends the namespace's tasks,
`SIGTERM`,
the wait,
`SIGKILL` through a pin,
and the copy goes with the namespace;
then the act's own unmount and the destroy follow.
What you see:
the clone destroyed,
and one line naming the sandbox and the tasks it ended.
What you lose:
everything the sandbox or container had not saved.
What a yes leaves undecided:
whether a locked namespace belonging to *another account* takes question 1's route or refuses.

**Option B:
keep `holder-locked`.**
How it works:
the removal refuses before any signal,
naming the namespace and its holder.
What you see:
exit 1 with that line,
and the clone intact.
What you lose:
the removal does not finish,
and you have to find and stop the sandbox yourself.

Ranking A > B,
because the only other way to free a locked copy is to stop its tasks by hand,
so B moves the same work onto you and calls it a refusal.
A amends the answer of 2026-11-22 quoted in
"What this amends",
and that amendment is the price.

### Question 4: a locked holder that is a service unit of your own user manager

**Status:
taken from the record as stated in a question,
unapproved beyond that text.**
The record's words for this decision,
the third of the four:

> - a holder that is a service of the person's own user manager is stopped through that manager first,
>   and its processes are ended only where the stop fails or the service comes back;

Option A below is that route in this design's own words.

This is the one locked holder the built arm already has a route for:
stop it through the manager
that owns it (`a_locked_holders_own_unit.rs`,
`a_service_unit_stopped_through_the_accounts_manager.rs`).

What this round found first,
and what it means for the question:
on systemd 259 with an unprivileged account,
a `PrivateMounts=yes` transient unit had **no mount
namespace of its own** and held no copy of the clone (`keep/arm-locked.log`),
and the image
forbids unprivileged user namespaces outright
(`kernel.apparmor_restrict_unprivileged_userns=1`),
so the account cannot make a locked namespace
by hand either.
The shape this question is about exists on this project's own record for root's manager on systemd
255,
and a bubblewrap sandbox on a machine whose kernel allows unprivileged user namespaces;
neither was available on this round's guest.
So this question is put on the 2026-11-27 reading and the code,
and this round's own contribution is
the `Restart=` reading and the fact that the shape did not appear.

**Option A,
recommended,
and the route the record states:
the manager's stop,
with the tasks' end as its fallback.**
How it works:
four reads tell the unit apart (the namespace's owner,
the unit's name in the control-group line,
the manager's answer for that name,
and your protected set);
then `StopUnit`,
and a wait of `T_stop` for the control group and the namespace to go;
where the stop was refused,
a task is still there at the bound,
or the unit is active again,
the act ends the unit's tasks and says so.
What you see:
the clone destroyed,
one line saying whether the manager's stop or the fallback did it.
What you lose:
the service's work,
ended the way its own manager ends it,
or,
in the fallback,
everything its tasks had not saved.
What a yes leaves undecided:
whether the fallback waits one `T_stop` for a `Restart=` unit to come back before ending tasks,
which this round measured mattering:
a unit whose main task was killed outside its manager was `active` again inside two seconds with a
new main task that held the clone (`keep/arm-unit-stops.log`).

**Option B:
end the unit's tasks directly and never ask the manager.**
How it works:
the signal stage over the unit's control group.
What you see:
the clone destroyed,
with no line from the manager.
What you lose:
the service's own cleanup,
which a stop runs and a `SIGTERM` to its tasks may not,
and the manager's accounting of what happened.
What a yes leaves undecided:
the same `Restart=` question,
with no manager call to answer it.

**Option C:
keep today's refusal.**
How it works:
`holder-locked`,
naming the unit and the stop command.
What you see:
exit 1 and a command to run.
What you lose:
the removal does not finish.

Ranking A > B > C:
A finishes and keeps the service's own way of leaving,
which is the only
difference between A and B;
B finishes and takes the service's cleanup away;
C does not finish.

### Question 5: the command must end its own session or one of its own ancestors

**Status:
answered,
"Detach first".**
The record's own words
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The removal detaches itself before it ends its own session"):

> How:
> after writing the destruction plan the wrapper forks;
> the child starts its own session,
> changes to a directory outside the clone,
> ignores SIGHUP,
> records itself as the requester and makes the act;
> the parent exits.
> What you see:
> the shell dies,
> the clone is gone,
> and the removal's own lines are in its receipt and plan,
> not on the dead terminal.
> Gives up:
> the terminal output and the exit status.
> Leaves open:
> whether a failure in the detached child is also printed by the next command,
> and how long a plan stands when the act never finishes.

The two things that text leaves open are the first two of
"What the answers did not decide".
Option A below is the same route in this design's own words,
and the detached child measured this round is its evidence.

The holder is your terminal's shell,
your terminal,
or a process above the command.
Ending it ends the session the removal is printing into.

**Option A,
recommended and the answer:
the removal detaches itself first.**
How it works:
after writing the plan,
the wrapper forks;
the child calls `setsid`,
changes to a directory outside the clone,
ignores `SIGHUP`,
writes the caller property with its own identity,
and makes the act;
the parent exits.
The act then ends the recorded session leader and ancestors,
which are neither its session nor
its ancestry any more.
What you see:
the shell dies;
the clone is gone;
the removal's own lines are in the receipt and
the plan,
not on the dead terminal.
Measured this round,
with a pty and a session leader holding the clone:
a child that stayed in the dying session received `SIGHUP`,
and a child that called `setsid`,
changed to `/` and ignored `SIGHUP` received nothing and kept working in a session of its own
(`keep/arm-session-death.log`).
What you lose:
the terminal's output,
which the other options lose too,
and the exit status,
which has no reader.
What a yes leaves undecided:
whether a failure in the detached child is reported only through the receipt or also through a
line the next command prints,
and how long the plan is kept when the act never finishes.

**Option B:
the removal re-executes itself as a unit of your own user manager.**
How it works:
a transient user unit runs the act and writes the request;
the wrapper waits for the receipt.
What you see:
the shell dies,
the clone is gone,
and the manager's journal names the unit.
What you lose:
the manager must be running **and lingering must be on**,
because ending the last
login session stops the account's manager after `UserStopDelaySec`,
ten seconds by default,
which stops the unit mid-act;
and the receipt is the only thing naming you as the cause.
What a yes leaves undecided:
which of the two fallbacks is used where lingering is off (the detach or the plan).

**Option C:
the plan and the next command.**
How it works:
write the plan,
end what must be ended,
print one line saying the next command finishes it,
stop.
What you see:
the shell dies,
then you run the removal again and it finishes from the plan.
What you lose:
one command,
as the owner's own option text says.
What a yes leaves undecided:
how long the plan stands before the slot refuses a new add.

**Option D:
unmount under them and end nothing.**
How it works:
the caller's namespace loses the copy;
the shell stays.
What you see:
the removal's ordinary report,
because the terminal survives,
or `EBUSY` while the
caller stands in the clone.
What you lose:
nothing is ended,
and the commonest case is not passed.

**Option E:
the root mode,
and a request that outlives your command.**
How it works:
the installed handler does the act after your command is gone.
What you see:
the clone destroyed with nothing on your terminal.
What you lose:
the rule that a forced request's authority lasts only while its writer lives,
quoted in "What this amends".

Ranking A > B > C > D > E:
A over B because A finishes on any account that can fork,
and B needs a manager and lingering,
which a server account and a container do not have and a desktop does not have by default,
while what B adds is a journal line and not a finished removal.
B over C because both finish and B finishes in one command where C needs two.
C over D because C passes every case by ending what holds the clone and D does not pass the caller
standing in it.
D over E because D ends nothing and needs no new authority,
where E makes a destructive request
act after its writer is gone,
which is the one thing the duration rule exists to prevent.

**Pairs that cannot both be built**:
B with question 6's option B.
B starts a unit,
and question 6's option B refuses every removal the manager started,
so the pair refuses the route it recommends.
Neither of the pair was taken:
question 5's answer is A,
and question 6's is A too.

### Question 6: a removal the service manager started

**Status:
taken from the record as stated in a question,
unapproved beyond that text.**
The record's words for this decision,
the fourth and last of the four:

> - a removal the service manager started is accepted when its control group names its unit.

Option A below is that route in this design's own words,
and the control-group lines read on this machine are its evidence.

Today the removal refuses `--force` outright when the command's parent is the manager,
or its session leader's parent is,
because the manager "cannot be told apart from the process that
asked for it" (`started_by_the_service_manager.rs`).

**Option A,
recommended,
and the route the record states:
lift it,
and name the requester by its own unit.**
How it works:
the removal reads its unified control-group line,
takes the last component,
and requires it to end
`.service` or `.scope`;
that unit's tasks are the never-end set;
a line whose last component names no unit refuses.
Read on this machine (`keep/arm-cgroups.log`):
a Pi run's own command carries
`0::/user.slice/user-1000.slice/user@1000.service/app.slice/<the run's unit>.service`,
and a command under `systemd-run --user --scope` carries `.../run-<token>.scope`.
The gate read's own probe,
kept beside this round's logs,
read `.../app.slice/claude-code-bash` for a Claude Code Bash command,
which names no unit.
What you see:
the removal runs where it refused before;
the report names the unit it was started from.
What you lose:
the sentence that told you to run it as a child of the process that wants it,
and the guarantee that a request from a unit cannot act:
its witnesses are the journal and the
receipt.
What a yes leaves undecided:
whether a unit name that no longer exists refuses or falls back to the session,
and whether the harness's own unit name (a run's service,
which is every command of that run)
should be the set rather than the command.

**Option B:
keep today's refusal.**
How it works:
exit 2 with the sentence naming the manager and the remedy.
What you see:
the same refusal as today,
under any force count.
What you lose:
a removal run from a unit,
a timer or a hook never finishes with any force count.
What a yes leaves undecided:
nothing;
it is today's behaviour.

Ranking A > B:
A is the only one of the two that finishes a removal the manager started,
and the property the refusal protected (the removal never ends the manager or an unrelated unit) is kept
by the new set;
B keeps a refusal whose stated reason was that the requester could not be told
apart,
which the control-group line answers.

### Question 7: which refusals survive two forces

**Status:
answered,
"Keep all three".**
The record's own words
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"Three guards stay under two forces"):

> How:
> two forces pass a person's lock,
> an unreadable plan whose clone still stands,
> an unprovable clone,
> a changed worktree and every endable holder,
> and still refuse at these three.
> Each refusal names itself and its reason.

The three,
in the record's own list:
a destruction plan that cannot be read while the pool no longer has the clone;
the four proof checks the forced removal still runs;
and a command whose control group names no unit when the service manager started it.
The record also says the same question listed eight states the act cannot read or cannot finish,
"which stay refusals because force has nothing to pass there",
so the eleven of "Every refusal that survives two forces" are all decided.
The list's twelfth was decision 2's,
which the answer withdrew.

Every state in "Every refusal that survives two forces" stays refused under the answer.
Each is listed with its reason there,
and each can be lifted only by a mechanism the act does not
have today:

- a blind read,
  an unendable holder and a task that outlives `SIGKILL` are states where the act
  does not know what stands or could not finish what it started;
- a parent mount that is not the checkout's,
  and a mount under the copy,
  would destroy another
  dataset's data;
- no destination for way 7 leaves no route that names the copy;
- a taskless namespace on a kernel without `listns` cannot be named;
- a control-group line that names no unit gives no identity;
- a plan that cannot be read whose clone is gone,
  and a lock that could not be deleted,
  are states where finishing deletes the only record,
  which the force round's own record keeps;
- and four refusals the force round's record keeps:
  transferred history,
  the origin-side hit,
  the deferred-origin checks,
  and the holder scans,
  which still run and still refuse what they
  cannot prove.

**Option A,
recommended and the answer:
keep all of them.**
What you see:
a removal that stops with a sentence naming the state and,
where a command helps,
the command.
What you lose:
a removal that meets one of these does not finish,
whatever you type.
What the answer leaves undecided:
whether any one of them should be lifted later,
which this answer does not decide for good.

**Option B,
not taken:
lift one or more by name.**

**Option B:
lift one or more by name.**
How it works:
the named state stops refusing,
and the act goes on with what it has.
What you see:
the removal finishes,
and the report says what it did without a proof.
What you lose:
for each lifted state,
the thing its reason protects,
which is another dataset's
data,
the only record of an earlier run,
or the truth of what the act could not read.
What a yes leaves undecided:
what the act does when the lifted state is the only thing that stood
between it and a destroy it cannot attribute.

Ranking A > B:
B lifts the only guards the act has for states it cannot read,
and each of them
protects data rather than a process;
A keeps them and says so.

### Question 8: `T_wait`, the wait between `SIGTERM` and `SIGKILL`

**Status:
a pick with the veto open.**
The record did not ask this one
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"The three waits,
which are the session's picks with the veto open"):

> Not asked.
> The design's eighth to tenth decisions carry step 22's proposals:
> 2000 ms between `SIGTERM` and `SIGKILL`,
> a handler heartbeat of 1000 ms with a window of 4000 ms,
> and 2000 ms for a locked unit's stop.
> The design states what contradicts the window past about 205 clones.
> Unapproved and non-final until the owner says otherwise.

**Option A,
recommended and the pick:
2000 ms**,
9.9 times the slowest cooperating exit this round measured (202.905 ms).
How it works:
a holder is asked out;
if it is still there after 2000 ms it is killed through the
same pin.
What you see:
a cooperating holder leaves in milliseconds and you never wait;
a holder that ignores the ask costs two seconds.
What you lose:
two seconds,
once,
for a holder that will not leave.
What a yes leaves undecided:
whether the wait is one budget for the whole act or restarted for each
holder,
which changes what a clone with three ignoring holders costs.

**Option B:
1000 ms**,
half,
4.9 times the slowest cooperating exit.
What you see:
an ignoring holder costs one second.
What you lose:
the margin over a holder that flushes a large file,
which this round did not measure
on a real disk.
What a yes leaves undecided:
the same budget question.

**Option C:
5000 ms**,
two and a half times A.
What you see:
an ignoring holder costs five seconds.
What you lose:
five seconds for every holder that will not leave.
What a yes leaves undecided:
the same budget question.

Ranking A > B > C:
A is the only one with margin over a measured cooperating exit and without a
five-second ceiling on a holder that ignores the ask;
B halves the margin for one second;
C pays three extra seconds for margin nothing measured a need for.

### Question 9: `T_h`, the heartbeat period, and its window

**Status:
a pick with the veto open.**
The record did not ask this one either,
and its words are the same paragraph as question 8's:
1000 ms,
with four periods,
is the design's eighth to tenth decision carried over from step 22,
"Unapproved and non-final until the owner says otherwise".

**Option A,
recommended and the pick:
1000 ms,
with four periods,
so a window of 4000 ms.**
How it works:
the handler advances a counter each period;
the wrapper reads four periods of no
movement as a dead handler.
What you see:
a dead handler costs four seconds before the removal cancels itself and leaves the
plan.
The lowest measured basis for it is this round's act stage at 40.232 ms,
so the period is 24.9
times the slowest stage and the window 99 times it.
What you lose:
nothing at rest;
on a parent past about 205 clones,
a live handler running one sweep
can be read as dead,
and the removal cancels itself and leaves the plan for the next command.
What a yes leaves undecided:
whether the window is four periods or a fixed duration,
which matters as soon as the period moves.

**Option B:
500 ms,
window 2000 ms.**
What you see:
a dead handler costs two seconds;
a sweep past about 100 clones can read as death.
What you lose:
half the window,
for twice the false cancellations on large parents.

**Option C:
2000 ms,
window 8000 ms.**
What you see:
a dead handler costs eight seconds,
and the window covers a 256-clone sweep.
What you lose:
eight seconds of a person's time every time a handler dies.

Ranking A > C > B:
A keeps step 22's window,
which covers this project's own parent size today
(between 31 and 33 linked worktrees when the gate read counted) and not a 256-clone sweep;
C covers the larger sweep and costs four more seconds of a dead handler;
B narrows the window to the point where a third of step 22's own 256-clone readings would read as
death.

### Question 10: `T_stop`, the wait for a locked unit's stop

**Status:
a pick with the veto open.**
The record did not ask this one either,
and its words are the same paragraph as question 8's:
2000 ms is the design's eighth to tenth decision carried over from step 22,
"Unapproved and non-final until the owner says otherwise".

**Option A,
recommended and the pick:
2000 ms.**
How it works:
the manager is asked to stop the unit;
the act waits up to 2000 ms for the control
group and the namespace to go,
then ends the unit's tasks and says so.
What you see:
a service whose own stop is quick is stopped cleanly;
a slow one is cut short at two
seconds and its tasks ended.
What you lose:
a service whose `ExecStop` needs longer than two seconds,
which the manager's own
default allows up to ninety,
is ended the hard way.
What a yes leaves undecided:
whether the wait is one per unit or one for the whole act,
and whether a unit still active at the bound is asked again before its tasks are ended.

**Option B:
1000 ms.** What you see:
the same,
one second earlier.
What you lose:
twice as many
services cut short.

**Option C:
5000 ms.** What you see:
the same,
three seconds later.
What you lose:
three seconds for a unit that is not going to stop.

Ranking A > C > B:
step 22 measured a transient unit's stop at 6 to 15 ms,
median 7,
and this round's slowest stop of a unit that holds nothing is 13.561 ms,
so the wait is a bound on a service's own cleanup and not on the
manager's answer;
A is the only arm that neither doubles the cut-short rate (B) nor pays three
extra seconds for a service that is not stopping (C).

## What the answers did not decide

An answer covers the text of its own option and no more.
Five states stand outside those texts:
two that the detach's own text names and leaves open,
and three that "End it too" says nothing of.
Each is stated here as **open**,
with every way it could work,
what that way stores or changes for good,
what it gives up,
and the way this design would pick and why.
None of them is decided in the body of this design:
the coordinating session adopts one or asks the owner.
A way named here is a proposal and nothing more.

### Whether a failure in the detached child is printed by the next command

The detach's text says the removal's own lines are in the receipt and the plan,
"not on the dead terminal",
and names this as one of the two things it leaves open.
What is already there to read:
the child files a receipt whose outcome is one of the receipt's own words and,
for a refusal or a failed step,
names the step that failed (`forced_receipt.rs`);
the holders the act ended are the handler's journal alone;
and the plan written before the fork holds every name the act settled.
What is not there is any reader:
the parent is gone,
the wrapper that would have waited on the receipt is gone with it,
and no command reads a receipt after the fact.

- **Way A:
nothing beyond the receipt and the plan.**
  How it works:
  the child files what it came to and the plan stands,
  and a person reads the plan with `git monochromatic-git-policy-cli cancel-worktree-removal <slot>`,
  which already reads it,
  and the receipt in its own file in the receipts folder,
  which no command reads today.
  What it stores:
  nothing new;
  both files are written by any act today.
  What it gives up:
  a failure is only where a person who was told to look for it looks,
  so a person who never returns to that slot never learns that the flag failed,
  and the answer's cost ("the terminal output and the exit status") becomes
  the loss of the answer itself.
- **Way B:
the next command that reads the slot prints one line of the receipt.**
  How it works:
  the removal's own entry already reads the slot's plan
  (`removal_resume.rs`,
  `plan_reading.rs`),
  so one more read of the receipts folder under the plan's `cloneGuid` and `run` nonce
  yields one line naming the slot and the failed step,
  printed before the command does anything else.
  It is printed again on every command until the plan is settled,
  which needs no state to know.
  What it stores:
  nothing;
  the receipt is the authority and no marker records that a line was printed.
  What it gives up:
  a line on a command that is not about the removal,
  because an add of that slot reads the same plan,
  and one file open on every such command where no receipt stands.
- **Way C:
the next command refuses while an unsettled plan stands.**
  How it works:
  the same read,
  and a refusal that names the plan and the settling command,
  as the unreadable-plan refusal already does.
  What it stores:
  nothing.
  What it gives up:
  a slot a person cannot use until the plan is settled,
  even where the act finished and only the receipt went unread,
  which turns a report into a stop the answer's text did not ask for.

**The way this design would pick:
B.**
A leaves the record where only a person already suspicious of it looks,
and the answer sold exactly that record as the substitute for the terminal.
C spends the slot's usability on a message.
B costs one read on a path that already opens a file and one line that cannot be stale,
and it reaches a person on the way back into the slot,
which is where a failure matters.

### How long a plan stands when the act never finishes

The detach's text leaves this open in its own words.
What a plan holds that is tied to one boot:
an unmount nonce and a mount id (`unmountMountId`),
and a start moment;
a mount id names no mount after a reboot,
which is the fact that decides between a clock and a boundary.
What the next removal of that slot does already:
it re-proves the clone it is about to destroy,
by the record's GUID against the pool and by the lineage proof
(`removal_entry_facts.rs`,
`lineage_proof.rs`).

- **Way A:
no bound at all.**
  How it works:
  the plan stands until a person settles it or a later removal of the same slot finishes from it.
  What it stores:
  nothing.
  What it gives up:
  a plan keeps offering to act after every part of it that names the machine is gone,
  so a command may resume an act whose mount id and pids now name other things.
- **Way B:
a bound in time from the plan's own start moment.**
  How it works:
  a plan older than the bound is named and not resumed.
  What it stores:
  one number,
  and the plan already carries the moment.
  What it gives up:
  the number itself,
  because what makes a plan unresumable is what a reboot or another command changed and not
  how long the clock ran;
  a plan interrupted over lunch would be refused while one interrupted overnight would not.
- **Way C:
a bound by the boot.**
  How it works:
  the plan gains the boot id the receipt already carries (`forced_receipt.rs`,
  whose boot id is read from `BOOT_ID_PATH`),
  and a plan from another boot is named with the settling command rather than resumed.
  What it stores:
  one key in the plan's header,
  which is a fixed list of eighteen keys today (`plan_words.rs`,
  `PLAN_KEYS_IN_ORDER`),
  so the grammar's version moves and a reader refuses an older plan by its version line
  instead of misreading it.
  What it gives up:
  an act interrupted by a reboot cannot be finished by any command,
  and every reader of a plan learns one more key.
- **Way D:
nothing new,
because the proof is the authority.**
  How it works:
  the plan's timed and process facts are read as hints,
  and the re-proof that already runs decides whether anything is destroyed.
  What it stores:
  nothing.
  What it gives up:
  the proof answers whether the clone is the record's and not whether a mount id recorded
  before a reboot names the same mount,
  so a design that leans on it here is claiming a read the proof does not make.

**The way this design would pick:
C,
with D's rule written beside it.**
A plan stands across every command of one boot with no time bound,
because each of those commands re-proves the clone before it destroys,
and a plan from another boot is named rather than resumed.
The boot is the boundary that names exactly the facts a reboot destroys;
a clock would refuse plans for a reason unrelated to what is false in them,
and D alone leaves a mount id read as if it still meant something.

### A unit that restarts its process and holds the next clone

"End it too" says what a person sees:
the clone is gone and the service has lost a process,
"or restarts if its unit says so and then may hold nothing or hold the next clone".
It does not say what the act does about the second half.
Measured this round:
a unit whose main task was killed outside its manager came back inside two seconds with a new
main task that held the clone again (`keep/arm-unit-stops.log`).
Question 4 leaves the same point open for the person's own units,
where the fallback is a manager stop.

- **Way A:
nothing beyond the answer's words.**
  How it works:
  the act ends the task and its report says the unit may restart.
  What it stores:
  nothing.
  What it gives up:
  the clone may be held again before the act's destroy,
  which then answers `dataset is busy`,
  so the removal stops after it has already ended a process.
- **Way B:
one read after the last signal,
reported and not acted on.**
  How it works:
  the act asks the manager once whether the holder's unit is active again and says so in the
  receipt and the report,
  ending nothing further.
  What it stores:
  one word in the act's answer beside the outcome it already files.
  What it gives up:
  nothing is prevented;
  what a person gains is the reason their removal stopped.
- **Way C:
the system manager asked to stop the unit,
as decision 4 does for the person's own.**
  How it works:
  `StopUnit` over the system manager,
  so the unit's own `ExecStop` runs and its restart policy is the manager's to apply.
  What it stores:
  nothing the act does not already write.
  What it gives up:
  the answer's own sentence,
  which ends "the system unit's process the way it ends another account's",
  and a stop through the manager is another act that ends the unit's work rather than one process;
  it also puts a machine-wide unit's life behind the flag rather than one of its tasks.
- **Way D:
a bounded loop that ends each new holder.**
  How it works:
  the act reads the holders again after a kill and ends the ones that came back,
  until the act's own give-up window closes.
  What it stores:
  nothing.
  What it gives up:
  a unit that restarts every second is fought until the window closes,
  and the bound borrowed for this is a wait nobody measured for this purpose.

**The way this design would pick:
B.**
A leaves a person with the pool's `dataset is busy` and no reason for it.
C and D both do more than the answer's text says,
one by ending a unit through its manager and one by ending an unknown number of processes,
and the text already accepts the restart as part of what the flag costs.
B makes that accepted sentence observable for one read and one word.

### A unit the root handler itself runs under

The act's root work is a service of root's manager,
and the act's receipt is filed into a root-owned folder by that side
(`forced_receipt.rs`).
Decision 6's never-end set is the tasks of the requester's own control group,
which spares the manager and anything above the requester's unit;
the handler's unit is none of those when a person in a terminal asks,
so under "End it too" its tasks are endable like any other system unit's.
That is the state the answer says nothing of:
a task of the unit that files the act's own receipt holds the clone.

- **Way A:
end it too,
like any other system unit's task.**
  How it works:
the same pin and the same wait as decision 1's.
  What it stores:
  nothing.
  What it gives up:
  the receipt,
  which is the one record the detach's answer keeps for a terminal that is gone,
  if the task that files it is the one that held the clone.
- **Way B:
the act's own recorder is excluded by process identity.**
  How it works:
the child records the process number and start time of the task that files the receipt in the
request,
and the matcher never ends that one,
by the rule the preflight already uses to name the caller and its ancestors.
  What it stores:
  nothing new;
  the identity travels in the request the act already writes.
  What it gives up:
  one more exclusion beside the never-end set,
  and a holder that happens to be the recorder itself is not ended.
- **Way C:
refuse where the holder's unit is the handler's own.**
  How it works:
the control-group read names the unit,
and the act refuses with a sentence naming it.
  What it stores:
  nothing.
  What it gives up:
  a removal that the handler's own work blocks stops,
  which is a new refusal the answer's text did not name.
- **Way D:
file the receipt from a task the act starts for it.**
  How it works:
a short-lived helper whose only work is the filing,
so no holder can be the filer.
  What it stores:
  nothing.
  What it gives up:
  the receipts folder gains a second kind of writer,
  and what makes a receipt trustworthy stops being the handler's own identity.

**The way this design would pick:
B.**
It keeps the answer's mechanism whole,
because every other task of that unit stays endable,
including the one that holds the clone,
and it costs one field in a request that already carries the caller's identity.
A risks the only record;
C stops a removal for a reason nobody decided;
D changes who writes the receipts.

### The first process of the machine

"End it too" says nothing of pid 1.
This design's own rule keeps it:
the manager,
pid 1 and anything above the requester's own unit are never ended by any count.
What the answer changed about it is nothing:
pid 1's control group is `/init.scope`,
so the `system.slice` read the withdrawn option would have added never covered it either,
and no way exists to take a mount reference or a descriptor out of another process from outside,
so nothing but ending the process frees a copy pid 1 holds.

- **Way A:
keep pid 1 in the never-end set,
and refuse there by name.**
  How it works:
  the preflight names the holder as the first process and the removal stops,
  with a sentence saying why no force count ends it.
  What it stores:
  nothing.
  What it gives up:
  the removal cannot finish in that state,
  which is the one place the answer's "everything" meets a process whose end is the machine.
- **Way B:
end it too.**
  How it works:
the same pin and the same wait.
  What it stores:
  nothing.
  What it gives up:
  the machine.
  No record of this project authorises it,
  and a state that needs it is a broken machine rather than a held clone.
- **Way C:
no exception in the preflight at all.**
  How it works:
the first process is classified like any other task and the act sends `SIGTERM`.
  What it stores:
  nothing.
  What it gives up:
  the difference between ending a service and ending the machine,
  which disappears exactly where the two are one process.
- **Way D:
no name,
and the pool's word instead.**
  How it works:
nothing ends pid 1 and the destroy answers `dataset is busy`,
which is what a person reads.
  What it stores:
  nothing.
  What it gives up:
  the name of the holder,
  so a person reads why the clone is busy without reading what holds it.

**The way this design would pick:
A.**
It is the one place where the answer's premise,
that a typed flag may stop a machine-wide service,
meets its limit,
that a typed flag may not stop the machine,
and A says so in a sentence where D hides it and B is not a way at all.

### Points the answers did not close, already stated beside their decisions

These are not new gaps.
The answer did not touch them and each stands where its decision put it:

- question 4's fallback:
  whether it waits one `T_stop` for a `Restart=` unit to come back before ending its tasks;
- question 6's two:
  whether a unit name that no longer exists refuses,
  and whether a run's own unit should be the set rather than the command;
- questions 8 to 10's one question each:
  whether a wait is one budget for the whole act or one per holder,
  whether a window is four periods or a fixed duration,
  and whether a unit still active at `T_stop` is asked again before its tasks are ended;
- question 7's:
  whether any of the eleven refusals should be lifted later,
  which the answer leaves open for good;
- question 1's:
  whether the line naming an ended task carries the task's command line.

## What the gate read got wrong

Each finding of the read of 2026-11-28,
and what this revision did with it.
A finding is "wrong" only where the line or the run that settles it says so.

### H1: the rules contradicted each other

**Right,
and fixed.**
The two sentences it quotes (the manager and "no other unit" never ended,
beside a unit's task
ended) are gone,
replaced by the one rule in "The two rules the gate read found contradicting each
other".
Its scope claim is right too and is corrected in "A scope,
and the shell that launched it":
the scope's jobs share the caller's session but not its control group,
so the shell that launched
the scope is outside the set,
and this revision says what happens to it.
Its absence finding (no table of holder classes) is answered by "Holder classes against no force,
one force and two".

### H2: the unit route's identity is unstated

**Right,
and fixed.**
"How long a forced request's authority lasts" is quoted in "What this amends" and kept:
the unit's own task writes the request,
so the requester of record is the process that runs the
act,
and the handler's identity check is meaningful.
"This is not the root mode" says why.
Lingering is named as part of the route's trigger,
with `UserStopDelaySec` and the ten-second
default.
What the read says the arms did not exercise (root's manager,
a script doing the kill itself)
is what question 5's option B still rests on:
**designed,
and not run on an unprivileged manager
with lingering off.**

### H3: what is built is misdescribed

**Right,
and fixed.**
The two rows carry an ending in the data,
the taskless route is built,
and the locked refusal is
in the preflight;
"What is built today" says all three,
and "The delta a release would have to
make" lists what a release changes.
One thing the read could not see,
because it read commit `0d03853329`:
merge `7c4962988d` landed
after that commit and the removal **does** read a force count now,
in the four places
"What is built today" names.
The read's statement that "the removal reads no force at all and no part of the code reads two" is
therefore wrong at `main` and right at the commit it read.
Its finding that no force count ends a process stands.

### H4: the values are round numbers carried over

**Right,
and fixed.**
"The values" states each as step 22's proposal with what sizes it,
and states what contradicts
them,
including its own 256-clone and 512-clone sweeps and the "above about 205 clones" reading.
The "sixty-four" figure is corrected there.
The read's point that a timer thread makes a stage's length no bound on the period is accepted:
`T_h` is now said to be bounded by starving the timer thread,
which nothing has measured.

### H5: the refusals and the fourth record

**Right,
and fixed.**
"Every refusal that survives two forces" listed twelve when the read was answered,
each with its reason,
and question 7 put
them to the owner.
One of the twelve is gone since the answer:
the refusal for a task of a system unit,
which leaves eleven,
and the first screen and that list say so.
The fourth record is named and quoted in "What this amends".
The scope-of-yes point is accepted:
a yes to question 1 covers ending another account's task and
nothing else,
and "what a yes leaves undecided" says so in each question.

### H6: the first screen

**Right,
and fixed**:
"What is asked,
what is recommended,
and what rests on a measurement".

### M1: the arms did not test what they were cited for

**Right,
and fixed by narrowing.**
The two service-manager arms' claims are no longer made:
the earlier revision's sentence that a
unit "held its copy" and the `EBUSY` it cited are gone,
and the `plan-then-next-run` arm is cited
only for what it shows,
that a plan survives and a second run finishes from it.
The candidate the read says was never examined (the detach) is now question 5's option A,
designed in full,
and measured this round with a pty:
a child that detaches receives no `SIGHUP` where one
that stays in the session does (`keep/arm-session-death.log`).

### M2: "holder gone, dataset free" through settle sleeps

**Right,
and fixed.**
`T_release` is proposed with this round's reading:
the destroy is asked at the instant the exit is
reported,
then every millisecond until it answers or one second passes.
The reading is in "This round's readings".

### M3: bundled decisions and unreachable combinations

**Right,
and fixed.**
Ten questions,
one decision each,
with the pair that cannot be built named in question 5.
The body no longer ranks complements as alternatives:
"end then unmount" is the act's order and
not an option beside its parts.

### M4: no reasons between adjacent pairs

**Right,
and fixed**:
every question's ranking gives one.

### M5: labels without a result, and refusals re-asked

**Right,
and fixed.**
Each option has "what you see",
"what you lose" and "what a yes leaves undecided",
and the slot
holds a choice rather than a cost.
Question 4's option B (keep today's refusal) is kept only because the read's point is that the
owner's own option text accepted the service manager:
so it is now question 6's option B and is
labelled as today's behaviour,
while question 4's is about the stop's route,
which the owner's
text did not touch.
Internal labels ("the retort",
"the protected set",
"way 7",
"the kind's own word") are gone from
the questions.

### M6: readings on the older stack read as settled

**Right,
and fixed by stating four facts with every reading.**
The earlier revision's sentences that read as settled are either corrected ("the shape 255 gives"
is now an open question for 262) or moved to "What was not measured,
and why".
This round added readings on a newer stack where it could,
and says which of the four facts each
of them has.

### M7: what a person loses

**Right,
and fixed**:
five losses the read names (ancestors,
other accounts,
dependent units,
outside the clone,
the clone's own uncommitted files) are in "What a person loses" and in each
option.

### L1: slips in what the design quotes

**Right,
and answered.**
None of the earlier revision's quoted blocks survives:
this revision quotes this round's own logs,
and every quoted line is checked against its log by a script before the commit
(`keep/check-quotes.py`,
whose finding count is in the report).
The earlier logs' slips (a start time,
six lines under the wrong log's name,
a paraphrased refusal,
two rounded multiples) are recorded here so a reader of the old revision knows what to distrust.

### L2: two timing arms were not the work they were named for

**Right,
and fixed.**
This round's stage arm is named `enter a holder's namespace, unmount, reap the holder, unmount at
home`,
and the enter-and-unmount is timed beside it as its own arm,
so the parts can be told apart.
Every ratio in "The values" is given with the range it was taken over where the arm has more than
one round,
and this round's own stage control turned out to time the fixture's creation rather than
an unmount,
which the values section says instead of using it.

### L3: arms whose controls could not have failed

**Right,
and fixed.**
The holder arm of this round has a before-state for every shape:
a plain unmount refused (path
holders) or a destroy refused with the pool's own `dataset is busy` (namespace holders).
`MNT_FORCE`'s reading cites the sources the read itself checked
(`do_umount` calling `umount_begin` only where the file system defines one,
and OpenZFS defining
none).

### L4: two numbering systems for "Question 3"

**Right,
and fixed**:
ten questions,
numbered once,
each named by its topic,
and no sentence refers
to a question by number alone.

### L5: re-running an arm on the backend the project uses

**Wrong at `main`.**
The earlier revision's block said an arm cannot reach its guest on the OVHcloud backend because of
the shared folder;
the package's own README says "Nothing an arm does is refused on `ovh` any
more",
and `bin/mvm-guest-shared-folder.ts` makes `/mnt/shared` once per guest.
This round ran every arm on that backend through that folder,
which is the run that settles it.

## The rounds that would build the forced act

Ten rounds,
in this order,
each one thing.
Each names the files it touches,
what it waits for,
and where it meets the four rounds that are now open on issues 6671 to 6675
(`doc/handover/questions-for-the-owner.md`,
"The forced removal,
shown against a real pool in a guest",
and `doc/handover/cli-git-rust-implementation.md`,
"The proposals,
and what each waits for").
Those four are the coordinating session's and come first;
a round here that meets one is blocked by it and says so.
Every round is unapproved and non-final,
and a round building a decision that is a pick with the veto open says which pick it stands on
in its commit.

The answer removed one round from what this design's recommended option implied:
nothing reads a holder's control group for `system.slice`,
so no round classifies a holder by the manager a unit belongs to.

### Round 1: the three waits take their values

Touches:
`src/native/worktree_clone_forced_removal/forced_arm_numbers.rs`,
`forced_arm_numbers_tests.rs`.
The three `Option` constants take 2000 ms,
1000 ms and 2000 ms,
so `TimeoutWindow::of_the_constants` arms and the act can run.

Waits for:
nothing.
It touches no removal path and runs beside the four fix rounds.
Meets the fix rounds:
none.

### Round 2: the removal's command path hands two forces to the forced arm

Built,
by the second of the two ways this round first measured.
Unapproved and non-final.

The block,
and the two ways past it.
The count can only reach the arm from the removal's own folder
(`src/native/worktree_clone_removal_proof_and_plan/`),
and the crate's `rust/folder-uses-links` rule refuses that use:
`worktree_clone_forced_removal` already uses `worktree_clone_removal_proof_and_plan` for its plan's shapes,
and it reaches the removal's folder in the other direction through `worktree_clone_unmount` and `worktree_copying`,
so the two folders sit in one loop the layout allow list tolerates today,
and a tolerated loop may only lose uses.
The two ways past that loop,
with what each costs:

- **Untangle the loop first**,
  which is what the rule's own help asks for:
  the shortest cut is `worktree_clone_unmount`'s use of `worktree_copying`,
  and even that leaves `worktree_clone_forced_removal` reaching
  `worktree_clone_removal_proof_and_plan` through `foundation`,
  `process`,
  `subvolume` and this crate's shared test support,
  so the round that lands this needs a graph without that loop,
  not one edge of it removed.
  What it costs:
  a structural change of several folders,
  landing before any of it.
- **Thread the arm down from the crate root**,
  which adds no allow-list line and closes no loop.
  What it costs:
  a removal-only seam in the signatures of the push and lock paths,
  and every test that builds those frames,
  for one implementation that never varies.

Which way was taken,
and why the first is still owed.
The coordinating session picked the second,
with the owner's veto open,
and that is what this round built.
The first stays work of the crate split and is nobody's here.

Where the seam's shapes live,
and what the linter said of each placement.
They live in `src/native/foundation/the_holders_a_forced_removal_hands_over.rs`:
one holder as the scan named it,
the question one scan asks,
what the arm did,
the refusal a person reads,
and the trait the removal and the arm meet at.
`foundation` is the one folder every frame between the crate root and the removal's completion already names,
so each of them may name the seam without gaining a use.
Measured with `monochromatic-lint` over the package,
one placement per run:

- the shapes in the forced folder,
  named by the removal's folder and by `invocation`,
  `push` and `worktree_copying`:
  nine `rust/folder-uses-links` findings,
  five of them the tolerated loop and four a missing `uses/` link.
- the arm's own table in the removal's folder,
  named by the same frames:
  seven of the same kind,
  four of the loop and three of a missing link.
- a shape that already sits in `foundation`,
  named by every one of those frames:
  no `rust/folder-uses-links` finding at all,
  and the one finding such a run gained was `entry.rs`'s own `rust/max-lines` count.
- the crate root naming the forced folder,
  which the allow list already tolerates:
  no finding either,
  which is why the arm can be built there.

The threading,
from the crate root to the removal's completion.
`src/native/main.rs` builds `TheForcedArmThisBuildHas`,
which it hands to `invocation::entry::run_process`,
which carries it through `drive`,
`ask`,
`run_an_invocation`,
`run_the_action` and `run_what_a_step_handed_up`.
The push path carries it through `stacking_step` and `the_push_itself`,
the lock path through `coordinated_step`,
`run_coordinated_forward`,
`the_end_of_the_run` and `after_the_run`,
and the forwarded run through `run_forwarded_git`,
`run_forwarded_git_with_its_own_steps` and `run_served`.
`TheSlotRemoval` holds it,
and `complete_the_bound_clones_removal` hands it to `RemovalCompletion`,
whose own field `forced_arm` is where the removal's order reads it.
The one point it is asked at is
`worktree_clone_removal_proof_and_plan::removal_completion_holder_scan::refuse_the_holders`,
the fresh all-namespace scan before each destroy,
and `RemovalForce::is_twice` is the one count that asks it.
Every refusal the record keeps past two forces has already passed at that point:
the lineage proof,
the plan's own refusals and the lock are the entry's,
and the deferred-origin check runs before the request the scan guards.

What this round built,
and what its controls hold.
`src/native/worktree_clone_forced_removal/the_holders_a_force_ends.rs` is the arm this build answers with:
one production caller of `ending_of`,
which names each holder's kind by the account its task runs as,
asks the table for that kind,
and answers with the sentence naming every holder,
its kind,
the ending the table gives it and the arm that kind still owes,
while making no ending.
Eight wiring controls in
`src/native/worktree_clone_removal_proof_and_plan/removal_completion_forced_arm_tests.rs` drive a whole removal over the scripted pool:
two forces hand a holder to the arm,
this build's arm stops the removal with its sentence while nothing is ended and nothing destroyed,
an arm's refusal is the removal's own stop,
one force stops at the holders and asks no arm,
no force does the same,
an inherited snapshot and an object the origin side recorded each refuse before the arm is asked anything,
with a scan that saw a holder in hand so a run that reached the arm would be seen to,
and a scan that saw no holder asks the arm nothing and lets the removal finish.
Two reds were taken.
With the whole call planted out of the scan,
five failed:
the hand-over,
this build's arm,
the arm's refusal,
one force and no force;
the three that stayed green are the two refusals and the clear scan,
which is what those three are about.
With the count's own guard planted out and the call left in,
two failed,
one force and no force,
which is the guard alone.

The two host gaps the round before this one named,
and their controls.
Both are plantable over the scripted pool,
and each now has one,
in `removal_completion_tests.rs`:

- a plan that cannot be read while the clone is gone:
  the plan file holds text the grammar refuses and the pool answers no identity for the clone,
  and `a_plan_that_cannot_be_read_while_the_clone_is_gone_stops_the_removal` holds the stop,
  the plan it names,
  and that nothing was unmounted or destroyed.
- a lock that could not be deleted:
  a folder stands where the lock file belongs,
  which is the one shape the unlink refuses on,
  and `a_persons_lock_that_cannot_be_deleted_stops_the_removal` holds that the unlink's own failure is the stop,
  that the sentence says the lock could not be deleted,
  and that the removal deleted nothing.

The sentences this round corrected.
No passage says a command reaches no holder,
because two forces do;
each says what is true now:
two forces hand the holders a fresh scan saw to the arm,
the arm this build has makes no ending,
and the removal stops at its sentence.
No passage says the act ends a holder or is shown against a real pool,
because neither is so.

What round 3 can stand on.
A count that reaches the arm at one point,
with the arm's own seam in `foundation` so any frame may name it.
Seven controls that hold the count's path,
this build's answer,
and the two refusals that answer before it.
The two host controls above,
which the round before this one had to leave out.
And the untangling of that folder loop,
still owed by the crate split and nobody's here.

Touches of this round as built:
`src/native/foundation/the_holders_a_forced_removal_hands_over.rs`,
`src/native/foundation/mod.rs`,
`src/native/testing/an_arm_that_ends_nothing.rs`,
`src/native/testing/mod.rs`,
`src/native/main.rs`,
`src/native/invocation/entry.rs`,
`src/native/push/`,
`src/native/lock/`,
`src/native/worktree_copying/`,
`src/native/worktree_clone_forced_removal/the_holders_a_force_ends.rs`,
`src/native/worktree_clone_removal_proof_and_plan/removal_completion_holder_scan.rs`,
`removal_completion_forced_arm_tests.rs`,
`removal_completion_tests.rs`,
`removal_command_path.rs`,
`removal_completion_inputs.rs`,
`removal_completion_head_present.rs`,
`removal_forced_acts.rs`,
`removal_stop.rs`,
`removal_stop_sentences.rs`,
`src/native/lib.rs`,
the source guard's name list and its two pinned passages,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.

Waits for:
nothing.
It meets no fix round,
and the guest arm against a real pool is round 10's.

### Round 3: the requester is named by its own control group

Built,
by replacing the parent-command check with the read decision 6 states.
Unapproved and non-final.

What the check got wrong,
on control-group text.
It refused `--force` when the command's parent,
or its session leader's parent,
was the manager,
and no command of this release asks it.
Two texts show both directions of the misreading.
The person's own scope reads this way:
`0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p498459-i546234.scope`,
whose line names a unit that holds only the command and its children,
and the check refused a removal run under it.
The harness's own directory reads this way:
`0::/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash`,
which has no manager above the command,
and the check passed it,
although the line names no unit whose tasks a removal spares.
It also never said which unit asked,
which is the one thing decision 6 makes the requester's identity.

What this round built,
and what its controls hold.
`src/native/worktree_clone_forced_removal/the_requesters_unit.rs` replaces
`started_by_the_service_manager.rs` and answers three values and one refusal:
the unit the command's own unified line names,
its control-group path,
the tasks the kernel lists in that unit's control group,
and why a line names no unit.
The parse is written by the kernel's own documentation:
the unified line is the one line `0::$PATH`,
which `/proc/$PID/cgroup` prints under "Organizing Processes and Threads",
the last component of that path must end `.service` or `.scope`,
a unit name is the manager's spelling,
its `\xNN` escapes stay as written
(`systemd.unit(5)`,
"Valid unit names",
and "String Escaping for Inclusion in Unit Names"),
and the never-end set is that unit's `cgroup.procs`,
which the kernel lists under "Core Interface Files".
Every read is the bounded one that cannot wait on a pipe,
and the tasks file is bounded at 64 KiB,
which held 343 bytes for the widest of this machine's ninety-five files under
`/sys/fs/cgroup/user.slice` (measured 2026-11-29,
`keep/cgroup-procs-bytes-and-the-shapes-of-this-machines-units.txt`).
Fourteen controls hold it:
twelve in `the_requesters_unit_tests.rs`,
whose texts are this machine's own lines,
and two in `the_refusal_sentences_tests.rs`.
Six plantings were made,
each taking one guarded line out,
and ten controls failed across them:
the ending check (three controls),
the empty-component skip (one),
the pick of the unified line (three),
the number parse (one),
the name's spelling (one),
and the sentence's escape (one).

The sentence.
`the_refusal_text` moved to `the_refusal_sentences.rs`,
with the other sentences a forced removal prints,
and it now names what the read found,
says nothing was changed,
and names `systemd-run --user --scope` as the command that gives a removal a unit of its own.
No passage says the act ends a holder or is shown against a real pool,
because neither is so.

The picks this round made with the owner's veto open,
and what each cost.
The read keeps the unit's name escaped as the kernel wrote it,
rather than decoding it,
so a manager asked for the unit in rounds 4 and 6 is asked for the spelling it holds;
decoding here would have given a name no manager has,
and the cost is that a reader who wants the plain text must unescape it.
`/proc/self/cgroup` is read through the crate's plain-file reader,
rather than a new call,
so a name another program swapped for a pipe cannot hold the read;
the cost is that the file's size bound and its open flags arrive from that reader.
A line of a tasks file that is no process number makes the whole read answer nothing,
rather than a list with that line dropped,
because a set with a hole in it is a set the removal cannot spare.
The tasks are the kernel's list in the kernel's order,
duplicates included,
because that is the text the kernel writes.
`CommandWord` and its bound stay where they were:
`ProcessRecord::command` is still that type,
and the record's shape is a later round's.
The read has no production caller yet,
and neither has the preflight:
the act's own caller comes with the round that wires the removal's order.
The chain the parent-command check sat beside is still there,
and it is the other half of the set:
`caller_chain_walk.rs` walks from the command to the first process,
and spares every ancestor,
which decision 6 replaces with the tasks of the requester's own unit,
and no round in this list touches that file,
so the set the order will spare is two halves,
until a round is named for the second one.
Keeping the ancestor half beside the unit's tasks is a pick nobody has made:
it costs a set that spares the shell that launched a scoped removal,
which is the correction "Under the service manager" makes.

What rounds 4 and 7 can stand on.
A read that answers the requester's unit and the tasks of it in one value,
`read_the_requesters_unit`,
so a sparing comparison never takes the name without the set;
a refusal that stops a removal whose line names no unit,
with its sentence;
and a per-process read that holds on this machine inside a scope,
and in a container,
which the host control shows,
by asserting the unit holds the test process itself.

Touches of this round as built:
`src/native/worktree_clone_forced_removal/the_requesters_unit.rs`,
`the_requesters_unit_tests.rs`,
`the_refusal_sentences.rs`,
`the_refusal_sentences_tests.rs`,
`src/native/worktree_clone_forced_removal/mod.rs`,
the source guard's published-name list,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.
The two files it replaced,
`started_by_the_service_manager.rs` and its tests,
are gone.

Waits for:
round 2,
because a count reaches the act only through the caller built there.
Meets the fix rounds:
none;
its evidence is this machine's own control-group lines and a host control over them.

### Round 4: another account's task, and a system unit's task, are ended

Built on the host,
with controls over children this account started and over holders a request names,
and with nothing shown against a real pool or a real foreign process.
Unapproved and non-final.

What stood when the round began,
and what changed.
Both rows carried the ending the decision of 2026-11-22 gives them,
with `shown_by` reading "no round shows this kind's end",
and nothing ended a holder of any kind:
`end_the_blockers` was a stage no caller asked,
and the arm a two-force removal reaches answered with its sentence
(`src/native/worktree_clone_forced_removal/the_holders_a_force_ends.rs`).
This round builds the one mechanism both kinds take,
the controls that show it,
and the read the request's own pair comes from.
No command reaches any of it:
the arm still makes no ending,
so a two-force removal still stops at its sentence.

The pin,
from the kernel's own documentation.
`pidfd_open(2)` makes "a file descriptor that refers to the task referenced by pid",
and `pidfd_send_signal(2)` sends the signal through that descriptor,
which its NOTES call "a stable reference to a specific process",
where `kill(2)` names a number "that may have been recycled for another process".
That call answers `ESRCH` when "the target process does not exist (i.e.,
it has terminated and been waited on)",
which is what a control reads once the pinned child has been reaped.
The number and its start time are proved either side of the open
(`src/native/process/member_signalled_through_its_pidfd.rs`,
`PinnedMember::open`),
and the start time is field 22 of `/proc/<pid>/stat`
(`proc_pid_stat(5)`,
"the time the process started after system boot",
"expressed in clock ticks").
A number comes back only after the kernel has handed out every number below it,
so the control that holds this rule runs in a PID namespace of its own,
and writes `/proc/sys/kernel/ns_last_pid`:
`the_pin_names_the_process_and_not_its_number` pins a child,
ends and reaps it,
has the kernel give its number to another task,
and proves two things about that moment:
the signal through the pin answers `ESRCH` while the task that took the number lives,
and the pair of the ended child's number with its own start time is one the pin refuses.

The mechanism,
and what its controls hold.
The request is `blocker_end.rs`'s `TheRequestThatEndsHolders`:
the process that asked,
with the start time that proves its number later,
and the holders,
each with the kind it was named by and the pair the preflight's endability read proved
(`holder_preflight.rs`,
`AHolderProvedEndable`,
which `ForcedPlan::holders_the_act_ends` carries on to the act).
`end_the_holders_the_request_names` refuses the whole of a request
whose holder list is past one scan's bound,
whose kind the table does not end by ending its blockers,
or whose requester the kernel refuses a descriptor for,
so no signal is sent to any holder of a request it will not serve.
It pins the requester first and reads that pin before every signal and after the wait,
so a request whose command has gone ends nothing and names every holder it left.
The holders then go through the stage that was already there:
`SIGTERM` through each holder's own pin,
the wait,
and `SIGKILL` to a survivor,
with the kill's effect read from the same descriptor.
Seven controls hold it in `blocker_end_tests.rs`,
one for each end of the wait:
`a_request_ends_a_task_of_another_account` reads the ask,
`a_request_kills_a_task_of_a_unit_that_ignores_the_ask` reads the kill,
`a_task_that_is_still_there_at_the_wait_s_end_is_survived` reads a task the kernel has released nothing of yet,
`a_request_names_a_task_that_has_gone_and_answers_gone` and
`a_request_whose_process_has_gone_sends_nothing` read the two proofs of absence,
and the last two read the two refusals.
Two controls elsewhere hold the round's other halves:
`holder_preflight_tests.rs`'s `the_plan_carries_the_holders_the_endability_read_proved`
holds the pair that travels from the proof to the signal,
and `holder_endings_tests.rs`'s `the_two_kinds_a_request_ends_say_which_control_shows_it_and_what_is_owed`
holds the two rows' words.

The wait's third end is stated rather than made.
A pidfd reports a task's end whichever way the task ended:
on this machine the descriptor answered `POLLIN` within a millisecond of a `SIGKILL`,
with the child in state `Z`,
and a task that outlives `SIGKILL` is one in uninterruptible sleep,
which no run of this crate may put a process into.
So that control states the kernel's answer,
through a test-only window beside the pin's own two injections
(`member_signalled_through_its_pidfd.rs`),
as the crate states a process in `D` for the same reason,
and what it holds is that the stage reads the pin after the kill,
and reports what it answered.

The reds.
Nine guards were planted,
each taking one line out and running the one control that line belongs to,
and every one of the nine failed without its line:
the ask,
the kind the stage does not end,
the requester's authority,
a holder that went before the pin,
the look after the kill,
the scan's bound,
the start time the pin proves,
the rows' evidence,
and the plan's carriage of the proved pair.
Each log is named for its planting under `keep/planted-control-reds/` of this round's
scratch folder of the run that made it,
and every green run's `test result` line is beside them.

What a command reaches after this round,
and what still stops it.
No command sends a signal to any process in this build.
`git worktree remove --force --force` on a ZFS clone reaches the arm at
`worktree_clone_removal_proof_and_plan::removal_completion_holder_scan::refuse_the_holders`,
and that arm makes no ending,
so the removal stops at its sentence and no holder of any kind is ended.
The controls that hold that answer are round 2's eight,
in `removal_completion_forced_arm_tests.rs`,
which still see the arm answer and the removal stop;
this round's own controls hold what an act that asked the request would get.
What stops a command from ending these two kinds is that no round in this list gives the
ordered act a caller of `end_the_holders_the_request_names`:
round 5 ends a locked namespace's tasks through it,
round 8 reaches a destroy only after the holders go,
round 9 writes the act's words and its receipts,
round 10 shows the act in a guest,
and the round that would ask the request from the removal's order is named by none of them.

The picks this round made with the owner's veto open,
and what each cost.
The proved pair travels in the preflight's answer and the plan,
rather than the act reading each holder's record again:
two reads of one record can describe two processes,
and the cost is two published fields and the read's own control.
The request lives in `blocker_end.rs`,
the stage's own file,
rather than a file of its own:
the cost is a longer file,
and the other way would put the request outside the files this round's paragraph names.
A request the stage may not serve answers a sentence rather than a new refusal word:
the receipt's seven words are round 9's to change,
and the cost is that a caller prints the sentence the stage built.
The names this round adds are `pub` and take lines in the source guard's list,
as the folder's other names do,
rather than `pub(crate)` with an allowance for code only tests call:
the cost is fourteen published names no crate outside this one calls,
and the other way would silence a lint with an allowance.
The guest arm's two phases are written here and run by no control of this round:
the other way leaves round 10 to write them blind,
and the cost is two phases this round compiled and never executed.

What round 5 can stand on.
One mechanism that ends a task through a pin,
`SIGTERM`,
the wait and `SIGKILL`,
gated by the table's own `ends_blockers`,
so round 5's locked row is what decides whether the stage may end a locked namespace's tasks:
changing that row is the whole of the gate,
and the stage's refusal names the kind and the ending it found.
A request that carries a kind the table refuses is refused whole,
which is the shape round 5 must be able to pass by changing one row.
And a preflight whose `Locked` variant refuses today carries the proved pair without
touching the refusal round 5 lifts.

What round 8 can stand on.
`SignalStage`'s endings are the answer "the holders went",
with `exited-after-the-ask`,
`killed`,
`survived`,
`gone` and `unproven` as the five words,
and the requester's own pin as the authority that stops an act whose command has gone.
No destroy is reached in this round,
because nothing asks the request,
so round 8's evidence still waits for the act's caller.

Touches of this round as built:
`src/native/worktree_clone_forced_removal/blocker_end.rs`,
`blocker_end_tests.rs`,
`holder_endings.rs`,
`holder_endings_tests.rs`,
`holder_preflight.rs`,
`holder_preflight_tests.rs`,
`src/native/process/member_signalled_through_its_pidfd.rs`,
`src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs`,
the source guard's published-name list,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.

Waits for:
rounds 2 and 3.
Meets the fix rounds:
neither 6671 nor 6674 in its own controls;
6672 and 6673 blocked its guest arm,
which needs a destroy to finish,
and all four are closed on `main` since,
so that arm is round 10's and nothing here waits for them.

### Round 5: a locked namespace that is not the person's own unit is ended

Built on the host,
with controls over a child this account started in place of a sandbox's task,
and with nothing shown against a real pool or a real sandbox.
Unapproved and non-final.

What stood when the round began,
and what changed.
The preflight refused every locked holder that was no service unit of this account's own user
manager (`ForcedRefusal::Locked`),
the table had one `LockedHolder` row and it carried
`StopTheAccountsOwnUnitThenGoOn` with the row's own words saying a holder that is no such unit "stays refused",
and `ends_blockers` answered false for it,
so the signal stage refused any request that named one.
This round lifts the refusal for a locked namespace whose tasks the endability read proved,
splits the row in two,
and gives the locked namespace that is no unit of ours the ending the stage already had.

What "locked" is,
from the kernel's own pages.
Each mount namespace has an owner user namespace,
and a new namespace whose mount list was copied from another user namespace's is less privileged.
`mount_namespaces(7)` says so under "Restrictions on mount namespaces",
point [1],
calling it "considered less privileged".
"Mounts that come as a single unit from a more privileged mount namespace are locked together and may not be
separated in a less privileged mount namespace",
and the page's own worked example runs `unshare --user --map-root-user --mount` and has `umount2` answer `EINVAL`
(`mount_namespaces(7)`,
point [3]).
That is the rule the design's third question measured as `EINVAL` for a plain unmount,
`MNT_FORCE` and `MNT_DETACH` (`keep/arm-userns.log`).
So no unmount reaches the copy,
and the tasks of that namespace are the one thing that frees it.
The read that tells a locked namespace that is this account's own unit from every other is
`the_unit_of_the_accounts_manager` in `src/native/process/a_locked_holders_own_unit.rs`:
the last segment of the task's unified control-group line must end `.service`,
no segment may be `session-<n>.scope` or a slice,
and some segment must be this account's own `user@<its number>.service`.
An `Err` from that read,
or a locked namespace with no task the endability read proved,
is the state that refuses.

The lift,
and the split.
`PreflightReads::locked` is `&[ALockedNamespaceTheActEnds]`:
one locked namespace,
the holder a report names it by,
and the tasks of it the endability read proved.
`ForcedPlan::locked_namespaces_the_act_ends` names the namespaces,
and `holders_the_act_ends` carries the proved holders' pairs and then those tasks,
which is the list `end_the_holders_the_request_names` serves.
A locked namespace whose list is empty still answers `ForcedRefusal::Locked`,
because nothing else frees its copy.
`HolderKind::LockedHolder` is now the namespace that is no unit of ours and carries `EndBlockersThenUnmount`;
`HolderKind::LockedUnitHolder` keeps `StopTheAccountsOwnUnitThenGoOn` and is round 6's to give its fallback.
`ends_blockers` is the stage's whole gate,
so one row is what lets the stage end a locked namespace's tasks and still refuse the own unit's.
The own unit's row and the two files under `src/native/process/` are untouched.

The controls,
and the reds.
`a_locked_holder_of_our_own_unit_is_stopped_and_another_is_routed_to_the_act` holds the route and
the two fields the plan carries,
and failed with the refusal put back,
with the tasks not carried,
and with the namespace not named.
`a_locked_holder_refuses_before_any_signal` holds the one locked state that still refuses,
and failed with the empty-tasks guard taken out,
as did `detaching_passes_no_other_refusal`.
`the_two_locked_rows_take_the_two_endings_the_answers_give` holds the two rows and their two endings,
and `the_two_kinds_a_request_ends_say_which_control_shows_it_and_what_is_owed` holds their
evidence and their owed arms.
`a_request_ends_a_locked_namespaces_tasks` starts a child of this account in a user namespace and a
mount namespace of its own,
proves the owner read says locked and the control-group read says no unit of ours,
and ends it through the request after the ask;
`a_request_kills_a_locked_namespaces_task_that_ignores_the_ask` holds the wait's other end.
Both failed with the row put back to the manager's stop.
`a_request_of_a_kind_the_stage_does_not_end_is_refused_whole` holds the own unit's kind still refused,
and failed with the kind gate taken out.
The other refusals were each planted out once and each fails the control that holds it:
`the_protected_set_refuses_first`,
`a_blind_read_refuses`,
`an_unendable_holder_or_unenterable_namespace_refuses` and
`a_structural_refusal_names_its_namespace_and_reason` for two runs each,
and `detaching_passes_no_other_refusal` for every one of them.
The sentence's own control failed with the clause the lift retired put back.
Each log is named for its planting under `keep/planting-red-*` of this round's scratch folder of the run that made it.

What a command reaches after this round,
and what still stops it.
No command sends a signal to any process in this build.
`git worktree remove --force --force` on a ZFS clone still reaches the arm at
`worktree_clone_removal_proof_and_plan::removal_completion_holder_scan::refuse_the_holders`,
and that arm makes no ending,
so the removal stops at its sentence and no holder of any kind is ended.
What the round that routes the act from the removal's order gets is one list,
`ForcedPlan::holders_the_act_ends`,
that names every task the decision may end of every kind,
the locked namespace's own included,
with the pair each was proved by;
and one refusal,
`ForcedRefusal::Locked`,
for the locked namespace whose copy nothing may free.
What stops a command is unchanged:
no round in this list gives the ordered act a caller,
and the sentence the arm answers now names a locked namespace's tasks as the stage's ending.

The picks this round made with the owner's veto open,
and what each cost.
`ForcedRefusal::Locked` stays for the locked namespace that holds no task the act may end.
The other way deletes the word,
and it costs the one refusal a locked copy whose tasks nothing may end has,
so the act would go on to an unmount the kernel answers `EINVAL`.
`LockedHolder` keeps its name for the namespace that is no unit of ours,
and the manager's stop takes a new kind,
`LockedUnitHolder`.
The other way renames the row round 6 is building its fallback in,
and it costs a rename in another round's file.
The locked namespace's tasks travel in `holders_the_act_ends` and the namespace's identity in a field of its own.
The other way carries the tasks alone,
which costs the report the sandbox or container whose copy went,
or the namespace alone,
which costs the act the list of tasks it ends.
`WhyNotStopped::NotAUnitOfThisAccountsManager` becomes `NoTaskTheActMayEnd`,
with the act a person can take instead of a stop command.
The other way leaves a sentence about a refusal this code no longer makes,
which costs the truth of the sentence the one state still reads.
The guest arm's phase `locked-holder-refused` ends its holder through the stage rather than through its own signal,
so no phase is added to `e2e/forced-act-guest.ts`.
The other way adds a phase and its expected line there,
which costs a change to the driver round 10 owns.

What the rounds after this one can stand on.
Round 6 has its own row,
`HolderKind::LockedUnitHolder`,
with `StopTheAccountsOwnUnitThenGoOn` on it,
and `ends_blockers` as the gate its fallback must pass to end the unit's tasks.
Round 9 has the plan's two lists to word the act's lines from:
the tasks it ends and the locked namespaces whose copies go with them.
Round 10 has a phase that ends a real sandbox's task through the act's own stage,
and the guest evidence issue 6673 blocked is no longer blocked:
the act's own unmount follows the tasks,
and the phase is what says whether the copy goes.

Touches of this round as built:
`src/native/worktree_clone_forced_removal/holder_preflight.rs`,
`holder_preflight_tests.rs`,
`holder_endings.rs`,
`holder_endings_tests.rs`,
`blocker_end.rs`,
`blocker_end_tests.rs`,
`forced_removal_words.rs`'s reading of the word,
`the_refusal_sentences.rs`,
`the_refusal_sentences_tests.rs`,
`the_forced_act_guest_arms_tests.rs`'s phase `locked-holder-refused`,
`src/native/worktree_clone_forced_removal/mod.rs`,
the source guard's published-name list,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.

Waits for:
round 4,
because it ends tasks through the same signal path.
Meets the fix rounds:
**6673 blocked its guest evidence**,
which needs the act's own unmount to finish after the tasks go;
it is closed and merged,
and round 10 runs that phase.

### Round 6: the stop's fallback for a locked unit of the person's own manager

Built on the host,
with controls over children this account started and over a socket no manager listens on,
and with its own guest phase against a real manager and a real pool on one OVHcloud machine.
Unapproved and non-final.

What stood when the round began,
and what changed.
The table's row for a locked holder whose unit is this account's own already gave it
`Ending::StopTheAccountsOwnUnitThenGoOn`,
and the stop wrote down three answers that still refused:
the manager refused the stop,
a task stayed past `T_stop`,
and the unit came back.
Nothing ended a task for any of the three,
so a person's locked holder was refused `holder-locked` with the command that stops the unit,
and no caller reached either half of the stop.
This round builds the second half,
the one the owner's answer gives that unit:
where the stop was refused,
a task is still in the unit's control group at `T_stop`,
or the unit is active again,
the unit's tasks are ended through the forced act's own signal stage,
and the act says which of the three it met.

What was built,
and what its controls hold.
`src/native/worktree_clone_forced_removal/the_units_tasks_ended_where_the_stop_did_not.rs`
is the fallback:
`WhyTheStopDidNotEndIt` names the design's three states,
`of_the_stops_answer` maps the stop's four answers onto them,
so a bus that could not be reached is a stop that was refused,
because the manager was never asked,
`the_tasks_file_of` and `the_tasks_the_unit_holds` read the unit's tasks from the
kernel's own `cgroup.procs` after the stop,
`end_the_units_tasks` hands them to `blocker_end::end_the_blockers` with the window and the
caller's liveness,
and `TheStopsFallback` carries the state it met,
what the manager or the wait said,
the stage's endings,
and one read of the unit after the last signal.
The read is
`process::a_service_unit_stopped_through_the_accounts_manager::the_units_state_after_the_last_signal`,
which connects to the account's own bus under the same bound the stop uses and takes one
`ActiveState`,
and the fallback hands it the stage,
so the read cannot be taken before the signals.
The act's journal has one line for it,
`AUnitsTasksEnded`,
naming the unit,
its control group,
the namespace,
which of the three,
each task's end,
the state the read gave and what it said.
Two things are refused whole rather than served in part:
an ending the table gives another kind,
because the stage below the request ends tasks no stop was tried for,
and a list of tasks past one act's own bound,
because the stage answers an empty result for such a list and an act that reported
"the tasks went" over it would be a lie.
The signal stage's request entry point keeps refusing a locked holder's task:
a request names no stop and so cannot prove one was tried,
and the fallback is the only way to that stage for this row.

The controls,
red first.
Eleven in `the_units_tasks_ended_where_the_stop_did_not_tests.rs`,
eight of them over children this account starts and ends itself:
the three states' words and the stop's four answers mapped onto them,
a stop that was refused ending its unit's task after the ask,
a task that stayed past the stop ended by the kill,
a unit that came back ending the task it came back with,
the one read taken once and handed the stage after the signals,
an ending of another kind refused with the child still alive,
a list past the bound refused whole with nothing read,
the tasks read from a file of the control's own,
the tasks file's own path,
the fallback serving the locked row's ending and no other,
and the request still refusing a locked holder's task.
Seven lines were planted and each took one control down:
`ends_blockers` answered true for the locked row,
which served a request naming such a task and failed
`a_request_still_refuses_a_locked_holders_task`;
the map from the stop's answers lost its bus arm;
the stage call was replaced by an empty stage;
the ending gate was removed;
the bound check was removed;
the read was taken before the stage;
and the tasks read answered nothing for a listing.
The eighth line a control needed,
the row's own words,
was planted in `holder_endings.rs` and failed the row's control.
Two controls elsewhere hold the other halves:
`holder_endings_tests.rs`'s
`the_two_kinds_a_request_ends_say_which_control_shows_it_and_what_is_owed`
holds that the row names the fallback and its own phase,
and `a_refusal_ends_no_blocker` holds that the row's ending still answers false at the
request's gate;
`the_acts_journal_lines_tests.rs` holds the line's fields.

The guest phase.
`e2e/forced-act-guest.ts`'s arm gained one phase,
`locked-unit-fallback`,
which the driver's marker list holds,
and the phase makes each of the three real with a unit it starts itself:
a unit with `RefuseManualStop=yes`,
which the manager answers
`org.freedesktop.systemd1.OnlyByDependency`
(`src/core/unit.c`,
`unit_queue_job_check_and_mangle_type`),
a unit with `KillMode=none`,
which leaves its processes "in their control group" after the stop
(`systemd.kill(5)`),
and a unit a `.timer` with `OnUnitInactiveSec=` activates one second after it was
deactivated
(`systemd.timer(5)`),
which is the manager's own way to bring a unit back,
because `Restart=` is not applied to "the service ... stopped with `systemctl stop`"
(`systemd.service(5)`).
The phase shows the red first:
a unit whose own stop ends it takes no fallback,
it is never signalled,
and its task is gone.
Its own line and the pool's answers are in `e2e/README.md`,
under "The forced act's guest arms".

What the guest runs taught,
and what changed for it.
A timer's `OnUnitInactiveSec=` elapses inside a window `AccuracySec=` sets,
which defaults to a minute
(`systemd.timer(5)`,
"AccuracySec="),
so a one-second arm lands anywhere in that minute:
the phase now sets `AccuracySec=1us`,
and the manager brings the unit back 1.09 s after a stop,
which two probes on the guest and the phase's own run all answer.
The phase's cleanup named `--kill-whom=cgroup`,
which the call refuses,
so a left-over task stayed in its unit's control group and a second run of the phase was
refused over the name;
`--kill-whom=all` ends the task,
the manager collects the unit,
and the name starts again.
The stop's wait lost the verdict it held:
its last look started after the deadline,
so the read could only answer a timeout,
and the phase reported `the-unit-stayed` for a unit its own journal shows running again
one second after the stop.
The wait now checks its end before a look starts,
cuts the pause to what the window has left,
and ends at once on a unit the manager reports running again,
because the design's third state is that answer and the rest of the window cannot change
it.
The phase's line gained `{what}-said`,
the sentence the manager or the wait answered,
which is what named that:
`the manager reports the unit active again` for the third state,
`a task is still in the unit's control group when the wait ends` for the second,
and `OnlyByDependency` for the first.

What a command reaches after this round,
and what still stops it.
No command sends a signal to any process in this build.
`git worktree remove --force --force` on a ZFS clone reaches the arm at
`worktree_clone_removal_proof_and_plan::removal_completion_holder_scan::refuse_the_holders`,
and that arm makes no ending,
so the removal stops at its sentence and no holder of any kind is ended.
The controls that hold that answer are round 2's eight,
in `removal_completion_forced_arm_tests.rs`;
this round's own controls hold what an act that ran the stop and its fallback would get.
What still stops a command from ending this kind is that no round in this list gives the
ordered act a caller:
the act's caller is the round named by none of them,
round 9 writes the act's words and its receipts,
and round 10 shows the act in a guest.
The stop's own wait has a value and no caller spends it,
so the fallback a person's command could reach is reached by no line of it.

The picks this round made with the owner's veto open,
and what each cost.
The fallback waits no second `T_stop` for a `Restart=` unit to come back before it ends
its tasks:
the way not taken delays every fallback by a whole wait for a unit that may not restart,
and what this one costs is that a unit which restarts afterwards holds the next clone,
which the one read reports and the destroy then refuses `dataset is busy`.
A unit still active at `T_stop` is not asked again:
the way not taken spends a second `T_stop` on a unit whose own cleanup is already late,
and what this one costs is that such a service is ended the hard way,
which `T_stop`'s own record says it bounds.
The three states' tasks are read from the kernel's `cgroup.procs` rather than from the
preflight's proved pairs:
a unit that was stopped and came back holds a task the preflight never saw,
and the cost is one file read after the stop.
The fallback lives in the forced removal's folder rather than beside the stop in
`process/`:
the stage it enters belongs to that folder,
and `process/` may not use it,
so the cost is that the stop's own half and its fallback sit in two folders.

What rounds 9 and 10 can stand on.
One ending for a locked unit that is this account's own,
with its fallback built and gated by the ending the table gives it,
so a locked holder's tasks are ended only where a stop was tried and did not end them.
The tasks read and the one read after the last signal,
each a value a receipt can print.
One journal line for a unit whose tasks the act ended.
And a guest phase that made each of the three real against a real manager and a real pool,
which round 10 can run again in a full act.

Touches of this round as built:
`src/native/worktree_clone_forced_removal/the_units_tasks_ended_where_the_stop_did_not.rs`
and its tests,
`the_acts_journal_lines.rs` and its tests,
`holder_endings.rs` and its tests,
`src/native/process/a_service_unit_stopped_through_the_accounts_manager.rs` and its tests,
`src/native/worktree_clone_forced_removal/mod.rs`,
`src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs`,
`the_forced_act_guest_arms_locked_unit_fallback_tests.rs`,
`e2e/forced-act-guest.ts`,
the source guard's published-name list,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.

Waits for:
round 1's `T_stop`,
which is on `main`,
and round 5's split rows,
which runs beside this round:
the one `LockedHolder` row that stands is the account's own unit's already,
because the preflight refuses every other locked holder,
so the fallback is built on the row as it stands and joins round 5's split when
`origin/main` is merged.
Meets the fix rounds:
none;
its own guest phase stops a unit and reads the pool,
and no removal finishes in it.

### Round 7: the removal detaches itself before it ends its own session

Built.
Unapproved and non-final.

What this round built,
and what its controls hold.
`src/native/worktree_clone_forced_removal/the_detached_child.rs` is the child the fifth answer
describes,
and every call it makes was taken from the kernel's manual pages read for this round:
`setsid(2)` makes the caller the leader of a session and a group of its own and refuses `EPERM` to a
process group leader,
which is why the call is in the child and never in the parent;
`fork(2)` gives the child a copy of the memory and the descriptor table,
and,
in a parent that holds more than one thread,
allows only async-signal-safe calls until an
`execve(2)`,
which this child never makes;
`signal(7)` gives `SIGHUP`'s default action as terminate and a child a copy of its parent's
dispositions;
and `credentials(7)` says a new session has no controlling terminal until its leader opens one.
What travels with the request is `RecordedAncestry`:
the session the command was started in,
its leader,
and every ancestor,
each by process number and start time,
so a number the kernel gave another process after that one ended is never taken for it.
A leader that has gone,
or whose number now belongs to a process of another session,
refuses the detach rather than travelling as a number to signal later.
The child's traces are the receipt it files and the progress file it publishes,
and a call that stops it before it can answer says so back through the pipe its parent still reads,
because the terminal may be gone by then.
`holder_preflight.rs` turns one refusal into a route:
the holder that is the command's own session or an ancestor is handed to the act by the read the
detached child makes,
and stays `ProtectedHolds` for the read a command makes.
Every other refusal of that list still refuses in both reads,
which is what `detaching_passes_no_other_refusal` holds.
The child's own file,
the set the request records and the line it says its session through sit in
three files,
because one file that held all of it passed the linter's code-line limit,
and the line's file and the child's use each other in one direction only,
which the folder's file-order rule holds.
Thirteen controls hold the child,
the six reds show which line each one rests on,
and every control owns its child through the number its own `fork` answered,
waits for it and ends it on every path.

What no release call takes yet.
The plan the child rereads is written by the removal's order
(`removal_entry.rs`,
`enter_the_removal_with_force`),
and no round of this list calls the act from there,
so `removal_command_path.rs` records where the fork belongs,
between the entry's return and the order's first act,
and names why it may not call it itself:
that file may not use the forced folder,
because the forced folder already uses the removal's folder for its plan's shapes,
and the crate's folder-uses rule lets a round remove a use and never add one.
So a person's `git worktree remove --force --force` starts no child,
detaches nothing and ends nothing after this round,
and what stops a held two-force removal is still the arm's sentence.
The preflight has no production caller either,
as it had none when round 3 left it.

The picks this round made with the owner's veto open,
and what each cost.
The child runs the act after `fork` without an `execve`,
which `fork(2)` allows only async-signal-safe calls before;
this crate's other forked act (`mount_namespace_child.rs`) has the same shape for `setns`,
and the cost is the limit stated rather than a feature that cannot work.
The two steps of the child that can stop it after the pipe is closed take the nearest words the
design already gives,
`holder-blind` for a plan it could not reread and `caller-gone` for a requester the kernel no longer
answers for,
because the receipt's grammar refuses a failed answer that names no step and the act's words are
round 9's.
A progress file that cannot be written leaves the receipt as the act's only trace and the act goes
on,
because both live in the same folder and a child that stopped there would answer nothing.
A child whose parent never read the session line makes the act too,
rather than stopping there or waiting for a handshake,
because the answer this round builds on ends the session the command was started in,
so a child held to its parent's read would not make the act the command asked for;
the cost is that an act can run with nobody left to print which session it started,
which the receipt and the progress file are for,
and that two answers `detach` gives are "the act may be running" and never refusals
(`the_detached_child_tests.rs`,
`a_child_whose_parent_never_reads_its_line_still_makes_the_act`,
and the `# Errors` of `detach` itself).
The new names stay published to the crate and not to another crate,
under a `dead_code` reason the round that wires the act deletes with its first caller,
rather than about forty lines of the published-name list for a surface nothing outside reads.

What round 9 can stand on.
A child that makes an act of its own session over a request that carries the recorded set and the
plan's own place,
with its own identity read from the kernel and its answer filed where a person can read it;
a preflight whose protected set is the one state two forces turn into a route,
held by a control that shows every other refusal still refusing;
and the place the fork belongs,
named in the command path's own doc.

Touches of this round as built:
`src/native/worktree_clone_forced_removal/the_detached_child.rs`,
`the_detached_child_tests.rs`,
`the_recorded_set_a_forced_act_may_end.rs`,
`the_line_the_child_says_its_session_in.rs`,
`mod.rs`,
`caller_property.rs`,
`removal_progress_file.rs`,
`the_childs_report.rs`,
`holder_preflight.rs`,
`holder_preflight_tests.rs`,
`the_forced_act_guest_arms_tests.rs`,
`src/native/worktree_clone_removal_proof_and_plan/removal_command_path.rs`,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.

Waits for:
rounds 2 and 3,
and **6671 and 6672**,
which have landed:
the child rereads the plan it was handed through the plan's own reader,
and the round that wires the act stands on the two fixes that made a forced removal reach its
destroy over a plan it was sent past and over a reused clone name.
Meets the fix rounds:
6671 and 6672 both.


### Round 8: the destroy is re-asked under `T_release`

Built.
Unapproved and non-final.

What stood when the round began,
and what changed.
The destroy was asked once,
at `removal_head_destroy.rs`'s `destroy_the_head`,
and its answer was read as final:
a refusal left the plan's head word at `refused` and the removal stopped with
`TheHeadDestroyWasRefused`.
Touches:
`forced_arm_numbers.rs` for the new constant and the pause,
`removal_head_destroy.rs` for the re-ask,
and their tests.
This paragraph named `removal_destruction.rs` as the file the re-ask lands in,
and that is the one place the built round and the paragraph disagree:
`removal_destruction.rs` ends before the head destroy and asks the snapshot batch,
which no mount holds,
so no refusal of it is a release still coming.
The destroy the design's own readings measured,
and the one a mount can hold,
is the head destroy,
and the mechanism landed in the file that owns it.

The kernel's rule the retry answers,
read at the guest's kernel.
`mntput_no_expire` (`fs/namespace.c`,
`v6.8`,
lines 1288 to 1354) drops the caller's reference and,
when the count reaches zero,
marks the mount `MNT_DOOMED`,
unhashes it,
and then defers the release itself two ways:
`init_task_work(&mnt->mnt_rcu, __cleanup_mnt)` and
`task_work_add(task, &mnt->mnt_rcu, TWA_RESUME)` run `cleanup_mnt` when that task next
returns to user mode,
and a task that cannot take the work
(`task_work_add` failing,
or a kernel thread) parks the mount on `delayed_mntput_list`,
where `schedule_delayed_work(&delayed_mntput_work, 1)` runs it one tick later.
A mount still attached to a namespace is not released by that call at all:
`if (likely(READ_ONCE(mnt->mnt_ns)))` returns after one count,
because the namespace's own reference is dropped after an RCU delay once `mnt_ns`
is turned NULL,
so a task that held a namespace holds the dataset until its namespace goes.
What bounds the delay in the source is the one-tick delay of `delayed_mntput_work`
and the RCU grace period around the namespace's reference;
nothing in the function waits for either,
which is what the act's own bound is for.

The value,
and the measurement beside it.
`T_release` is 1,000 ms and `RELEASE_ASK_PAUSE` is one millisecond.
The design's readings all answered `gone` at the first call,
so they set no bound,
and this round measured one in its own guest
(`e2e/forced-act-guest.ts`,
the `release-*` phases):
one holder of each kind the act ends,
ended by each of the two signals,
with the destroy asked while it still held as the positive control,
and the time from the `waitpid` that reported the exit to the first destroy the pool took.
Three runs of the six shapes are eighteen readings,
and the first ask took 6.7 ms to 16.1 ms in every one of them,
so the value is sixty times the longest of the times this round measured.
The six phases' lines are in `e2e/README.md`,
under "The forced act's guest arms",
with the commit the guest built and the guest's four facts.
What the value does not cover:
a release the kernel defers past the bound,
which no reading of this round made happen;
the removal then stops with the sentence that names `holder-still-holds`,
and the next run adopts the plan.

What this round built,
and what its controls hold.
`removal_head_destroy.rs`'s `ask_the_destroy_again` is the loop:
the first ask is made before any pause,
a refusal that answers anything but `EBUSY` ends it at once,
the pause is never longer than what the bound has left,
and the answer carries the count of asks,
the time they took and the pool's words.
`destroy_the_head` asks through it and carries those three facts on `HeadDestroyed`,
and `removal_completion_head_present.rs` turns a head the pool still answers under
`EBUSY` with every name settled into `RemovalStop::TheDestroyStillMetAHolder`,
whose sentence says `holder-still-holds`,
the pool's answer,
the count and the time;
the self-cancelling stop point that was already there answers before it.
The two numbers travel through the arm the crate root threads down,
because the removal's folder may not name the forced folder,
and a build whose bound is unset stops before the first ask with
`RemovalStop::TheReAskBoundHasNoValue`.
Reading the arm's answer and filling the destroy's request became a step of its own,
`removal_head_destroy_the_act_asks_again.rs`,
when the two files that could have held it reached the linter's 300-line bound:
`the_head_destroy_the_act_asks_again` reads the arm once and asks the destroy,
so a control that answers the arm answers the bound the same way.
The guest phases' test module is declared in `the_forced_act_guest_arms_tests.rs`
for the same bound,
which the folder's own index reached with a third test module in it:
the test keeps its file and its name in the driver's filter,
and its module's path gains the arm's segment.
Seven controls hold it:
two in `removal_head_destroy_tests.rs` (a release the pool refuses twice and then takes,
and a pool that never takes it,
read against a control's own bound and pause),
one in `removal_completion_tests.rs` (the head answer becomes the new stop and its
sentence),
two in `forced_arm_numbers_tests.rs` (the bound has a value,
the pause is shorter than it,
and the refusal names `T_release`),
one in `removal_completion_forced_arm_tests.rs` (an arm that answers no bound stops the
removal before its destroy),
and the head control that was there already,
which now reads the count and the empty pause of a first ask.
Six guards were planted,
each taking one line out and running the control that line belongs to:
the re-ask,
the bound,
the pause,
the count of asks,
the stop that carries the word,
and the refusal of a build with no bound.
Their logs are the run's `keep/planted-control-reds/`.

The picks this round made with the owner's veto open,
and what each cost.
The two numbers travel through `TheHoldersAForceEnds`,
which the removal already holds,
rather than through a parameter of `RemovalStart` that only a control would plant:
the cost is a method on a seam whose other answer is an arm that ends things,
and the other way threads a second value down every frame the arm already travels.
The pause is its own constant of one millisecond rather than no pause at all,
which would spend the whole bound asking and burn a core for it:
the cost is a second number to keep.
The stop is a new `RemovalStop` variant rather than a word added to
`forced_removal_words.rs`,
which is round 9's file and the receipt's own grammar:
the cost is that the word `holder-still-holds` lives in the removal's sentence today,
and round 9 decides whether the receipt carries it too.
The re-ask is made in the file that owns the destroy rather than in
`removal_destruction.rs`,
for the folder's file-order rule:
the cost is the disagreement with this paragraph's own touch list.

What a command reaches after this round,
and what still stops it.
A removal with no force,
with one force or with two reaches the same head destroy,
so the re-ask is reached by every removal of a clone that still stands:
a destroy the pool refuses with `EBUSY` is asked again,
and a pool that never takes it stops the removal with the sentence this round wrote.
The forced act's own endings are round 9's and the caller's round's:
the caller's round landed on `main` after this one,
and it asks `before_the_removal_acts` of the same arm,
so this round's part of that seam is the destroy's two numbers
and every command's removal answers them.

Waits for:
round 4,
because a destroy is reached only after the holders go.
Meets the fix rounds:
**6673 gated its guest evidence**,
because a clone standing on its staging folder never reaches a destroy at all,
and it is closed on `main` since,
so this round's six phases ran.

Touches of this round as built:
`src/native/worktree_clone_forced_removal/forced_arm_numbers.rs`,
`forced_arm_numbers_tests.rs`,
`the_holders_a_force_ends.rs`,
`the_forced_act_guest_arms_release_tests.rs`,
`the_forced_act_guest_arms_tests.rs`,
`mod.rs`,
`src/native/foundation/the_holders_a_forced_removal_hands_over.rs`,
`src/native/testing/an_arm_that_ends_nothing.rs`,
`src/native/worktree_clone_removal_proof_and_plan/removal_head_destroy.rs`,
`removal_head_destroy_the_act_asks_again.rs`,
`removal_head_destroy_tests.rs`,
`removal_completion_head_present.rs`,
`removal_completion_fixtures_tests.rs`,
`removal_completion_tests.rs`,
`removal_completion_forced_arm_tests.rs`,
`removal_stop.rs`,
`removal_stop_sentences.rs`,
`e2e/forced-act-guest.ts`,
`e2e/README.md`,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.

### Round 9: the act's words, its receipts, `SPEC.md` and the records

Touches:
`the_refusal_sentences.rs`,
`forced_removal_words.rs`,
`removal_force_refusal_sentences.rs`,
`forced_receipt.rs`,
`SPEC.md`'s forced-arm section,
`mod.rs`'s own doc,
and the records "What this amends" names,
at the sentence that section quotes.
One vocabulary:
no refusal names a system unit as a holder the act will not end,
the line that reports an ended holder says which manager its unit belonged to,
and each refusal that names a command names the state it leaves and the command that answers it.

Waits for:
rounds 4 to 8,
because it writes their words.
Meets the fix rounds:
**6675 gates it.**
That issue is a person sent to the settling command by a refusal about a plan,
who is answered instead about the clone's absence;
it asks for that answer to name the plan the refusal was about,
and for the record to say which states have no route and what a person does then.
This round is where a refusal and the state with no route are written down together,
including the one state in "Every refusal that survives two forces" where a person has no way out in
this build.

Must also show,
from the alpha.54 read's M2 and the issue draft that read left:
the bookmark rule's count written in one place.
One force and two forces waive the rule that refuses a removal leaving a
bookmark no live snapshot and no plan line explains,
which no answer and no design record states,
so the shipped records said "nothing in this route destroys a bookmark" while
the code destroyed it.
The round for issue 6690 built that count:
a removal refuses at such a bookmark with no force and with one,
naming each bookmark and the two forces that pass it,
two forces pass it,
and the report names each bookmark that went with the clone's head,
`README.md` and `SPEC.md` state the count in one place,
and the guest arm that holds the rule asks for it.
What this round still owes is its own list:
the act's words and its receipts,
`SPEC.md`'s forced-arm section,
`mod.rs`'s own doc,
and the records "What this amends" names,
none of which states the bookmark rule's count.

### Round 10: the guest arms that show the act against a real pool

Touches:
`the_forced_act_guest_arms_tests.rs`,
`the_forced_act_guest_arms_locked_unit_tests.rs`,
and the driver in `e2e/forced-act-guest.ts`.
One thing:
the evidence that the act works,
arm by arm,
including the two kinds whose rows carried an ending no round had shown.

Waits for:
rounds 1 to 9.
Meets the fix rounds:
**6671,
6672 and 6673 all block it**;
no arm can run on a forced removal that stops at the plan,
waits out an unmount that never comes,
or opens another clone's staging folder.
It meets 6674 not at all:
that issue is the staged-change refusal a removal meets under no force,
before any force count reaches the act,
and no round here touches it.

### The never-end set: the requester's own unit's tasks, in place of the ancestor chain

Built on the host,
with controls over injected reads and over this machine's own control-group lines,
and with nothing shown against a real pool or a real manager.
Unapproved and non-final.
This round is named by none of the ten:
round 3 left the second half of the never-end set to a round the list does not
number,
and this is that round.

What stood when the round began.
`caller_chain_walk.rs` walked from the command to the first process and proved
one set with two users:
the spared set of `holder_preflight.rs`,
which was the caller,
every task of its session and every ancestor up to the first process
(`CallerChain::spares`),
and round 7's `the_recorded_set_a_forced_act_may_end.rs`,
which records the session leader and the ancestors a detached child may end
from the same chain.
`the_requesters_unit.rs` read the requester's unit and the tasks in its control
group,
and no command asked it.

What this round built,
and what its controls hold.
`src/native/worktree_clone_forced_removal/the_never_end_set.rs` is the set the
sixth decision gives:
`TheNeverEndSet` holds the command's own record and the requester's unit with
the tasks the kernel lists in it,
and `the_holder_the_set_spares` answers which half spares a holder,
as the pair `PreflightReads::protected` already takes.
The halves are four:
the command itself,
a task of the requester's own unit,
a process above that unit,
and the machine's first process.
`runs_in_the_units_cgroup` spares a task that moved into a group of its own
under the unit,
`runs_above_the_unit` reads the two unified control-group paths and spares a
process of a control group the requester's own sits inside,
and it spares the account's own manager's unit and the group inside it the
manager's own processes stand in,
worked out from the `user-<number>.slice` the requester's path names.
`caller_chain_walk.rs` keeps the walk and no longer spares anything:
the session and the ancestors are what the request records,
which is round 7's set and the act's.
`holder_preflight.rs` answers which of the four halves spared a holder and
hands one to the act only where the half is the requester's own unit,
so a holder the first process or a group above the unit put in the way refuses
the removal in the command's read and in the detached child's read alike.
`README.md` and `SPEC.md`'s forced-arm section say what the set is,
and the two printed sentences now give each half's own reason
(`why_no_count_ends_it`),
because the sentence that said the holder "is the caller,
or is in the caller's
session or its ancestor chain" would send a person to a process the removal
now may end.

What each force count does at each row after the change.
The caller's own session or one of its ancestors:
no force refuses (`ProtectedHolds`),
one force refuses,
and two forces end them through the detached child,
which is round 7's route and unchanged by this round,
because what that child ends is the set the request records and not the
never-end set.
A scope and the shell that launched it:
no force refuses where either holds the clone,
one force ends them as tasks of their own units,
and two forces spare the scope's own tasks and end the shell,
which is in the session and not in the scope's control group,
so the correction under "Under the service manager" now holds in the code.
A unit of the person's own user manager:
the manager and anything above the requester's unit are refused by both reads
under every count,
and another unit's tasks are what decisions 1 to 4 end.
The machine's first process:
refused by both reads under every count,
which is the fifth open state's pick.

Which code keeps the manager,
the first process and anything above the requester's own unit from being ended.
Once the ancestors leave the spared set,
three things hold that rule:
`FIRST_PROCESS_NUMBER` spares the machine's first process by its number,
because the kernel never reaps it and so never gives its number to another,
`runs_above_the_unit` spares the manager's own group and every group the
requester's own sits inside,
and `plan_the_forced_removal` hands the act a holder only where its half is the
requester's own unit,
so a half no count ends is a refusal in the detached child's read too.
Controls hold all three:
`the_never_end_set_tests.rs`'s
`the_manager_and_the_first_process_are_never_among_what_the_act_may_end` and
`holder_preflight_tests.rs`'s
`a_holder_no_count_ends_is_refused_by_the_child_too`.

What the act's caller can stand on.
One value and one comparison:
`TheNeverEndSet::of(caller_record, read_the_requesters_unit()?)` reads both
halves,
`the_holder_the_set_spares` answers the pair the preflight's `protected` field
takes,
and the answer names the half in `SparedBy`,
which the refusal carries and the plan keeps.
What it must not assume:
the preflight does not read the set itself,
so the caller reads it before it judges any holder,
and a read the unit refuses is the caller's to turn into the sentence
`the_refusal_text` prints,
because this round's set is built from a unit that was read and never from a
line that names none.

The picks this round made with the owner's veto open,
and what each cost.
The command itself is the set's first half,
though the kernel's tasks list also names it,
so the caller's identity is one comparison even where the list lost it;
the cost is a comparison that list would have answered.
A task of the unit is spared by the number the kernel listed and not by a
start time,
so a number the kernel gave another process after the unit's task ended is
spared as a refusal and never ended,
because `blocker_end.rs` proves a holder's pair again before any signal;
the cost is a removal that refuses where the clone is held by a process the
kernel gave such a number.
"Above the requester's own unit" is read from the two unified control-group
paths rather than from the manager's own answer for its unit,
which would need the session bus and a manager's reply in a preflight that has
neither;
the cost is a path that names no `user-<number>.slice`,
which a container's does not,
so a container's removal has no manager clause,
and a manager's task outside its `init.scope` is not spared by this half.
`PreflightReads` keeps one `protected` slot and the half travels in it,
rather than a second field for the halves no count ends;
the cost is a guard inside the decision instead of a shape that cannot be
written wrong,
and the benefit is one place the caller fills.
The receipt word stays `caller-protected-holds`,
though "the caller's protected set" is no longer what the set is called,
because the words a receipt and a report print are round 9's;
the cost is a word that says "caller" where the set is the requester's unit.
Finally,
`caller_chain_walk.rs` lost `SparedBy`,
`CallerChain::spares` and `CallerChain::why_spared` rather than keeping them beside the new set,
because a set a removal never ends that two places answer is two sets;
the cost is that anything holding the old names takes the new module's.

What this amends,
and what it leaves unedited.
"What this amends" item 3 reads decision 5 as replacing the forced design's set
of processes a forced removal never ends
(`doc/decision/cli-git-zfs-forced-removal-authority-and-reach.md`,
"Which processes a forced removal never ends",
which chose "a forced removal never ends the caller's session or any ancestor of
the command up to the first process,
and refuses,
naming it,
when one of them holds the clone").
This round replaces that sentence with the sixth decision's set instead:
the session and the ancestors are what the detached child may end,
and what a removal never ends is the requester's own unit's tasks,
the processes above it and the first process.
The record stands unedited,
and the sentence where the two differ is a question for the owner in this
round's report.

Touches of this round as built:
`src/native/worktree_clone_forced_removal/the_never_end_set.rs`,
`the_never_end_set_tests.rs`,
`caller_chain_walk.rs`,
`caller_chain_walk_tests.rs`,
`holder_preflight.rs`,
`holder_preflight_tests.rs`,
`mod.rs`,
`process_session_record.rs`'s two sentences about the old set,
`the_refusal_sentences.rs`,
`the_refusal_sentences_tests.rs`,
the source guard's published-name list,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.

Waits for:
rounds 2 and 3,
because a count reaches the act only through the caller built there and the set
is the unit round 3 reads.
Meets the fix rounds:
none;
its evidence is this machine's own control-group lines and the controls over
them.

### The round the list does not number: the act gets its caller

Built.
Unapproved and non-final.

What stood,
in the three built rounds' own words.
Round 4:
"the round that would ask the request from the removal's order is named by none of them."
Round 3:
"the act's own caller comes with the round that wires the removal's order."
Round 7:
"no round of this list calls the act from there",
and "`removal_command_path.rs` records where the fork belongs".
A search of `src/native` for each of the four pieces found each one called by its own tests and by nothing else:
`plan_the_forced_removal` is called by `holder_preflight_tests.rs` alone,
`read_the_requesters_unit` by `the_requesters_unit_tests.rs` and the two tests of `the_unit_a_two_force_removal_reads.rs` this round adds,
`end_the_holders_the_request_names` by `blocker_end_tests.rs` and the guest arms,
and `detach` by `the_detached_child_tests.rs`.

What this round built,
and what its controls hold.
`src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs` is the act's own caller.
The removal's order asks it once,
through `TheHoldersAForceEnds::before_the_removal_acts`,
after the entry unmounted the clone and wrote the plan,
and before this removal's first destroy
(`src/native/worktree_clone_removal_proof_and_plan/removal_act_the_order_asks_for.rs`).
The unmount comes first,
so a holder that refuses it stops the removal before the act is asked;
the round of 2026-11-30 that corrected the records to that order wrote these four lines.
It reads the requester's own unit,
refuses by round 3's sentence where the account's service manager started the command and its line names no unit,
records the requester's own identity and walks its chain,
weighs every holder the scan named,
and refuses the whole act when a record cannot be read or a kind's ending is not the blockers' end.
Otherwise it sends `SIGTERM` through each holder's own pin,
waits `T_wait`,
and sends `SIGKILL` to a survivor,
with the requester's pin read before every signal.
A holder that is the command's own session leader or one of its ancestors is ended by a child of the
command's own session instead
(`the_childs_act.rs`):
the command forks,
the child starts a session and a group of its own,
changes to `/`,
ignores `SIGHUP`,
rereads the plan the order wrote through the order's own reader,
ends those holders,
makes the rest of the removal through `TheRestOfTheRemoval`,
and files its receipt,
and the command stops with the line that names the child and the receipt's file and ends `0`.
The status this passage states is `1` since `0b1f8f0121` (2026-11-30T07:52:00-05:00),
where the line reads `This command ends here with status {status} and says nothing further`,
and `{status}` is `REFUSED_EXIT_CODE`,
which is `1`;
note added 2026-11-30T21:03:00-05:00.
The fresh scan before each destroy still refuses a holder it sees after that act,
with its own sentence,
so no destroy is sent under a holder that took the clone afterwards.

The order of the act,
step by step,
and who does each.
The plan is the entry's (`removal_entry.rs`,
`enter_the_removal_with_force`);
the request is the act's own,
made from the requester's record and the scan's holders;
the fork happens where the protected set holds,
in `the_childs_act.rs`,
and nowhere else;
the child's session,
its directory and its ignored hang-up are `the_detached_child.rs`'s;
the caller property is `caller_property.rs`'s,
written by the child with its own identity;
the plan reread is the order's reader,
handed through the seam as `ThePlanToReread` and `TheRestOfTheRemoval`;
the preflight's decision (`plan_the_forced_removal`) is still reached by no release call,
because the reads it decides over (every holder's mount table,
its lock,
its route) have no
production reader either,
and this round's read is the endability,
kind and protected-set read the request needs;
the structural stage (`make_the_way_ready`) and the unmount stage (`take_the_copy_out`) are
rounds beside this one's to reach;
and the destroy is the removal's own,
reached only after the act and the fresh scan.

Where the call lives,
and why.
The seam's shapes live in `foundation`
(`foundation/the_holders_a_forced_removal_hands_over.rs`),
as round 2 threaded the arm down from the crate root for the same reason:
the removal's folder may not name the forced folder,
because the two folders sit in one loop the folder-uses rule tolerates and lets a round remove a use and
never add one.
The seven `dead_code` reasons round 7 left for the child and the two files it uses are deleted with the
pin that listed them (`source_guard/lint_attribute_tests.rs`),
because the act reaches them.
A file loop this round would have closed,
between the act and the child that makes it,
is untangled by moving the shapes and the endings both use into
`the_acts_shapes_and_endings.rs`,
which sits before both.

The requester's unit.
Decision 6 names the requester by its own unit and refuses a line that names none,
and the answers record keeps that guard for "a command whose control group names no unit when the
service manager started it".
The record's condition is what decides a command inside the gate's container:
read for this round,
`podman run ... cat /proc/self/cgroup` in the gate's own image printed `0::/` alone,
and `0::/` names no component at all,
so an unconditional guard would refuse every forced removal the gate's controls run.
What such a command is answered is therefore the record's:
it keeps its removal,
spares no unit,
and its ancestor set stands,
which is the pick "Keeping the ancestor half beside the unit's tasks" that nobody has made,
and what the never-end-set round beside this one replaces.
No release rule is weakened for a test:
the two switches a control uses are compiled out of a release build,
and every control states its own reason for what it reads.

Two answers no round wrote,
and what this round chose.
What a person sees:
the command ends `0` with one line naming the child and the receipt's file,
and the removal's own lines are in the receipt and the plan,
which is the owner's answer read whole.
The status this paragraph states is `1` since `0b1f8f0121` (2026-11-30T07:52:00-05:00),
where the line reads `This command ends here with status {status} and says nothing further`,
and `{status}` is `REFUSED_EXIT_CODE`,
which is `1`;
note added 2026-11-30T21:03:00-05:00.
What the detach gives up:
the terminal's output and the exit status,
which that answer names,
and a plan that stands while the child works,
which the next command resumes.

What stays refused.
A request carrying a kind the table refuses is refused whole,
which the locked holder is today and stays in this round;
the three guards the owner kept still refuse,
the eight states the act cannot read or finish still refuse,
and each is held by a control that fails when its guard is taken out
(`blocker_end_tests.rs`,
`holder_preflight_tests.rs` and this round's own tests).

What a command reaches after this round,
as `SPEC.md` says it.
A typed `git worktree remove --force --force` of a clone on a ZFS dataset asks the act once,
ends the holders it names through their pins,
sends a command whose protected set holds to a child of its own session,
and goes on to its own destroy.
What stops it is a blind read,
a kind the table refuses,
a holder that outlived `SIGKILL`,
a requester that went,
a holder that takes the clone after the act,
and every refusal the record keeps.

What rounds 8,
9 and 10 can stand on.
Round 8 stands on an act that has already ended the holders before the destroy,
so its bounded re-ask has a holder-still-holds state to answer.
Round 9 stands on the act's whole set of sentences,
including the one this round adds for the detach and the `holder-unendable` word a failed child files,
which it sharpens.
Round 10 stands on an act that a typed command reaches,
so its guest arms run the act rather than a value a control drives.

Touches of this round as built:
`foundation/the_holders_a_forced_removal_hands_over.rs`,
`src/native/worktree_clone_forced_removal/the_act_the_removal_asks_for.rs`,
`the_act_the_removal_asks_for_tests.rs`,
`the_acts_shapes_and_endings.rs`,
`the_childs_act.rs`,
`the_unit_a_two_force_removal_reads.rs`,
`the_unit_a_two_force_removal_reads_tests.rs`,
`the_holders_a_force_ends.rs`,
`the_holders_a_force_ends_tests.rs`,
`mod.rs`,
`caller_property.rs`,
`removal_progress_file.rs`,
`the_recorded_set_a_forced_act_may_end.rs`,
`the_refusal_sentences.rs`,
`blocker_end.rs`,
`holder_endings.rs`,
`forced_arm_numbers.rs`,
`src/native/worktree_clone_removal_proof_and_plan/removal_act_the_order_asks_for.rs`,
`removal_completion.rs`,
`removal_completion_holder_scan.rs`,
`removal_completion_head_present.rs`,
`removal_forced_acts.rs`,
`removal_stop.rs`,
`removal_stop_sentences.rs`,
`removal_command_path.rs`,
`plan_publication.rs`,
`mod.rs`,
`removal_completion_forced_arm_tests.rs`,
`removal_completion_fixtures_tests.rs`,
`src/native/testing/an_arm_that_ends_nothing.rs`,
`src/native/worktree_copying/worktree_removal_said_before_it_runs.rs`,
`worktree_removal_said_before_it_runs_tests.rs`,
`src/native/lib.rs`,
the source guard's name list and its pin of the seven `dead_code` reasons,
`SPEC.md`'s forced-arm section,
`README.md`'s forced-arm passage,
and this paragraph.

Waits for:
rounds 2,
3,
4 and 7,
all on `main`.
It meets no fix round.

## Revisions

- The round that gave the forced act its caller
  (`d87262453c`,
  `60d615bf84`,
  `7b5179e175` and `168507d865`):
  the paragraph above,
  written from its touches to what was built,
  the searches that showed each of the four pieces had no caller,
  the record's narrowing of the unit guard and the gate's own `0::/` line read for it,
  the act's order step by step with the item that does each,
  the file loop it untangled and the seven excuses it deleted,
  and the picks it made with their costs.
- The round that wrote the first text:
  the structure,
  the four questions and the guest arms of 2026-11-28.
- The same round's second text:
  the measurements quoted with the logs that answered them.
- The sixth round's revision after its guest runs:
  the timer's accuracy,
  the cleanup's kill spelling,
  and the stop's wait keeping the verdict it holds,
  with what each run answered.
- The revision against the gate read of 2026-11-28 (`06cf14219a` and the commits after it):
  one first screen,
  one table of holder classes,
  what is built against what a release changes,
  the identity answer,
  the refusals listed,
  the values restated,
  ten questions in place of five,
  and this section.
  The round that made it also ran its own arms on an OVHcloud guest,
  and each reading below
  carries that guest's four facts.
- The round that wrote the owner's answers in (`c7f144c55a` and the commits after it):
  each decision's status line with the record's own option text quoted,
  the withdrawal of the refusal for a task of a system unit and every passage that leaned on it,
  the five open states of "What the answers did not decide",
  and the ten rounds of "The rounds that would build the forced act".
  Its commit subjects name each step,
  and its own findings came from one same-vendor second pass,
  which is not an independent review either.
- The round that built round 2 by threading the arm down from the crate root
  (`a16c6f684f` and the commit after it):
  round 2's own paragraph rewritten from a block to what was built,
  the seam's shapes moved to `foundation` with the linter's answer for each placement,
  the threading named frame by frame,
  the eight wiring controls and the two host controls the round before it could not write,
  every sentence about a command reaching no holder replaced with what is true now,
  and this entry.
  Its way is a pick the coordinating session made with the owner's veto open,
  and the other way it measured,
  untangling the folder loop first,
  stays work of the crate split.
- The round that built round 7
  (the commit that added `the_detached_child.rs`,
  `2026-11-29`):
  round 7's paragraph rewritten from its touches to what was built,
  the kernel pages each call of the child rests on,
  the set the request records and the leader that refuses the detach,
  the one refusal the preflight turns into a route and the control that keeps every other one a
  refusal,
  the place the fork belongs and why the command path may not call it,
  the picks this round made with their costs,
  and this entry.
- The round that built round 3,
  `8944d318de` (2026-11-29T06:28:55-05:00) and `e62dd78da1` (2026-11-29T06:29:53-05:00):
  round 3's paragraph rewritten from its touches to what was built,
  the two control-group texts that show what the parent check got wrong,
  the read's own grammar cited from the kernel's and systemd's documentation,
  the fourteen controls and the seven reds,
  the sentence moved to `the_refusal_sentences.rs`,
  the picks this round made with their costs,
  and this entry.
- The round that built round 6
  (`feat/git-policy-cli-zfs-forced-act-round-6-the-stops-fallback-for-a-locked-unit-of-the-persons-own-manager`,
  and the commits after its first):
  round 6's paragraph rewritten from its touches to what was built,
  the manager's own answers each of the three states rests on,
  the fallback's own gate and the request's gate kept where they were,
  the journal line,
  the controls and the eight planted lines,
  the guest phase and the three units it starts,
  what the guest's four runs taught and what each changed,
  the picks this round made with their costs,
  what rounds 9 and 10 can stand on,
  and this entry.
- The round that built the never-end set
  (`4bd046541a`,
  2026-11-29T19:54:31-05:00):
  a paragraph after round 10's,
  because it is a round the list does not number,
  with what each force count does at each row after the change,
  the three things that keep the manager,
  the first process and anything above the requester's own unit from being
  ended,
  the two printed sentences rebuilt around each half's own reason,
  the picks this round made with its costs,
  what the act's caller can stand on and what it must not assume,
  and this entry.
- The round that built round 8
  (`22658f613b`,
  2026-11-29T20:31:49-05:00,
  and the commits after it):
  round 8's paragraph rewritten from its touches to what was built,
  the kernel's own rule for a mount's last release quoted from `fs/namespace.c` at `v6.8` with its lines,
  what defers that release and what in the source bounds it,
  the fourth value with this round's own guest measurement beside it,
  three runs of that measurement and the range they answered,
  the seven controls and the six plantings,
  the re-ask's own seam file,
  named with the bound the folder's index reached,
  the guest phases' module declared beside the arm its phases continue,
  the picks this round made with their costs,
  and this entry.
- The round that built round 4,
  `c81d5a8cb7` (2026-11-29T07:45:16-05:00),
  `940989cce4`,
  and `325c1e8e50`:
  round 4's paragraph rewritten from its touches to what was built,
  the kernel's own grammar for the pin quoted from `pidfd_open(2)`,
  `pidfd_send_signal(2)` and `proc_pid_stat(5)`,
  the request and its four refusals named,
  the seven controls and the two elsewhere,
  the wait's third end and why it is stated rather than made,
  the nine plantings and their logs,
  the picks this round made with their costs,
  what rounds 5 and 8 can stand on,
  and this entry.
- The round that built round 5,
  `365c92ca20`,
  whose build time is `2026-11-29T20:04:56-05:00`,
  and the commits after it:
  round 5's paragraph rewritten from its touches to what was built,
  the kernel's rule for a mount namespace another user namespace owns quoted from `mount_namespaces(7)`,
  the read that tells the person's own unit from every other named,
  the lift and the split in the order the paragraph gives them,
  the controls and every red,
  what a command reaches and what the act's caller gets,
  the picks this round made with their costs,
  what the rounds after it can stand on,
  and this entry.
  Its way of landing the split is a pick the round made with the owner's veto open:
  the word `holder-locked` stays as the refusal for a locked namespace whose copy nothing may free.
  The other way deletes it.
- The round of 2026-11-30 that read the alpha.58 second pass over the act's words and its order
  (`d61309e6e9`):
  the act's caller's paragraph corrected to the order the code has
  (the entry's unmount comes first,
  the plan last,
  and the act after both),
  with the sentence that drew the wrong order from it,
  and what follows for a holder that refuses the unmount.
  That round changed no code of the act:
  it is unapproved and non-final,
  and the owner declares completion.
