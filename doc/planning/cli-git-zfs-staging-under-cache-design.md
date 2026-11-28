# Staging under `~/.cache` and the wrapper's cleanup

Amended 2026-11-20 in the question tool by the project's acceptance,
answering "Accept,
boundary (a) (Recommended)";
the decision record is
[`doc/decision/cli-git-zfs-staging-under-cache.md`](../decision/cli-git-zfs-staging-under-cache.md).
The text below stands as accepted.
Where the last diff-only gate check's lows correct a statement,
the record carries the corrected form and this file keeps the accepted wording;
this note is the only change the acceptance made here.
The "non-final" and "unapproved" words below describe the design before that acceptance.

Non-final,
unapproved design proposal by an agent.
It is not approved by the project owner and nothing in it is
final.
It designs the open item "Staging under `~/.cache` and the wrapper's cleanup" of the accepted ZFS worktree
design,
and it makes no decision that design or the project's answers of 2026-11-19 did not make,
beyond the
writer's choices,
its reading of how the accepted no-implicit-remount default covers the rollback,
and the question
about where the scene boundary of the stacking refusal runs,
all of which "Choices this revision marks for the
project's veto" lists for the project to settle.
It ran no ZFS command that changes anything,
started no VM and
no container,
touched no pool,
and edited no other file.

Every kernel fact here is read at upstream Linux `v6.8`,
and at `v7.3` where a fact the host's newer kernel decides
between the two tags,
in the files listed under "Sources read";
every OpenZFS fact is read at tag `zfs-2.4.4`.
Nothing in this design was measured,
on any host or any guest:
every measurement it owes stays owed,
and no sentence
here reports a run.

This revision answers the independent reviews,
all outside this repository,
and then applies the project's answers
of 2026-11-19.
The reviews are the gate review of tip `2258de74d8`,
its first re-check of tip `3972d4bf90`,
the
second re-check of tip `a879cd9be8`,
the gate review of tip `e8f7ec4fa6`,
the gate re-check of tip `9f1e0c9087`,
and the narrow check of tip `f2e2f551fe`,
under `~/temp/agent/zfs-staging-under-cache-design-gate-review-2026-11-19/keep/`,
`~/temp/agent/zfs-staging-under-cache-design-revision-gate-recheck-2026-11-19/keep/`,
`~/temp/agent/zfs-staging-under-cache-design-second-revision-gate-recheck-2026-11-19/keep/`,
`~/temp/agent/zfs-staging-under-cache-design-owner-answers-gate-review-2026-11-19/keep/`,
`~/temp/agent/zfs-staging-under-cache-design-third-revision-gate-recheck-2026-11-19/keep/` and
`~/temp/agent/zfs-staging-under-cache-design-fourth-revision-narrow-gate-check-2026-11-19/keep/`
(scratch,
deleted on 2026-11-27;
what this record uses from it is stated here).
No review's finding
numbers are used here:
every reference is to a fact,
an assumption,
a limit or a measurement arm of this design.
The reviews' points stay where they apply:
the folder's name derived on both sides from the clone's dataset GUID in
"The staging target and who creates it",
the staged-folder record in A1 and "The staged-folder record",
the recovery
capability in "The unmount call from staging" and M6,
the retained states split by cause in F11 and L11,
and the corrected descriptor facts in F14 and F30.
The later reviews' points stay where they apply too:
the rollback's
end state and destination in "The private bind" and M1,
the record's two void cases in "The staged-folder record"
and M6,
the descriptor kinds in that section,
the other-boot settlement in A1,
A5 and that section,
the void test's
order and the guard that carries its safety,
the classification of the rollback and the scene boundary of the
stacking refusal,
both in the veto section,
and the choices those reviews asked be marked as the writer's in
"Choices this revision marks for the project's veto".
The narrow check's points stay where they apply as well:
what the veto section asks the project,
in that section;
the `ESTALE` justification in "The unmount call from staging";
the receipt-path rule in A1,
A5 and the Way A list;
the list of who voids a record in "What a writer can settle
without asking";
the no-capability arm in M6;
the device number the folder identity carries in L14 and M6;
the
propagated copies a stacked mount leaves in "The private bind" and M1;
the scope of L13;
the `v7.3` citations in L2,
F29 and "Sources read";
and where the checker's output is kept,
in "Revisions".
The project's answers of 2026-11-19,
and the threat model they state,
are listed under "Answers of 2026-11-19" and followed throughout.
The revision history,
with each commit's committer timestamp from `git log --format=%cI`,
is under "Revisions".

The design is [the decision record][decision],
the whole design is [the proposal][proposal],
the evidence is
[the measurement record][measurements],
and the build order is [the implementation plan][plan].
The plan lists the
item as step 9's blocker,
"blocking for every unmount",
and as writer design work
([plan][plan],
"Open items and the step that needs each"),
and step 9 records that it "also owes the interface that
unmounts a staged mount from the held descriptor".
Steps 14,
16 and 17 wait on it as well
([plan][plan],
step 9,
"Open items"),
and the plan's "What can start now" puts "step 9 and steps 14 to 23" behind
step 9's design.

## Answers of 2026-11-19

The design put three questions and a list of veto-open proposals to the project,
in the question tool between
`2026-11-19T20:35` and `2026-11-19T20:43:51-05:00`.
The record is `doc/handover/cli-git-rust-implementation.md` in
`main`,
the paragraph beginning `THE ROUND WAS ASKED`,
committed at `c55ab25eb4`;
this branch forked before that
commit and so does not carry it.
The answers,
in the project's words:

- Where a clone's mount waits,
  and who creates the folder:
  "Private bind per removal (Recommended)".
  Way A is
  therefore the design:
  the wrapper creates one folder per removal,
  the handler binds it,
  makes the bind private and
  moves the clone onto it,
  and the unbind ends the bind ("The staging target and who creates it",
  "The private bind",
  "Ways to meet it").
- How a later sweep finishes an unmount the handler left behind:
  "Record the file handle (Recommended)".
  The handler
  writes the folder's file handle before the first mount,
  and a sweep opens the folder from that record and unmounts
  ("The staged-folder record",
  "The unmount call from staging",
  M6).
- What the handler does when the move lands on a mount the account stacked:
  "Move it back at once (Recommended)",
  answered after "What?"
  to the same question and a second asking in plain words.
  The handler rolls the exact mount
  back to its slot by its own descriptor,
  and keeps it staged only if the rollback fails,
  which is the accepted
  sentence's "retaining and reporting it only if rollback fails" ([proposal][proposal],
  "Project decisions",
  "Misplaced attach") and,
  in the first asking's words at `16e46d6f49`,
  "keep it staged only if that fails".
  The design reads a rollback whose proof cannot pass as a failed rollback,
  which is its own reading and not the
  answer's text;
  "The private bind" and "Choices this revision marks for the project's veto" say so.
- The proposals left open to veto:
  "Veto none (Recommended)",
  for the `~/.cache` lookup from the pinned UID's passwd
  home,
  for the `user-cache` pin,
  and for the two readings of a `/proc`-path argument,
  that a `umount2` on it acts on
  the held descriptor and that a `mount(2)` on it is not path-based.
  Each is now the design ("Proposals the owner
  settled").
- Where the handle record lives:
  "In ~/.cache".
  The design had placed it in
  `/var/lib/monochromatic-git-policy-cli/`;
  the coordinator agreed the record need not be durable,
  the handover
  recording "a reboot drops every mount",
  and recommended a per-boot root file in `/run`;
  the project asked "Why not
  ~/.cache ?",
  was told that any program running as the account could swap a handle there and steer a root unmount,
  and answered with the sentence that follows.

The threat model that answer states,
and that this design now designs to,
is the project's own sentence for this
machine:
"We have to assume my machine isn't compromised.
sudo is passwordless here anyway."
The account is
trusted,
and root and the account are not a security boundary here.
Where the design argues about what the account
could do,
it says whether the argument survives that sentence,
and "Hardening the stated threat model may make
unnecessary" lists the checks a hostile account motivated,
with the entries that answer more than that saying so.
Those entries are suggestions for the project to decide:
none is dropped on the strength of the sentence alone.

The design follows every answer,
and each place says so:
the record's place and name in "The staged-folder
record",
the binding route in "The private bind" and "The unmount call from staging",
the rollback in "The private
bind",
the arms in "Owed measurements in a throwaway VM",
and the settled proposals in "Proposals the owner
settled".
Two answers depart from a sentence of the accepted design,
and each departure quotes the sentence beside
it:
the record's one field that a cache cannot rebuild,
and the privileged write of the record into the account's
tree,
both in "The staged-folder record".
The rollback's remount is not counted among them:
the design reads it as
the accepted "Misplaced attach" rule applied within the invocation that made the move,
so "the exception" that
default records stays the checked reattach the project answered for with "Keep,
one exception (Recommended)",
and those sentences stand as recorded.
That reading is the design's and is open to the project's veto,
where a veto
takes the second-exception reading and amends the sentences that say one exception ("The private bind",
"Choices this revision marks for the project's veto").

## The open item and the answer it carries

The open item,
quoted whole ([proposal][proposal],
"Open items the decisions leave"):

> Staging under `~/.cache` and the wrapper's cleanup.
> The answer's words:
> "Under ~/.cache,
> and make the wrapper
> clean after itself."
> The folder's creation,
> the private bind that makes a staged mount safe to unmount there,
> and
> what the wrapper removes and when are undesigned,
> including after an interrupted or failed removal.
> This answer
> gives up the protection the draft proposed,
> a root-owned `0700` bind outside account-controlled trees,
> so the
> account can substitute or remove the staging target,
> and nothing replaces that protection
> ([Decided defaults][decided-defaults]).
> The interface that
> unmounts a staged mount from the held descriptor,
> after the move,
> is not designed either,
> and no unmount runs from
> staging until it is.
> Nothing orders the `zpcachyos/nosnap/user-cache` dataset's mount before the private bind into
> `~/.cache`:
> a bind made before that dataset mounts lands on the home underlay,
> and the dataset's later mount hides
> it.
> The cleanup also has to stop at any mount,
> because during an interrupted removal a clone is mounted inside the
> staging folder and a recursive delete there would delete the worktree's files.

The answer the item carries,
in the owner's words:
"Under ~/.cache,
and make the wrapper clean after itself."

The round of 2026-11-19 answered what the item left undesigned.
The wrapper creates one folder per removal,
the handler binds it and makes the bind private for that removal,
a later sweep finishes an interrupted removal by
opening the folder from the recorded file handle,
and a clone the move lands on a stacked mount goes back to its slot
at once.
"Answers of 2026-11-19" lists the questions with the project's own words,
and "Questions the owner answered"
records what each answer left untaken.

## Decisions of the accepted design that bound this proposal

- Staging location.
  Decided as "Account-owned place",
  then placed by the answer quoted under "The open item and the
  answer it carries",
  and recorded as a decided default
  ([proposal][proposal],
  "Decided defaults"):
  "Staging in an account-owned place,
  decided as "Account-owned place"
  against the ranking the question round carried,
  and then placed by a further answer:
  "Under ~/.cache,
  and make
  the wrapper clean after itself.""
  That entry also states the trade:
  "a folder under `~/.cache` is one the account
  can rename,
  replace or delete,
  so the account can substitute or remove the staging target",
  and "the descriptor
  identity checks still run before each move,
  and they catch a substitution made before them,
  not one made after."
- The staging step's unmount rule ([proposal][proposal],
  "Descriptor mount and unmount"):
  "Recheck the canonical
  lookup before moving."
  The move then goes to "the decided staging folder,
  verify the mount there,
  release
  descriptors that would hold it busy,
  then unmount without force or lazy detach,
  acting on the held descriptor and
  never on a path inside the folder the account can change".
- The plan forbids the same thing in one line ([plan][plan],
  "What the design forbids"):
  "No path-based mount or
  unmount on the account's tree",
  attributed there to "Descriptor mount and unmount".
- No unmount exists yet ([proposal][proposal],
  "Descriptor mount and unmount"):
  "The interface that unmount from
  staging needs,
  after the move and from that descriptor,
  has no design yet,
  and no unmount runs from staging until
  it exists".
- Staging reuse across sweeps ([proposal][proposal],
  "Descriptor mount and unmount"):
  "Reuse only a verified staging
  mount on subsequent sweeps;
  validate its identity and private propagation before each move."
- Staged state is not absence ([proposal][proposal],
  "Descriptor mount and unmount"):
  "Track and report staged
  identity and location across interruption:
  absence at the slot does not mean the mount is gone.
  Treat absence from
  the handler's namespace as local detach,
  not completed unmount."
- Private staging and private parent ([proposal][proposal],
  "Mounts held by other namespaces"):
  "This descriptor
  route requires a verified private immediate parent and verified private staging,
  not private ancestors of the
  checkout",
  and "Private staging does not eliminate the all-namespace check" ([proposal][proposal],
  "Project decisions",
  the checkout propagation bullet).
- Staging counts as a live mount ([proposal][proposal],
  "Mounts held by other namespaces"):
  the design defines
  "Unmounted" as absence "in every mount namespace holding the clone's ZFS source,
  including binds and staging",
  and "a missing or mismatched unmount still blocks removal outright".
- Reattach when safe ([proposal][proposal],
  "Project decisions",
  "Busy unmount after a staging move"):
  the decision
  "moves the same mount back to the original slot only after revalidation,
  and retains it staged otherwise.
  Reattach restores the worktree's visibility but adds a second attach and a race";
  "Both routes require staged-state
  tracking",
  and neither reattach nor crash recovery was measured.
- One exception to no implicit remount ([proposal][proposal],
  "Decided defaults"):
  "No implicit remount after a
  failure or restart:
  kept,
  with one exception ... The exception is the checked reattach of a removal that cancels
  itself without `--force`".
- Receipts and requests ([proposal][proposal],
  "Requests,
  results and ordering"):
  the wrapper asks for a fresh scan
  "by writing a new `v1:<nonce>:unmount` intent on the clone it removes,
  and the handler answers under that same
  nonce,
  so a receipt always names the scan that produced it and no receipt is reused for a later one."
  "No request supplies a path,
  dataset name or mount flags."
  Receipts are root-owned mode `0644` under
  `/run/git-worktree-clone-mount-results`,
  read-only to the wrapper.
  The handler "cannot take conflicting actions on
  the same mount",
  and a per-slot claim "only serializes cooperating wrapper operations".
- The boot unit does not establish staging ([proposal][proposal],
  "Boot and shutdown unit",
  "Open items the
  decisions leave"):
  the proposal lists the folder's creation,
  its private bind and its cleanup as undesigned,
  and its `ExecStart` step says so where it tells the unit what it does not do.
  Its stop pass "Unmount the verified
  managed mounts only;
  do not change durable intent",
  and it must "never force or detach" a busy clone.
- The boot and test controls the build owes ([proposal][proposal],
  "Descriptor safety and mount authority"):
  "Test staging setup at boot and refuse shared or replaced staging and checkout mounts until a private setup is
  verified".
- Removal's report for a staging failure ([proposal][proposal],
  "Waiting and refusal"):
  "For staging or rollback
  failure,
  give the staged location and administrator recovery instructions."
- `doctor` reports staging ([proposal][proposal],
  "What doctor checks and prints"):
  "Check the staging folder under
  `~/.cache` and the propagation of its live bind separately from the checkout",
  and `doctor` "does not start a
  service,
  create a test dataset,
  repair registrations or change configuration."
- The acceptance item the build owes ([proposal][proposal],
  "Decided behaviours with no test yet"):
  "After a
  completed removal,
  assert the staging folder holds no mount and no entry a recursive delete could reach a worktree
  through.
  After an interrupted one,
  assert cleanup deletes nothing under a mounted tree and that any retained
  staged mount is tracked and reported,
  since retaining it is the state the busy-unmount decision allows."
- Mount authority stays root's ([proposal][proposal],
  "Scoped delegation"):
  the account's `mount` grant "is an ioctl
  prerequisite,
  not Linux mount-namespace authority",
  and the design grants no `mountpoint` or `canmount`.
  Only the root handler makes mounts.
- What the handler may not do ([proposal][proposal],
  "ZED reconciliation and mount safety"):
  it "does not load code
  from the checkout,
  run Git,
  create or remove account slots,
  or widen sandbox access to `/dev/zfs`",
  and the handler
  uses verified slot descriptors "for mount management,
  not privileged writes into the account's tree"
  ([proposal][proposal],
  "Descriptor mount and unmount").
- Placements this proposal leaves alone ([proposal][proposal],
  "One-time move and checkout boot protection"):
  "Hardening those existing mount targets is outside this proposal",
  `~/.cache` among them.
- The forced arm can change the staging rule ([proposal][proposal],
  "Forced removal and deferred origins"):
  "A force-unmount result would change two statements in this file:
  the busy-teardown rule that reports which clone
  holds the mount and never forces or detaches it ... and the staging step's unmount without force or lazy detach."
- The handler's record of slot identity is root's ([proposal][proposal],
  "Descriptor mount and unmount"):
  records
  live in `/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities`.
  The staged-folder record is
  not one of those,
  and by the project's answer it lives in `~/.cache` instead ("The staged-folder record").

## Facts

Each fact names its source and the lines read.
Nothing here is a measurement taken on this host beyond the
read-only reads named.

- F1.
  The account's `~/.cache` is the mount `zpcachyos/nosnap/user-cache`,
  file system `zfs`,
  propagation `shared`,
  mode `0700` owned by the account.
  Read on this host 2026-11-19 with
  `findmnt --output TARGET,SOURCE,FSTYPE,PROPAGATION --target /home/user/.cache` and
  `stat --format '%n %i %U %a'`;
  the same mount row,
  with `shared`,
  is the fixture's host inventory in
  [the measurement record][measurements],
  "Fixture and evidence".
- F2.
  `zpcachyos/nosnap` is an unmounted container (`mountpoint` `none`,
  `canmount` `off`),
  and its child
  `user-cache` carries `com.sun:auto-snapshot=false`;
  the proposal's sanoid block excludes it
  ([proposal][proposal],
  "Snapshots and setup reporting").
  Read on this host with `zfs list -H` and `zfs get -H`.
- F3.
  `~/.cache` is a recorded substitution exposure for a dataset mountpoint inside an account-owned home path,
  and hardening it is outside the proposal ([proposal][proposal],
  "One-time move and checkout boot protection").
- F4.
  The measured staging route was a bind of the staging directory made private:
  item 3's harness ran
  `mount --bind <stage> <stage>` then `mount --make-private <stage>` in the guest's boot namespace
  (`guest-probe.py`,
  item 3,
  in `~/temp/agent/zfs-measurements-owed-before-acceptance-2026-11-18/keep/`;
  scratch,
  deleted on 2026-11-27;
  what this record uses from it is stated here),
  and the
  item's log reads the staging row as `private` ([measurements][measurements],
  item 3).
  The measured order is the
  bind first and the propagation change second,
  because the bind is attached under a shared parent (F22).
- F5.
  `move_mount` refuses `EINVAL` when the moved mount's current parent is shared (Linux `v6.8`,
  `fs/namespace.c:3163` to `:3166`,
  "Don't move a mount residing in a shared parent").
  The same refusal was measured with a shared checkout,
  and the move succeeded with only the checkout private
  ([measurements][measurements],
  item 3).
- F6.
  Attaching a mount into a shared destination propagates it to that peer group and marks the moved tree shared
  (Linux `v6.8`,
  `fs/namespace.c:2335` to `:2349`).
  A move into a plain directory under the `shared` `~/.cache` mount
  (F1) is therefore not the measured route and is not private.
- F7.
  `umount2` resolves its argument with `LOOKUP_MOUNTPOINT | LOOKUP_FOLLOW` (Linux `v6.8`,
  `fs/namespace.c:1904` to `:1919`),
  and `LOOKUP_MOUNTPOINT` means "follow mounts in the end"
  (`include/linux/namei.h:26`).
  After the walk the kernel steps into the mount at the final dentry
  (`fs/namei.c:2465` to `:2471`,
  called from `:2486` to `:2489`),
  and that step follows mount after mount to the
  topmost one in the caller's namespace (`fs/namei.c:1838` to `:1843`,
  `:1431` to `:1446`,
  `:1378` to `:1410`;
  `fs/namespace.c:722` to `:736`).
  A `/proc/self/fd/<n>` argument reaches the same step with the descriptor's own
  path,
  because that path is a magic link whose resolution jumps to the descriptor's `f_path`
  (`fs/proc/fd.c:171` to `:190`;
  `fs/proc/base.c:1741` to `:1757`;
  `fs/namei.c:995` to `:1013`).
  So `umount2("/proc/self/fd/<n>", 0)` unmounts the topmost mount at the location the descriptor names,
  and no path
  inside that location is resolved.
  The step follows the descriptor's own mount object (`fs/namespace.c:695` to
  `:736`),
  so the descriptor must be one the handler opened inside its own mount namespace;
  a descriptor another
  namespace's process opened resolves in that namespace and then fails `check_mnt` (F8).
- F8.
  The unmount then requires the resolved path to be the root of its own mount in the caller's namespace:
  `may_mount` gives `EPERM` without `CAP_SYS_ADMIN` (`fs/namespace.c:1875`,
  returning at `:1876`),
  `path_mounted`
  gives `EINVAL` (`:1877`,
  returning at `:1878`),
  and `check_mnt` gives `EINVAL` when the mount is not in the
  caller's namespace (`:1879`,
  returning at `:1880`),
  with `check_mnt` itself at `:858` to `:860`.
  A mount carrying
  the locked flag,
  `MNT_LOCKED`,
  gives `EINVAL` at `:1881` to `:1882`;
  that flag marks a copy a less privileged
  namespace was given,
  and no mount this design unmounts carries it.
- F9.
  A non-lazy unmount refuses `EBUSY` when the mount has child mounts or more than the reference count the call
  expects (Linux `v6.8`,
  `fs/namespace.c:1791` to `:1793`;
  `propagate_mount_busy`,
  `fs/pnode.c:407` to `:421`;
  `do_refcount_check`,
  `fs/pnode.c:352` to `:355`).
  A working directory or an open file raises that count;
  item 4 measured the refusal with a cwd holder in the staged clone and success after the holder exited
  ([measurements][measurements],
  item 4).
- F10.
  An open descriptor holds the mount of the path it was opened through,
  because the file keeps the looked-up
  path (Linux `v6.8`,
  `fs/open.c:1084` to `:1087`,
  `:1175`),
  and what that mount is depends on when the descriptor
  was opened relative to the mounts that cover the path.
  Opened before the bind,
  the folder's descriptor names the
  `user-cache` mount,
  which pins neither the bind nor the clone,
  so both stay at the count F9 accepts.
  Opened after
  the bind,
  a descriptor resolved through the bind names the bind,
  and one resolved through the moved clone names the
  clone;
  each adds the reference F9 counts,
  so each must be closed before the mount it names is unmounted.
- F11.
  Deleting or renaming a name that is a mountpoint fails `EBUSY` only when the mountpoint is in the caller's own
  mount namespace:
  `__is_local_mountpoint` walks `current->nsproxy->mnt_ns` (Linux `v6.8`,
  `fs/namespace.c:753` to
  `:770`),
  and the `rmdir`,
  `unlink` and `rename` paths test it (`fs/namei.c:4201` to `:4202`,
  `:4330` to `:4331`,
  `:4862` to `:4863`).
  After a successful `rmdir` or a rename over the name,
  `vfs_rmdir` calls `detach_mounts(dentry)` (`fs/namei.c:4216`;
  rename-over target `:4894`),
  and `__detach_mounts` runs
  `umount_tree` on every mount on that dentry in every namespace (`fs/namespace.c:1815` to `:1842`).
  So a caller in
  a namespace that does not hold the mount removes the name,
  and every namespace loses the mounts on it:
  no mount
  row is left at that name anywhere,
  and what a holder keeps alive is a detached mount with no mountpoint (L11).
  The handler runs in the host namespace ([proposal][proposal],
  "ZED reconciliation and mount safety"),
  and the account can create a mount namespace of its own (F24).
- F12.
  Mounting at a path hides whatever mount already holds that path.
  VM item 9 measured `zfs mount -a` attaching a
  path descendant to the home underlay and the later checkout attach hiding it while its mount ID stayed
  ([measurements][measurements],
  item 9;
  [proposal][proposal],
  "One-time move and checkout boot protection").
  That is what a bind made before the `user-cache` mount would suffer.
- F13.
  A mounted ZFS dataset holds a long hold on it for the life of its superblock:
  `zfs_domount` calls `zfsvfs_create` (`module/os/linux/zfs/zfs_vfsops.c:1375`,
  `:651`),
  which owns the objset with
  `dmu_objset_own` (`:660`),
  and owning sets the long hold in `dsl_dataset_tryown`
  (`module/zfs/dsl_dataset.c:1049` to `:1062`).
  `zfs_umount` releases it through `dmu_objset_disown`
  (`zfs_vfsops.c:1526` to `:1553`) and `dsl_dataset_disown` (`dsl_dataset.c:1036` to `:1045`).
  Head destroy refuses
  `EBUSY` while the long hold stands (`module/zfs/dsl_destroy.c:766` to `:777`).
  The hold `zpl_get_tree` takes at
  `module/os/linux/zfs/zpl_super.c:868` is released in the same function at `:894` and is not the persistent one.
  The same item measured the refusal as `dataset is busy` while reader namespaces held the clone,
  and success after
  they stopped ([measurements][measurements],
  item 15).
- F14.
  `umount2` has no form that takes a descriptor;
  its argument is a path,
  and F7 is what a descriptor can be used
  for.
  The descriptor-taking mount calls are `open_tree` (with `OPEN_TREE_CLONE` and `AT_EMPTY_PATH`),
  `move_mount` (with `MOVE_MOUNT_F_EMPTY_PATH` and `MOVE_MOUNT_T_EMPTY_PATH`),
  `fsmount` and `mount_setattr` (with
  `AT_EMPTY_PATH`) (Linux `v6.8`,
  `fs/namespace.c:2692` to `:2741`,
  `:4071` to `:4115`,
  `:3943`,
  `:4647` to `:4693`;
  `include/uapi/linux/mount.h`).
  `AT_EMPTY_PATH` adds `LOOKUP_EMPTY` and nothing else (`fs/namei.c:192` to `:200`,
  `:208` to `:214`),
  and an empty name keeps the descriptor's own mount and dentry (`:2362` to `:2363`,
  `:2418` to
  `:2441`),
  so no lookup crosses a mount.
  Which mount each call then acts on differs by call,
  and only two of them
  keep the covered mount.
  `open_tree` reads the descriptor as its source and `mount_setattr` changes the mount its
  path names,
  so a descriptor opened before a bind keeps the covered mount,
  and those two act on it rather than on
  the mount stacked over it.
  The destination of `move_mount` and the target of `mount(2)` are the other way round:
  `do_lock_mount` follows the mount stack from the given path until the top mount is found (`fs/namespace.c:2409` to
  `:2490`,
  called by `do_move_mount` at `:3127` and by `path_mount` through `lock_mount` at `:2500` to `:2502`),
  so a mount the account stacked on the destination receives the moved mount on top of itself.
  `fsmount` takes a
  filesystem context descriptor and no path (`:3943`),
  so it names no mount at all.
  `mount_setattr` and `mount` with
  `MS_PRIVATE` change propagation only for a path that is the root of its own mount:
  `do_mount_setattr` refuses
  `EINVAL` otherwise (`:4433` to `:4439`,
  and `change_mnt_propagation` at `:4426` is what its commit calls),
  and
  `do_change_type` likewise (`:2549` to `:2573`).
  The folder is not the root of the `user-cache` mount,
  so the bind's
  own descriptor is the only thing that can carry the propagation change,
  and F28 is how the design obtains it.
- F15.
  A receipt names the operation,
  the matching nonce,
  the outcome and the mount identity,
  and the request
  grammar carries no path,
  dataset name or mount flag ([proposal][proposal],
  "Requests,
  results and ordering").
  The mount identity is the mount's own,
  so no receipt carries a path or a folder name,
  and the staging claim a removal
  writes is what ties one of its nonces to one folder.
  The folder's name is not in the receipt either:
  it derives from the clone's dataset GUID,
  which both sides hold (F33).
- F16.
  The wrapper already owns a claim,
  owner and reap pattern for staging containers:
  a container named
  `.cli-git-worktree-copy-<uuid>` beside its destination,
  claimed in a journal root under the Git common directory
  before it exists,
  keyed to an owner,
  and reaped only when the owner is dead
  (`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim.rs:501` to `:530`;
  `worktree_copy_stage.rs:205` to `:213`;
  `worktree_copy_selection.rs:46` to `:48`).
  That pattern admits only its own
  shape:
  a claim is read only when the container it names starts with `STAGE_PREFIX`
  (`worktree_copy_stage_claim_reaping.rs:215` to `:224`),
  a claim naming anything else reads as unreadable and is
  moved aside (`worktree_copy_unreadable_records.rs:178` to `:191`),
  and every settlement of a named container ends
  in `remove_stage`,
  which changes every directory's mode to `0700` and deletes the tree recursively
  (`worktree_copy_journal_removal.rs:34` to `:52`,
  `:91` to `:98`,
  `:440` to `:446`;
  `worktree_copy_stage_claim_reaping.rs:520` to `:531`).
  The existing reaper deletes its containers recursively and
  aborts its whole pass on one that is a mount,
  so a staging folder must never be one of those containers,
  and a staging claim is its own kind.
- F17.
  The wrapper has the descriptor and identity helpers this design needs:
  `open_root`,
  `open_directory_at`
  (which refuses a mount crossing with `EXDEV`),
  `open_directory_beneath`,
  `handle_path`,
  `identity_of` (device,
  inode and birth time),
  `make_directory_at` and `remove_at`
  (`package/git-policy/cli/src/native/subvolume/fs_beneath.rs`,
  `:184`,
  `:203`,
  `:230`,
  `:307`,
  `:384`,
  `:267`,
  `:335`).
- F18.
  The wrapper maps a descriptor to its device and inode (`opened_file_of_our_own`,
  a `statx` with
  `AT_EMPTY_PATH`,
  `process/open_file_of_a_descriptor.rs:235` to `:255`),
  to the mount ID of a path
  (`mount_of`,
  `process/process_use.rs:313`),
  to the file system type of a mount named in a process's mount table
  (`file_system_of_mount`,
  `open_file_of_a_descriptor.rs:104` to `:137`),
  and to the holders of a path
  (`processes_using_until`,
  `process_use.rs:552`).
  No helper returns a mount's source,
  so mapping an identity to a
  dataset's source and checking it against the binding's recorded GUID is new code this design adds,
  not reuse.
- F19.
  The measured staging in items 3 and 4 was one path on the guest's root file system,
  covered by the moved
  clone mount and unmounted by path,
  not this location,
  not a wrapper-created folder,
  and not a folder per removal
  ([measurements][measurements],
  items 3 and 4;
  `guest-probe.py`,
  items 3 and 4).
- F20.
  The wrapper's `REPORT_SCAN_CEILING` is the health report's own scan bound,
  measured on this host on
  2026-11-09,
  and not a shipped mount or unmount limit
  (`package/git-policy/cli/src/native/service/wait_ceilings.rs:1260` to `:1281`).
  Step 9 introduces the unmount
  deadline and step 22 sizes it ([plan][plan],
  "Wrapper code the design reuses",
  step 9,
  step 22).
- F21.
  Every mount structure gets its own ID (`mnt_alloc_id`,
  Linux `v6.8`,
  `fs/namespace.c:131` to `:139`,
  called from `alloc_vfsmnt` at `:202` to `:208`),
  and a propagation copy is a new structure (`clone_mnt`,
  `:1179` to
  `:1236`).
  A copy therefore carries a different ID from the mount it copies,
  so no scan can match a clone or a bind
  across namespaces by ID.
  A clone mount is matched by its dataset source,
  and a bind cannot be:
  `/proc/self/mountinfo`
  prints the source through the file system's `show_devname` when it has one (`fs/proc_namespace.c:175` to `:181`),
  ZFS has one (`zpl_show_devname`,
  `module/os/linux/zfs/zpl_super.c:301` to `:304`,
  registered in the superblock
  operations at `:1058`),
  and it prints the objset name the superblock was opened on (`__zpl_show_devname`,
  `:271`
  to `:299`,
  through `dmu_objset_name`),
  not the `mnt_devname` that `clone_mnt` copies.
  A bind therefore prints the
  same source and the same file system as the mount it binds,
  so it is matched by its mountpoint path,
  its root field,
  its parent mount and its ID within the current boot (`fs/proc_namespace.c:135` to `:151`).
- F22.
  `mount --bind` clones the covering mount with the same peer group,
  so the bind is a peer of the shared
  `user-cache` mount (`__do_loopback`,
  `fs/namespace.c:2581` to `:2603`,
  which calls `clone_mnt` with no
  `CL_PRIVATE`;
  `clone_mnt` copies the group ID at `:1193`),
  and the attach then runs `propagate_mnt` because the
  destination is shared (`fs/namespace.c:2335` to `:2347`;
  `fs/pnode.c:287` to `:326`),
  which copies the bind into
  every eligible peer mount and slave group of the destination,
  that is,
  every one whose root contains the target
  dentry (`propagate_one`,
  `fs/pnode.c:224` to `:233`).
  The measured bind is made private afterwards (F4),
  which changes the host's instance only.
  Those copies do not stay behind when the host's bind goes:
  an unmount follows
  the parent's propagation,
  not the unmounted mount's own group (`umount_tree` with `UMOUNT_PROPAGATE`,
  `fs/namespace.c:1795`;
  `propagate_umount`,
  `fs/pnode.c:573` to `:631`,
  which looks the copy up under every peer
  and slave of the parent at the same mountpoint),
  and an idle unlocked copy with no mounted child is unmounted
  with it (`__propagate_umount`,
  `fs/pnode.c:478` to `:517`).
  A copy a process is working inside raises the busy
  check instead,
  and the whole unbind then refuses `EBUSY` (F9,
  F30),
  so the host's bind and every copy of it stay.
  Propagation only reaches namespaces that already hold such a peer or slave;
  a namespace created later receives a
  full copy of whatever is mounted at the time it is created,
  which is a separate exposure (M6).
- F23.
  `/proc/self/mountinfo` prints each mount's current path and tags a mount `shared:`,
  `master:` or `unbindable`
  only when it has that property,
  so a private mount is the one that carries none of those tags
  (Linux `v6.8`,
  `fs/proc_namespace.c:135` to `:170`).
  `statmount` returns a mount's current mountpoint by mount ID
  (`fs/namespace.c:4828` to `:4837`,
  `:4906` to `:4941`;
  `struct statmount` in `include/uapi/linux/mount.h`),
  and `listmount` enumerates them.
  Both interfaces skip a mountpoint outside the observer's root:
  `seq_path_root`
  returns `SEQ_SKIP` (`fs/proc_namespace.c:150` to `:170`) and `statmount_mnt_point` turns that skip into success
  with an empty path (`fs/namespace.c:4828` to `:4837`).
  For an observer whose root contains the mount,
  which the
  handler's `/` does,
  a rename of an ancestor changes the printed path but does not leave the mount unnamed,
  so no design may claim a mount cannot be named after a rename.
- F24.
  The account can hold a mount namespace of its own,
  and it can mount in the host namespace through a setuid
  helper:
  `/usr/bin/fusermount3` and `/usr/bin/fusermount` are mode `-rwsr-xr-x` owned by `root` on this host (read
  2026-11-19 with `stat --format '%n %A %U'`).
  This host allows unprivileged user namespaces:
  `/proc/sys/user/max_user_namespaces` reads `252369` and `/proc/sys/kernel/unprivileged_userns_clone` reads `1`
  (read 2026-11-19).
  The premise "the account cannot mount in the host namespace",
  which the reviewed draft relied
  on,
  is therefore unsupported,
  and FUSE stacking in the host namespace is possible.
- F25.
  A mount cannot be moved out of another namespace:
  `do_move_mount` refuses `EINVAL` unless the destination's
  mount is in the caller's namespace ("The mountpoint must be in our namespace",
  Linux `v6.8`,
  `fs/namespace.c:3141` to `:3142`) and unless an attached source mount is the caller's own
  ("either ours or the root of anon namespace",
  `:3149` to `:3150`).
  A child that unshares a mount namespace
  receives copies,
  so a host mount stays in the host namespace.
- F26.
  GNU `rm` crosses mounts by default and offers `--one-file-system` only as an option:
  `rm --help` on this host
  reads "skip any directory that is on a file system different from that of the corresponding command line argument"
  under `--one-file-system` (coreutils,
  `rm --help`,
  read 2026-11-19).
  A third-party recursive delete of `~/.cache`
  therefore reaches a clone mounted inside it,
  unless that tool passes the option.
- F27.
  No existing pass can see a staging claim,
  and none may:
  every pass lists the journal root and keeps only its
  own suffix,
  `claim_names` keeps `.stage` (`worktree_copy_stage_claim.rs:662` to `:681`),
  `read_listed_journals`
  keeps `.json` (`worktree_copy_journal.rs:577` to `:607`),
  the temporary sweep keeps `.tmp` and the scratch suffix
  (`worktree_copy_stage_claim_reaping.rs:383` to `:400`),
  and the made-object sweep keeps `MADE_SUFFIX`
  (`worktree_copy_stage_claim_swept_files.rs:70` to `:90`).
  All of them list `journal_root`,
  which is `<common>/monochromatic-git-policy-cli-worktree-copy/v1` (`worktree_copy_journal.rs:132` to `:136`),
  and the forwarding check counts every entry of that directory except the unreadable folder as pending work
  (`journal_items_exist`,
  `:400` to `:415`,
  called from `worktree_copy_recovery.rs:596`),
  so a staging subdirectory
  under `v1` would make every forwarded command in that repository run the recovery pass.
  A claim directory beside
  `v1`,
  under the same private parent,
  is listed by no pass and counts as no pending work.
- F28.
  A by-name lookup under a directory descriptor crosses every mount on the way and lands on the topmost one:
  `step_into` runs the mount traversal (`fs/namei.c:1838` to `:1843`,
  `:1527` to `:1560`),
  which swaps the path for
  the covering mount (`__traverse_mounts`,
  `:1378` to `:1420`),
  and `RESOLVE_NO_XDEV` turns that crossing into
  `EXDEV` (`:1547` to `:1551`,
  `:1890`,
  `:1933`) while `RESOLVE_BENEATH` leaves it alone and guards only escapes
  (`:1912`,
  `:1945`).
  `/proc/<pid>/fdinfo/<n>` prints the mount ID of the descriptor's own mount (`fs/proc/fd.c:59`
  to `:61`,
  from `real_mount(file->f_path.mnt)->mnt_id`),
  so a by-name open under the `~/.cache` descriptor without
  `RESOLVE_NO_XDEV` returns a descriptor on the bind,
  and the number it prints is the identity the design checks
  against the bind's row (F21).
- F29.
  A file handle names an inode without a path:
  `name_to_handle_at` encodes one (`fs/fhandle.c:15` to `:75`),
  it
  refuses `EOPNOTSUPP` when the file system cannot encode a handle (`:30` to `:31`,
  under the comment from `:26`),
  it
  reports the size to ask for by `EOVERFLOW` (`:57` to `:66`),
  and `AT_EMPTY_PATH` takes the handle from a descriptor
  (`:97` to `:113`).
  `open_by_handle_at` opens it again under a directory descriptor (`:258` to `:266`),
  needs `CAP_DAC_READ_SEARCH`
  (`:182` to `:186`),
  keeps the directory descriptor's own mount (`get_vfsmount_from_fd`,
  `:118` to `:135`) and the
  decoded dentry (`:142` to `:165`),
  and opens the empty path under it (`file_open_root`,
  `:235`),
  so no mount is
  crossed.
  Every error the decode reports other than `ENOMEM` reaches the caller as `ESTALE`
  (`fs/exportfs/expfs.c:577` to `:591`;
  at `v7.3` the same normalization is in `do_handle_to_path`,
  `fs/fhandle.c:278` to `:281`).
  ZFS implements both directions (`zpl_export_operations`,
  `module/os/linux/zfs/zpl_export.c:251` to `:257`;
  `zpl_encode_fh` at `:36`,
  `zpl_fh_to_dentry` at `:100`),
  and it
  resolves a handle by object number and generation:
  an object that is unlinked,
  or whose generation differs,
  gives `ENOENT` (`module/os/linux/zfs/zfs_vfsops.c:1584` to `:1695`),
  which `zpl_fh_to_dentry` turns into `ESTALE`
  (`zpl_export.c:130` to `:131`).
  A renamed folder therefore still resolves and a folder deleted and re-made under
  the same name does not.
  The generation is the creation transaction group,
  so a folder removed and re-made in one
  transaction group that happens to reuse the object number would resolve;
  the identity check the design runs after
  each open,
  birth time included,
  is the backstop,
  and the handle alone is not the proof.
- F30.
  The unbind is a non-lazy unmount,
  so its busy check covers the copies as well,
  with one exception that leaves
  a copy mounted.
  `do_umount` calls `propagate_mount_busy(mnt, 2)` (`fs/namespace.c:1792`),
  which refuses when the
  mount itself holds more references or has a mount under it,
  and refuses for a copy under a peer or slave of its
  parent at the same mountpoint only when that copy holds more references or has exactly one covering mount on it
  (`fs/pnode.c:407` to `:441`,
  with `do_refcount_check` at `:352` to `:355`).
  A copy with any other mount under it is
  skipped by that check (`:433` to `:437`) and left mounted without refusing,
  because `__propagate_umount` finds a
  mounted child and moves the copy to the restore list instead of unmounting it (`:478` to `:517`).
  So a process
  working inside a copy refuses the host's unbind with `EBUSY`,
  and the host's bind stays until that copy is
  released,
  its namespace exits,
  or the mount is lazily detached,
  which this design forbids;
  a copy with a mount
  under it survives a successful unbind,
  so the receipt's "bind gone" is true of the host namespace and not of every
  copy.
  The next `rmdir` of the folder detaches what survives (F11),
  so the exposure is a mount that stands a little
  longer,
  not one that stays.
- F31.
  A new mount namespace gets the peer groups of the one it was copied from:
  `copy_mnt_ns` copies the tree with
  `CL_COPY_UNBINDABLE | CL_EXPIRE` and adds `CL_SHARED_TO_SLAVE` only when the new namespace belongs to another user
  namespace (Linux `v6.8`,
  `fs/namespace.c:3760` to `:3788`).
  A namespace created in the same user namespace therefore
  holds peers of the host's shared mounts,
  and one created in a new user namespace holds slaves of them;
  both receive propagation.
  A namespace whose own tree was already made private,
  which is what a session that runs
  `mount --make-rprivate` leaves behind,
  holds a private copy and receives nothing,
  so any arm about copies must say
  which kind of reader it uses.
- F32.
  A boot id names one boot:
  the kernel's `/proc/sys/kernel/random/boot_id` holds one random identifier,
  mode `0444` owned by root,
  and a new boot gives a new value.
  Read on this host 2026-11-19 with `cat` and `stat`;
  the value is not recorded here.
  It is what tells a reader of a record whether a recorded mount ID or mount
  namespace inode still means anything (L10).
- F33.
  Both sides of a staging removal hold the clone's canonical numeric dataset GUID,
  and an accepted sentence
  names it in a filename.
  The handler verifies the clone's GUID when it enumerates the pinned parent's children and
  reads the desired-state property ([proposal][proposal],
  "Requests,
  results and ordering"),
  the wrapper's durable
  binding record carries the clone's GUID ([proposal][proposal],
  "Add and Git registration"),
  and the receipt's
  filename is that GUID ([proposal][proposal],
  "Requests,
  results and ordering":
  "using only the canonical numeric
  dataset GUID as the receipt filename").
  A folder component derived from it therefore needs no request to carry
  it and no claim for the other side to read.

## Assumptions

- A1.
  The handler acts in the host mount namespace,
  as the design states,
  and the wrapper normally does too.
  The `EBUSY` protection of F11 holds only inside the namespace that holds the mount,
  so the handler records the device
  and inode of its `/proc/self/ns/mnt` beside the boot id that gives them meaning (F32) in one record per
  clone GUID,
  and the wrapper reads that record,
  compares the pair with its own,
  and refuses on a mismatch before it
  removes any folder.
  That comparison belongs to the receipt path,
  where the record is this boot's and the pair means
  what it says.
  A record from another boot takes the other route:
  the wrapper reads it as void and settles the folder,
  record,
  temporary name and claim on its own mount-table read,
  as "The staged-folder record" says.
  The record also
  carries the folder's file handle and identity,
  which is what a later sweep opens the folder from (F29,
  L12).
  It lives at
  `<home>/.cache/monochromatic-git-policy-cli-staging-<guid>.json`,
  beside the folder of the same component,
  by the project's answer "In ~/.cache" and under the threat model that answer states ("Answers of 2026-11-19").
  It is therefore data the account can read and replace,
  which the project's sentence accepts,
  and it is a cache of the
  folder's handle rather than root's authority:
  a record of this boot that is not void and does not match the folder's
  identity is a refusal,
  and never proof ("The staged-folder record").
- A2.
  The account home the staging target lives in is the passwd home of the pinned UID,
  not `$HOME` or
  `$XDG_CACHE_HOME`,
  because a root handler has neither and the answer names `~/.cache`.
  The project accepted that
  trust source without veto ("Proposals the owner settled").
- A3.
  `~/.cache` stays the mount of `zpcachyos/nosnap/user-cache` at boot and is not replaced by the account between
  setup and a removal.
  If it is replaced,
  the source-and-parent identity check refuses rather than adopts it.
- A4.
  The account does not deliberately sabotage its own staging,
  which is what the project's threat model for this
  machine states directly:
  the account is trusted,
  and root and the account are not a security boundary here
  ("Answers of 2026-11-19").
  It is also the same-account residual the delegated destroy decision already accepts
  ([proposal][proposal],
  "Clone removal identity protection").
  Routine cleaning of `~/.cache` is not sabotage and is
  covered by "Limits".
- A5.
  The removal flow obtains a receipt for its `unmount` nonce,
  showing the clone absent in every namespace and the
  bind gone from the host namespace,
  before the wrapper removes anything,
  and that is the receipt path;
  a removal
  whose receipt never arrives,
  or arrives unclear,
  keeps its staged state reported and removes no folder.
  The one
  removal the receipt requirement does not gate is the settlement of a record from another boot,
  which runs on the
  wrapper's own mount-table read and on `rmdir`'s `EBUSY` ("The staged-folder record").
  A refused step is a clear
  receipt of the other kind:
  it names the failed step,
  the errno and,
  where a mount refused it,
  the copy that
  refused it,
  and the wrapper then removes nothing.
  A cancelled removal has a third receipt kind,
  naming the clone at its canonical slot and the bind gone from the host
  namespace,
  and it is the only one on which the wrapper removes a staging folder while the clone still stands at its
  slot ("The private bind");
  where that receipt says the bind survives,
  the folder stays for the sweep.
- A6.
  The staging folder is only ever a mountpoint carrier:
  nothing but the bind and the moved mount is put inside
  it,
  so a successful unbind leaves it empty.
- A7.
  A staged mount's presence in the host namespace is acceptable to the account,
  since the folder sits in the
  account's own `~/.cache`,
  at the mode F1 records,
  and the project treats the account as trusted ("Answers of
  2026-11-19").

## Limits

- L1.
  No run exercised this design.
  Every VM statement in [the measurement record][measurements] comes from guest
  `6.8.0-147-generic` with OpenZFS `2.4.4-1`;
  nothing ran on `7.3.5-1-cachyos`,
  and the wrapper,
  handler and binding have not been built.
- L2.
  Kernel citations are to upstream Linux `v6.8`,
  fetched by URL at that tag,
  and to `v7.3` at that tag where a
  fact differs between the two and the host's kernel decides it (the capability and descriptor test order,
  the shared-parent refusal,
  and where the `ESTALE` normalization sits,
  which at `v7.3` is `do_handle_to_path` in
  `fs/fhandle.c` rather than `fs/exportfs/expfs.c`).
  The guest kernel is Ubuntu's `6.8.0-147-generic`,
  whose patch set is not upstream `v6.8`,
  and the host kernel is `7.3.5-1-cachyos`,
  whose patch set no citation here
  covers:
  the `v7.3` lines say what that tag does,
  and no arm has run on the host.
- L3.
  No measurement exists for an unmount or an unbind through a descriptor on the covered folder,
  for the mount
  recovered from a recorded file handle,
  for the by-name open that reaches the bind,
  for a bind of this location,
  for a wrapper-created folder,
  for two removals at once,
  or for this location's boot ordering.
- L4.
  Item 2 measured an account renaming `.claude` between the open and the attach;
  item 4 measured a rename after
  the open.
  Neither measured a substitution between the staging identity check and the move at this location.
- L5.
  Free-running interleavings,
  concurrent same-name replacement,
  a failed reattach and crash recovery were not
  measured ([measurements][measurements],
  "What this repeat did not show").
- L6.
  The forced arm is still owed,
  and if a force-unmount works it changes the staging unmount rule this proposal
  keeps ([proposal][proposal],
  "Forced removal and deferred origins").
- L7.
  Nothing here sizes a shipped deadline,
  and no timing claim is made.
  Step 22 sizes the waits.
- L8.
  The staging route's cost in account-visible churn is unmeasured:
  the proposal states no number,
  and this proposal adds none.
- L9.
  A third-party recursive delete can cross into a staged clone (F26),
  and the account can clean `~/.cache` at
  any time.
  The design does not prevent that.
  It reports a staged mount (the `doctor` line of "What a writer can
  settle without asking") and leaves the clone's worktree files inside the mount,
  so a reattach after such a delete
  restores what the delete did not remove.
- L10.
  A mount ID is unique only while its mount structure lives (F21),
  and a reboot gives new structures;
  a mount
  namespace's inode number is boot-scoped in the same way.
  A record may therefore carry a mount ID or a namespace
  pair only beside the boot id that gives it meaning (F32),
  and a reader voids both when the boot id
  differs.
  This design's staged-folder record carries the namespace pair and no mount ID at all;
  the folder's file
  handle is the one field a later sweep cannot rebuild within a boot,
  which is what the recovery route and M6 rest
  on.
  The record sits in
  `~/.cache`,
  so the account can replace it;
  the project's threat model accepts that,
  and the sweep's folder identity
  check is what refuses a record that describes some other folder (F29,
  "The staged-folder record").
  The device in
  that identity is the mount's anonymous device,
  whose value across a reboot is L14's limit.
- L11.
  A folder removed or renamed over from a namespace that does not hold its mounts detaches every mount at it in
  every namespace (F11),
  so a mount at a folder that is gone has no row anywhere.
  What stays is a detached mount held
  by whatever holds it,
  the refusal a removal then sees is the destroy's `dataset is busy` (F13) rather than a mount
  row,
  and `doctor` reports the busy refusal and the retained state.
  Nothing in this design releases such a mount,
  and no later move can reattach it,
  because `do_move_mount` refuses a source that is not mounted
  (`fs/namespace.c:3145` to `:3146`).
- L12.
  The recorded-handle route of F29 is designed from source and measured nowhere:
  not for this file system's
  handle encoding,
  not for the capability the handler holds,
  not for a folder renamed or replaced between the record
  and the recovery,
  and not for a mount the account stacks on the folder.
  It is also the route a sweep needs and the
  only one it has;
  M6 carries its arms and every one of them is owed.
- L13.
  The other-boot settlement cannot use the recorded namespace pair,
  because the pair is void with the boot id that
  made the record one to settle.
  Its guards are the wrapper's own mount-table read and `rmdir`'s `EBUSY`,
  and both
  hold only in the host namespace:
  a wrapper whose namespace holds a private copy of `user-cache` that predates the
  bind sees neither,
  and would detach whatever stands at the folder,
  including a bind a binding invocation made after
  the wrapper's read.
  A namespace that holds a peer or a slave copy of the host's shared mounts receives propagation
  and holds the bind's copy,
  so `rmdir` there refuses `EBUSY` (F31,
  F11),
  and the exposure is the private copy alone,
  which is what a session that ran `mount --make-rprivate` leaves behind (F31).
  The receipt path's pair check catches
  an unshared wrapper;
  this path has no equivalent,
  `doctor` reports the state,
  and no arm measures the scene.
- L14.
  The folder identity the record and the claim carry includes the folder's device,
  and on ZFS that is the mount's
  anonymous device:
  `sget_fc` takes it from `set_anon_super_fc` (`module/os/linux/zfs/zpl_super.c:872`),
  `get_anon_bdev` allocates it as the lowest free minor of one global IDA that every file system without a block device
  shares (Linux
  `v6.8`,
  `fs/super.c:1177` to `:1214`),
  and `zpl_generic_fillattr` reports it as `st_dev`
  (`module/os/linux/zfs/zfs_vnops_os.c:1751`).
  This host's mount list puts the ZFS mounts' anonymous minors among the
  minors of tmpfs,
  devpts,
  cgroup2 and FUSE mounts (read 2026-11-19 with `findmnt --list`),
  so the number is allocated
  at mount time from a counter other mounts also use and may differ after a reboot;
  nothing here measured that it
  does.
  If it differs,
  the other-boot settlement's identity comparison fails and the wrapper keeps the folder,
  the record and the claim and reports them:
  it fails closed,
  so the post-reboot orphan the settlement exists to clear
  stays,
  becomes the administrator's,
  and `doctor` prints it.
  The risk is inherited rather than this design's:
  the
  accepted proposal records and rechecks "device,
  inode,
  UID,
  permissions and access/default ACLs" from opened folders
  in durable root records ([proposal][proposal],
  "Descriptor mount and unmount"),
  and the pin keeps the mount root's
  inode and the device of the boot that wrote it ("Proposals the owner settled",
  accepted with "Veto none"),
  which
  is why the pin compares no device across a boot.
  M6's device-across-a-reboot arm settles the record's field,
  and it runs a staging step after the reboot as well,
  so the pin's comparison is seen not to be what fails there.

## The parts that need a design

The item names the staging target's creation,
the private bind,
the wrapper's cleanup,
the unmount interface,
and the ordering against the `user-cache` mount.
Each is stated here as the shape every way fills.

### The staging target and who creates it

The target is a directory under the account's `~/.cache` that the root handler can bind and into which it can move a
clone mount.
Its identity is recorded before the first bind and rechecked before every move,
and no request carries
its name,
since no request carries a path (F15).
Its name is therefore derived on both sides from data both sides
already hold:
`monochromatic-git-policy-cli-staging-<guid>`,
where `<guid>` is the clone's canonical numeric dataset
GUID spelled as the accepted receipt filename spells it (F33).
The handler derives the same component for the clone
whose intent it serves,
so it needs no path from the request and no claim to read,
and one folder belongs to one
clone,
so two removals of one clone cannot share a folder and two clones cannot collide.
The nonce stays out of every
filename:
it is data in the receipt and in the claim ("The staging claim").

The path from the pinned home to the folder crosses one mount,
`~/.cache`,
and that crossing is the deliberate one:
the descriptor on the home reaches the dataset's mount,
whose source and root inode are checked against the pin,
and
whose mount ID is checked against the `user-cache` row,
and every walk beneath that descriptor crosses nothing else,
which is why `open_directory_at`'s `EXDEV` (F17) is the right refusal for a walk that must not cross and the wrong
call for the one crossing that is wanted (F1,
F28,
and the accepted hop of [proposal][proposal],
"Descriptor mount and unmount":
"Omit `RESOLVE_NO_XDEV` only for that hop").

The handler's pre-bind check is then about the folder and its own record,
not about the claim:
a directory owned by
the pinned UID,
at the mode F1 records,
empty,
named exactly the derived component,
reached under the `~/.cache`
descriptor,
on the mount whose ID `/proc/self/fdinfo` prints for that descriptor and which equals the `user-cache`
row's (F17,
F21,
F28).
A record for this GUID that already stands is tested for voidness before that identity
comparison runs,
because a void record proves nothing about the folder:
it may describe a folder that is gone,
or one whose boot-scoped fields belong to a boot that ended,
and the handler replaces it under the rules of "The
staged-folder record".
A record that is not void and whose identity does not match the folder is a refusal;
where there is no record,
and where it replaced one,
the handler writes the new record before it binds (A1,
F29,
"The staged-folder record").
No channel from the claim to the handler exists,
so this design adds none and states that the handler never reads a
claim.
One consequence is stated rather than hidden:
before the first bind there is no identity to compare with,
so
shape is all the handler can check,
and a folder the account substituted before that first bind is bound and recorded
as it stands;
the wrapper's own claim identity is what then refuses to remove it,
and the receipt and `doctor` report
it (M1).

The owner's words name the wrapper as the cleaner,
and the first question's answer made that the design:
the wrapper creates the folder.
The proposal's rule stops the handler from creating or removing "account slots" and
calls its slot descriptors descriptors "for mount management,
not privileged writes into the account's tree",
and
whether a staging folder is such a slot was a writer's reading of those lines;
the answer settles it for the folder.

### The private bind

The bind is what makes the staging target a mount instance whose propagation the handler sets,
because attaching a
mount under a shared parent propagates it (F6) and `~/.cache` is shared (F1).
F4 records the measured shape.
The order is load-bearing:
the bind is attached first,
which also copies it into every peer and slave namespace of
`~/.cache` (F22),
and made private second,
after which the clone's move onto it propagates nowhere.
The propagation
change needs the bind's own descriptor,
and the folder descriptor cannot give it:
`mount_setattr` requires the path
to be the root of its own mount (F14),
and the folder is not the root of `user-cache`.
The handler therefore takes
the bind's descriptor with the design's only by-name lookup after a mount covers the folder:
a name under the
`~/.cache` descriptor opened with `O_PATH | O_DIRECTORY` and with `RESOLVE_BENEATH`,
`RESOLVE_NO_SYMLINKS` and
`RESOLVE_NO_MAGICLINKS`,
omitting `RESOLVE_NO_XDEV` for that one hop so the walk crosses into the bind,
which is the
flag set the accepted hop already prescribes ([proposal][proposal],
"Descriptor mount and unmount":
"Omit `RESOLVE_NO_XDEV` only for that hop"),
and confirmed by the mount ID `/proc/self/fdinfo` prints (F28,
F21).
That lookup is not a path-based mount or unmount:
it is a read that names the mount,
the propagation change runs on the
descriptor,
and the only calls that carry a path string are `mount(2)` and `umount2`,
whose argument is a descriptor's
`/proc` path,
a reading the project accepted without veto ("Proposals the owner settled").
The bind is a mount in
the host namespace at a path inside the account's tree,
which is the exposure the decided default accepts
([proposal][proposal],
"Decided defaults");
its copies in other namespaces are a further exposure this design states
rather than denies,
and the unbind's rule over them is F22 and F30.
The project's sentence treats the account as
trusted and root and the account as no security boundary ("Answers of 2026-11-19"),
so these exposures are
documented rather than defended against here;
"Hardening the stated threat model may make unnecessary" lists the
checks that guard them anyway.

The move is the one step whose destination does not keep the covered mount:
`move_mount`'s destination follows the
stack to its top mount (F14),
so a mount the account stacks on the folder after the bind receives the clone on top
of itself,
and no descriptor call closes that window.
The project's answer to what the handler then does is "Move it
back at once (Recommended)" ("Answers of 2026-11-19"),
which is the accepted rule for a clone that lands somewhere
other than its slot ("Misplaced attach" under [proposal][proposal],
"Project decisions").
The post-move check reads
the topmost mount at the folder and asserts it is the clone,
by its dataset source and root,
and that the clone's own
parent row is the bind,
which is how F21 says a bind is told apart from the mount it binds.
The check names two
failing scenes,
and the handler answers them in this order.

Where something is mounted on the clone,
the topmost mount at the folder is not the clone.
A move takes the clone's
whole subtree,
so any mount on the clone is a child of the clone and would travel with it (`attach_recursive_mnt`,
the `moving` branch,
Linux `v6.8`,
`fs/namespace.c:2350` to `:2355`,
under the function comment at `:2235` that
calls the source a mount tree).
The handler refuses,
rolls nothing back,
leaves the clone staged with that mount over
it,
reports both mounts,
and unbinds nothing,
exactly as the pre-call check of "The unmount call from staging"
answers the same scene.
This test comes first,
because a mount on the clone and a clone whose parent is not the bind
can stand in the same folder,
and then a rollback would carry the account's mount to the slot.
The scene where a
mount stands on the clone alone,
the clone itself having landed on the bind,
is one the third question did not
cover,
so that refusal is the writer's,
marked for the project's veto ("Choices this revision marks for the
project's veto").
The combined scene,
a mount on the folder the clone landed on and a second mount on the clone,
meets the third question's precondition,
because the clone landed on a mount the account stacked:
the clone is kept
staged there without the move being attempted,
because a rollback takes the clone's whole subtree and would carry
the second mount to the slot,
so the accepted proof that the held identity received the exact mount cannot pass.
The design reads that as the accepted answer's "retaining and reporting it only if rollback fails"
([proposal][proposal],
"Project decisions",
"Misplaced attach"),
and so departs from the answer's label,
"Move it
back at once",
in that scene:
rolling back anyway is that label's literal reading,
and the veto section ranks it as
the alternative rather than as the answered text.
Whether the boundary reaches the clone-alone scene too is the
project's to draw,
and it is put there.

Where the clone is the topmost mount and its parent is not the bind,
the move landed on a mount the account stacked
over the folder,
which is the scene the third question answered,
and nothing is mounted on the clone.
The handler
rolls the exact mount back once,
never in a loop,
by its own descriptor and a slot descriptor it opens for the
purpose,
under these rules:

- The destination is the clone's recorded slot,
  opened after the move,
  by name,
  from the slot's parent descriptor,
  which the accepted no-crossing walk gives ([proposal][proposal],
  "Descriptor mount and unmount":
  "Reopen the recorded parent from the verified checkout using the no-crossing `openat2` walk").
  The final-slot open is
  `O_PATH | O_DIRECTORY` with `RESOLVE_BENEATH`,
  `RESOLVE_NO_SYMLINKS` and `RESOLVE_NO_MAGICLINKS`,
  and,
  unlike the
  accepted slot hop,
  with `RESOLVE_NO_XDEV`:
  the rollback must not cross into anything covering the slot,
  so a mount
  standing there turns the open into `EXDEV` (F28,
  F17) and the rollback refuses before any call.
  The descriptor's
  device,
  inode,
  birth time,
  owner and mode are checked against the clone's recorded slot identity,
  and the mount ID
  `/proc/self/fdinfo` prints against the slot parent's row (F17,
  F18,
  F21,
  F28).
- The move is `move_mount` from the clone's own descriptor to that slot descriptor with `MOVE_MOUNT_F_EMPTY_PATH` and
  `MOVE_MOUNT_T_EMPTY_PATH`.
  The destination still follows overmounts (`do_lock_mount`,
  Linux `v6.8`,
  `fs/namespace.c:2442` to `:2498`),
  so a mount stacked at the slot between the open and the move receives the clone;
  the one-attempt proof detects that landing and does not prevent it,
  and no descriptor call closes the window.
- The proof is the accepted one,
  applied to the rollback:
  "After attach,
  prove both that the held identity received
  the expected mount and that a fresh walk from the checkout finds that mount at the canonical slot"
  ([proposal][proposal],
  "Descriptor mount and unmount").
  The handler asserts the clone's source and root at the
  topmost row of the slot,
  that row's parent equal to the slot parent's mount ID,
  and a fresh walk from the checkout
  finding that mount at the canonical slot (F21,
  F28).
  A fresh walk from the checkout alone does not discriminate,
  because it lands on the topmost mount and that is the clone in every case here;
  the parent clause is the one that
  tells a clone standing on the slot's own parent from one standing on a mount stacked at the slot.
- The rollback needs an unshared parent:
  `do_move_mount` refuses `EINVAL` when the moved mount's parent is shared
  (Linux `v6.8`,
  `fs/namespace.c:3163` to `:3166`;
  `v7.3`,
  `:3789` to `:3790`),
  and the clone's parent is the
  account's mount.
  That mount is private when it was stacked after the bind's propagation change,
  a new mount under
  a private parent,
  and shared when it was stacked between the bind's attach and that change,
  because an attach into
  a shared parent marks the attached tree shared (F6).
  In that scene the clone's own attach propagates as well:
  an attach under a shared mount is copied to every peer of the destination except the destination itself (Linux
  `v6.8`,
  `fs/pnode.c:304` to `:305`),
  and the commit loop slides whatever already stands at that dentry under the
  copy (`fs/namespace.c:2375` to `:2378`).
  The clone therefore has copies in the host namespace beside the one at the
  folder,
  and the receipt and the all-namespace scan see more than one row for it.
  A rollback from a shared parent
  refuses `EINVAL` at the source check before any attach,
  so the move does not happen and the proof never runs;
  the clone stays staged on the account's mount,
  the staged state that the rule for a failed destination open or move
  names,
  with those copies beside it.
  The receipt names the refused step,
  the errno and the mount IDs it read,
  and M1's stacked-before-the-propagation-change arm records the scene.
- Where the destination open or the move fails,
  the clone stays at the folder,
  staged,
  and the receipt names the
  failed step,
  the errno and the mount IDs it read;
  keeping the clone staged is the state the busy-unmount decision
  allows.
- Where the move succeeds and the proof fails,
  the clone is no longer staged:
  it stands at the slot the descriptor
  named,
  under whatever the destination lock found there,
  and,
  where an ancestor was renamed in between,
  at that
  dentry under its new name rather than at the canonical slot.
  The handler reports the observed topmost row with its
  mount ID,
  parent and root instead of claiming a placement,
  unbinds nothing and removes nothing.
  The bind is empty,
  so the folder,
  record and claim wait for the sweep as for an empty bind,
  and the removal refuses because a mount of
  the clone stands where the receipt says.

The move back is the project's answer,
and the accepted rules are applied to it;
what this design adds is the
destination's `RESOLVE_NO_XDEV`,
its slot-identity and mount-row checks,
and the one-attempt proof,
all the writer's
and marked for the project's veto ("Choices this revision marks for the project's veto").

The rollback is a remount of a mount this removal already moved,
and the design reads it as no exception to "No
implicit remount after a failure or restart".
The accepted default records "one exception",
"the checked reattach
of a removal that cancels itself without `--force`",
and the project answered for that text with "Keep,
one exception (Recommended)" ([proposal][proposal],
"Decided defaults";
"Answers of 2026-11-19").
Read as the accepted
"Misplaced attach" rule ([proposal][proposal],
"Project decisions") applied within one invocation,
the rollback is
that rule and not a second exception:
the default's words reach a remount that follows a failed or restarted
invocation,
and this move repairs a placement inside the invocation that made it,
on the check that failed there,
before that invocation ends.
The design therefore keeps the accepted text unchanged,
and the reading is its own:
"Choices this revision marks for the project's veto" puts it there,
where a veto takes the second reading,
under
which the rollback is a second exception and the sentences that record one are amended on acceptance.
It composes with
the standing `unmount` intent because it creates no new managed attach:
the mount that returns to the slot is the
clone's own mount,
which the intent and the all-namespace scan already counted before the move,
so the scan's
exclusion of new managed attaches is unchanged and the removal refuses because that mount is present,
not because a
new attach appeared.

What a successful rollback leaves is the state the first asking's option text described,
quoted from the revision
that question was asked at,
`16e46d6f49`,
which the project answered past with "What?"
before the plain-words
asking:
"the worktree is back at its slot,
so the removal that was blocked is blocked again".
The clone's mount is
at its recorded slot,
proven by the rollback's fresh walk;
the handler's bind is still in the host namespace,
with whatever the account stacked over the folder still covering it;
the folder,
the staged-folder record with the
folder's handle and identity,
the claim and the standing intent are unchanged;
and the only mounts at the folder are
the handler's bind and whatever the account stacked over it.
The receipt is the refusal kind A5 describes,
naming the
step that refused ("staging move" or "post-move check"),
the outcome "misplaced,
rolled back",
the errno where a call
failed,
the clone's mount ID and its slot,
and the ID of the mount that received the move.
The removal refuses and
removes nothing,
because a mount of the clone stands in the host namespace,
so the accepted "Unmounted" definition
fails (A5).
The folder,
record and
claim then wait for the staging sweep M6's first arm defines for an empty bind:
the bind is empty once the clone is
back at its slot,
so a later sweep opens the folder from the record's handle,
verifies the folder's identity and the
bind's row,
and unbinds the bind when the topmost mount at the folder is the recorded bind.
While the account's mount
covers it,
the sweep's pre-call check refuses as it does for any mount it did not make,
and reports both.
The
removal's next attempt starts at the slot,
where the first asking's option text put the block.
The receipt's wording
and the settlement that follows are the writer's,
marked for the project's veto;
the outcome is that text's,
which the plain-words asking did not restate.

The checked reattach of "Busy unmount after a staging move" and the guarded `cancel-worktree-removal` end with the
same staging state and a different receipt.
Plan step 9 builds the reattach and plan step 17 the cancel,
and each
owns its own settlement;
what this design fixes is the state they leave and the receipt the wrapper reads.
Both put
the clone's mount back at its slot under the rollback's proofs,
so the bind is empty;
the reattaching invocation
unbinds that bind where its topmost check finds the recorded bind,
and where it finds anything else the bind waits
for the sweep.
Its receipt names the nonce,
the clone at its slot,
whether the bind is gone from the host namespace,
and the mount IDs it read.
That receipt is the one case in which the wrapper removes a staging folder while the
clone still stands at its slot,
because A5's clear receipt shows the clone absent and a cancelled removal never
reaches that state:
the wrapper removes the folder only where the receipt says the clone is at its slot and the bind
is gone,
after its claim,
identity,
namespace-pair and boot-id checks on the receipt path,
and unlinks the record
beside it.
A record from another boot needs no receipt,
and the wrapper settles it on its own mount-table read ("The
staged-folder record").
Where the bind survives,
the folder,
record and claim stay for the sweep.

### The unmount call from staging

The unmount must not force or lazily detach,
must not act on a path the account can change,
must release
descriptors that would hold the mount busy,
and must end with the mount absent from every namespace (F9,
F13,
and the decided sentences quoted under "Decisions of the accepted design that bound this proposal").
F7 says how:
a `umount2` call whose argument is `/proc/self/fd/<n>`,
with the descriptor taken on the staging folder before the
bind.
The lookup lands on the topmost mount at that folder,
so the first call unmounts the clone and the second
unmounts the bind,
and both calls meet the decided sentence because the string they receive names a descriptor in
`/proc`,
not a path inside the account's tree.
The descriptor keeps a pathname substitution out of the call,
but it
cannot keep a mount the account stacks on the folder out of the stack the kernel selects (F24):
the call removes the
topmost mount whatever it is.
The handler therefore checks the topmost mount's identity before each call and refuses
without calling when that mount is not the recorded clone or the recorded bind,
then checks the transition after each
call,
that the recorded clone is gone and the recorded bind is now topmost,
then that the bind is gone and no mount
is left.
The pre-call check narrows the window and cannot close it:
a mount stacked between the check and the call is
the one the call removes,
and the post-call transition check is what then catches it,
because the mount it finds is
not the one it expected.
A mount stacked on the staged clone after the move is a different scene from the one the
third question answered,
because no clone landed on it:
when the pre-call check sees it,
the refusal leaves the clone
on the bind,
reports the stacked mount,
and unbinds nothing ("The private bind" gives that rule and marks it for the
project's veto).
F7 also means the call needs no name under
any ancestor,
so a rename of an ancestor cannot take the staged mount out of reach.
The reviewed draft tested only a
descriptor opened through the clone,
which F10 says holds the clone and must refuse (F9);
M2 keeps that reading as
the control.

That descriptor lives one handler invocation.
A later sweep has no descriptor of its own and cannot make one by name:
a by-name open crosses the bind or the clone (F28) and the descriptor it returns pins the very mount the sweep would
unmount,
so the call then refuses `EBUSY` (F9,
F10).
The sweep therefore opens the folder from the handle the handler
recorded before the bind (F29).
Recording it costs no capability;
the recovery needs `CAP_DAC_READ_SEARCH` in the
initial user namespace (`fs/fhandle.c:182` to `:186`) and every mount call needs `CAP_SYS_ADMIN` (F8),
so both entry
points,
ZED's child and the boot unit's service,
have to keep both capabilities:
a unit hardening that drops either
one stops every recovery,
and M6 arms exactly that.
The descriptor the handle returns is on the `user-cache` mount,
names the folder whatever its name is now,
and does not cross the bind,
so `umount2("/proc/self/fd/<n>", 0)` then
selects the topmost mount at that dentry exactly as the held descriptor does.
A handler that cannot record the handle
before the bind does not bind:
it refuses,
reports the failed step,
and the clone stays at its slot,
which is a state
the accepted design already blocks a removal on.

What a sweep then finds is not one state but three,
and they need different answers.
A sweep whose process lacks the
capability gets `EPERM` from its first `open_by_handle_at` and unmounts nothing.
A sweep whose handle gives
`ESTALE` while no row in its mount table names the folder path treats the folder as gone,
which is the pair of tests
"The staged-folder record" states and not proof that the inode died,
so there is nothing at that path for it to
unmount:
what may remain is a detached mount that its holders keep alive,
or a live mount under another name.
In the
detached case only those holders ending frees the dataset,
and the live mount keeps it busy until something unmounts
it (F11,
L11).
A copy of the bind in another namespace that a process works inside refuses the unbind with `EBUSY`
(F30),
and the host's bind stays.
In each of the three the sweep unmounts nothing,
removes nothing and reports the
retained state.
What then clears it is the writer's reading,
not the second
question's answer,
which settled the sweep's route and not who clears a refusal:
the administrator,
or a later
removal that binds the folder again.
None of this is measured (L12,
M6).

The accepted design asks for "the interface that unmounts a staged mount from the held descriptor" and for an act
"on the held descriptor and never on a path inside the folder the account can change".
This design reads the held
descriptor as the folder descriptor the handler holds from before the bind,
and,
where no descriptor outlives the
invocation,
the recorded handle as the way a later sweep holds that same folder again:
a handle names the inode and
generation the descriptor named,
and it is not a path.
All three readings are the project's,
because the sentence's
words are:
that `umount2` on a descriptor's `/proc` path acts on the held descriptor,
that the same call is not a path
unmount,
and that a descriptor reopened from the record is the held descriptor too.
All three were put to the project
and accepted without veto ("Proposals the owner settled").

### What the wrapper removes and when

The answer's words are "make the wrapper clean after itself".
The cleanup must not recurse over a mount,
must not
remove a name it cannot prove it made,
must cover an interrupted or failed removal,
and must leave a retained staged
mount tracked and reported (the acceptance item quoted under the decisions).
The wrapper already owns a claim,
owner
and reap pattern for staging containers (F16),
which is the nearest existing owner of this responsibility,
and F16 also says why a staging claim cannot be one of those containers:
the existing reaper deletes its containers
recursively and aborts its whole pass on one that is a mount.
The claim also has a place that no existing pass counts
as pending work,
because a folder inside the journal root would make every forwarded command in that repository run
the recovery pass (F27).
The folder itself is removed by `rmdir` of a name the wrapper can prove:
the component the
claim records,
or the one an identity scan of `~/.cache` finds for the recorded device and inode after a rename (the
handle of F29 survives a rename;
a name does not).
Because the component is the clone's dataset GUID (F33),
the wrapper can match an entry to a clone,
and to that clone's staged-folder record,
without the claim.
Two proofs stay
apart:
the wrapper removes a folder only where its own claim and that claim's recorded identity agree with it,
and `doctor` prints as an orphan every entry that matches no live clone's GUID or no clone's record,
and removes none.
The record is a file beside the folder and is removed by `unlinkat` of that same component and suffix after the
folder's `rmdir`,
so the settlement removes one folder and one file and never a tree.
`doctor` lists `~/.cache` by
descriptor,
keeps folders and records apart by kind and suffix,
prints each entry it cannot match and the state of
each it can,
and only a removal's own sweep settles a folder ("The staged-folder record").

The claim's proof is what defends against a name the wrapper did not make,
and the project's sentence treats the
account as trusted ("Answers of 2026-11-19").
The design keeps the proof anyway,
as one entry of "Hardening the
stated threat model may make unnecessary" rather than as something the sentence removed.

### Ordering against the mount of `~/.cache`

A bind made before `zpcachyos/nosnap/user-cache` mounts lands on the home underlay and is hidden when the dataset
mounts later (F12).
Nothing orders the two today,
and the design's open item says so.
Any way must either refuse to
bind until the recorded mount source is present or be created after that mount exists.
The pin is the dataset's
source (`zpcachyos/nosnap/user-cache`) and the inode of the mount root under it,
which are the fields "Proposals
the owner settled" says every check compares,
and never a mount ID across a boot (L10).

## Ways to meet it

Each way covers the parts named in "The parts that need a design".
Way A is the design,
by the answer "Private bind
per removal (Recommended)" ("Answers of 2026-11-19").
The other ways are kept as ways not taken,
because each one's
cost is a fact the design must not walk back into,
and because a later revision that needs one of them has to carry
that cost openly.
Costs are enumerated work,
not sizes or times;
none is measured.

### Way A: a claimed, depth-one folder per removal, bound and made private for that removal

- The wrapper checks `~/.cache`'s mount against the pin of "Proposals the owner settled" before it creates
  anything,
  so a missing or replaced `user-cache` mount writes no entry on the home underlay (F12),
  then reads the
  clone's dataset GUID,
  creates `<home>/.cache/monochromatic-git-policy-cli-staging-<guid>` once per removal,
  at the
  mode F1 records,
  and claims it in a staging claim of its own kind ("The staging claim") before the folder exists.
  The component is the clone's GUID,
  never the intent's nonce,
  and the handler derives the same one (F15,
  F33).
- The handler opens `~/.cache` by descriptor from the pinned home,
  checks the mount against the pin,
  opens the folder by `openat2` under that descriptor with `O_PATH | O_DIRECTORY` and with `RESOLVE_BENEATH`,
  `RESOLVE_NO_SYMLINKS`,
  `RESOLVE_NO_MAGICLINKS` and `RESOLVE_NO_XDEV`,
  the last refusing `EXDEV` when a mount already
  covers the folder (F17),
  and keeps that descriptor,
  which is on the `user-cache` mount (F10,
  F17,
  F28).
  It then
  checks shape and its own record rather than the claim:
  directory,
  owner,
  mode,
  empty,
  the derived component,
  and the descriptor's mount ID against the `user-cache` row (F21,
  F28,
  "The staging target and who creates it").
  It records the folder's file handle,
  its identity and its own mount-namespace identity and the boot id in the
  staged-folder record (A1,
  F29),
  attaches the bind with the descriptor's path as both source and
  target (`/proc/self/fd/<n>`),
  opens the bind by name under the `~/.cache` descriptor with the accepted hop's flags
  and no `RESOLVE_NO_XDEV` so the lookup crosses into the bind,
  checks that descriptor's `mnt_id` in
  `/proc/self/fdinfo` against the bind's row (F28,
  F21),
  and makes it private with
  `mount_setattr(fd, "", AT_EMPTY_PATH, ...)` (F14),
  then closes that descriptor and moves the clone onto the bind
  by `move_mount` from the clone's own descriptor (F14,
  F5).
  The descriptor lifetimes stay apart (F10):
  the folder
  descriptor,
  opened before the bind and kept until the bind is gone;
  the bind descriptor,
  which exists only for the
  propagation change and is closed before the move;
  and every clone descriptor,
  closed before the clone's unmount.
  Because the move's destination follows whatever is stacked on the folder (F14),
  the post-move check reads the
  topmost mount,
  asserts it is the clone by its dataset source and root,
  and asserts the clone's parent row is the
  bind;
  where the clone's parent is not the bind it is rolled back once to its slot under the destination and proof
  rule of "The private bind",
  and where the account's mount sits on the clone the handler refuses and keeps it
  staged ("The private bind",
  M1).
- The unmount is two `umount2("/proc/self/fd/<n>", 0)` calls,
  clone then bind (F7,
  F8),
  each preceded by a check of
  the topmost mount's ID in the mount table:
  the clone is confirmed by its dataset source and the bind by its root,
  parent and mountpoint,
  which F21 says is the only way to tell a bind from the mount it binds.
  Both run after every
  descriptor on the clone is closed (F10) and after the holder scan is clear.
  A later sweep runs the same two calls
  from the handle of F29,
  in the same order and with the same checks (M6).
- The handler unbinds,
  scans every namespace for the clone's source,
  writes the receipt,
  and the wrapper removes the
  folder by `rmdir` only after that clear receipt on the receipt path,
  after its own mount-namespace identity
  matches the handler's recorded one,
  and after re-checking the folder's identity against the claim the wrapper
  wrote (A5,
  F11);
  the settlement of a record from another boot is the one removal that receipt does not gate,
  and it runs on the wrapper's own mount-table read and `rmdir`'s `EBUSY` (A5,
  "The staged-folder record").
  The unbind
  unmounts the copies in peer and slave namespaces too;
  a copy a process works inside refuses the whole unbind with
  `EBUSY`,
  and the handler then reports the copy,
  its namespace and the processes holding it instead of claiming the
  bind is gone (F22,
  F30).
  A copy that carries a mount under it is left mounted by a successful unbind,
  so the receipt says the bind is gone from the host namespace,
  which is what it can prove (F30,
  L11,
  M4).
- The folder's only ancestor inside `~/.cache` is the mount root of the dataset,
  which the account cannot rename in
  the host namespace (F11),
  so no ordinary ancestor can carry the bind away.

Pros:
no privileged write of content into the account's tree,
since the handler writes one record file,
the departure
"The staged-folder record" quotes,
and creates no directory of root's there;
the creator of the folder is also the
cleaner;
one claim per removal;
the bind lives one removal,
so concurrent removals use their own folders and their
own binds and need no lock;
the unmount and unbind act on a descriptor's own path and never on a name inside the
account's tree (F7);
the depth-one folder removes the renamable ancestor the reviewed draft carried,
and the recorded
handle survives a rename of the folder from a foreign namespace (F29),
so only a recovery the handle cannot serve is
left to the administrator;
the retained staged state the busy decision allows is a folder whose name and record this
design can prove and report.

Cons:
the account can remove the empty folder before the first bind and replace it,
and the first bind has no
identity to compare,
so the replacement is bound and recorded as it stands while the wrapper then refuses to remove
it (M1's replacement arm);
the bind is copied into peer and slave namespaces of `~/.cache` at attach time (F22,
M3),
and a successful unbind takes those idle copies with it while a copy a process works inside refuses the unbind (F30,
M4);
the by-name open of the bind is the one lookup that runs after a mount covers the folder,
and its mount ID
check is what keeps it honest (F28);
a recovery needs the handle,
which the wrapper cannot record on the handler's
behalf,
so a lost handle is a retained mount (L12);
a wrapper crash between claim and folder removal leaves a folder
and a stale claim the staging sweep must settle;
a third-party recursive delete of `~/.cache` reaches a staged clone
(F26,
L9).

Build cost:
one wrapper module for the staging claim,
folder creation,
identity check,
`rmdir`,
the orphan scan and
notices;
one handler step for the handle record,
bind,
propagation change,
move,
two unmounts,
unbind and the
receipt,
with its state fields;
a new deadline owned by step 9 and sized by step 22 (F20);
`doctor` text for a
retained staged mount,
an orphaned folder,
an unprovable claim,
a handle that no longer resolves,
and a detached
mount that still holds the dataset.

Test cost:
device-free tests for the staging claim kind,
the folder grammar,
`rmdir`-only removal,
each refusal's text,
the identity mismatches and the namespace identity check;
the VM arms M1,
M2,
M3,
M4's positive,
host-namespace,
foreign-namespace,
renamed and copied arms,
M5,
every arm of M6,
and M7's two-folder arm.

### Way B: a root-made target per removal, bound for that removal

- Root creates `<home>/.cache/monochromatic-git-policy-cli-staging-<guid>` mode `0700` owned by root,
  says so in the
  staged-folder record,
  binds it,
  makes it private,
  moves the clone onto it,
  unmounts,
  unbinds,
  and the wrapper
  removes the target after the clear receipt.
  Root draws the name here,
  which is the one way the handler does not have to derive it (F33,
  A1).
- The wrapper creates no folder;
  it records the removal and waits for receipts.

Pros:
the account cannot plant content in the target,
and the identity it is checked against comes from root's own
record rather than from the wrapper's claim,
though that record is itself account-writable now ("The staged-folder
record");
the account's rename of the target's name is refused by the descriptor identity check before the move,
as in Way A.

Cons:
root writes a directory into the account's tree,
which the writer's reading of the proposal's slot rule
avoids;
root owns an object under an account-owned parent,
which the account can still remove or rename from a
foreign namespace (F11),
so the protection buys less than it appears to;
the wrapper must report a state it cannot
create,
and `doctor` must explain a root-owned entry in the account's cache;
the wrapper's cleanup of a root-made
object needs an ownership rule the design does not have.

Build cost:
Way A's handler work plus target creation,
ownership and removal,
a root-state record per target,
a refusal path for an account-removed parent,
and the wrapper's side reduced to waiting,
reporting and `rmdir`.

Test cost:
Way A's arms plus M8,
and the same device-free tests for the wrapper's reduced side.

### Way C: one boot-made target, bound private once per boot, with a folder per removal inside it

- The boot unit creates `<home>/.cache/monochromatic-git-policy-cli-staging`,
  binds it,
  makes it private (the bind's
  own descriptor,
  taken and checked as in Way A,
  is what carries the change:
  F14,
  F28),
  records its identity,
  and keeps it until the stop pass.
  Each removal creates its folder inside the bind,
  named from the clone's GUID as
  everywhere else (F33),
  and moves its clone there.
- Each removal's unmount is one call,
  on the clone only:
  after that the folder is a plain directory inside the bind,
  not the root of a mount,
  so a second `umount2` through a folder descriptor would fail `path_mounted` (F8).
  The bind is removed by the stop pass,
  which needs its own anchor:
  either a descriptor the boot unit kept alive or a
  path unmount under `~/.cache`,
  which the decided sentence forbids.
  No answer covers a boot-made bind whose anchor
  is gone,
  because the recorded handle names a staged folder and not that bind.

Pros:
the bind exists before any removal,
so a removal never waits for a mount transition;
the boot unit's start
reconcile gains one setup step instead of an on-demand step;
the folders inside one private bind do not interact,
so no global claim and no serialisation of unmounts is needed (this corrects the reviewed draft,
which read the shared
target as forcing one).

Cons:
a mount in the host namespace for the whole boot;
every removal's folder sits inside it,
so an account
`rmdir` from a foreign namespace detaches the bind and every staged mount with it (F11);
the stop pass must unmount
a staged clone before the bind,
and must never force it;
the stop pass also needs an anchor for the bind itself,
which a boot-once process does not keep,
and the recorded-handle route is the design's answer only for the folder it
was recorded for;
the boot unit must order the bind after the `user-cache` mount,
which
nothing does today (F12);
the bind's copies in peer and slave namespaces live and go with it,
with the same busy rule
as Way A's (F22,
F30);
the bind's removal falls to the boot unit rather than to the wrapper,
so the owner's "make
the wrapper clean after itself" does not cover it.

Build cost:
Way B's creation work moved to the boot unit,
plus stale-bind recovery and reporting,
plus boot ordering
in the boot unit and its `doctor` text,
plus the stop pass's extra step.

Test cost:
Way A's arms plus M4's renamed-folder arm,
M5's delayed mount and M7's Way C arm.

### Way D: make `~/.cache` private, and stage in a plain folder with no bind

- The boot unit makes `~/.cache` private (`mount --make-private` or `mount_setattr` on the dataset's mount;
  a descriptor opened on `~/.cache` is that mount's root,
  so the descriptor call works on it,
  F14),
  records the mount's
  source and identity,
  and each removal creates a plain folder inside it.
- Nothing is bound:
  the clone is moved onto a folder under a private parent,
  so the attach propagates nowhere (F6),
  and the unmount is one `umount2("/proc/self/fd/<n>", 0)` on the folder descriptor.

Pros:
no bind at all,
so no copy in a peer or slave namespace (F22) and no second mount to track;
the unmount and
the move both act on the descriptor F7 provides;
a propagation event never carries the staged clone into another
namespace,
though a namespace created while it is staged still receives a copy (F22,
M6);
a retained staged mount has
no bind to unbind and no copy that can refuse that unbind (F30).

Cons:
it changes the propagation of an existing mount,
which the proposal leaves outside itself ("Hardening those
existing mount targets is outside this proposal"),
so the owner must accept it;
the same change stops late mounts
under `~/.cache` from reaching already-confined readers,
which is the cost the proposal recorded for the checkout's
private propagation,
though the proposal names no consumer of that delivery under `~/.cache`;
the boot unit must
re-apply it after a replacement mount,
which the proposal lists as an open item,
and a replacement mount in the
middle of a boot arrives with the propagation its attach gives it,
which for this mount is shared again (F1,
F6).
`zfs mount -a` is not that trigger:
against an already-mounted dataset it returns success without mounting
anything (`cmd/zfs/zfs_main.c:7380` to `:7388`),
so only an unmount and a fresh mount,
or a reboot,
replaces the mount.

Build cost:
a boot-unit step,
a recorded source and identity check,
the same claim and folder management as Way A
without the bind,
and re-application reporting.

Test cost:
M1,
M2,
M3's propagation arms on `~/.cache` itself,
M5,
every arm of M6,
and M7,
plus M3's
late-mount arm,
which is the control that an already-confined reader loses a late mount under `~/.cache` once it is
private.

### Way E: a root-owned empty source bound onto an account-made folder

- Root owns an empty directory under `/var/lib/monochromatic-git-policy-cli/`,
  binds it onto the account-made
  folder,
  makes the bind private,
  and moves the clone onto the bind.
- The unmount and unbind are Way A's;
  the source directory stays root's for the boot.

Pros:
the mount's source is root's,
so the folder's content side is not account-controlled,
and the account cannot
plant a file that a later reattach would restore.

Cons:
the target holds no content at all (A6),
so the protection covers nothing this design stores;
the mountpoint is
still account-made,
so the account can remove or rename it from a foreign namespace (F11) and the exposure is
unchanged;
root's empty directory is a root-owned place outside the account's tree,
which is the shape the project
vetoed when it refused the root-owned `0700` bind at `/run/git-worktree-clone-mount-staging`;
it adds a second root
object and its lifecycle for no measured gain.

Build cost:
Way A's work plus a root-owned source directory,
its boot-long lifecycle,
and a check that the source is
still root's empty directory.

Test cost:
Way A's arms plus M8's replacement arms against the source rather than the target.

### Way F: one claimed staging root two levels deep, with a folder per removal

- This was the reviewed draft's leading way:
  the wrapper creates
  `<home>/.cache/monochromatic-git-policy-cli/stage` once and each removal's folder under it.

Pros:
one recognizable staging root for `doctor` to print,
and one identity to check instead of one per removal.

Cons:
the root's parent `monochromatic-git-policy-cli` is an ordinary directory the account can rename in the host
namespace,
which carries the bind and the staged clone to a new path and makes the recorded path fail;
a durable
record of the root's identity then refuses every unmount until an administrator re-records it after a legitimate
recreation of `~/.cache`;
it buys nothing Way A does not have.

Build cost:
Way A's work plus a durable root identity record and its adoption rule.

Test cost:
Way A's arms plus M4's renamed-folder arm.

### Refused ways

The namespace teardown is refused,
not ranked.
It would have the handler create a child in a private mount namespace,
move the clone into it,
and let the child exit,
so no mount ever lands in the account's tree.
F25 refuses it at
`v6.8`:
`do_move_mount` requires the moved mount to be the caller's own,
so a child that unshares receives copies and
the host's clone stays where it is.
The reviewed draft offered it as an option and called it unmeasured;
it is worse
than unmeasured,
it cannot be built,
and M9 records the refusal.

Ways B,
C,
D,
E and F are not refused by any decision:
each is a design a writer could build,
and none of them is
the design,
which the answer of 2026-11-19 fixed as A.
They are recorded with the cost that kept each out:
C moves
the bind's removal to the boot unit and to an anchor no long-lived process keeps,
E protects a folder that holds no
content and repeats a shape the project vetoed,
and F buys one printed path with a renamable ancestor and an adoption
rule.
The first question's other two options were D and B,
and what each leaves untaken is one sentence under
"Questions the owner answered".

## Ranking

The answer of 2026-11-19 makes A the design;
this ranking is what its costs decide,
and it is kept so that a later
reader can see why the others were not taken.
Order:
A > D > B > C > E > F.

- A > D,
  because A changes no existing mount,
  while D removes the bind and every copy it creates (F22) and pays by
  changing `~/.cache`'s propagation,
  which the proposal leaves outside itself,
  and by cutting late-mount delivery
  under `~/.cache` to confined readers.
  A's price is the recovery anchor and the copied bind's unbind rule:
  a sweep
  without the capability cannot clear a retained bind,
  and a copy a process works inside refuses the unbind (F29,
  F30),
  while D has no bind to recover and no copy to be busy.
- D > B,
  because D has no root-made directory in the account's tree and no root-owned object under an
  account-owned parent,
  and B's content protection covers a folder that holds no content (A6).
  The record write
  that every way now shares ("The staged-folder record") does not separate them.
- B > C,
  because B's object and bind live one removal,
  while C keeps a host-namespace bind for a whole boot,
  puts every staged mount inside it,
  and moves a mount transition into boot reconcile where nothing orders it after the
  `user-cache` mount (F12).
- C > E,
  because C's target is account-made and needs no root-owned source,
  while E adds a root-owned directory and
  its lifecycle to protect content the folder never holds,
  and repeats the shape the project vetoed at `/run`.
- E > F,
  because E at least changes what the mount's source is,
  while F adds a renamable ancestor,
  a durable root
  identity and an adoption rule in exchange for a single printed path.

## Owed measurements in a throwaway VM

Each runs in a disposable guest on a file-backed fixture pool,
as the [measurement record][measurements] fixture
does,
with the built wrapper and the built handler,
as account and as root,
never against this host's pool and never
with its `/dev/zfs`.
The fixture's own datasets are named,
never this host's:
the arms create
`<fixture pool>/home/cache` as the guest's `user-cache` shape and mount it at the guest home's `.cache`,
and the pin
the handler checks is configured to that dataset.
A run records `uname --kernel-release`,
`zfs version` and
`/sys/module/zfs/version` first,
and keeps its commands and output.
Every arm names an assertion that can fail and a
control,
because a null result is worth nothing without one.
Mounts are matched by source (the guest's dataset name)
and by the guest's own mount namespaces (each distinct `/proc/<pid>/ns/mnt`),
never by mount ID across namespaces
(F21).

### M1. The staged move and the descriptor-armed unmount

Set up a clone at a slot,
a private bind on a depth-one staging folder,
and the move.
Arms:

- Positive:
  no holder.
  Unmount the clone by `umount2("/proc/self/fd/<folder descriptor>", 0)`;
  assert the call
  returns success,
  no row in the host namespace whose source is the clone's dataset,
  an empty folder,
  and the
  clone's `zfs destroy` then succeeding.
  Control:
  a destroy attempt before the unmount refuses `dataset is busy`
  (F13),
  which proves the refusal is observable in this fixture.
- Busy:
  a cwd holder inside the staged clone.
  Assert `EBUSY`,
  the clone's source row still in the host namespace,
  and the destroy refusing.
  Control:
  the same arm after the holder exits reaches success.
- Replaced before the open:
  the account removes the folder and makes a new one of the same name before the handler
  opens it.
  Assert the first bind cannot tell the difference,
  so the bind proceeds on the substituted folder and the
  record carries its identity,
  and then that the wrapper's removal refuses on the claim's identity mismatch and
  reports it (F17,
  F29).
  Control:
  the undisturbed folder in the same run,
  whose removal proceeds.
- Replaced between the open and the bind:
  the account removes the folder after the handler holds the descriptor and
  makes a new one.
  A removed dentry cannot become a mountpoint:
  `vfs_rmdir` marks the inode dead and calls
  `dont_mount` (`fs/namei.c:4213` to `:4216`),
  and `d_set_mounted` refuses an unlinked dentry with `ENOENT`
  (`fs/dcache.c:1369` to `:1394`).
  So assert the bind is refused,
  the replacement name holds no mount,
  and the state is reported;
  record the errno.
  Control:
  M1's positive arm in the same run,
  where the undisturbed folder
  carries the bind and the clone,
  so the refusal in that arm is the removal's and not the fixture's.
- Stacked before the move:
  the account stacks a FUSE mount on the folder with `fusermount3` after the bind and its
  propagation change and before the move.
  Assert the move succeeds and its destination is the account's mount,
  so the
  topmost mount is the clone and the clone's parent row is the account's mount and not the bind,
  then that the handler
  rolls the clone's own mount back to its slot by its descriptor and the slot descriptor it opened (F14,
  F24).
  Assert the clone's source row is at its slot again,
  the account's mount still covers the folder,
  the bind's row is
  still present with the folder path as its mountpoint,
  the staged-folder record still names the folder and its
  handle still resolves,
  and the receipt carries the outcome "misplaced,
  rolled back" with the slot path and both
  mount IDs;
  assert the removal refuses and removes nothing.
  Control:
  M1's positive arm in the same run,
  where the
  topmost mount is the clone and its parent is the bind,
  and the check passes.
  No kernel call closes this window;
  the arm records what it costs.
- Stacked between the bind and its propagation change:
  the account stacks a FUSE mount on the folder with
  `fusermount3` after the handler has opened the bind by name and checked its `fdinfo` mount ID,
  and before it makes
  the bind private with `mount_setattr`,
  so that mount is attached into a shared parent and is shared itself (F6).
  The stack has to land after that lookup,
  because the lookup itself follows mounts (F28) and an earlier stack would
  change what it finds.
  Assert the move succeeds,
  the clone is topmost at the folder with the account's mount as its
  parent row,
  and the rollback's `move_mount` refuses `EINVAL` at the source check,
  because
  the clone's parent is shared (`fs/namespace.c:3163` to `:3166`);
  assert the clone stays staged on the account's
  mount,
  the receipt names the refused step and the errno,
  and the host's rows by source name the clone more than
  once,
  because the attach propagated into the peer group of the account's mount (`fs/pnode.c:304` to `:305`).
  Record the bind's parent row as it reads after the move,
  since an attach that propagates slides the mount already
  at that dentry under the copy (`fs/namespace.c:2375` to `:2378`),
  and assert the bind's row is still present by its
  mountpoint and
  root.
  Then assert a reader namespace holding a peer or a slave copy of `user-cache` shows both the account's mount
  and the clone (F22,
  F31),
  and nothing is unbound.
  Control:
  M1's stacked-before-the-move arm in the same run,
  whose account's mount is private and whose rollback proceeds.
- Stacked on the clone before the read:
  the account stacks a FUSE mount on the staged clone itself with
  `fusermount3` after the move and before the post-move check.
  Assert the topmost mount at the folder is the
  account's mount and the clone's parent row is still the bind,
  so the handler refuses and rolls nothing back:
  the
  clone's source row is still at the folder,
  the account's mount is still on the clone,
  the bind's row is unchanged,
  the receipt names the stacked mount and the clone,
  nothing is unbound,
  and the removal refuses.
  Control:
  M1's
  stacked-before-the-move arm in the same run,
  where the clone's parent is the account's mount and the rollback runs,
  so a handler that treats the two scenes alike fails one of the two arms.
- Stacked over the folder and on the clone:
  the account stacks a FUSE mount on the folder before the move,
  so the
  clone lands on it,
  and a second FUSE mount on the clone before the post-move check.
  Assert the topmost mount at the
  folder is the second mount,
  the clone's parent row is the account's folder mount and not the bind,
  the handler
  refuses and rolls nothing back,
  the clone's source row is still under the folder,
  both account mounts are still
  present,
  and nothing is unbound.
  Control:
  the stacked-before-the-move arm in the same run,
  where the clone's parent
  is not the bind and nothing is mounted on the clone,
  so the rollback runs:
  a handler that rolls back on the parent
  test alone carries the second mount to the slot and fails this arm.
- Stacked at the slot after the open:
  the same stacking before the move,
  and a FUSE mount stacked on the clone's slot
  after the handler opened the slot descriptor and before the move.
  Assert the move succeeds,
  the destination lock
  lands the clone on the account's mount,
  the topmost row at the slot is the clone and its parent row is the
  account's mount,
  the proof fails on the parent clause while the fresh-walk clause passes,
  the receipt reports the
  observed row and its IDs instead of a placement,
  the bind's row is still at the folder,
  and the removal refuses.
  Control:
  the stacked-before-the-move arm,
  whose slot stands uncovered when the descriptor is opened and whose proof
  passes.
- Stacked at the slot before the rollback:
  the same stacking on the folder,
  and a FUSE mount stacked on the clone's
  slot before the rollback opens it.
  Assert the slot open with `RESOLVE_NO_XDEV` refuses `EXDEV` (F28,
  F17),
  so the
  handler rolls nothing back,
  the clone stays staged on the account's mount,
  the receipt names the refused open,
  and nothing is unbound.
  Control:
  M1's stacked-before-the-move arm,
  whose slot stands uncovered and whose rollback
  proceeds.
- Stacked before the move,
  rollback refused:
  the same stacking,
  and the slot's directory removed from a foreign
  namespace before the rollback,
  so the slot open refuses `ENOENT`.
  Assert the clone stays staged,
  the receipt carries
  the misplaced state,
  `doctor` prints it,
  nothing is unbound,
  and the clone's source row is not at its slot.
  Control:
  M1's stacking arm in the same run,
  where the slot stands and the rollback succeeds.
- The bind's descriptor:
  after the bind and before the propagation change,
  open the folder by name under the
  `~/.cache` descriptor with `O_PATH | O_DIRECTORY` and with `RESOLVE_BENEATH`,
  `RESOLVE_NO_SYMLINKS` and
  `RESOLVE_NO_MAGICLINKS`,
  and no `RESOLVE_NO_XDEV`;
  assert `/proc/self/fdinfo/<n>` prints the mount ID of the bind's
  row (F28,
  F21),
  then assert `mount_setattr(fd, "", AT_EMPTY_PATH, ...)` succeeds and the row loses its `shared:`
  tag (F14,
  F23).
  Control:
  the same two calls on the folder descriptor taken before the bind,
  where the `fdinfo`
  mount ID is `user-cache`'s and `do_mount_setattr` refuses `EINVAL` (F14),
  and no row changes;
  and an
  `open_tree` on the folder descriptor with `""` and `AT_EMPTY_PATH`,
  which must also report `user-cache`'s mount ID,
  so a reader that prints the bind's ID for both has not read what it claims (F14,
  F28).
- Account attempts on the folder's names:
  the account renames and `rmdir`s the folder and `~/.cache` from the host
  namespace while the bind stands;
  assert `EBUSY` for each.
  Control:
  M4's foreign-namespace arm,
  which must succeed,
  so the refusals here are the namespace's and not the kernel's everywhere.
- Two folders:
  two clones staged in two folders;
  assert both source rows are present before either unmount,
  that
  unmounting one leaves the other's source row in the host namespace,
  and that unmounting the second then succeeds.
  Control:
  the two-row scan before the unmounts,
  which proves the scan finds mounts when they exist.

### M2. The unmount argument: covered folder, clone root, and a name under the descriptor

- Covered folder:
  M1's positive arm,
  then a second `umount2("/proc/self/fd/<folder descriptor>", 0)` for the bind.
  Assert success for both calls,
  no row in the host namespace whose mountpoint is the folder path,
  and the clone's
  dataset gone from `zfs list`.
  Control:
  M2's clone-root arm.
- Clone root:
  after the move,
  open `O_PATH` on the folder through the clone and unmount by that descriptor.
  Assert `EBUSY` and the clone's source row still present (F10).
  Control:
  the covered-folder arm in the same run.
- Name under the descriptor:
  unmount the path `/proc/self/fd/<cache descriptor>/<folder name>`,
  built from a
  descriptor on `~/.cache` and the folder's name.
  Assert success and no row for the clone's dataset.
  This records
  that the reviewed draft's route works at the kernel level,
  and that the design does not use it because it names a
  component inside the account's tree (F7,
  and the plan's forbidden line).
  Control:
  the covered-folder arm,
  which must reach the same outcome without that name.
- Substituted top mount,
  seen by the check:
  the account stacks a FUSE mount on the staged folder with `fusermount3`
  after the handler's identity check and before its first pre-call check.
  Assert the pre-call check refuses without
  calling,
  so the FUSE mount is still there,
  the recorded clone is still under it,
  no `umount2` ran,
  and the handler
  reports and unbinds nothing.
  Control:
  the covered-folder arm in the same run,
  where the topmost mount before the
  call is the recorded clone and the call proceeds.
- Substituted top mount between the check and the call:
  the account stacks the FUSE mount after the second call's
  pre-call check and before its `umount2`.
  Assert the call removes the FUSE mount,
  that the post-call transition check
  finds the bind where it expected no mount,
  and that the handler therefore refuses,
  reports and unbinds nothing,
  so the bind stays.
  Control:
  the covered-folder arm in the same run,
  where the second call finds the bind gone.
  This
  arm records what the race costs:
  a mount the account made can be the one the call removes,
  and no kernel call closes
  that window (F24).

### M3. The private bind is required, and what it copies

- Positive:
  bind the folder,
  make it private,
  move the clone,
  and assert the folder's row in the host
  `/proc/self/mountinfo` carries no `shared:`,
  `master:` or `unbindable` tag (F23),
  and that a reader namespace
  started before the move has no row whose source is the clone's dataset at any path.
  The reader must hold a peer or
  a slave copy of the `user-cache` mount,
  so the arm asserts its `user-cache` row carries `shared:` or `master:`
  before the bind:
  a namespace copies peer groups as they are and turns them into slaves only when it belongs to
  another user namespace (F31),
  and a session that already made its own tree private gives a private copy,
  which
  would receive nothing whatever the arm did.
  Control:
  that same reader namespace shows a row whose mountpoint is the
  folder path,
  with the bind's root field and the dataset's source (F21),
  after the bind and before the unbind,
  which proves its scan can see the folder's mounts (F22);
  a second control is the same reader made private before the
  bind,
  which must hold no such row.
- Negative:
  the same move into a plain folder under the shared `~/.cache` without a private bind.
  Assert a peer
  namespace that holds a copy of the `user-cache` mount shows a row for the clone's dataset at the folder path,
  and that its row carries `shared:` (F6).
  Control:
  the positive arm's reader,
  which must show none.
- Checkout shared:
  the same positive arm with the checkout shared.
  Assert the move refuses `EINVAL` (F5).
  Control:
  the positive arm's checkout,
  private,
  which must move.
- Late mount lost:
  with `~/.cache` made private before the reader namespace is created,
  mount a new file system under
  `~/.cache` after the reader exists.
  Assert the reader holds no row for that mount (F6,
  F31).
  Control:
  the same
  mount under a shared `~/.cache` in the same run,
  which the reader must see.
  This is Way D's cost,
  and it is the arm
  that shows the delivery a private `~/.cache` gives up.

### M4. Removing the bind, and what the account can still do from where

- Positive:
  unbind by the covered-folder descriptor after M1's unmount.
  Assert success,
  no row in the host namespace
  whose mountpoint is the folder path,
  the wrapper's `rmdir` succeeds,
  and the folder is gone.
  Control:
  an `rmdir` before the unbind gives `EBUSY`.
- Host-namespace account arm:
  while the bind stands,
  the account runs `rmdir` on the folder and on `~/.cache` in the
  host namespace;
  assert `EBUSY` each time and the host rows unchanged.
  Control:
  M4's foreign-namespace arm,
  which must succeed.
- Copied bind,
  idle:
  a reader namespace holding a peer or a slave copy of the `user-cache` mount (F31),
  opened
  before the bind.
  Assert the reader holds the bind's copy at the folder path,
  then that the host's unbind succeeds
  and the reader's copy is gone in the same scan (F22).
  Control:
  the same reader before the unbind,
  whose copy is
  the assertion,
  so a scan that never found the copy could not claim it went.
- Copied bind,
  held:
  the same reader with a process whose working directory is the folder inside its own copy.
  Assert the host's unbind refuses `EBUSY`,
  the host's bind row stays,
  and the receipt and `doctor` name the copy,
  its mount namespace and the holding process (F30,
  A5).
  Control:
  the idle arm in the same run,
  which succeeds,
  so the refusal is the copy's and not the fixture's.
- Copied bind,
  mounted under:
  the reader from the idle arm mounts a file system on a folder inside its own copy,
  so
  the copy has a mount under it.
  Assert the host's unbind succeeds,
  the host's bind row is gone,
  and the reader's copy
  is still mounted at the folder path with the mount under it (F30).
  Then assert the next `rmdir` of the folder from
  a namespace that holds no mount at it detaches both (F11,
  L11).
  Control:
  the idle arm in the same run,
  where the copy goes with the unbind.
- Foreign-namespace account arm:
  an account process in a private mount namespace created before the bind runs
  `rmdir` on the folder while a cwd holder sits inside the staged clone.
  Assert success,
  the host namespace loses
  the bind and the clone (F11),
  the holder's reference keeps the dataset busy under a detached mount,
  so a
  `zfs destroy` refuses `dataset is busy` (L11),
  and `doctor` names it.
  Control:
  the same arm with no holder,
  where
  the detach leaves no row for the bind in any namespace the scan reads (the assertion),
  and the destroy's output is
  recorded rather than predicted,
  because a dataset whose last reference went may either destroy or refuse;
  the host-namespace arm in the same run refuses with `EBUSY`.
- Renamed folder arm:
  from a foreign namespace,
  rename the folder while the bind stands.
  Assert the recorded bind's
  mount ID is still in the host namespace,
  printed at a different mountpoint than the recorded folder path,
  and that
  the staged clone is still on it:
  a rename moves the source dentry and its mounts,
  and only an overwritten target is
  detached (F11,
  F23).
  Control:
  the `rmdir` arm detaches,
  so a scan that finds the bind after a rename can also
  distinguish a detach.

### M5. Ordering against the guest's `user-cache` dataset

- Negative:
  mount the fixture home without `<fixture pool>/home/cache`,
  or delay that dataset's mount,
  then run the
  wrapper's claim and creation step and the handler's staging step.
  Assert both refuse,
  no row for the bind appears,
  no entry is created on the home underlay
  (the underlay's listing is unchanged and `findmnt --target <guest home>/.cache` names the fixture home),
  and `doctor` names the pin's dataset.
  Control:
  the positive arm in the same run.
- Positive:
  with `<fixture pool>/home/cache` mounted,
  assert the folder's row has the cache dataset's
  `sb_dev_major:minor` and the same source as the dataset's own row,
  and that its root field and mountpoint make it
  the bind rather than the dataset's own mount,
  which F21 says a source comparison alone cannot do.
  Assert the pin's
  recorded source matches,
  and that the inode of the guest's `.cache` mount root equals the pin's recorded one,
  which
  is the second field every check compares ("Proposals the owner settled").
  Control:
  the negative arm,
  whose refusal must not be reachable here.
- Mismatched pin inode:
  with the dataset mounted as the positive arm has it,
  rewrite the pin's recorded inode to a
  different value and leave its source as it was,
  then run the wrapper's creation step and the handler's staging
  step.
  Assert both refuse,
  no row for the bind appears,
  no entry is created on the home underlay,
  and `doctor`
  names the pin's dataset.
  Control:
  the positive arm in the same run,
  whose source is the same and whose inode
  matches,
  so a check that reads the source alone passes both runs and fails this arm.
- Boot order:
  assert the ordinary boot order reaches the positive arm on the first attempt.
  Control:
  the negative arm's delayed mount,
  which must be the only way to the refusal.

### M6. Interruption, namespace identity, and the cleanup pass

- Kill between the bind and the move.
  Assert the bind's row is present,
  the clone's source row is still at its slot,
  the staging claim is present,
  the staged-folder record carries the folder's handle,
  its identity,
  the handler's
  namespace pair and the boot id,
  and no later pass removes the folder or the claim.
  Then assert the next `unmount`
  intent's sweep opens the folder from that handle (F29),
  unmounts the empty bind,
  and leaves the clone at its slot,
  so the removal starts over at the slot and may refuse there again,
  which is the accepted busy refusal.
  Control:
  M1's positive arm in the same run,
  where an undisturbed handler moves the clone.
- Kill after the move,
  before the unmount.
  Assert the staged clone's source row is present,
  the staging claim is
  present,
  the staged-folder record carries the folder's handle,
  its identity,
  the handler's namespace pair and the
  boot id,
  no later pass removes the folder or the claim,
  and no reattach happens (the no-implicit-remount default).
  Then assert the next `unmount` intent's sweep opens the folder from that handle (F29),
  checks the descriptor's
  `fdinfo` mount ID against `user-cache`'s row and the folder's identity against the record,
  completes the unmount
  and the unbind,
  and only then allows the folder's removal.
  Control:
  an undisturbed removal reaches M1's positive
  arm.
- The handle against the by-name route:
  the same kill,
  then two sweeps from fresh processes,
  the by-name sweep first,
  because the handle sweep removes what the by-name sweep would test.
  Assert the by-name sweep unmounts nothing and
  records `EBUSY` from its first call,
  with its descriptor's `fdinfo` mount ID equal to the clone's row (F10,
  F28),
  and then that the handle sweep unmounts the clone and then the bind.
  Control:
  the handle sweep's success in the same
  run,
  so the arm shows the handle route does what the name route cannot.
- No capability:
  run the sweep of the kill-after-the-move state from a unit that drops `CAP_DAC_READ_SEARCH`,
  with the `mount_fd` opened as "The staged-folder record" says,
  `O_RDONLY | O_DIRECTORY`.
  Assert the first
  `open_by_handle_at` refuses `EPERM` (`fs/fhandle.c:182` to `:186`),
  nothing is unmounted,
  nothing is removed,
  the retained state is reported,
  and `doctor` prints it.
  Control:
  the same state swept by a unit that keeps both
  capabilities in the same run,
  which unmounts and reports as the kill-after-the-move arm says.
  At `v6.8` the
  capability test runs before the descriptor is taken (`fs/fhandle.c:170` to `:182`),
  so this arm refuses `EPERM`
  with either descriptor kind and cannot catch an `O_PATH` `mount_fd`;
  a second control keeps both capabilities and
  asserts that the `O_PATH` `mount_fd` gives `EBADF` while the `O_RDONLY` one opens the folder,
  which is the arm that
  proves the descriptor kind.
  The host's own kernel takes the two tests the other way round:
  at `v7.3` the descriptor
  is taken first (`fs/fhandle.c:384`) and the capability test follows it (`:389` to `:392`),
  so on that kernel this
  arm refuses `EBADF` with an `O_PATH` `mount_fd` and `EPERM` with the `O_RDONLY` one,
  and the arm records which
  kernel it ran and which errno it saw.
  Then run a binding invocation for the same clone from the same hardened
  unit,
  in the state a handler killed between the record's write and its first bind leaves:
  the record of this boot
  stands,
  no bind stands,
  and the clone is at its slot.
  Assert its first `open_by_handle_at` refuses
  `EPERM` on either tag,
  because the `mount_fd` is `O_RDONLY` and the capability test refuses it,
  that the handler
  voids nothing on that failure,
  because a failure other than `ESTALE` refuses rather than voiding,
  and that it
  therefore refuses before its bind,
  names the failed step,
  and leaves the clone at its slot with nothing bound.
  Control:
  the same state and the same removal from a unit that keeps both capabilities,
  whose handle resolves,
  so it voids nothing,
  rewrites the record and binds.
- A folder substituted from a foreign namespace:
  an account process in a private mount namespace created before the
  bind removes the folder and makes a new one of the same name,
  then the sweep runs.
  Assert `open_by_handle_at`
  refuses `ESTALE` (F29),
  that no namespace holds a row for the bind or the clone because the removal detached every
  mount at that dentry (F11),
  that a holder left inside the staged clone keeps `zfs destroy` refusing
  `dataset is busy` (F13,
  L11),
  that the sweep unmounts nothing and removes nothing,
  and that the claim and `doctor`
  name the state.
  Control:
  the undisturbed handle resolves in the same run,
  where the bind and the clone still have
  rows.
- Kill after the unmount,
  before the folder removal.
  Assert the next pass removes the folder only after a clear
  receipt for the last scan and after its mount-namespace identity and boot id match the handler's recorded ones,
  then unlinks the record beside it,
  and prints a notice.
  This is the receipt path;
  a record from another boot is
  settled without one,
  as the other-boot arm states.
  Control:
  the same pass with the receipt withheld keeps the
  folder and the record and reports both.
- The record's place and atomic write:
  assert the record is at
  `<home>/.cache/monochromatic-git-policy-cli-staging-<guid>.json`,
  on the `user-cache` mount and not the home
  underlay,
  mode `0644`,
  and that it appears in one rename.
  Kill the handler between the temporary write and the
  rename,
  then assert the recorded name is absent or holds the previous whole record,
  the temporary name is the only
  stray,
  the sweep reports the folder as unrecorded and unmounts nothing,
  and the next removal rewrites the record.
  Control:
  the undisturbed handler writes it once,
  which the sweep reads.
- A record from another boot,
  swept first:
  write a record carrying a boot id the machine does not hold now,
  and run the sweep.
  Assert it voids the handle and the namespace pair on the boot id alone,
  unmounts nothing,
  rewrites nothing because a sweep is a non-binding pass,
  leaves the folder and the record standing for the wrapper's
  settlement,
  and reports the state.
  Control:
  the record of the current boot in the same run,
  whose handle the sweep
  opens.
- A record from another boot,
  met by a binding invocation:
  write the other-boot record,
  then run a removal for
  that clone so a binding invocation reads the record before its first bind.
  Assert it voids the record on the boot
  id alone without opening the handle,
  writes its own record carrying this boot's id,
  namespace pair and a handle
  that resolves,
  then binds,
  and that the wrapper's later read finds no other-boot record to settle.
  Control:
  the swept-first arm in the same run,
  where the sweep rewrites nothing because it is a non-binding pass.
- A record from another boot,
  settled:
  the same record,
  a reboot having dropped every mount,
  and the standing
  `unmount` intent resumed for a clone that is not mounted,
  so no binding invocation rewrites the record and it still
  carries the other boot's id.
  Assert the wrapper removes the folder,
  unlinks the record and any temporary name and
  releases the claim on its own scan rather than on a handler receipt,
  with no mount row naming the folder path in
  its namespace;
  assert `doctor` no longer
  prints the entry.
  Control:
  the same folder with a mount standing at it in the host namespace,
  whose `rmdir` refuses
  `EBUSY`,
  which the wrapper keeps and reports.
- The device number across a reboot:
  write the record,
  then reboot the guest,
  then run the wrapper's settlement
  against that record.
  Assert first that the guest's `st_dev` for the fixture home's `.cache` is the number it was
  before the reboot,
  and record both numbers where it is not;
  then assert the settlement's outcome follows that
  comparison:
  the folder settled where the number held,
  and kept,
  reported and printed by `doctor` where it changed,
  which is L14's fail-closed case.
  Then,
  whichever way the settlement went,
  run a removal for that clone and assert
  that its staging step binds the folder,
  because the pin compares the source and the mount root's inode and not the
  device the reboot changed;
  record the pin's fields beside the two numbers.
  Control:
  the same settlement within one
  boot,
  where the number cannot have changed,
  so an arm that settles in both runs has shown nothing about the field;
  and the other-boot arm,
  whose record describes a folder the same boot can still see.
- A record whose folder is gone:
  remove the folder from a foreign namespace,
  or let an account cleanup delete it,
  and leave the record,
  then run a removal for that clone.
  Assert the wrapper creates the folder,
  the handler reads
  the record,
  its handle gives `ESTALE` (F29),
  no row in the handler's mount table names the folder path,
  the handler
  replaces the record with one describing the new folder and binds,
  its receipt says which record it replaced and
  why,
  and the removal is not refused on the old record.
  Control:
  the same removal with the old folder renamed
  rather than deleted,
  from a foreign namespace,
  whose handle still resolves,
  so the handler refuses and reports the
  record instead of replacing it and the removal refuses.
- Namespace created while staged:
  a reader namespace enters while the clone is staged,
  then the wrapper's cleanup
  runs.
  Assert first that the scan names the reader's copy and the wrapper removes nothing (the reader's rows are the
  assertion),
  then that after the reader exits and a clear receipt arrives the wrapper removes the folder and the
  reader's namespace holds no row for it.
  Controls:
  a scan with no reader is clear and the folder is removed at once;
  a wrapper run in a namespace whose `/proc/self/ns/mnt` identity differs from the handler's recorded one refuses
  and removes nothing.
- Kept folders:
  a folder holding a foreign file is kept and reported;
  a folder whose component matches no live
  clone's dataset GUID is kept and reported as an orphan;
  a folder whose recorded identity no longer matches is kept
  and reported.
  Control:
  the same three folders with nothing wrong in them,
  which must each be removed by `rmdir`,
  so a sweep that keeps every folder fails the arm.
- A claim lost with the common directory:
  remove the repository's staging claim and leave the folder,
  its record and
  its handle standing.
  Assert the sweep keeps the folder,
  reports it,
  and that `doctor` prints it as an orphan,
  because without that claim nothing proves the wrapper made the folder.
  Control:
  the same folder with its claim
  standing and its identity matching,
  which the sweep removes by `rmdir` after the clear receipt.

### M7. Two removals at once

- Two folders,
  each with its own bind:
  assert each receipt carries its own nonce and matches the claim that records
  it,
  each unmount removes only its own clone (the other's source row remains in the host namespace),
  and both folders are gone.
  Control:
  the serial case,
  one removal after the other.
- Way C's shape:
  two folders inside one boot-long private bind;
  assert both clones are visible at their own folders
  at the same time,
  each unmount leaves the other,
  and no second move covers the first.
  Control:
  the same run with
  one removal.

### M8. A root-made target

- Root creates the target,
  and the account then renames it,
  removes it and replaces it (from a foreign namespace
  where the host refuses with `EBUSY`),
  and the handler is asked to proceed.
  Assert the identity check refuses each
  time,
  no row for the clone's dataset appears,
  and `doctor` names the state.
  Control:
  the undisturbed target
  proceeds,
  and the account's write inside a `0700` root-owned target is refused with a positive control that the
  account can write beside it.
- Source arm for Way E:
  assert the bind's row's source is root's empty directory and its `sb_dev_major:minor` is the
  directory's file system.
  Control:
  Way A's arm,
  whose source is the account's folder.

### M9. The refused namespace teardown

- Run in the guest's boot namespace,
  where the unit that attaches runs,
  so the clone the child reaches for is the
  one the host actually holds.
  A child unshares a mount namespace and then tries `move_mount` of the host's clone
  into it.
  Assert the move fails `EINVAL` (F25),
  the clone's row is still in the boot namespace,
  and record the
  errno.
  Control:
  the same move inside one namespace (M2's covered-folder route) succeeds.

Each live way needs M1,
M2,
M3,
M5 and every arm of M6.
Way A,
the design,
additionally needs M4's positive,
host-namespace,
copied-idle,
copied-held,
copied-mounted-under,
foreign-namespace and renamed arms,
M7's two-folder
arm,
M1's stacking arms,
named as M1 names them,
"Stacked before the move",
"Stacked between the bind and its
propagation change",
"Stacked on the clone before the read",
"Stacked over the folder and on the clone",
"Stacked at the slot after the open",
"Stacked at the slot before the rollback" and "Stacked before the move,
rollback
refused",
and M6's record-place,
atomic-write,
folder-gone,
other-boot and device-across-a-reboot arms.
Way B needs
Way A's handler arms plus M7 and M8.
Way C needs M1,
M2,
M3,
M5,
M6,
M4's renamed arm and M7's Way C arm.
Way D
needs M1,
M2,
M3's propagation arms and its late-mount arm on `~/.cache`,
M5,
M6 and M7.
Way E needs Way A's arms and
M8's source arm.
Way F needs Way A's arms and M4's renamed arm.
No live way needs M9,
which exists only to record the
refused way's failure.

## Questions the owner answered

No question put to the owner in that round stands open.
The plan calls the item writer design work,
so these were the
points where a writer would
otherwise have had to add a decision the accepted design did not make,
or reverse one;
the three questions and the
veto list were answered on 2026-11-19,
and "Answers of 2026-11-19" lists them with the answers in the project's
words.
What this revision leaves to the project instead is put in "Choices this revision marks for the project's
veto":
its reading of how the no-implicit-remount default covers the rollback,
which a veto returns to the
second-exception reading,
and the question about where the scene boundary of the stacking refusal runs.
What each answer left untaken,
in the project's terms:

- The first question's other two ways.
  Making `~/.cache` private once at boot would change an existing mount,
  which
  the accepted proposal puts outside this work,
  and letting root create the folder writes into the account's tree,
  against the proposal's rule on slots.
  Both stay described under "Ways to meet it" as ways not taken.
- The second question's other two routes.
  A boot-long supervisor holding every staged folder open adds a privileged
  process whose crash returns the removal to the administrator,
  and waiting for the administrator makes every handler
  crash leave a worktree unremovable until a person acts.
- The third question's other two answers.
  Leaving the clone on the mount the account stacked keeps the dataset busy on
  a mount the handler did not make,
  and moving it onto the folder's bind again repeats the step that was interfered
  with.
- The one proposal the project did not take as written:
  the record under
  `/var/lib/monochromatic-git-policy-cli/`,
  which now lives in `~/.cache` ("The staged-folder record").

Three ways are described and ranked under "Ways to meet it" without having been offered as a question:
the boot-made
bind around a folder per removal leaves the bind's removal to the boot unit and to an anchor no long-lived process
keeps,
and the project's sentence names the wrapper as the cleaner;
the root-owned empty source protects a folder
that holds no content and repeats the root-owned shape the project vetoed at `/run/git-worktree-clone-mount-staging`;
the staging root two levels deep buys one printed path with a renamable ancestor and an adoption rule.
A fourth way,
the namespace teardown,
cannot be built at all,
because the kernel refuses to move a mount out of another namespace.

### Not asked, and why

- How long a retained staged mount may stand.
  The accepted acceptance item already says a retained staged mount is
  tracked and reported,
  and `doctor` prints the folder's recorded age,
  so a refusal or a time limit is an addition
  nobody asked for.
  It becomes a question only if the project wants one,
  with the number it would use.
- Whether a lazy detach or a path unmount may clear a retained mount.
  The decided sentences exclude both,
  so reversing them is a separate request,
  not an option inside this design.
- Whether the namespace teardown may stage a clone.
  The kernel refuses to move a mount out of the namespace that
  holds it,
  so this is recorded as a refused design rather than asked.

## The staging claim

The existing claim pattern admits only its own container shape,
and its settlement deletes recursively through
whatever is mounted (F16).
A staging claim is therefore a kind of its own,
with every one of its parts:

- Its own place:
  `<common>/monochromatic-git-policy-cli-worktree-copy/staging/`,
  a private directory beside `v1`
  under the same private parent.
  It cannot live inside `v1`:
  the forwarding check counts every entry there except the
  unreadable folder as pending work,
  so a subdirectory would make every forwarded command in that repository run the
  recovery pass,
  and a directory beside `v1` is listed by no pass (F27).
- Its own suffix:
  `<guid>.staged`,
  where the component is the clone's canonical numeric dataset GUID,
  so no reader
  of `.stage` or `.json` ever sees it (F27,
  F33).
- Its own reader:
  a staging sweep that understands only this shape,
  and that keeps and reports a claim it cannot
  read instead of moving it aside,
  because an unreadable claim may name a folder whose state is unproven.
  It runs
  from a removal,
  for that repository's own claims,
  and no forwarded command pays for it.
  `doctor` reads the claims
  and prints what it finds;
  it settles none,
  because it changes nothing ("What a writer can settle without asking").
- Its own settlement:
  `rmdir` of the folder,
  then `unlinkat` of the record beside it,
  and only after the recorded
  identity of the folder still matches and one of two conditions holds:
  a clear receipt or a cancelled-removal
  receipt for the nonce the claim records (A5),
  whose scans the wrapper re-checks against the handler's recorded
  mount-namespace pair and boot id;
  or the wrapper's own scan of a record from another boot,
  where that boot id
  differs and the namespace pair is void with it ("The staged-folder record").
  A refused step settles nothing.
  It never changes a mode,
  never deletes recursively,
  and never calls the stage removal helper.

The claim carries the nonce of the `unmount` intent it is waiting for,
the owner token and the folder's recorded
identity (device,
inode,
birth time,
owner,
mode).
Its filename is the folder's component,
which the wrapper derives
from the clone's dataset GUID and the handler derives the same way,
so no record has to hand a name to the other side
(F33).
A retry that writes a new nonce for the same removal keeps the standing folder and updates the claim's nonce
before it writes the intent,
so the receipt's nonce always matches the claim's own and a receipt never has to name a
folder (F15).
A new folder is made only after the standing one is removed and its claim released,
which is also what
keeps two removals of one clone apart,
since both would derive one component.
An intent whose folder was never made
leaves a claim whose folder is absent,
and the sweep releases that claim with a notice.

The accepted text says three things this section has to honour.
"No request supplies a path,
dataset name or mount
flags" ([proposal][proposal],
"Requests,
results and ordering");
"Nonces appear only as validated data in the
receipt,
never in a filename" ([proposal][proposal],
"Requests,
results and ordering");
and the receipt directory
uses "only the canonical numeric dataset GUID as the receipt filename" ([proposal][proposal],
"Requests,
results
and ordering").
The folder's component is the same GUID the accepted text already puts in that directory's names,
the intent's nonce stays data in the receipt and the claim,
and no request carries anything new.
The handler checks the
component against the clone GUID it derived before it opens the folder,
so a name it did not derive is never used.

One limit stays,
and it is per repository:
a claim lives in a repository's Git common directory,
so a repository
whose common directory is gone takes its claims with it,
and a folder it left under `~/.cache` has no readable claim.
Such a folder is reported rather than removed:
`doctor` lists `~/.cache` by descriptor,
matches each entry's component
against the live clones' dataset GUIDs and their staged-folder records,
and prints as an orphan every entry it cannot
match to a live clone,
or cannot match to that clone's record.
It removes nothing,
and it claims no index of
repositories it does not have;
only a removal's own sweep settles a folder,
because only that removal holds the claim
that proves it made the folder ("The staged-folder record").

The device-free test this owes:
in a private user and mount namespace (no ZFS device,
no pool),
bind a directory
holding a sentinel file onto a claimed folder,
write a staging claim whose owner is dead,
then run the existing
recovery pass and the staging sweep.
Assert the recovery pass returns success,
the sentinel's directory keeps its
mode,
the sentinel survives,
and the staging sweep keeps and reports the claim.
A pass that aborts,
changes a mode or
deletes a byte fails the test.
The control is the same fixture with the mount replaced by a plain directory,
where the staging sweep must remove the folder by `rmdir` and the recovery pass must still return success.

## The staged-folder record

A later sweep needs three things a receipt cannot give it:
the folder's file handle,
because a name may have moved
or gone (F29),
the folder's identity,
because the handle alone is not the proof,
and the boot id with the
mount-namespace pair that say whether a recorded mount ID or inode still means anything (F32,
L10).
They live in one
record per clone GUID,
at `<home>/.cache/monochromatic-git-policy-cli-staging-<guid>.json`:
the folder's own
component with a `.json` suffix,
beside the folder of that component,
so one name pair under `~/.cache` says which
folder a clone's mount waits in and which record describes it (F33).
The suffix is one no staging claim keeps (F27),
and no journal pass lists `~/.cache` at all.
The record is a file and not a folder,
so the staging folder stays the
empty mountpoint carrier A6 describes,
and the unlink that removes the record is not a delete under any mount.

The handler writes it before the first bind,
through the `~/.cache` descriptor and so on the `user-cache` dataset,
at mode `0644`,
and the write is atomic:
the handler unlinks any stale `<component>.json.tmp` left by a killed handler
under its `~/.cache` descriptor,
creates the temporary name beside the record with `O_CREAT | O_EXCL`,
writes and
`fsync`s it,
renames it over `<component>.json` with `renameat`,
and `fsync`s the directory.
A reader therefore sees
the whole record of one write or the one before it and never half of one,
and a temporary name needs no settlement of
its own because the next write replaces it.
The wrapper,
`doctor` and a later sweep read it;
the handler is the only
writer,
and the wrapper's settlement unlinks it after the folder's `rmdir` succeeds.

That descriptor,
the one the record's directory `fsync` syncs and a sweep hands `open_by_handle_at` as its
`mount_fd`,
is opened `O_RDONLY | O_DIRECTORY` and never `O_PATH`:
both calls take the descriptor through `fdget`,
which masks `FMODE_PATH` and refuses an `O_PATH` one with `EBADF` (`fs/fhandle.c:118` to `:135`,
`fs/file.c:1131` and
`:1157`;
`fs/sync.c:206` to `:214`).
The folder descriptor stays `O_PATH | O_DIRECTORY`,
which `name_to_handle_at`
takes the handle from (F29).
The wrapper's `open_directory_at` already opens `O_RDONLY | O_DIRECTORY` and its handle
helper `O_PATH | O_DIRECTORY`,
both through a walk that always sets `RESOLVE_NO_XDEV` (F17).
The folder open beneath
the cache descriptor is therefore a helper call,
while the one crossing from the pinned home into `~/.cache` cannot
be:
it is the deliberate hop of "The staging target and who creates it",
new code with the `O_RDONLY | O_DIRECTORY`
kind this section needs,
followed by the pin check.
The by-name hop into the bind is new code too,
because the helper
would refuse a crossing.

The record is written by root into a directory the account owns,
so it is data the account can read,
replace or
delete.
The project's answer to where it lives accepts that and states why:
"We have to assume my machine isn't
compromised.
sudo is passwordless here anyway."
("Answers of 2026-11-19").
It is therefore not authority against the
account.
It is the only cache the design has of a handle no live state can rebuild once the handler's invocation has
ended,
and both the sweep and the wrapper check it against the folder's own identity before acting on it (F29,
A1).
Writing it is also a privileged write into the account's tree,
which the accepted sentence about the handler's
descriptors does not allow:
they serve "mount management,
not privileged writes into the account's tree"
([proposal][proposal],
"Descriptor mount and unmount").
The project's answer puts the record there,
so this design
takes that departure for this one file,
at this one name,
and keeps every other handler write inside its descriptors'
own mount management.

The accepted text says two things about root's files,
and the record's place keeps both.
"Publish in
`/run/git-worktree-clone-mount-results`,
using only the canonical numeric dataset GUID as the receipt filename"
([proposal][proposal],
"Requests,
results and ordering") holds because the design writes nothing else into that
directory,
and nothing into `/var/lib/monochromatic-git-policy-cli/` for staging:
the record is not a receipt and
does not live beside the slot identities.
"The runtime files are a cache,
not authority to act;
rebuild them from
live state and durable intent" ([proposal][proposal],
"Requests,
results and ordering") is the sentence this
section departs from,
and the departure is exactly the record's handle.
In place and ownership the record is a cache:
the account's file,
under the account's directory,
that any later run can replace.
In every field but one it is
rebuildable:
the identity is re-read from the folder,
the namespace pair and boot id are re-read from the running
handler,
and the nonce comes from the intent.
The handle alone cannot be rebuilt from live state once the invocation
that opened the folder has ended.
So the record is a cache that holds one field of authority,
the right to reopen one
folder,
and no authority to unmount:
it names no mount,
carries no mount ID,
and every act after it is checked against
the folder's identity and the live mount table (F29,
F21).
The project's answer "Record the file handle
(Recommended)" accepted that field ("Answers of 2026-11-19").

The record is one JSON object.
It holds the folder's component,
the clone's dataset name and GUID,
the folder's
identity,
its file handle,
the nonce of the intent it last served,
the handler's mount-namespace device and inode,
and the boot id those belong to.
It carries no bind mount ID:
the bind's row is read live,
from its root field,
its
parent and its mountpoint (F21),
which is what lets the whole record be written before the bind (F29).
The namespace
pair,
the boot id and the handle are the boot-scoped fields,
and a reader voids all three when the boot id is not the
one it reads now (L10,
F29).
A later invocation for the same GUID reads the record before it binds.
The boot id is
tested first and on its own:
a record carrying another boot id is void,
and its handle,
namespace pair and mount IDs
are not consulted.
For a record of this boot the handle is tested next:
`ESTALE` with no mount row at the folder path
voids,
and a failure other than `ESTALE` refuses rather than voiding,
because the record may still be the only handle
to a live mount;
`EPERM` from the capability test and `EBADF` from the descriptor both fail before any decode,
and `ENOMEM` is the one decode error the export code leaves unnormalized (F29).
A record that carries no handle is the
malformed case the record's read rule names:
it is read as unrecorded,
the handler writes a fresh one before it
binds,
and a sweep that meets one unmounts nothing and reports the folder as unrecorded,
because the handler never
writes a record for a folder it binds without its handle.
Only a record that passes both void tests reaches the
identity comparison,
where a mismatch refuses.
A binding invocation that finds another boot's record standing voids
it on the boot id and writes its own before it binds,
which is what keeps the boot-id proof true for every folder
bound in this boot.
The cost is stated:
a handler unit that drops `CAP_DAC_READ_SEARCH` refuses every staging whose folder already has a
current-boot record,
not only a recovery,
and M6's no-capability arm records it.
The wrapper reads the record before
it removes a folder,
which is where its mount-namespace check comes from (A1),
and `doctor` reads it to print a
folder's age and to keep a record apart from a folder when it lists `~/.cache`.
No request and no receipt carries any
field of it (F15).

It is read the way the accepted slot-pointer rule reads the other account file root reads:
"check only a bounded,
regular,
no-follow pointer file and never resolve a path from its contents as root" ([proposal][proposal],
"Descriptor mount and unmount").
A reader opens it through the `~/.cache` descriptor with `O_RDONLY` and
`O_NOFOLLOW`,
refuses one larger than the record's bound,
and treats a malformed,
oversized or wrong-GUID record as
unrecorded:
the wrapper reads it as a record it cannot use,
and the handler writes a fresh one before it binds.
The handle is two fields of the object,
the handle type and the byte array `name_to_handle_at` reports,
sized from what
that call says,
so no fixed length is assumed (F29).
One clone has one record and one live removal at a time ("The
staging claim"),
and the handler is the only writer,
so the temporary name has a single writer and needs no lock of
its own;
a stray temporary name from a killed write is unlinked by the next write,
and a clone destroyed before any
next write leaves it to `doctor` to print,
which is why the record's component is in its name.

Its lifetime is the folder's.
It is written before the first bind,
replaced atomically by every later binding
invocation for that GUID,
and unlinked after the folder's `rmdir`.
A crash between that `rmdir` and the `unlinkat`
leaves a record whose folder is gone,
and nothing removes it:
`doctor` prints it,
and a clone destroyed before any
later binding invocation leaves it as litter that describes nothing and blocks nothing,
because no removal of that
GUID can run again.
Two kinds of record describe no folder the design can act on,
and the design says who voids each
instead of leaving it to refuse every later staging of that clone.

A record whose folder is gone is void,
and the handler voids it,
because only the handler reads both the handle's
answer and the mount table.
What it acts on is a pair of tests,
and the design states the pair rather than calling
either one proof.
The handle
the record carries names the folder's inode and generation and resolves only while that inode lives (F29).
`ESTALE`
is necessary for a dead inode and not sufficient:
an unlinked object and a different generation both give it,
and so does every other decode error,
because the export code reports all of them but `ENOMEM` as `ESTALE`
(`fs/exportfs/expfs.c:577` to `:591`;
`zpl_export.c:130` to `:131`;
F29),
so a handle of the wrong type,
a shortened
one,
and one whose object number or generation was altered all reach the caller as `ESTALE` with the inode alive,
because the decode,
not the inode's death,
is what failed.
What carries the safety is therefore the second test and
not the first,
and that test is the path-keyed one:
a row of the host mount table naming the folder path,
which a
live bind or a clone at that dentry leaves.
Before it binds,
the handler reads the record;
where the handle gives
`ESTALE` and no such row stands,
it replaces the record with one describing the folder it is about to bind,
under the
write rule of this section,
and its receipt says it replaced a void record and why.
Two conditions on one path key
leave one narrow scene uncovered,
and the design states it rather than hiding it:
a non-death `ESTALE`,
from an edited
record or a transient error inside the decode,
together with a live staged folder renamed off its recorded path from a
foreign namespace,
which leaves no row at the recorded path,
so the handler replaces a record whose mount is alive and
the last handle to that mount is gone.
It takes two actions under the trusted account A4 describes;
a guard that also
treated any row whose source is the clone's dataset as live would close it,
and the veto section records that reading
as an option for the project.
A current-boot record whose handle resolves is never void,
whatever the folder's
identity now is:
a resolving handle means the recorded inode lives,
and a folder renamed from a foreign namespace keeps
its handle (F29),
so such a record is kept and reported,
and a removal refuses while it stands,
because the mount it
may name is still somebody's.
The wrapper unlinks no record of its own for this case,
and it removes one only with the
folder,
after a receipt.
Such a folder does have an exit,
and it is the sweep's and the wrapper's:
the sweep opens the
folder from the record's handle,
verifies its identity,
and unbinds the bind where the recorded bind is topmost,
which leaves the folder empty (A6);
the wrapper's
`rmdir` then settles either the claim's component or the entry its identity scan finds by the recorded device and
inode after the rename,
and unlinks the record that still bears the derived component afterwards.
Where no sweep can
run,
because a unit lacks the capability or the decode fails otherwise than with `ESTALE`,
the state is the
administrator's and `doctor` prints it with the next safe step.
Where the account has put a new entry of the component
in place,
the wrapper's creation refuses `EEXIST` and it reports the entry as one it did not make instead of removing
it;
once the account removes it,
a later removal creates the folder,
the handler voids the stale record on `ESTALE`,
and the removal proceeds,
which is the case this rule exists for.

A record carrying another boot id is void too,
and the wrapper settles the folder,
the record,
any temporary name
beside it and the claim.
Every binding invocation writes the record before its first bind and replaces it on every
later one,
so a record whose boot id is not this boot proves that,
as of the wrapper's read of it,
no invocation in
this boot had bound that folder,
and a reboot ended every mount of the previous boot (F32,
L10).
It does not follow
that nothing
is mounted at the folder now:
a mount the account made there in this boot is not a bind of this design,
and no record
describes it.
The wrapper therefore settles only where its own read of the mount table finds no row naming the folder
path in its namespace,
and leaves the folder and reports it otherwise,
which is also the case where `rmdir` in the
host namespace refuses `EBUSY` (F11),
and that refusal is what catches a binding invocation that bound the folder
between the wrapper's read and its `rmdir`.
A wrapper whose namespace holds a private copy of `user-cache` that
predates the bind sees neither the host's row nor that refusal (F31),
and would detach whatever stands at the folder
with the folder's name,
a bind of this design included when a
binding invocation made it after the wrapper's read;
that is the exposure A4 bounds and L13 records.
A sweep that
runs before that settlement voids the handle and the namespace pair on the boot id alone,
unmounts nothing and
reports the state;
it is a non-binding pass,
so it does not rewrite the record,
and the wrapper's settlement is where
a leftover record from another boot stops being read.

The two void rules and their settlements are the writer's,
marked for the project's veto ("Choices this revision
marks for the project's veto").

Nothing else ages a record out,
and no timer touches it.

## What a writer can settle without asking

- The settled answers are the design's own:
  one folder per removal with its private bind,
  the recorded handle as a
  sweep's route,
  and the rollback of a clone that lands on a mount the account stacked ("Answers of 2026-11-19").
- The folder grammar under `~/.cache`:
  one readable component that says what it holds,
  at the mode F1 records,
  and that component is the clone's canonical numeric dataset GUID and no other variable part (F33).
- The unmount and unbind route:
  the covered-folder descriptor and the two `umount2` calls (F7,
  F8,
  F10,
  F14),
  the
  topmost-mount check before each call and the transition check after it,
  the by-name open that reaches the bind for
  the propagation change (F28),
  and the recorded handle a later sweep opens the folder with (F29).
- The order inside a removal,
  where the post-move check passes:
  write the staged-folder record with the handle,
  the
  identity,
  the namespace pair and the boot id,
  bind,
  take the bind descriptor and make it private,
  move,
  verify that
  the topmost mount is the clone and that its parent is the bind,
  unmount the clone,
  unbind,
  scan every namespace,
  write the receipt,
  then the wrapper's `rmdir` and the record's `unlinkat` after the clear receipt.
- The rollback exit,
  where that check fails:
  stop the removal sequence at the check,
  roll the clone back once under
  the destination and proof rule of "The private bind" where the clone's parent is not the bind,
  refuse where the
  account's mount sits on the clone,
  write the refusal receipt with the outcome it names,
  and leave the bind,
  folder,
  record and claim standing for the sweep.
- The wrapper's mount-namespace identity check before any folder removal,
  comparing `/proc/self/ns/mnt`'s device and
  inode and the boot id with the handler's recorded ones in the staged-folder record,
  and refusing on a mismatch
  (F11,
  A1).
  That check runs on the receipt path,
  where the two records' boot ids agree;
  a record whose boot id
  differs is void,
  and the wrapper settles its folder,
  record,
  temporary name and claim on its own mount-table read,
  with `rmdir`'s `EBUSY` as the second guard ("The staged-folder record").
- That a later `unmount` intent's staging sweep completes an interrupted removal's unmount and unbind from the
  recorded handle (F29),
  re-verifying the folder's identity and the mount table's rows before it acts,
  and that anything the handle cannot serve stays staged and reported.
- The identity fields checked before each move and before each removal:
  device,
  inode,
  birth time,
  owner,
  mode,
  access and default ACLs from the held descriptor,
  plus the mount's source and parent (F17,
  F18,
  F21).
- The record's place,
  shape and atomic write:
  one record per clone GUID beside the folder of the same component
  under `~/.cache`,
  mode `0644`,
  written by the handler before the first bind through a temporary name renamed over
  the final one,
  read under the bound and no-follow rule of "The staged-folder record",
  holding what that section
  names,
  and unlinked after the folder's `rmdir` (A1,
  L10).
- Who voids a record:
  the handler,
  before it binds,
  for a record whose handle gives `ESTALE` while no row in its
  mount table names the folder path;
  a binding invocation,
  for a record from another boot,
  which it voids on the boot
  id alone and replaces with its own before it binds;
  and the wrapper's own settlement for a record from another
  boot,
  with its mount-table read and `rmdir`'s `EBUSY` as the guards ("The staged-folder record").
- The receipt and notice wording for a retained staged mount,
  a mounted folder that cannot be unmounted,
  a handle
  that no longer resolves,
  a copy that refused the unbind,
  a detached mount that still holds the dataset,
  an orphan
  folder,
  a folder the wrapper cannot prove it made,
  a rollback refused and a rollback that landed on a stacked
  mount,
  and a cancelled removal's reattach receipt.
- That cleanup is `rmdir`-only and never recursive,
  that it stops at any mount,
  and that it runs from the staging
  sweep keyed to a dead owner rather than from a timer.
- That the wrapper never removes a folder while a mount covers it in the host namespace,
  and that the handler never
  removes a folder it did not bind.
- That the unmount,
  bind and unbind waits share the removal deadline step 9 introduces and step 22 sizes (F20).
- That both entry points keep `CAP_DAC_READ_SEARCH` and `CAP_SYS_ADMIN` (F8,
  F29),
  and that a unit hardening which
  drops either one is a defect for every recovery,
  which M6 arms.
- That `doctor` prints the staging folder,
  its live bind's propagation,
  any staged mount with its dataset and age and
  the next safe step,
  that it reads the claims and the staged-folder records and prints what it finds,
  that it settles no claim and removes no folder,
  and that it changes nothing,
  as the `doctor` decision quoted under
  "Decisions of the accepted design that bound this proposal" states.
- That the staging claims live in the place and the shape "The staging claim" names,
  and the records in the place and
  the shape "The staged-folder record" names.

## Proposals the owner settled

The project answered four of these entries,
the `~/.cache` lookup,
the pin and the two `/proc`-path readings,
with "Veto none (Recommended)" ("Answers of 2026-11-19"),
and the other two rest on answers of the same round:
the descriptor re-obtained from the handle on the second question's answer,
and the record's place on "In ~/.cache".
Every entry is now the design.
The list stays because each entry names what the design decides beyond the accepted
text.

- Pinning the `user-cache` mount:
  the handler records the dataset's source and the inode of the mount root under it,
  and the device the boot that wrote the pin read at that root,
  and each check refuses when the mount at `~/.cache` is
  not that source or the inode of its root is not the recorded one.
  Those two fields are what every check compares,
  at boot reconcile,
  before every bind,
  and in the wrapper before it creates a folder,
  and this entry is the one place
  that says which fields those are.
  The device is recorded for `doctor` to print and is never compared,
  because it is
  the anonymous per-mount minor L14 names,
  whose value a reboot may change,
  so no durable root key can gate on it;
  no check compares a mount ID (L10).
  The pin is one key of the root-controlled
  `/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc` the proposal keeps root's
  ([proposal][proposal],
  "ZED reconciliation and mount safety");
  the handler reads it before every bind,
  the boot
  reconcile reads it before it verifies staging,
  and the wrapper reads it before it creates a folder.
  This is new
  root configuration the accepted design does not pin,
  and it is what makes F12's ordering checkable rather than
  assumed.
  The proposal owes the boot-time shape of the same check ("Test staging setup at boot and refuse shared or
  replaced staging and checkout mounts until a private setup is verified"),
  and this design meets it by verifying the
  pin at boot reconcile and by verifying each removal's bind and the checkout's propagation before each move.
  Accepted,
  veto none.
  Which fields those checks compare was ambiguous before this revision,
  because this entry
  described a source check while the ordering paragraph called the mount root's identity part of the pin;
  this
  revision states the pair that entry's sentence needs,
  the source and the root's inode,
  leaves the device recorded
  and uncompared for L14's reason,
  and marks that field set as the writer's,
  open to the project's veto.
- Reading the staging location from the Pinned UID's passwd home (A2),
  rather than from an environment variable a
  root handler does not have.
  Accepted,
  veto none.
- Reading `umount2` on a descriptor's `/proc` path as an act on the held descriptor rather than on a path.
  The argument is a string,
  and what makes it safe is that the kernel never resolves a name of the account's tree:
  it jumps to the descriptor's own location (F7).
  `umount2` has no form that takes a descriptor,
  so this reading is the
  only way to act from the held descriptor at all.
  Accepted,
  veto none,
  and the design unmounts this way.
- Reading a `mount(2)` call whose source and target are the same descriptor's `/proc` path as not being a path-based
  mount.
  The call does receive a string,
  and the sentence it tests is "No path-based mount or unmount on the
  account's tree" ([plan][plan],
  "What the design forbids");
  the design reads the forbidden thing as a name inside
  that tree.
  Accepted,
  veto none,
  and the design binds this way.
- Reading a descriptor re-obtained from the recorded file handle as "the held descriptor" the accepted sentence
  names,
  rather than only a descriptor a running process still holds.
  Accepted with the file-handle route the second
  question's answer took (F29,
  L12).
- The folder's file handle.
  The design first put it in a durable record under
  `/var/lib/monochromatic-git-policy-cli/`,
  and the project's answer moved it to `~/.cache` with the threat model
  that answer states ("Answers of 2026-11-19").
  The record now lives beside the folder,
  at `<home>/.cache/monochromatic-git-policy-cli-staging-<guid>.json`,
  as one cache file rather than root's state
  ("The staged-folder record").

## Choices this revision marks for the project's veto

The answers of 2026-11-19 settled the ways,
the questions and the four proposals they list ("Answers of
2026-11-19",
"Proposals the owner settled").
The behaviour this section lists is what this revision had to decide to
carry those answers through,
and the project never chose it:
each entry says what the design does,
which other
options it had,
and why it ranks where it does.
A veto returns the entry to the writer;
taking none of them leaves
the design as it stands,
and "veto none" is the default of every veto-open ranking here.
Two entries stand apart
from a choice of behaviour.
The reading of how the accepted no-implicit-remount default covers the rollback is the
design's,
and a veto of it takes the second-exception reading,
which amends the sentences that record one
exception.
The scene boundary of the stacking refusal is a question for the project rather than a veto of a
behaviour:
the design refuses in either scene,
and the question is which scenes the accepted answer's own limit
reaches.
That question has no default,
unlike every veto here:
silence would make the project's answer cover a
refusal the project never weighed,
so until it is answered the design's attribution of the combined-scene refusal
stays the writer's reading,
and the question stands open to be answered with the acceptance.
One option inside an
entry is the project's decision rather than the writer's:
the rollback entry's option (c) relaxes the accepted
"prove both" in one scene,
so taking it amends an accepted sentence,
which no writer can offer as a veto of its
own addition.

- The rollback's destination and its proof.
  The design opens the slot after the move with the no-crossing walk plus
  `RESOLVE_NO_XDEV`,
  checks the descriptor and the mount row against the recorded slot identity,
  moves once,
  and proves the result with both halves of the accepted proof;
  where the proof fails it stops and reports.
  The halves
  are the held identity receiving the expected mount,
  which the check of the clone's source and root at the slot's
  topmost row supplies only together with that row's parent being the slot parent's mount,
  and the fresh walk finding
  that mount at the canonical slot.
  Options:
  (a) this route;
  (b) a move to a descriptor opened with the accepted slot
  hop's flags and no identity or mount-row check,
  which is one call and one check fewer but lets a mount stacked at
  the slot receive the clone,
  repeating the misplacement the rollback undoes;
  (c) the same destination open and
  identity checks and the same check of the clone's source and root at the slot's topmost row,
  with the placement
  proved by the accepted fresh walk alone and the parent-row clause dropped,
  which is one comparison fewer but cannot
  tell a clone standing on the slot's parent from one standing on a mount stacked at the slot.
  In the scene where the
  halves part,
  (c) loses the first half:
  where the account stacks a mount at the slot between the open and the move,
  the clone lands on that stacked mount,
  so the accepted first half is false there,
  and both of (c)'s clauses pass
  anyway,
  because its source-and-root clause reads the topmost row,
  which is the clone,
  and the fresh walk lands on
  that same topmost mount (M1's "Stacked at the slot after the open" arm,
  where the proof fails on the parent clause
  and the fresh-walk clause passes).
  Choosing (c) therefore relaxes the accepted "prove both" in that scene,
  which
  amends an accepted sentence:
  that makes it the project's decision and not a writer's addition,
  so (c) is put here
  for the project to take or refuse,
  and not for a veto to return to the writer.
  Refusing to roll back at all is
  not offered:
  the third question's answer is to move it back at once,
  so that would reverse an answer of 2026-11-19
  rather than complete it,
  and a rule that refused whenever the slot were not provably free would reduce to (a)'s
  pre-open `EXDEV` refusal,
  because the slot cannot be proven free at the move.
  Ranking a > c > b:
  a > c because a
  keeps the parent clause,
  the only comparison that tells a clone on the slot's parent from one on a mount stacked
  at the slot,
  and keeps the accepted proof whole there,
  while c leaves that scene to the fresh walk and needs an
  accepted sentence relaxed to stand;
  c > b because b also lets a mount stacked at the slot receive the clone,
  repeating the misplacement the rollback undoes.
- The scene where a mount is stacked on the clone after the move,
  and where that scene ends.
  The design refuses,
  leaves the clone staged with the account's mount over it,
  reports both,
  and unbinds nothing.
  Two scenes share the
  refusal,
  and they stand differently.
  The combined scene,
  a mount on the folder the clone landed on and a second
  mount on the clone,
  meets the third question's precondition,
  and there the design keeps the clone staged without
  attempting the move:
  a rollback takes the clone's whole subtree and would carry the second mount to the slot,
  so the accepted proof of the exact mount cannot pass.
  That is the design's reading of the accepted "retaining and
  reporting it only if rollback fails" ([proposal][proposal],
  "Project decisions",
  "Misplaced attach"),
  and it departs from the answer's label,
  "Move it back at once";
  the scene where the clone landed on the bind and a
  mount stands on the clone alone is one the question never covered,
  so the refusal there is the writer's.
  Options:
  (a) this refusal in both scenes;
  (b) rolling back anyway,
  which is the answer's literal reading and carries the
  account's mount onto the slot because a move takes the clone's whole subtree;
  (c) unmounting the account's mount
  first and then rolling back,
  which removes a mount the handler did not make and cannot verify.
  Ranking a > c > b:
  a > c because a removes nothing it did not make and leaves the clone where the handler can still reach it,
  while c removes a mount the handler cannot verify;
  c > b because b moves the account's mount over the worktree.
- Where the accepted answer's own limit reaches.
  The design refuses in both scenes the stacking entry names,
  and this entry asks which of those refusals the project's answer covers as its own limit,
  and which are the writer's.
  This entry has no default:
  silence cannot stand for an answer here,
  because the answer decides whether a refusal
  is recorded in the project's name,
  so until the project answers,
  the design's reading is its own and the question
  stands open.
  Each option gives the behaviour it leaves or changes and the option of the stacking entry it
  coincides with.
  Options:
  (a) this revision's reading,
  under which the combined scene is the accepted sentence's
  own limit,
  read through "retaining and reporting it only if rollback fails" because the rollback's proof cannot
  pass there,
  though it departs from that answer's label "Move it back at once",
  and the refusal for a mount on the
  clone alone is the writer's,
  open to a veto on its own.
  Behaviour:
  both refusals stand as the design writes them,
  which is the stacking entry's option (a).
  (b) the same limit read to reach both scenes,
  because the proof fails
  the same way in each,
  a rollback carrying a mount the handler did not make.
  Behaviour:
  both refusals still stand
  as the design writes them,
  again the stacking entry's (a);
  what changes is that neither refusal is the writer's
  any more,
  so no veto of either is open.
  (c) neither refusal the answer's,
  so the answer's literal "Move it back at
  once" stands wherever a rollback could be attempted and both refusals are the writer's.
  Behaviour:
  the handler
  attempts the rollback in both scenes,
  which is the stacking entry's option (b),
  the one ranked last there,
  so an
  answer of (c) here and (a) there cannot both stand.
  Ranking a > b > c:
  a > b because a keeps the answer to the scene
  whose precondition it names,
  a clone that landed on a mount the account stacked,
  while b extends it to a scene the
  answer never described;
  b > c because b keeps the proof's reason visible in both scenes,
  while c leaves "move it
  back at once" standing where the move would carry a mount the handler did not make.
- The end state and the receipts after a successful rollback,
  after a reattach and after a cancel.
  The design keeps
  the bind,
  folder,
  record and claim for the sweep,
  writes a refusal receipt for a removal and a cancelled-removal
  receipt for a reattach or a cancel,
  and lets the wrapper remove the folder on the second.
  Options:
  (a) this
  route;
  (b) unbinding and removing the folder and record at once after every rollback,
  which tidies sooner but
  cannot succeed while the account's mount covers the bind and would remove the wrong mount or none;
  (c) leaving
  every one of the three to the administrator,
  which settles nothing automatically.
  Ranking a > b > c:
  a > b because a
  settles what can be proved and reports the rest while b promises a teardown the covered bind forbids;
  b > c because
  c leaves a state every later `doctor` prints with no automatic way out.
- A record whose folder is gone.
  The handler replaces a record whose handle gives `ESTALE`,
  and no row in its mount
  table names the folder path,
  before it binds.
  Options:
  (a) this route;
  (b) a wrapper scan that unlinks a record
  whose recorded identity matches no live entry under `~/.cache` before it creates the folder,
  which needs no
  capability but cannot tell a dead dentry from a live one hidden under a covering mount,
  so it would discard the
  only handle to a live staged mount;
  (c) leaving the record and reporting it,
  which fails closed until a person
  deletes the file;
  (d) widening the mount-row guard to any row whose source is the clone's dataset,
  whichever path
  it stands at,
  which closes the one scene a non-death `ESTALE` and a folder renamed off its recorded path leave
  open,
  at the cost of a source comparison in every void test and one more scene that keeps and reports a record.
  Ranking a > d > c > b:
  a > d because a is the guard the answered route needs,
  on one key,
  while d reads a second
  key and keeps a record in one more scene;
  d > c because d clears the block where c blocks every later staging of
  that clone;
  c > b because b can lose a live recovery handle.
- A record from another boot.
  The handler voids such a record on the boot id alone,
  without opening its handle,
  and writes its own before it binds;
  the wrapper settles the folder,
  the record,
  any temporary name and the claim once
  the boot id differs,
  with its own mount-table read and `rmdir`'s `EBUSY` as the guards.
  Options:
  (a) this route;
  (b) waiting for a later removal of that clone to rewrite the record,
  which the standing `unmount` intent may never
  produce;
  (c) leaving the folder to the administrator after `doctor` prints it;
  (d) a binding invocation that meets
  an other-boot record refusing to bind,
  leaving the record to the wrapper's settlement instead of rewriting it.
  Ranking a > d > c > b:
  a > d because a needs no wait and d makes a removal wait for one settlement;
  d > c because d
  still settles itself once,
  where c needs a person;
  c > b because b promises a settlement that may never come.
  Both guards need the host namespace:
  a wrapper whose namespace holds a private copy of `user-cache` that predates the
  bind is the case L13 records,
  and no arm measures that scene.
  The identity that settlement compares is the one L14
  says a reboot may not leave in place.
- How the accepted no-implicit-remount default covers the rollback.
  The design reads the rollback as the accepted
  "Misplaced attach" rule applied within the invocation that made the move,
  so it is no exception,
  and "the
  exception" the default records stays the checked reattach the project answered for.
  Options:
  (a) this reading,
  which leaves "Keep,
  one exception (Recommended)" and the sentences that quote it true as recorded,
  at the cost it
  takes:
  the rollback is itself a remount of a mount the removal already moved,
  and the default's recorded reason,
  that "an implicit remount would race the standing `unmount` intent and any staged mount" ([proposal][proposal],
  "Decided defaults"),
  reaches that rollback too,
  so the reading accepts that reason's application to it and
  answers it where "The private bind" shows the rollback creates no new managed attach,
  the mount returning to the
  slot being the clone's own mount that the intent and the scan already counted;
  (b) the
  second-exception reading,
  under which the rollback stands beside "the checked reattach of a removal that cancels
  itself without `--force`" and the sentences that record one exception are amended on acceptance:
  the proposal's
  "Decided defaults" bullet,
  its "the one remount the no-implicit-remount decision allows",
  and the plan's entries on
  what a cancelled removal restores;
  (c) settling neither,
  which leaves an implementer to guess which default the
  rollback tests.
  Ranking a > b > c:
  a > b because a keeps the project's recorded answer and the accepted sentences
  true,
  while b revises that answer's "one exception" and amends the sentences that quote it;
  b > c because b states
  which exception the rollback would be where c states nothing.

## Hardening the stated threat model may make unnecessary

The project's sentence treats the account as trusted and root and the account as no security boundary on this machine
("Answers of 2026-11-19").
Several checks in this design were added because a draft assumed a hostile account.
Some of them also catch an accident or a correctness case,
and each entry says which.
None is removed here on the
strength of that sentence:
each is listed with what it costs today and what dropping it would simplify,
as a suggestion for the project to decide.
Taking one up is a revision of this design,
not a reading of the sentence,
because the design would lose a refusal that its arms currently assert,
and two entries would reverse an answer of
2026-11-19 as well.

- The account-owned folder,
  and the root-owned alternatives of Ways B and E.
  The design reasons about who owns the
  staging folder,
  checks its owner and mode before binding,
  keeps M1's replacement arms and M8,
  and the project
  vetoed a root-owned `0700` bind at `/run`,
  giving up the protection that placement outside account-controlled trees
  carried.
  Under a trusted account that whole argument loses its premise:
  the folder's ownership protects against a
  substitution the project's sentence says will not happen.
  What it costs:
  a shape check on every bind,
  the
  replacement arms,
  and Way B's and Way E's extra root objects and their lifecycles.
  What removing it would simplify:
  the folder could be made by either side,
  the owner and mode checks would go,
  and the two root-owned ways would need
  no defence for an account that is not hostile.
  F11 still bounds this:
  root ownership does not stop a rename or
  `rmdir` from another mount namespace,
  so dropping the argument buys less than it first appears.
- The claim's identity proof,
  and the orphan scan that replaces it.
  The wrapper removes a folder only where its own
  claim and that claim's recorded identity agree with the folder;
  a folder whose claim is gone is kept and reported;
  `doctor` lists every entry it cannot match to a live clone.
  What it costs:
  the staging claim kind with its own
  place,
  suffix,
  reader and settlement ("The staging claim"),
  the orphan scan,
  the "kept folders" and "claim lost"
  arms of M6,
  and the notice wording for each.
  What removing it would simplify:
  settlement becomes `rmdir` of any
  entry whose component is a live clone's dataset GUID after a clear receipt,
  the claim kind leaves the build,
  and `doctor` prints the folder without proving who made it.
- The stacking defences.
  The post-move check and the rollback it triggers,
  the topmost-mount check before each
  `umount2`,
  M1's stacking arms and M2's substituted-top-mount arm all answer a mount the account stacked with
  `fusermount3`.
  What it costs:
  a second privileged move per misplaced attach,
  an unmeasured failed-rollback route,
  two checks per removal,
  and `doctor` text for a misplaced state.
  What removing it would simplify:
  the removal keeps
  the accepted misplaced-attach rule as the only rollback path and needs no staging-specific check,
  and the mount
  table is read once per call instead of twice.
  The design keeps both checks,
  and M1 and M2 keep their controls.
  The
  third question's answer of 2026-11-19 ("Move it back at once (Recommended)") relies on the post-move check and the
  rollback,
  so taking this entry up reverses that answer too,
  which is the project's to decide.
- The `user-cache` pin.
  A root configuration key,
  a boot-reconcile check and a per-removal check against the dataset's
  source and the mount root's inode exist because a bind made before that dataset mounts lands on the home underlay
  (F12).
  What it costs:
  one new root key,
  one boot step,
  two checks per removal and M5's three arms.
  What removing it
  would simplify:
  no root configuration for staging,
  no boot ordering step,
  and no per-removal source comparison.
  This one is not purely a defence against the account:
  it also catches a mount ordering accident,
  which the trusted
  account sentence does not make impossible,
  so dropping it needs a different answer to the ordering question.
  The
  pin itself got "Veto none (Recommended)" in the same round ("Proposals the owner settled"),
  so this entry reverses
  an answer of 2026-11-19 as well as changing the ordering answer.
- The wrapper's mount-namespace pair and boot-id check.
  The wrapper compares `/proc/self/ns/mnt`'s device and inode
  and the boot id with the handler's recorded ones before it removes a folder on the receipt path,
  and refuses on a
  mismatch there.
  It does not refuse a record from another boot:
  that record is void,
  and the wrapper settles its
  folder on its own mount-table read and `rmdir`'s `EBUSY` instead ("The staged-folder record").
  What it costs:
  two record fields,
  one comparison,
  one refusal,
  the settlement read and M6's namespace arms.
  What removing it would
  simplify:
  the record carries no namespace pair,
  and the wrapper's removal path is one check shorter.
  It also
  catches an accidentally unshared wrapper on the receipt path,
  which is a tooling accident rather than an attack,
  so the sentence alone does not retire it;
  the other-boot path is the one place no such check can run,
  and L13 records
  what that leaves.
- The folder's shape checks.
  The handler refuses a folder that is not owned by the pinned UID,
  not at the mode F1
  records,
  or not empty.
  What it costs:
  a `stat` of a few fields on every bind and the replacement arms.
  What removing it would simplify:
  the handler binds the folder as it finds it,
  which A6 says holds nothing but mounts,
  so no content can be at stake.
- The record's identity check before a sweep acts.
  The sweep re-reads the folder's identity after opening it from the
  handle and refuses on a mismatch.
  What it costs:
  one check per recovery and M6's foreign-namespace substitution
  arm.
  What removing it would simplify:
  the sweep acts on whatever the handle resolves to.
  It is also the backstop
  F29 names for a folder re-made in one transaction group with a reused object number,
  so it is a correctness check
  and not only a defence.

The rest of the design's refusals are not on this list because they answer something other than a hostile account:
a busy mount (F9),
a shared checkout (F5),
a missing capability (F29),
a receipt that never arrives (A5),
and the destroy refusal a mounted dataset gives (F13) all protect the worktree's own data or the caller's own state.

## How the accepted sentences are met

- "Reuse only a verified staging mount on subsequent sweeps" has no work to do for a completed removal under Way A,
  which binds,
  verifies and unbinds within one invocation.
  It does bite for an interrupted one:
  a bind,
  and possibly
  a staged clone,
  outlives that invocation (M6),
  so the staging sweep opens the folder from the recorded handle
  (F29),
  re-verifies the folder's identity and the mount table's rows for the bind's source and parent before it
  acts,
  and reports instead when the handle no longer resolves.
  Way C,
  which keeps a bind across sweeps by
  design,
  verifies it before each move.
- "Test staging setup at boot and refuse shared or replaced staging and checkout mounts until a private setup is
  verified" is met twice:
  at boot reconcile,
  the pin of "Proposals the owner settled" is checked;
  at each removal,
  the handler refuses when the checkout's propagation is not private (the move would fail anyway,
  F5) or when the
  bind it made does not read private in the mount table (F23).
  The spec's wording asks for a boot test;
  this design adds the per-removal test beside it and says which sentence it strengthens rather than replaces.
- "Unmounted" as absence in every namespace holding the source,
  including binds and staging,
  is met by the receipt's
  all-namespace scan and by the wrapper's `rmdir` only after that receipt shows absence on the receipt path (A5),
  with the settlement of a record from another boot as the one removal the receipt does not gate.
- The acceptance item's two halves are met by M1 and M6:
  after a completed removal no mount and no entry remain;
  after an interrupted one,
  nothing under a mounted tree is deleted and the retained mount is tracked and reported.
- "The runtime files are a cache,
  not authority to act;
  rebuild them from live state and durable intent" is met
  for every field of the staged-folder record but one,
  and that field is the departure quoted in "The staged-folder
  record":
  no live state rebuilds the folder's handle once the handler's invocation has ended,
  and the project's
  answer "Record the file handle (Recommended)" accepted that one field ("Answers of 2026-11-19").

## What this proposal does not do

- It adds no decision that the accepted design or the project's answers of 2026-11-19 did not make,
  beyond the ones
  "Choices this revision marks for the project's veto" lists,
  which the project has not seen and may veto.
  The
  answers settled the ways and the questions ("Answers of 2026-11-19"),
  and the proposals they left open are now the
  design ("Proposals the owner settled").
  The ways not taken stay described as alternatives,
  and every measurement
  arm stays owed.
- It runs no VM measurement and no host probe beyond read-only reads of `findmnt`,
  `stat`,
  `zfs list`,
  `zfs get`,
  `rm --help`,
  `/proc/sys/kernel/random/boot_id` and the round's record in the handover.
- It does not design the removal workflow,
  the mount handler's modes,
  the boot unit's ordering,
  the ABI gate,
  the all-namespace scan or the deferred-origin checks.
- It does not change the measurements record,
  the proposal,
  the plan or any wrapper code.

## Revisions

Each revision is named by the first commit that carries it,
whose committer timestamp its entry gives
(`git log --format=%cI`).
A revision that was still changing when its label was written also gives,
in its entry's
body,
the second-precise timestamp of the last commit that changed the revision's text,
because a commit cannot name
its own hash;
a revision of one commit has no such label.
Later commits of one revision amend its text in place,
and the entry says what they add,
so the name stays the revision's first commit rather than its last.

- `a709cd7f58` at `2026-11-19T18:02:34-05:00`:
  the first complete design,
  with its facts,
  ways,
  questions and measurement arms.
- `2258de74d8` at `2026-11-19T18:03:18-05:00`:
  names the plan's statement that the steps after step 9 wait on this
  design.
- `ff0a4019d9` at `2026-11-19T18:53:06-05:00`:
  the first revision,
  answering the gate review with a
  descriptor-anchored unmount and the questions split by creator and lifetime.
- `3972d4bf90` at `2026-11-19T18:53:29-05:00`:
  records the host's user-namespace knobs the design read.
- `0f0f61c15b` at `2026-11-19T19:38:48-05:00`:
  the previous revision,
  answering the first re-check:
  the recorded
  handle a later sweep recovers the folder with,
  the bind's own descriptor,
  the unbind's rule over the copies,
  the
  claim's place beside `v1`,
  the corrected mount-source mechanism,
  and the questions rebuilt as one choice among the
  ways plus three follow-ups.
- `ca9ca049fd` at `2026-11-19T20:25:12-05:00`:
  the second re-check's revision,
  answering it:
  the folder's component
  derived on both sides from the clone's dataset GUID,
  the capability the recovery needs and the units that must keep
  it,
  the retained states split by cause,
  the corrected descriptor facts for a move's destination and for a copy
  with a mount under it,
  the durable staged-folder record that replaces the `/run` bind record,
  the questions rebuilt
  as three that stand alone in a dialog,
  and the readings of decided sentences moved into the veto list.
  Its later
  commits in the same revision add the arms those facts earn:
  a mount the account stacks between the bind and the
  move,
  a copy that carries a mount under it and survives the unbind,
  a sweep run without the recovery capability,
  a sweep of a folder a foreign namespace removed,
  the late mount a private `~/.cache` stops delivering,
  and a folder
  whose claim is gone;
  they also name which axis separates each pair of options in the first question,
  and keep a
  folder whose claim is gone instead of removing it.
- `16bed58b7a` at `2026-11-19T20:48:31-05:00`:
  this revision,
  applying the project's answers of 2026-11-19:
  "Answers of 2026-11-19" with each answer in the project's words and the threat-model sentence quoted,
  "Questions
  the owner answered" in place of the questions with what each answer left untaken,
  "Proposals the owner settled" in
  place of the veto list,
  and the staged-folder record moved beside the folder in `~/.cache` with its name,
  format,
  atomic write,
  readers and lifetime.
  That commit and its later commits also add "Hardening the stated threat model may
  make unnecessary",
  make Way A the design with the rollback of a clone that lands on a stacked mount,
  add the
  pre-call and post-call mount checks and the arms the record's place and the rollback earn,
  and name the design's
  own arms at the end of the measurements.
  Its label is the committer timestamp of `7ce390f69a` at
  `2026-11-19T21:03:31-05:00`,
  the last commit that changed this revision before this label was written,
  because a commit cannot name its own hash;
  the prose checker under
  `~/temp/agent/zfs-staging-under-cache-design-second-revision-gate-recheck-2026-11-19/notes/`
  (scratch,
  deleted on 2026-11-27;
  what this record uses from it is stated here)
  passes on this
  revision and fails on a control copy with planted faults.
- `353d37ad15` at `2026-11-19T21:43:49-05:00`:
  this revision,
  answering the gate review of `e8f7ec4fa6`,
  which found
  no high finding,
  six mediums and seven lows,
  and no change to a decision the project made.
  It gives a successful
  rollback its end state:
  the clone at its slot proven by a fresh walk,
  the bind,
  folder,
  record and claim standing,
  a refusal receipt naming the outcome "misplaced,
  rolled back",
  and the removal blocked again;
  splits the removal's
  order into the passing sequence and the rollback exit;
  and names the same exit for the checked reattach of plan
  step 9 and the cancel of plan step 17,
  with the cancelled-removal receipt the wrapper settles on (A5).
  It settles
  the rollback's destination:
  the slot opened after the move from the recorded parent,
  with `RESOLVE_NO_XDEV`,
  checked against the recorded slot identity,
  moved once,
  and proved by the accepted fresh walk,
  with the third
  question's answer recorded as a second exception to "No implicit remount".
  It orders the two failing scenes so a
  mount stacked on the clone is refused before any parent test,
  because a rollback would carry it,
  and separates a
  failed open or move,
  which leaves the clone staged,
  from a successful move whose proof fails,
  which leaves the
  clone at the slot and reported rather than staged.
  It voids two kinds of record so neither blocks staging forever:
  one whose folder is gone,
  replaced by the handler on the handle's `ESTALE` with no mount row at the folder path,
  and one from another boot,
  settled by the wrapper on its own mount-table read and `rmdir`'s `EBUSY`.
  It corrects the
  leftover that made the handle outlive a boot,
  states the descriptor kind the `mount_fd` and the directory `fsync`
  need and why the no-capability arm cannot prove it at `v6.8`,
  fixes the stale claim that the handover paragraph is
  uncommitted,
  scopes "Veto none" to the four items it names,
  lists the three departures,
  corrects the ranking clause
  that every way now shares,
  names the answers the two hardening entries would reverse,
  and adds the record's read
  and write rules.
  It also rechecks every plan citation against `main`'s plan without changing one,
  and adds
  "Choices this revision marks for the project's veto" for the behaviour the project never chose.
  Its label is the
  committer timestamp of `1ae91c7351` at `2026-11-19T21:56:48-05:00`,
  the last commit that changed this revision's
  text before this label was written,
  because a commit cannot name its own hash;
  the prose checker under
  `~/temp/agent/zfs-staging-under-cache-design-second-revision-gate-recheck-2026-11-19/notes/`
  (scratch,
  deleted on 2026-11-27;
  what this record uses from it is stated here)
  passes on this
  revision and fails on a control copy with planted faults.
- `500e3d71d8` at `2026-11-19T22:36:35-05:00`:
  this revision,
  answering the gate re-check of `9f1e0c9087`,
  which
  found no high finding,
  two mediums and seven lows,
  and no change to a decision the project made.
  Every finding was
  accepted and fixed,
  and none was dismissed.
  The other-boot settlement reaches the places that still refused on a
  different boot id:
  A1,
  A5,
  the writer's namespace bullet and the hardening entry state the receipt path,
  and a record from another boot is settled on the wrapper's own mount-table read with `rmdir`'s `EBUSY` as the second
  guard,
  which is also what catches a binding invocation that bound the folder after that read.
  The record section
  gives its rules one precedence,
  the boot id first and on its own,
  then the handle for a current-boot record,
  then the identity comparison;
  it says which invocation writes and that a sweep is a non-binding pass.
  The gone-folder
  record's void test is the handler's alone,
  the wrapper unlinks no record of its own for it,
  and the section states
  that `ESTALE` is necessary and not sufficient,
  that the path-keyed mount-row guard carries the safety,
  which narrow
  scene that leaves open,
  and that widening the guard is an option in the veto entry for a record whose folder is
  gone.
  A limit,
  L13,
  records the unshared wrapper the other-boot path cannot catch.
  Each record state that had no
  exit now has one:
  the renamed live folder through the sweep and the wrapper's identity scan,
  the binding invocation that meets an
  other-boot record,
  a failure that is not `ESTALE`,
  and the litter a crash between `rmdir` and `unlinkat` leaves.
  The rollback is recorded both as a second exception and as the accepted "Misplaced attach" rule applied within one
  invocation,
  with the project asked to amend the sentences that say one exception or to say the rollback is outside
  that default;
  the veto section gained that question;
  the entry for the rollback's destination and proof gained a
  third option that proves by the fresh walk alone;
  the entry for the stacking scene gained the combined case named as
  the answered one and its scene boundary put to the project;
  and the entry for a record whose folder is gone gained
  the widened guard as an option;
  and every ranking now gives a reason per adjacent pair.
  M1's slot-at-the-open arm is
  corrected,
  the rollback proof is said to detect a landing rather than prevent it,
  and a new arm stacks a mount
  between the bind and its propagation change,
  which is why the rollback needs an unshared parent.
  M1's stacking arms
  are named one to one where the Way A list names them;
  M6's no-capability arm says what it expects at `v6.8` and at
  `v7.3`,
  and an M6 arm covers a binding invocation that meets an other-boot record.
  Two citation drifts are corrected
  (`do_lock_mount` to `:2498`,
  `zpl_export.c:130` to `:131`),
  `Sources read` no longer points at deleted scratch and
  names `fs/file.c`,
  `fs/sync.c` and the `fs/fhandle.c` lines,
  and the option text is quoted from `16e46d6f49`.
  The revision-history lead and the "Questions the owner answered" lead say what their entries are.
  Every plan and
  proposal citation was re-checked against `main` at `59152e567b` and none changed.
  Its label is the committer
  timestamp of `367ac87e1a` at `2026-11-19T22:49:35-05:00`,
  the last commit that changed this revision's text before
  this label was written,
  because a commit cannot name its own hash;
  the prose checker kept in
  `~/temp/agent/zfs-staging-under-cache-design-fourth-revision-narrow-check-findings-fixed-2026-11-19/keep/`
  (scratch,
  deleted on 2026-11-27;
  what this record uses from it is stated here),
  with
  copies of its output for this revision and the planted-fault control,
  moved there from the scratch folder that run
  used,
  passes on this revision and fails on a control copy with planted faults.
- `146bc62e42` at `2026-11-19T23:25:49-05:00`:
  this revision,
  answering the narrow check of `f2e2f551fe`,
  which
  found no high finding,
  one medium and eight lows,
  and no change to a decision the project made.
  Every finding was
  accepted and fixed,
  and none was dismissed.
  The veto section now says what the project is asked:
  option (c) of
  the rollback entry states that it keeps both halves of the accepted "prove both" proof and drops only the
  writer's parent-row comparison,
  so a veto can still take it (the next revision's entry corrects that claim:
  (c) loses the accepted first half in the one scene where the halves part,
  which makes it the project's decision);
  the stacking entry states the combined-scene refusal as the design's reading of the accepted "retaining and
  reporting it only if rollback fails",
  which departs from
  the answer's label "Move it back at once",
  and names rolling back anyway as that label's literal reading;
  and the
  scene boundary becomes its own question,
  with options and a reason per adjacent pair,
  named by the lead and by
  "Questions the owner answered".
  The rollback's classification is now the accepted "Misplaced attach" rule applied
  within the invocation that made the move,
  the reading under which the recorded "Keep,
  one exception
  (Recommended)" and the sentences that say one exception stay true;
  its entry marks that reading for the project's
  veto with "veto none" as the default,
  and a veto takes the second-exception reading,
  which amends those
  sentences.
  The `ESTALE`-means-gone sentence states the pair of tests the record section gives;
  the receipt-only
  sentences and the Way A bullet say the receipt path,
  with the other-boot settlement as the one removal it does
  not gate;
  A1 reads an other-boot record as void;
  the list of who voids a record gains the binding invocation's
  boot-id void;
  a record with no handle is the malformed case the read rule names,
  with its exit;
  and M6's
  no-capability arm gains a binding invocation meeting a current-boot record.
  L14 records the folder identity's
  device as ZFS's anonymous per-mount number,
  inherited from the accepted device-and-inode records,
  says that a
  changed number makes the other-boot settlement fail closed and leaves the orphan to the administrator,
  and M6's
  device-across-a-reboot arm settles it.
  The stacking rule and its M1 arm say the clone's attach propagates in that
  window,
  so the host table holds more than one row for it,
  and the arm records the bind's parent row.
  L13 and the
  record section scope the unshared-wrapper exposure to a private copy of `user-cache` that predates the bind,
  and the other-boot veto entry points at L13.
  L2,
  F29 and "Sources read" carry the `v7.3` citations the text makes and
  no others.
  Every plan and proposal citation was re-checked against `main` as it now stands:
  no quoted sentence
  moved,
  and one quote lost a period it had added inside the quotation.
  Its label is the committer timestamp of
  `7c17fb2766` at `2026-11-19T23:29:30-05:00`,
  the last commit that changed this revision's text before this label
  was written,
  because a commit cannot name its own hash;
  this entry was written at
  `2026-11-19T23:29:39-05:00`.
  The prose checker kept in
  `~/temp/agent/zfs-staging-under-cache-design-fourth-revision-narrow-check-findings-fixed-2026-11-19/keep/`
  (scratch,
  deleted on 2026-11-27;
  what this record uses from it is stated here),
  with
  its output for this revision and the planted-fault control,
  passes on this revision and fails on the control,
  and the citation checker finds every one of its checks in `main`'s plan and proposal;
  its output and quote list are
  kept beside the prose checker,
  and its script,
  which lived only in that round's scratch,
  is kept in the next
  revision's `keep/`.
- `19bb36fe11` at `2026-11-20T00:03:37-05:00`:
  this revision,
  answering the diff-only gate check of `94bcd5c53e`,
  which found no high finding,
  one medium and ten lows,
  and no change to a decision the project made.
  Every finding
  was accepted and fixed,
  and none was dismissed.
  The rollback entry's option (c) no longer claims it keeps both
  accepted halves:
  the accepted first half needs the parent-row clause as well as the source-and-root clause,
  so (c),
  which drops the parent clause,
  loses that half where the account stacks a mount at the slot between the open and the
  move,
  and both of its clauses pass the clone that landed there.
  Choosing (c) therefore relaxes the accepted "prove
  both" in that scene,
  which amends an accepted sentence,
  so it is marked the project's decision rather than a veto of
  a writer's addition,
  and the veto lead names it beside the two entries that already stand apart.
  The scene-boundary
  question has no default any more:
  silence would record a project answer the project never gave,
  so the question
  stands open to be answered with the acceptance,
  and each option gives the behaviour it leaves and the stacking
  entry's option it coincides with,
  its (c) being that entry's (b).
  The no-implicit-remount entry gives option (a) its
  cost,
  the default's recorded race reason,
  and points at the answer in "The private bind".
  The rollback's end-state
  paragraph credits the first asking's option text to that asking and its outcome to that text,
  which the plain-words
  asking did not restate.
  The `ESTALE` consequence is what may remain,
  a detached mount that only its holders ending
  frees or a live mount under another name that stays busy until something unmounts it.
  The propagation rule and its
  M1 arm name the peer group of the account's mount,
  and the refused rollback leaves the staged state with its copies
  beside it.
  The pin entry is the one place that names the fields every check compares,
  the dataset's source and the
  mount root's inode,
  says which ambiguity that settles,
  says the device is recorded and never compared,
  being the anonymous minor L14 names,
  so no mount ID and no device gates a durable key,
  and marks the field set as the
  writer's,
  open to the project's veto;
  the ordering paragraph,
  the `EXDEV` paragraph,
  the Way A bullets,
  M5 and the
  hardening entry follow it or point there,
  and M5 gains a mismatched-inode arm.
  L14 says the device-across-a-reboot
  arm settles the record's field and runs a staging step as well,
  and the other-boot entry points at L14 beside L13.
  M6's no-capability binding invocation starts from the state a handler killed between the record's write and its
  first bind leaves.
  "Sources read" gains `fs/super.c` and `zfs_vnops_os.c`.
  Four paragraphs are rewrapped at their
  phrase boundaries and a stray blank line leaves the revision list.
  The fifth revision's entry marks the claim this
  corrects,
  and its checker sentence says where the citation scripts are kept.
  The round's commits before this entry
  are `19bb36fe11` at `2026-11-20T00:03:37-05:00`,
  `7eaca7debd` at `2026-11-20T00:04:20-05:00`,
  `78d5da9cfb` at `2026-11-20T00:06:44-05:00`,
  `19ee82fb11` at `2026-11-20T00:08:10-05:00` and `738067398d` at
  `2026-11-20T00:13:36-05:00`.
  Its label is the time this entry was written,
  `2026-11-20T00:14:25-05:00`,
  because a
  commit cannot name its own commit;
  the entry names every commit the round made before it instead.
  The prose checker
  and the citation checker are both kept in
  `~/temp/agent/zfs-staging-under-cache-design-fifth-revision-diff-check-findings-fixed-2026-11-20/keep/`
  (scratch,
  deleted on 2026-11-27;
  what this record uses from it is stated here),
  with their outputs,
  the citation quote list and the planted-fault control:
  the prose checker passes on this
  revision and fails on the control,
  and the citation checker finds all of its checks in `main`'s plan and proposal.

## Sources read

- Linux,
  upstream tag `v6.8`,
  files fetched by URL at that tag:
  `fs/namespace.c`,
  `fs/namei.c`,
  `fs/pnode.c`,
  `fs/open.c`,
  `fs/dcache.c`,
  `fs/proc/fd.c`,
  `fs/proc/base.c`,
  `fs/proc_namespace.c`,
  `fs/exportfs/expfs.c`,
  `include/linux/exportfs.h`,
  `include/linux/namei.h`,
  `include/uapi/linux/mount.h`,
  `fs/file.c`,
  `fs/sync.c`,
  `fs/super.c` and `fs/fhandle.c`.
  The `fs/fhandle.c` lines this design cites are `:15` to `:75`,
  `:97` to `:113`,
  `:118` to `:135`,
  `:142` to `:165`,
  `:170` to `:186`,
  `:235` and `:258` to `:266`.
  At `v7.3`,
  also read at that
  tag,
  they are `:170` to `:197`,
  `:265` to `:282`,
  which carries the `ESTALE` normalization in
  `do_handle_to_path`,
  `:317` to `:362` and `:384` to `:392`,
  and they are what the host kernel's order of the
  capability and descriptor tests rests on (M6,
  F29).
  The `v7.3` `fs/namespace.c` line this design cites is `:3789`
  to `:3790`,
  the shared-parent refusal the rollback meets ("The private bind").
- OpenZFS,
  tag `zfs-2.4.4`,
  commit `71a9f9578616a90c3c14bb59629fb4d31bfd68d1`:
  `module/os/linux/zfs/zpl_super.c`,
  `module/os/linux/zfs/zfs_vnops_os.c`,
  `module/os/linux/zfs/zfs_vfsops.c`,
  `module/os/linux/zfs/zpl_export.c`,
  `module/zfs/dsl_dataset.c`,
  `module/zfs/dsl_destroy.c`,
  `cmd/zfs/zfs_main.c`.
- This repository's `main`,
  against which every plan and proposal citation here was re-checked:
  the earlier
  revisions checked them at `59152e567b`,
  and this one re-read `main` at `8b1cec7883`,
  where the plan has gained four
  lines at its container-base paragraph and the proposal is unchanged,
  so the plan's later line numbers moved and no
  sentence the design quotes did.
  [decision][decision],
  [proposal][proposal],
  [measurements][measurements],
  [plan][plan],
  and `AGENTS.md`.
  The branch's merge base with `main` is `73eaad0846`,
  so this branch does not carry
  `main`'s later commits.
  The round's answers were read on 2026-11-19 from
  `doc/handover/cli-git-rust-implementation.md` in `main`,
  the paragraph beginning `THE ROUND WAS ASKED`,
  committed at `c55ab25eb4`.
- Wrapper code:
  `package/git-policy/cli/src/native/subvolume/fs_beneath.rs`,
  `package/git-policy/cli/src/native/process/open_file_of_a_descriptor.rs`,
  `package/git-policy/cli/src/native/process/process_use.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim_reaping.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim_swept_files.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_selection.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_journal.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_journal_removal.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_recovery.rs`,
  `package/git-policy/cli/src/native/worktree_copying/worktree_copy_unreadable_records.rs`,
  `package/git-policy/cli/src/native/service/wait_ceilings.rs`.
- The measurement harness items 3 and 4 ran:
  `guest-probe.py` in `~/temp/agent/zfs-measurements-owed-before-acceptance-2026-11-18/keep/`
  (scratch,
  deleted on 2026-11-27;
  what this record uses from it is stated here),
  read for the staging bind's creation and
  the unmount calls.
- This host,
  read-only,
  2026-11-19:
  `findmnt --output TARGET,SOURCE,FSTYPE,PROPAGATION --target /home/user/.cache`,
  `findmnt --list --noheadings --output MAJ:MIN,FSTYPE,TARGET`,
  `stat --format '%n %i %U %a' /home/user/.cache`,
  `stat --format '%n %A %U' /usr/bin/fusermount3 /usr/bin/fusermount`,
  `rm --help`,
  `zfs list -H -o name,mounted,mountpoint,canmount,com.sun:auto-snapshot zpcachyos/nosnap/user-cache`,
  `zfs get -H -o property,value,source mountpoint,canmount,mounted zpcachyos/nosnap`,
  and `cat` and `stat` of
  `/proc/sys/kernel/random/boot_id`,
  whose value is not recorded here.

## Links

[decision]: ../decision/cli-git-zfs-worktree-design.md
[proposal]: cli-git-zfs-worktree-design-proposal.md
[measurements]: cli-git-zfs-measurements-owed-before-acceptance.md
[plan]: cli-git-zfs-worktree-implementation-plan.md
[decided-defaults]: cli-git-zfs-worktree-design-proposal.md#decided-defaults
