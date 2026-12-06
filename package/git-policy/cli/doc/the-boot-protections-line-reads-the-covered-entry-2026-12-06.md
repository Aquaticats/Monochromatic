# The boot protection's line reads the covered entry

Recorded 2026-12-06 by the round whose branch is `fix/git-policy-cli-doctors-boot-protection-line-reads-the-checkouts-covered-entry-and-answers-its-verdict`.
Unapproved and non-final:
the owner declares completion.

## What this page is about

`doctor`'s route section prints one line per check.
The line named `boot-protection`,
the covered entry of the checkout's underlay,
answered `unknown` on every machine,
whatever stood at the checkout path.
The gather handed the check a constant instead of a reading:
`machine_route_facts/the_facts_a_later_step_owns.rs:60` held `THE_ENTRY_IS_A_LATER_STEPS_FACT`,
and lines 111 to 118 filled `BootProtectionFacts` with that refusal,
naming `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service` as the entry it could not read.

The check and the read were whole and tested before this round.
The check is `health/doctor_zfs_route/boot_protection_checks.rs:93`,
which judges a `BootProtectionFacts` and was already the boot's own answer to this question.
The read is `checkout_underlay_entry/underlay_entry_read.rs:169`,
whose `LiveEntryReader` makes two `statx(2)` calls,
and the verdict is `underlay_entry_verdict.rs:214`.
What was missing was the gather that hands the read's value to the check.

The records had already decided the line.
`SPEC.md:1033` says the checkout's covered entry answers the underlay entry's own verdict,
`README.md:3673` says the same,
and the runbook's "Protect the covered entry" asks a person to verify the immutable flag,
while the checkout is unmounted (`doc/runbook/zfs-checkout-migration-and-boot-setup.md:322`).
What this round adds is the read those sentences describe.

## The state it replaced

The guest arm of 2026-12-04 read the old line,
on a checkout the page's own migration had made (`doc/doctor-s-route-report-on-the-checkout-the-pages-migration-made-2026-12-04.md:198`):

```text
zfs: boot-protection: unknown: the checkout's covered entry was not read, so whether its underlay is protected is unproved: the entry of `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service` could not be read (this gather reads the machine's own route facts, and the checkout's covered entry is plan step 19's to read), so whether the checkout's underlay is protected is unknown. Nothing was attached, mounted or changed. Ways forward: read the path by hand as root with `stat --format='%d %i %u %a %A'` and confirm it exists and is reachable; a path that is gone needs the migration or a restore before it is served.
```

The line sent a reader to a unit file the check never reads,
and said nothing about the checkout path the reading is about.

## The read, and where each fact comes from

`machine_route_facts/the_covered_entry_read.rs` is the file this round adds.
It takes the checkout path the route's layout named,
the read of the entry,
and the account the folder above the checkout is on,
and it answers the `BootProtectionFacts` the check judges.

The facts themselves stay where the boot takes them:

- the entry's device,
  inode,
  owner,
  mode,
  whether it is a directory,
  whether it carries the immutable attribute,
  whether the filesystem reports that attribute at all,
  and whether it sits on its parent's device:
  one read of `checkout_underlay_entry`'s `LiveEntryReader`,
  which is two `statx(2)` calls,
  one on the checkout path with `AT_SYMLINK_NOFOLLOW` and one on its parent (`underlay_entry_read.rs:171` to `:203`,
  `statx_one` at `:221`);
- the account:
  `worktree_clone_mount_handler/sweep_covered_entry.rs:93` to `:107`,
  `the_required_owner`,
  which is the boot's own answer;
- the verdict itself:
  `verify` in `underlay_entry_verdict.rs`,
  which the check calls,
  so the report and the gate a boot takes cannot say different things.

The read opens no file,
asks the pool nothing,
opens no `/dev/zfs`,
and needs no root:
the crate's own control reads a fixture folder as the test account:
`checkout_underlay_entry/underlay_entry_read_tests.rs:37` to `:63`.

`the_machines_route_facts` hands the read in the way it hands `the_boot_setup_read` in:
`TheMachinesReads` gains one seam,
and `gather_the_machine_route_facts` states `LiveEntryReader` there,
so a control states its own answer through the field a release fills with the kernel's.

`the_facts_a_later_step_owns` no longer answers the entry as not read:
it hands the value in,
and Sanoid's coverage comparison is the one fact of a later step left.

## The account, and why it is that one

The account the entry must belong to is the account of the folder above the checkout's,
which is what `SPEC.md:10619` to `:10625` fixes and what the sweep already reads.
The design's measured condition is that the entry is that account's,
and every folder above the entry's parent is one the account cannot write,
and no configuration key pins a user id in this build.

`this_account()`,
the account this process runs as,
is the wrong question here,
and it is the value the old gather filled the facts with while the entry was unread.
`doctor` reports a machine it did not necessarily start on,
and a run as root would compare a correctly owned entry with root and report it as another account's finding.
The line therefore compares the entry with the folder above the checkout's,
read from the kernel by `the_required_owner`.

A folder that cannot be read answers the check's `unknown` in that refusal's own words,
and no account is made up for it:
`the_covered_entry_read` records the unknown in the gather's own list,
which stands in the check's line's place,
and the facts it answers carry a number no file on a Unix filesystem carries (`NO_ACCOUNT_WAS_READ`),
because the check compares whatever account it is handed,
and the route section prints the recorded unknown in that line's place,
so the number never reaches a printed line.

## What the line answers

A protected entry passes,
with what it read:
the verdict's sentence names the device,
the inode,
the owner,
the mode,
`immutable true`,
`attributes-reported true` and `same-device-as-parent true` (`boot_protection_checks.rs:105`;
`underlay_entry_verdict.rs:150` to `:175`).

An entry that is no directory,
one a mount stands over,
one whose flag is clear,
and one another account owns are findings,
each naming the field a person repairs:
`entry`,
`mount`,
`immutable` or `owner` (`boot_protection_checks.rs:106`,
and `field_of` at `:122` to `:132`),
each in the verdict's own repair sentence.

A filesystem that reports no immutable attribute at all,
answers `unknown` in the verdict's sentence (`boot_protection_checks.rs:107`),
which is what `SPEC.md:10634` decides:
"`unknown` admits nothing here".

A path the kernel refuses answers `unknown` in the read's own words (`boot_protection_checks.rs:96` to `:101`),
which is `SPEC.md:1015`'s rule that a read the machine refuses,
answers the checks it feeds unknown with that read's own words.

## The mount at the path, and how a person gets the pass

`SPEC.md:10637` to `:10645` decides that a mount standing at the checkout path only reports:
a mount holds the path,
and the verdict reads the flag while the checkout is unmounted.
`doctor` reads the entry when it runs,
so a checkout that is mounted at its path gets the `mount` finding,
and an unmounted one gets the flag's verdict.
This round changes neither the read nor that rule,
and nothing here reads before the checkout's own mount.

A person who wants the pass unmounts the checkout and runs `doctor` again,
which is the runbook's own sentence,
and the guest step this round adds does exactly that.

## The controls

`machine_route_facts/the_covered_entry_read_tests.rs` drives the release's own gather,
`the_machines_route_facts`,
with a fixture's places,
a scripted pool and a stated entry,
and reads the `boot-protection` line out of the section `the_route_section` prints.
No control reads this machine's mounts,
`/etc` or `/dev/zfs`,
and none sets the immutable flag.
A control states a machine that hangs together:
where its entry is the underlay's own,
the table it hands names no mount at the checkout path,
and the one control whose entry is a mount hands the fixture's own table.

One control per state:

- `an_entry_carrying_the_flag_on_its_parent_s_device_passes`:
  the pass names `immutable true`,
  `same-device-as-parent true` and the account of the folder above the fixture's checkout,
  and the gathered value's own account is that one,
  read from the kernel by the control rather than by the release's probe;
- `an_entry_that_is_no_directory_is_a_finding_about_the_entry`:
  `finding: entry:`;
- `a_mount_standing_at_the_checkout_path_is_a_finding_about_the_mount`:
  `finding: mount:`;
- `an_entry_whose_flag_is_clear_is_a_finding_about_the_immutable_attribute`:
  `finding: immutable:`;
- `an_entry_another_account_owns_is_a_finding_about_the_owner`:
  `finding: owner:`,
  naming the account it found and the account the folder above the checkout is on;
- `a_filesystem_that_reports_no_attribute_answers_unknown`:
  `unknown`,
  in the verdict's sentence;
- `a_read_the_kernel_refuses_answers_unknown_in_the_read_s_own_words`:
  `unknown`,
  carrying a refusal taken from the release's own read of a path that is not there,
  so the words are the program's rather than typed;
- `the_live_read_of_the_fixture_s_checkout_is_the_entry_the_line_answers`:
  the release's own `LiveEntryReader` at the fixture's checkout folder,
  whose line must be `finding: immutable:` and carry the inode the kernel answered for that path,
  with the flag clear because no control sets it.
  A filesystem that reports no immutable attribute is stated in the log rather than asserted past,
  which this round's run did not need:
  the crate's own control proves it,
  `a_fixture_folder_reads_as_the_entry_on_its_parent_s_device`,
  and the rented machine reports it.

`the_route_section_when_nothing_is_configured_tests.rs`'s pinned section,
`the_machines_route_facts_tests.rs`'s list of checks a fixture cannot prove,
and `the_facts_a_later_step_owns_tests.rs` answer the states the same fixtures now make:
the entry's line is a finding rather than an unknown,
the entry is handed through rather than stated,
and the coverage comparison is the one fact of a later step left.

## The guest arms

The executable's own arm,
`binary/binary_zfs_doctor_route_guest_tests.rs`,
mounts the checkout dataset at the checkout path,
so its `boot-protection` line is now the `mount` finding,
and it prints the line whole.
Its two assertions that the entry was unread are gone,
and `the_releases_gatherer_answers_the_same_report` still passes,
because that comparison takes the entry's facts from the release's gather.

The migration's doctor reading claims two more things about the line:
it is not the "was not read" unknown,
and on this guest,
whose checkout dataset is mounted at the migrated path,
its answer is `finding: mount:`.

One step of the migration is new,
`e2e/step-19-guest-arms/migration-unmounted-entry.ts`,
run after the doctor reading and before the rollback:
it unmounts the migrated checkout,
starts `doctor` from inside the checkout's own folder,
requires `zfs: boot-protection: pass:` naming `immutable true` and `same-device-as-parent true`,
and mounts the dataset again.
A run may plant one fault there:
the flag is cleared with `chattr -i` before the reading and set back with `chattr +i` in the same step,
and the line must answer `finding: immutable:`.

## The lines the guests answered

The migration's doctor reading on the mounted checkout its own acts migrated:

```text
zfs: boot-protection: finding: mount: the checkout path is a mount of its own, so this read saw the dataset and not the underlay entry the flag protects. Nothing was attached or changed. Ways forward: verify the entry while the checkout is unmounted, which is what the boot does before it attaches anything; `findmnt --target <checkout path>` says whether it is mounted now.. The reading was: device 49 inode 34 owner 0 mode 040755 immutable false attributes-reported true same-device-as-parent false.
```

The unmounted reading the new step takes:

```text
zfs: boot-protection: pass: the checkout's covered entry is protected: it is the unmounted underlay entry on its parent's device and carries the immutable attribute (device 47 inode 2 owner 0 mode 040755 immutable true attributes-reported true same-device-as-parent true).
```

The planted fault that clears the flag before that same reading:

```text
zfs: boot-protection: finding: immutable: the checkout's covered entry does not carry the immutable attribute, so the account can rename or remove the path while it is unmounted. Nothing was attached or changed. Ways forward: re-run the setup's protection step (`chattr +i <checkout path>` as root on the home dataset) and verify again; a rollback to a snapshot taken before the flag loses it, which is why the check runs after every reimport and rollback.. The reading was: device 47 inode 2 owner 0 mode 040755 immutable false attributes-reported true same-device-as-parent true.
```

Each is quoted whole from its log in this round's own folder.
The verdict's sentence names the numbers it read and no path,
so each log prints the checkout path the route names on the line beside the verdict,
`STEP19-MIGRATION unmounted-entry=pass-immutable-true checkout=/home/zfs-step19-migration/Monochromatic`.

## What this round did not run

The boot gate's own modes on a checkout record,
which is a question with the owner (`doc/handover/questions-for-the-owner.md`,
`Open: whether doctor reports the checkout record the boot gate reads`).
No control reads a real `/etc`,
a real `/dev/zfs` or a real store.
Nothing of this round changed `checkout_underlay_entry/`,
`boot_protection_checks.rs`,
or the sweep's preconditions and sentences.

## The records that now read wrong

The page states each of these with the amendment this round would make,
and edits none of them,
because none is this round's to change.

- `SPEC.md:1033` and `README.md:3673` stand as written:
  the checkout's covered entry answers the underlay entry's own verdict,
  and this round is what makes them true.
- the runbook,
  `doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
  reads at its `:327`:
  "`doctor` reports it once plan step 18's wiring adds the line."
  The wiring is here,
  so the amendment is:
  "`doctor` reports it:
  a mounted checkout answers the `mount` finding,
  and an unmounted one the flag's own verdict."
- `doc/handover/cli-git-rust-implementation.md`,
  at its `:7178` to `:7181`,
  says the line "answers unknown in the same shape against `SPEC.md:1033`,
  and no round is briefed for it yet."
  The amended paragraph says the round answered it,
  and the handover line is the owner's to move.
