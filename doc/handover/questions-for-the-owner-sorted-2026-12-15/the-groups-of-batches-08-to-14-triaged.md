# Parked questions of batches 08 to 14 triaged (2026-12-15)

This file triages the groups of batches 08 to 14 of the sorted owner questions file,
reading each cited entry at its source lines and checking it against the tree and records of 2026-12-15.
It is unapproved and non-final.
A Pi run on the project's writer wrote it,
and nobody has checked it.

## Counts

- `ask`:
  8
- `settled by a rule`:
  3
- `settled by a record`:
  12
- `a pick with the veto open`:
  17
- `overtaken`:
  1
- There are 26 groups,
  split into 41 classified parts under 11 group headings;
  the counts by class are counts of those parts,
  and the group headings follow the batches file's order.

### Group 29

Class:
`settled by a record`

The owner answered on 2026-12-02 with "One fault at a time (Recommended)" that a `cargo-shadow` state
needing two or more separate faults at once is written into the `README.md` as a limit and gets no round,
with the cost named as a rebuild,
which settles both states
(`lines-5577-to-8296.md` lines 6886 to 6899;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6428-6434`).

### Group 30

Class:
`settled by a rule`

Rules `SZ1` to `SZ3` settle both forced-acts states:
nobody has met either,
and what is lost is an earlier act's lines or two small files per clone,
so each gets its stated limit and no round
(`lines-5577-to-8296.md` lines 6906 to 6928).
The owner's journal choice of 2026-11-22 stands,
and round E2 writes one journal entry per removal that ended a process
(`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md:105-113`).

### Group 31

Class:
`settled by a record`

The three clock states are accepted as stated limits by the owner's answer of 2026-12-01,
and the clock-flag proposal is closed with no change by the session on 2026-12-02
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5316-5361`,
`:6519-6523`).
The automount lookup and the mount-table-only pass are stated in `package/cargo-shadow/cli/README.md:2916-2989`,
and the issue 6879 mark descriptor merged as `7c9819b687`.

Class:
`a pick with the veto open`

The scope start's mark takes the lowest free descriptor from 3 to 9
(`package/cargo-shadow/cli/README.md:1802-1880`,
merge `7c9819b687`),
while issue 6849 stays open for the descriptor choice;
undoing it takes changing the mark's descriptor choice or returning to another way to write the mark
(`lines-5577-to-8296.md` lines 6937 to 6954).

### Group 32

Class:
`ask`

Question header:
`Weigh task`

Context:
A two-force ZFS removal weighs the tasks of a holder namespace to decide which holders it ends.
When the kernel refuses one task's mount-namespace link or control-group line,
the removal now goes on,
does not signal that task,
and prints a line naming the task,
the file the kernel refused,
and the kernel's answer
(issue 6821,
merge `516f2eac75`;
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_the_act_weighs.rs:240-244`).
The gate reader of 2026-12-01 recommended stopping the removal instead,
and the record leaves the owner's veto as the choice between going on with the line and stopping
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5761-5786`).

Options:

- Refuse the removal when a task cannot be weighed:
  the refused read stops the removal before the act ends or unmounts anything,
  adding a refusal that names the task,
  file and kernel answer for good;
  it guarantees every candidate was weighed and prevents the last destroy failing busy after history is gone,
  but adds a refusal for a kernel read the wrapper could not make,
  against the owner's direction declining a refusal for the neighbouring scan state,
  and leaves such removals stopped for a person.
- Go on with the line,
  the current pick:
  the removal continues,
  does not signal the unweighed task,
  and reports the task,
  file and kernel answer for good;
  it changes nothing currently ended,
  unmounted or destroyed and adds only the line,
  matching the owner's same-day choice for scan unfinished reads,
  but gives up any check that every candidate was weighed,
  so if the unweighed task kept the clone the last destroy can fail busy after the history is gone.

Ranking:
refuse first,
then go on with the line.
Refusing delivers the proof that every candidate was weighed and avoids destroying history before a busy destroy;
going on with the line adds no refusal and changes nothing ended today but gives up that proof.

Sources:
`lines-5577-to-8296.md` lines 7362 to 7372;
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5761-5786`;
`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/the_tasks_the_act_weighs.rs:240-244`.

### Group 33

Class:
`settled by a record`

The owner chose option `B: keep the rule, accept the limit (Recommended)` on 2026-12-01
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4829-4837`),
and the mend applying that rule to a workspace reached through a bind merged as `faa9d91cd6`
(`lines-5577-to-8296.md` lines 7398 to 7412).

### Group 34

Class:
`settled by a record`

The owner's chosen "Cheapest that fits" text keeps sizes whose vCPUs and memory are both at least the ask
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:361-376`),
and the planning page records that the owner answered "the numbers mean at least" on 2026-11-28
(`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md:1463-1470`);
the later note calling it unanswered (`mvm-gains...:388-392`) conflicts with those two.

Class:
`ask`

Question header:
`GPU picks`

Context:
The owner wrote "Please don't pick GPU?"
on 2026-11-28 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:226`),
and the same record lists "no GPU size is ever taken",
built as a list of the five general families,
as open to the veto and not answered (`:388-392`).
Today the tree keeps seven family tokens,
`b2`,
`b3`,
`c2`,
`c3`,
`d2`,
`r2` and `r3`
(`package/mvm/cli/src/backend/ovh/flavor-families.ts:68-75`),
and leaves out GPU and accelerator families,
storage-shaped `i1`,
bare metal,
other-OS families and unknown families
(`package/mvm/cli/README.md:731-760`).
That keep list applies to sized create,
numberless create and clone,
while `--server-type` or `MVM_OVH_FLAVOR` still takes any family named outright (`package/mvm/cli/README.md:762-768`).
The choice changes which families `mvm` may pick without being told a size and therefore which billed machines it may make.

Options:

- Keep the keep list,
  the current build:
  only families `b2`,
  `b3`,
  `c2`,
  `c3`,
  `d2`,
  `r2` and `r3` are candidates without a named size,
  and any unknown or later-added family is refused rather than booted unseen;
  it keeps GPU and special families out even when one is the only in-stock size that fits,
  but refuses a region whose only fitting size is outside the list.
- Leave out only known GPU and accelerator families:
  every other Linux family becomes a candidate;
  it keeps today's known GPU families out and admits storage and other general Linux families,
  but a GPU family OVHcloud adds later under a name not on the drop list could be picked,
  against the owner's words and the "no GPU size is ever taken" sentence.
- Take any in-stock family when no kept family fits:
  a create falls back to another family when the keep list has no size in stock;
  it lets a create succeed in a region the keep list would refuse,
  but it can pick a GPU or unseen special family when that is the only size in stock.

Ranking:
keep the keep list first,
leave out only known GPU families second,
any-family fallback third.
The keep list refuses a GPU family added later unseen,
while a drop list cannot know its name;
the drop list still keeps known GPUs out,
while the fallback can pick a GPU or unseen family whenever it is the only size in stock.

Sources:
`lines-8297-to-10840.md` lines 9364 to 9372;
`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:226,388-392`;
`doc/planning/mvm-create-takes-vcpus-and-memory-and-picks-a-size.md:1067-1077`;
`package/mvm/cli/src/backend/ovh/flavor-families.ts:68-75`;
`package/mvm/cli/README.md:555-562,731-768`.

### Group 35

Class:
`settled by a rule`

Rule `SZ1` settles the four ways:
no production code calls the reader that gives up on a parent past about 205 clones in this build
(`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/forced_arm_numbers.rs:102-118`;
`package/git-policy/cli/SPEC.md:7184-7192`),
and a missed window loses nothing but leaves the plan as non-force work for a later trigger,
so the limit gets its stated sentence beside `GIVE_UP_HEARTBEATS` and no round;
no constant changes
(`lines-8297-to-10840.md` lines 9387 to 9399;
`doc/planning/cli-git-zfs-step-22-guest-half-measurements.md:566-603`).

Class:
`a pick with the veto open`

The forced act's six code picks of merge `e151e12464` stand:
the `Option`/`RefusedClock` shape,
the window statement beside `GIVE_UP_HEARTBEATS`,
named constants for the record's figures,
the rewritten window control,
seven extra files corrected,
and the changed guest-arm assertion that was not run;
undoing any takes changing the shape or statement and running that arm
(`lines-10841-to-13138.md` lines 12801 to 12860).

### Group 36

Class:
`a pick with the veto open`

The ZFS shutdown pass keeps the five picks of merge `871e0be314`:
it compares no live dataset GUID with the recorded one,
removes a readiness record the route's reader refuses while refusing a directory the route did not make,
withdraws the record and publishes no second one,
names a busy mount's holder by mount namespace and never by process,
and unmounts from the descriptor opened without crossing the slot's mount after the clone's descriptor is dropped,
standing in `package/git-policy/cli/README.md:4035-4075`,
`package/git-policy/cli/SPEC.md:10631-10687` and the shutdown pass sources;
undoing any takes restoring the alternative the entry names,
or changing the spec and code where it names none
(`lines-8297-to-10840.md` lines 9416 to 9430).

### Group 37

Class:
`settled by a record`

The owner chose "Keep all three (Recommended)" on 2026-11-28,
keeping under two forces the four proof checks:
transferred history,
origin-side hit,
deferred-origin checks and holder scans
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1112-1134`;
`package/git-policy/cli/README.md:2793-2798,2824-2834`).

Class:
`settled by a record`

The owner's "Two force does everything.
One force - you pick."
and "Follow Git for four" answers set the one-force gradation,
and the README states that one force passes Git's cleanliness refusal
while no force refuses it
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:284-300,355-380`;
`package/git-policy/cli/README.md:2800-2823`).

Class:
`a pick with the veto open`

One force refuses at an unexplained bookmark and two forces pass,
naming each bookmark that went,
merged as `7de9ae6c12` and stated in `package/git-policy/cli/README.md:2814-2817`;
the record calls it the session's pick open to the owner's veto,
and undoing it takes waiving the rule whenever a force is given or changing its count
(`lines-8297-to-10840.md` lines 9491 to 9493;
`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:360-392`).

Class:
`settled by a record`

A spelling Git itself refuses counts as no force,
the recorded rule stated where the README counts
each spelling as Git counts it (`package/git-policy/cli/README.md:2732-2736`,
merge `7c4962988d`;
`lines-8297-to-10840.md` line 9494).

Class:
`settled by a record`

A clone mounted somewhere that is no staging folder stays Git's with or without force;
the README states it is left to Git because no answer names it
(`package/git-policy/cli/README.md:3059-3062`,
merge `7c4962988d`;
`lines-8297-to-10840.md` lines 9495 to 9497).

### Group 38

Class:
`ask`

Question header:
`MVM refusals`

Context:
Two merged mvm rounds govern clone and create size options,
and `mvm` creates machines that spend the owner's money.
Today a cloud clone refuses `--server-type` before reading the source,
and `create --from` refuses `--server-type` before reading the source
(`package/mvm/cli/README.md:265-277,572-577`).
A region with no kept family in stock is refused rather than given a size of another family (`:568-571`).
A refusal names only the ways the calling command has:
`mvm create` and `mvm sizes` parse `--server-type`,
while `mvm run` does not,
so a run's refusal names `MVM_OVH_FLAVOR` alone (`:282-293`).
The libvirt backend ignores `--server-type` on every command,
a clone included (`:278-280`).
The entry records the branch's choices and leaves the wording and these questions open
(`lines-8297-to-10840.md` lines 10158 to 10247;
`lines-14740-to-16512.md` lines 15690 to 15771).

Decision 1,
numberless `create --image windows` in a region whose only in-stock sizes are other-OS families:

- Refuse the create,
  the current branch:
  the region's sizes are all outside the kept list,
  so the create exits nonzero and tells the person to name a size;
  it keeps one kept-family rule on every path and creates nothing,
  but a numberless Windows create in such a region must now name its size.
- Take the smallest size and let OVHcloud refuse the boot,
  as `main` did:
  the create sends a size from the other-OS family and lets the provider judge the image;
  it serves a numberless Windows create where OVHcloud boots it,
  but gives up the single family rule and needs a second narrower list beside `isKeptFlavor`.

Ranking:
refuse first,
take the size second.
Refusing keeps one kept-family rule and tells the person the size word;
taking the size serves the request but gives up that rule and may only reach a boot refusal.

Decision 2,
`create --from` with `--server-type`:

- Refuse it,
  the current branch:
  the option cannot be honoured by a clone whose disk is the source's,
  so the create stops before reading the source;
  it tells the person `MVM_OVH_FLAVOR` names a clone's size,
  but refuses a command that gave the option rather than ignoring it.
- Drop it silently:
  the clone proceeds at the source's size;
  it never refuses the option,
  but makes a person think a named size was honoured when it was ignored.

Ranking:
refuse first,
drop silently second.
Refusing stops a wrong expectation and names the accepted size word;
dropping silently hands the person a machine of the source's size without saying the option went.

Decision 3,
what a numberless `run` refusal names:

- Name only the ways the calling command has,
  the current branch:
  `mvm run` names `MVM_OVH_FLAVOR` alone while create and sizes name `--server-type` or the variable;
  it names no option the command rejects,
  at the cost of the caller telling the create path which option it parses.
- Name only `MVM_OVH_FLAVOR` everywhere:
  every refusal would carry the same variable word;
  it is short and uniform,
  but under-names create's accepted `--server-type`
  and costs plumbing the calling command's remedies through the backend interface.

Ranking:
name only the calling command's ways first,
name only the variable second.
The current wording avoids handing a person an unknown option and a second try;
one variable word hides `--server-type` where the command accepts it and needs the remedies threaded through the backend.

Decision 4,
libvirt clone with `--server-type`:

- Keep ignoring it,
  the current pick:
  libvirt ignores `--server-type` on every command and its help says so;
  it keeps one rule across libvirt commands,
  but a person naming a size for a libvirt clone is still dropped silently.
- Refuse it on a libvirt clone too:
  the clone stops with a refusal for an option libvirt ignores everywhere else;
  it stops the silent drop,
  but makes `create --from --server-type` differ from `create --server-type`
  on the same backend and adds a refusal for an option libvirt does not use.

Ranking:
keep ignoring first,
refuse on the libvirt clone second.
Ignoring keeps libvirt's one rule and its help sentence true;
refusing stops a silent drop but introduces a refusal for an ignored option and splits the create forms.

Decision 5,
refusal wording:

- Leave the round's wording,
  the current build:
  the phrases and the two changed clauses stay as built;
  they are built and read in both positions.
- Replace the two clauses named open:
  the owner supplies replacement text for "without being told a size" and "a size mvm picks without being told one",
  and the build updates refusal strings and tests;
  it would read in the owner's words,
  but no replacement text exists yet and both positions must still read correctly.

Ranking:
leave the wording first,
replace the clauses second.
The current clauses are built and cover both positions;
replacement has no proposed text yet and must preserve both readings.

Sources:
`lines-8297-to-10840.md` lines 10158 to 10247;
`lines-14740-to-16512.md` lines 15690 to 15771;
`package/mvm/cli/README.md:265-293,555-577`.

Class:
`a pick with the veto open`

The built picks stand:
a cloud clone refuses `--server-type` before reading the source,
a run tells the create path which option it parses rather than gaining `--server-type`,
the refusal lives at the first statement of each cloud clone,
the caller states the option it parses,
`ephemeralRun` passes no flag,
the sizes ask carries the flag,
the MCP `create_vm` refuses `server_type` beside `from`,
the fixture's default flavor id is `d2-2`,
and `FlavorFit` keeps `leftOut` and `largestLeftOut`
(merges `5a8ef429e1` and `8a051bfaaa`;
`package/mvm/cli/README.md:261-293,574-577`);
undoing any takes changing its placement,
parameter or refusal class in the code and docs
(`lines-8297-to-10840.md` lines 10158 to 10247;
`lines-14740-to-16512.md` lines 15690 to 15771).

### Group 39

Class:
`ask`

Question header:
`Price note`

Context:
The decision record's owner-chosen example says `--vcpus 2 --memory 6` ends on `d2-8` at CA$0.0596 per hour,
which is the instance row
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:370`).
The build now prints 0.06392 CAD per hour for that ask,
counting the instance,
its public IPv4 address and its local storage,
excluding tax (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:754-764,784-785`;
merge `e2c95d5529`).
The round may not edit `doc/decision/`,
so the example stands as written,
and the owner may want it amended
(`lines-8297-to-10840.md` lines 10248 to 10319).

Options:

- Keep the quoted example and add a correction note:
  line 370 stays as the owner's 2026-11-28 text,
  and a note below names 0.06392 CAD per hour as the whole hour
  and says the record's figure was the instance row;
  it preserves the quoted answer and gives the current figure,
  at the cost of two figures a reader must reconcile.
- Amend the example's figure in place to 0.06392 CAD per hour and say whole hour:
  the record carries one current figure,
  but the owner's quoted chosen text is rewritten
  and the history of the chosen answer is no longer verbatim.
- Leave the example as written with no note:
  nothing changes,
  but the record keeps a figure the build contradicts and a reader of the money decision is misled.

Ranking:
keep the quote with a correction note first,
amend the figure second,
leave it third.
A kept quote with a note preserves the owner's words and states the current figure;
amending removes the stale figure but rewrites the quoted answer;
leaving it changes nothing but leaves the record contradicting the build.

Sources:
`lines-8297-to-10840.md` lines 10248 to 10319;
`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:361-376,754-764,784-785`.

### Group 40

Class:
`settled by a record`

The owner chose "Provider's label,
printed truly (Recommended)" on 2026-11-28,
whose text changes the create line to say what the size holds with example `8000 MiB (7.81 GiB)`
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:837-853`),
and the current line keeps the catalogue label beside the true figure
(`package/mvm/cli/README.md:397-420`).

Class:
`a pick with the veto open`

The other picks of merge `51fb938ef0` stand:
a twin out of stock leaves its pair out of the walk and the walk goes on;
a clone prints the size it made and whether it is a twin;
`mvm list` still prints the catalogue's number;
and the round waited inside a bounded command for memory room
(`package/mvm/cli/README.md:516-562`;
`lines-10841-to-13138.md` lines 11973 to 12029).
Undoing any takes restoring refusal when a twin is missing,
removing the clone line,
changing `list`,
or not waiting;
the later resource policy uses `beam` on spot capacity only
and provisions no OVH or on-demand instances,
while the `mvm` OVH code and README still stand
(`doc/handover/cli-git-rust-implementation.md:17-21`).

### Group 41

Class:
`a pick with the veto open`

The mount handler's four picks of merge `c1b0dcce71` stand:
the fixture writes the removal's `unmount` intent,
the wrapper's folder step accepts a directory the name holds,
the reader is named in the receipt's `failed-step`,
and `RecoveryOutcome` and `StagedSweep` live in `staged_unmount_recovery_outcome`;
they stand in `package/git-policy/cli/src/making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/staged_unmount_recovery_outcome.rs`
and `.../the_receipts_and_requests_of_a_clone_mount/clone_mount_receipt.rs`,
and undoing any takes restoring the other fixture mount request,
refusing in the folder step,
adding a free-text receipt field,
or moving the two types back
(`lines-10841-to-13138.md` lines 12861 to 12913;
issue 6673 is closed as completed).

### Group 42

Class:
`ask`

Question header:
`Kill cleanup`

Context:
The ZFS fixture recipe asks a cloud provider for a machine under a 120 s create bound.
When the create is killed by that bound or fails after the provider was asked,
the recipe asks `mvm destroy` once and reads the listing until the name is gone or the 360 s removal bound runs out
(`package/zfs/request-to-openzfs-kernel-device/e2e/create-the-machine-step.ts:142`,
`package/zfs/request-to-openzfs-kernel-device/e2e/what-a-failed-create-leaves.ts:193`,
`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:1088`).
Whether a real provider accepts a delete of a machine in `BUILD` state,
and how long that takes,
could not be shown without a real provider.
The current picks ask for the destroy once,
then name the name and command if the listing still shows it,
and keep the destroy step under the 120 s host bound,
below `mvm`'s own 300 s delete wait
(`package/zfs/request-to-openzfs-kernel-device/e2e/host-commands.ts:36`;
`lines-14740-to-16512.md` lines 14762 to 14861).

Decision 1,
provider refuses the delete of a building machine for longer than a minute:

- Ask for the destroy once,
  then name the machine and command,
  the current pick:
  one destroy attempt,
  then a bounded listing read,
  ending by naming the name and the command that removes it;
  it does not keep a billed machine alive through its build,
  and each attempt costs about three API calls,
  but a machine the provider refuses while building stays billed until a person runs the named command.
- Wait out the build and retry the delete:
  the recipe keeps asking until gone or the removal bound runs out;
  it could take the machine once active without a person,
  but each attempt is about three API calls,
  it keeps a billed machine alive through its build,
  and a listing alone does not prove the provider has finished refusing.

Ranking:
ask once and name the machine first,
wait and retry second.
Asking once avoids keeping a billed machine alive through its build and names the exact command;
retrying could remove it automatically but keeps it billed and a listing does not prove the refusal ended.

Decision 2,
the destroy step's bound:

- Raise the destroy step to the removal's 360 s bound:
  one line lets `mvm`'s own 300 s delete wait finish before the recipe stops waiting;
  it confirms the removal instead of killing `mvm` inside its wait,
  but lets the destroy step run up to 360 s.
- Keep the destroy step at 120 s,
  the current pick:
  the step stops sooner,
  but it is below `mvm`'s 300 s wait,
  so the recipe would kill `mvm` inside its wait and report an unconfirmed removal.

Ranking:
raise to 360 s first,
keep 120 s second.
The 360 s bound lets `mvm` finish its own 300 s delete wait and confirm the removal;
120 s kills `mvm` inside its wait and reports an unconfirmed removal.

Sources:
`lines-14740-to-16512.md` lines 14762 to 14861;
`package/zfs/request-to-openzfs-kernel-device/e2e/create-the-machine-step.ts:133-142`;
`package/zfs/request-to-openzfs-kernel-device/e2e/host-commands.ts:36`;
`package/zfs/request-to-openzfs-kernel-device/e2e/what-a-failed-create-leaves.ts:193`;
`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:1088`.

Class:
`a pick with the veto open`

The seven picks of merge `10f266ed43` stand:
removal bound 360 s,
one destroy attempt then a bounded listing read,
the removal outcome carried in one error,
the new code in three modules,
the `all` message saying a failed create removed its own machine,
`mise.toml` gaining `oxlint:paths`,
and the destroy and prepare steps keeping the 120 s bound;
undoing any takes changing that bound,
adding the retry loop,
rethrowing and reporting on standard error,
moving the code back into `run-fixture.ts`,
restoring the old message,
changing the task,
or changing a step's bound
(`lines-14740-to-16512.md` lines 14762 to 14861).

### Group 43

Class:
`a pick with the veto open`

The alpha.21 dependency-file picks stand:
a fixed 4 MiB file bound (`package/cargo-shadow/cli/src/lean_build_trees/dependency_information.rs:82`),
the deadline as the only time bound,
a C compiler's escaping as an extra reading,
a profile directory with no lock file locked,
scanned and timed with the tree skipped,
the trash keeping only names its own claims write,
the count split in two,
`NOT_AN_IMAGE` losing a form
(`package/cargo-shadow/cli/src/lean_podman_real.rs:135`),
and the linter's `--fix` moving line breaks in three Markdown files;
undoing any takes changing its bound,
budget,
escaping,
lock,
trash rule,
count,
image error list or fixer run
(`lines-14740-to-16512.md` lines 14862 to 14922).

### Group 44

Class:
`ask`

Question header:
`MVM floors`

Context:
The owner chose one default of 4 vCPUs and 8 GiB for a numberless `mvm create` on every backend
(`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:738-795`,
committed as `55266bd89e`).
The branch left three questions and made six picks with veto open
(`lines-14740-to-16512.md` lines 15109 to 15215).
Today on cloud backends a caller who writes one of the two numbers has the unwritten floor unconstrained:
`--vcpus 1` asks for one vCPU and sets no memory floor,
and on OVHcloud ends on `d2-2` at 0.02102 CAD per hour
(`package/mvm/cli/README.md:240-259`).
The OVHcloud clone takes the smallest size meeting the floors through an unpriced walk (`:563-567`).
The Hetzner create line names the hour only when the default set the floors (`package/mvm/cli/src/backend/hetzner/size-line.ts:80`).

Decision 1,
a caller who writes one of the two numbers:

- Leave the unwritten floor unconstrained,
  the current pick:
  the backend's own order picks among sizes meeting only the written number;
  it keeps the owner's `--vcpus 1` escape hatch and the cheapest small machine,
  but a one-number ask can buy too little of the other resource.
- Fill the missing number from the default too:
  a caller writing one number gets the default floors for the other;
  it makes a one-number ask impossible to under-size,
  but removes the `--vcpus 1` escape hatch and on OVHcloud would make that ask cost 0.06392 CAD per hour instead of 0.02102,
  about three times as much for a machine the caller asked to keep small.

Ranking:
leave the unwritten floor unconstrained first,
fill it from the default second.
The current pick keeps the cheap `--vcpus 1` machine and the owner's named escape hatch;
filling it prevents under-sizing but costs about three times the hour for a small ask and removes that escape hatch.

Decision 2,
the OVHcloud clone's size order:

- Give the clone the create's price order:
  the clone reads the public catalogue and buys the cheapest size meeting the floors;
  it buys the cheapest machine,
  matching the owner's chosen create order,
  but adds a catalogue read and a second change in the same path.
- Keep the clone's own size order,
  the current pick:
  the clone takes the smallest size meeting the floors in the source's region through an unpriced walk;
  it keeps the old order and reads no hourly price,
  but can buy a dearer machine than the cheapest size meeting the same floors.

Ranking:
give the clone the price order first,
keep its own order second.
The price order buys the cheapest size meeting the floors and matches the owner's create order;
the current order reads no price and keeps the old path but can cost more for the same floors.

Decision 3,
the Hetzner create line for a caller's own floors:

- Name the hour for a caller's own floors too:
  the line reads `GET /pricing` for currency and prints the type's hourly gross price for every sized create;
  it makes the two lines read alike and shows every caller the cost,
  at the cost of one more read per sized create.
- Name the hour only when the default set the floors,
  the current pick:
  a caller who wrote their own floors sees the type's numbers without the hour;
  it saves one read,
  but leaves a caller who names the size without the hourly price and keeps two lines unequal.

Ranking:
name the hour for a caller's own floors first,
keep it only for the default second.
Naming it everywhere shows every caller what the machine costs and makes the two lines alike;
the current pick saves one read but hides the price from a caller who supplied the floors.

Sources:
`lines-14740-to-16512.md` lines 15109 to 15215;
`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:738-810`;
`package/mvm/cli/README.md:240-259,563-567`;
`package/mvm/cli/src/backend/hetzner/size-line.ts:80`.

Class:
`a pick with the veto open`

The six picks of merge `a2d9019e88` stand:
the local backend keeps its own constants derived from the shared floors
(`package/mvm/cli/src/config.ts:104,110`),
the Hetzner line names the hour when the default set the floors,
a clone keeps its own order and only gains the floors,
refusal wording names the default's floors where met first,
`flavorMeetingFloors` lives in `package/mvm/cli/src/backend/ovh/clone-size.ts`,
and the default's phrase is a parenthetical;
undoing any takes changing the constant source,
line,
clone order,
refusal wording,
module placement or phrase
(`lines-14740-to-16512.md` lines 15109 to 15215).

### Group 45

Class:
`settled by a record`

The owner chose "One default:
4 and 8 (Recommended)" for a create without numbers,
recorded 2026-11-28T21:31:52 (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:738-795`),
committed as `55266bd89e`;
the entry's first question is answered by that choice
(`lines-13139-to-14739.md` lines 14459 to 14573).

Class:
`settled by a rule`

`flavors.ts` is 687 lines and over the `max-lines` rule;
rule `MXL` settles that as a defect to split into sibling files or modules re-exporting from `index.ts`,
not an owner question
(`lines-13139-to-14739.md` lines 14459 to 14573;
`package/mvm/cli/src/backend/ovh/flavors.ts`).

Class:
`a pick with the veto open`

The two decisions of merge `bb2ee9dd5f` built with the veto open under the owner's instruction
"Please make any non-destructive options ... yourself ... each stands open to the owner's veto" stand:
when no size meets the ask the create refuses and names three nearest sizes with numbers,
disk,
whole hourly price and which way each is off (`NEAREST_SIZES_NAMED = 3`,
`package/mvm/cli/src/backend/size-request.ts:516`),
and the create's own line and `mvm sizes` show the size and price
(`LISTED_SIZES = 4`,
`package/mvm/cli/src/backend/sizes-listing.ts:27`),
ordered by price on both cloud backends with the marked row following the create;
undoing either takes taking the nearest size instead of refusing,
or removing the list command or create line
(`lines-13139-to-14739.md` lines 14459 to 14573;
`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md:684-728`).

### Group 46

Class:
`a pick with the veto open`

The four remaining picks of merge `6ca683b1f9` stand:
the marker rather than a rewritten claim and `.maker` record,
a refused removal named while the pass goes on,
a record of another boot naming no machine keeping the stage on a host with a machine ID,
and the `chmod -R u+w` advice in `kept_stage_words` and the swapped-settlement line;
they stand in `package/git-policy/cli/README.md:8850-8935`,
`.../copying_ignored_files_into_a_stage/worktree_copy_stage_reaping_proof_and_words.rs:224`,
`.../copying_ignored_files_around_one_git_command/worktree_copy_stage_claim_reaping_of_a_claim.rs:217-241`,
and `.../copying_ignored_files_into_a_stage/worktree_copy_stage_maker_standing.rs:210`;
undoing any takes returning to rewritten claim and `.maker` records,
ending the command at a refusal,
reading such a `.maker` as `Gone`,
or leaving `rm -r` alone
(`lines-14740-to-16512.md` lines 16186 to 16240).

Class:
`overtaken`

The shared-rule pick named `package/git-policy/cli/src/native/process` and `.../native/landing`,
and both folders are gone under `origin/main`;
the split sweep `3284e2bb3e` moved every source file,
and the shared rule stands at new paths under `copying_ignored_files_...` and
`waits_logs_names_and_checksums_used_everywhere/.../service_index_identity.rs` (`lines-14740-to-16512.md` lines 16186 to 16240).

### Group 47

Class:
`settled by a record`

The owner's measure of 2026-11-12 allows a commit to add the larger of 5 s and twice real Git's own time
(`package/git-policy/cli/bin/native-perf-judge.ts:22-32`),
and the 20,000-correction shape after merge `1b06cb8a24` ran at 2.9155,
2.9507 and 2.8689 of real Git,
inside the bound in all three rounds
(`package/git-policy/cli/doc/the-one-pack-staging-measured-in-three-arms-2026-12-07-evidence/the-machines-log-of-run-7-2026-12-07.txt:880-882`),
so the bound stands for that shape (`lines-1-to-2906.md` lines 224 to 235).

### Group 48

Class:
`a pick with the veto open`

The line for a worktree kept for a hidden process names every process that keeps it,
decided by the session on the split after the control proved the old line named only the first hidden process;
the tests at `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_worktree_removal_held_commit_tests.rs:2426,2549,2624`
hold that the line names every process,
and the owner's 2026-12-11 answer added `sshd` to the hidden-process exemption without answering this;
undoing it takes naming only the first hidden process and updating those tests
(`lines-1-to-2906.md` lines 2235 to 2243).

### Group 49

Class:
`ask`

Question header:
`Push retries`

Context:
A push address below the worktree whose own entry is a symbolic link with an absent target,
or a mount point whose drive is away,
now keeps its retries;
a name the filesystem proves nothing can reach still ends the plan,
and the word `DISABLED` still ends the plan.
The mend and corrected sentences merged as `76c021bb21` on the owner's decision that
"an address that might come back (an unmounted drive,
a host that is down) keeps its retries"
(`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md:45-53`).
No record decides whether a link into a drive that is not mounted is such an address
(`lines-2907-to-5576.md` lines 3186 to 3245).

Options:

- Treat it as an address that might come back,
  the branch's answer and current build:
  the retries stay for a link whose absent target may return with its drive;
  it keeps the decision's promise for the drive-behind-a-link case,
  but accepts a limit read from the source and not measured:
  a mount point whose underlying directory holds at least one entry with its drive away
  reads as an ordinary directory and proves the name gone.
- End the plan for every name below the worktree,
  option `A`:
  leave the plan ending for all such names;
  it keeps the words of commits `1f8332414d` and `6e470964de` and changes no ending,
  but loses the drive-behind-a-link retry,
  so a person whose backup drive is behind a link pushes by hand,
  and costs the sentence the record's own words forbid for an unmounted drive.
- End the plan only for a name whose own entry below the worktree is a directory on this filesystem,
  option `C`:
  the plan keeps retries for the `DISABLED` word and other non-directory entries;
  it keeps those retries,
  but loses issue 6320's fix for the most common way this reading is reached.

Ranking:
the branch's answer first,
option `A` second,
option `C` third.
The branch's answer keeps the decision's promise for the found case;
option `A` loses only the drive-behind-a-link retry;
option `C` loses issue 6320's fix for the commonest way the reading is reached.

Sources:
`lines-2907-to-5576.md` lines 3186 to 3245;
`doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md:45-53`;
merge `76c021bb21`.

### Group 50

Class:
`a pick with the veto open`

The merge pass keeps the windowed index walk beside the whole-file parser,
merged as `095a876bce` in
`package/git-policy/cli/src/combining_two_versions_of_the_same_file/rerunning_a_merge_word_by_word/merge_second_pass_worktree_watch_index.rs`;
it holds 1,056,768 bytes at the peak for a 67,108,856-byte index against 184,037,376 before,
at the cost of a second place to keep equal to Git's index grammar;
undoing it takes returning to the whole-file parser or taking one of the ways not taken
(the entry says the round gave no ranking),
and the bound in `package/git-policy/cli/SPEC.md:2790-2792` is not changed
(`lines-2907-to-5576.md` lines 3246 to 3307).

### Group 51

Class:
`a pick with the veto open`

A command's line about a push record says only what the command can prove,
merged as `62236615ed`:
it says the push runs once those programs have been handed over or once that command ends,
and never that the values have not arrived
(`package/git-policy/cli/SPEC.md:20691-20696`);
it gives up naming a queued push,
and undoing it takes adding a service protocol message that asks the service what it holds,
with its answer,
service reach on such records and words for no service answer
(`lines-2907-to-5576.md` lines 3308 to 3359).

### Group 52

Class:
`a pick with the veto open`

The sentence for a forced act's lines file now gains a clause for a file that stands and cannot be read,
with the reader's reason and the file's name,
built by round C7 and merged as `14019ee493`
(`package/git-policy/cli/src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_failed_acts_receipt_sentence.rs:90-92,194-207`);
undoing it takes removing that clause so the sentence says the act filed none as it does for an absent file
(`lines-2907-to-5576.md` lines 3462 to 3511).

### Group 53

Class:
`a pick with the veto open`

The sentence for a session with no commit service and no user manager keeps the order the round gave it,
leading with what the command saw,
then the account's own way to a manager,
then the possibility that an unreachable manager started the service and saw its program fail,
then the program and the two limits with the command reading each,
merged as `34b8f2cb9f`;
undoing it takes reordering those clauses and editing the specification lines that fix the order
(`lines-2907-to-5576.md` lines 3578 to 3650).

Class:
`ask`

Question header:
`Limit line`

Context:
The same sentence for a commit in a worktree with no commit service and no user manager
names the program and the two limits with the command that reads each,
including the limit on open files.
The record that settles what a manager is asked for fixes no order of the clauses,
and the entry says the limit is not the round's to move and no record decides whether the limit should stay
(`lines-2907-to-5576.md` lines 3578 to 3650;
`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:180-186`;
`package/git-policy/cli/SPEC.md:15105-15110,26092-26099`).

Options:

- Keep the limit clause:
  the sentence continues to name the program and both limits with the command that reads each;
  it tells a person which number to raise,
  at the cost of a longer sentence.
- Drop the limit clause:
  the sentence omits the two limits and the command that reads each;
  it needs a specification change first and removes the one place a person is told which number to raise.

Ranking:
keep the limit first,
drop it second.
Keeping it tells a person the number they may need to raise;
dropping it removes that guidance and needs a specification change before anything can be built.

Sources:
`lines-2907-to-5576.md` lines 3578 to 3650;
`doc/decision/cli-git-commit-service-needs-no-service-manager-owner-answers-2026-11-12.md:180-186`;
`package/git-policy/cli/SPEC.md:15105-15110,26092-26099`.

### Group 54

Class:
`settled by a record`

The owner's direction of 2026-11-13 made `install <tool>` work as `pnpm i -g <package>` does
(`doc/decision/chromapm-install-takes-a-tool-owner-answers-2026-11-13.md:27-30`),
and the README's design rule records the owner's words "Please go with pnpm style instead of blocking questions
that can be resolved by it on me",
with `install <tool>` converging every row of the lock as pnpm's install does
(`package/chromapm/cli/README.md:109-122,1765-1778`),
so converging every locked tool is settled by that record
(`lines-2907-to-5576.md` lines 3732 to 3758;
issue 6834 is closed;
merge `76208dcbbb`).
