# The boot setup's line reads the plan and the machine

Recorded 2026-12-05 by the round whose branch is
`feat/git-policy-cli-doctors-boot-setup-line-reads-the-plan-s-files-the-key-unit-and-the-datasets-under-the-checkout`.
Unapproved and non-final:
the owner declares completion.

## What this page is about

`doctor`'s route section prints one line per check.
The boot setup's line,
`service-unit`,
answered `unknown` on every machine,
whatever stood at the plan's install paths.
It named no provider,
no bound and no file,
so a gate an older release left read exactly like one this build wrote,
and the four files the plan writes beside the gate were never compared at all.

The records had already decided the line reads the machine.
`SPEC.md` lists the boot setup plan step 19 installs among the checks,
and says the line reads the gate,
the files beside it and the datasets measured under the checkout.
The step 19 decision names the provider,
whether a key unit exists,
every dataset under the checkout not set `canmount=noauto`,
the time bounds,
and the installed file's identity.
What was missing was the read.

This page records that read,
the controls that hold it,
and the guest arm that writes the units and reads the line there.

## The state it replaced

The gather handed the check one constant,
`THE_BOOT_SETUP_IS_A_LATER_STEPS_FACT`,
and filled the facts with it at the gate's path alone:
the gate's file was `FileAtInstallPath::Unreadable`,
`others` was empty,
`key_unit` was none,
and `nested` was empty.

The guest arm of 2026-12-04 read that line on the checkout the page's own migration had made
(`doc/doctor-s-route-report-on-the-checkout-the-pages-migration-made-2026-12-04.md`):

```text
zfs: service-unit: unknown: the boot setup's answer is unproved because /etc/systemd/system/reconcile-git-worktree-clone-mounts.service (this gather reads the machine's own route facts, and the boot setup's files are plan step 19's to install and read) could not be read
```

The check that answers was already whole and tested
(`health/doctor_zfs_route/boot_setup_checks.rs`,
`check_service_unit`),
with its own controls over each fact it judges.

## The read, and where each fact comes from

`machine_route_facts/the_boot_setup_read.rs` gathers four facts,
each through a place of `TheRoutePlaces` or the pool seam a control scripts.

- The five files `install_plan` writes.
  Each is read at its own install path under the places' unit folder,
  and turned into one `FileAtInstallPath`:
  the text,
  nothing at the path,
  an entry that is not a regular file,
  or a read that refused.
  The unit folder is the place this round added to `TheRoutePlaces`,
  so a control reads a fixture's folder and no control reads `/etc/systemd/system`.
- The key-loading unit,
  built by `boot_unit_names::key_load_unit_name` from the checkout dataset's own `encryptionroot` reply.
  The name is `zfs-load-key@<escaped encryption root>.service`,
  which the ZFS mount generator writes
  (`doc/planning/cli-git-zfs-checkout-boot-mount-provider-and-ordering-design.md`,
  where the generator's own source is quoted).
  The gate the check compares is planned with that unit,
  so the plan and the file are about one machine.
- Every dataset whose mountpoint lies inside the checkout,
  each with the `canmount` value its own reply answered.
  The walk starts at the pool the checkout dataset sits in,
  and asks `TheMachinesPool::the_containers_children` for each dataset's children,
  because the route's own nested dataset sat under another parent in the same pool
  (`doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
  "Before anything").
  A dataset at any depth is found,
  a direct child of the checkout included.
- The route's layout and the checkout dataset's reading,
  which the gather had already made,
  so no dataset is read twice for one report.

A path nobody could read stays unknown,
and a listing or a reply the read could not get answers the check's own unknown,
rather than a shorter list that would pass.

One fact the guest taught this round:
OpenZFS's reply for an unencrypted dataset carries neither `encryption` nor `encryptionroot`,
so the key-loading unit is named only by a root the reply answers.
A reply that names a cipher and no root stays unknown,
because a unit nobody can name is a gate nobody can check.

## What the line answers

A file that stands as the plan writes it passes.
The pass names the gate,
the provider its `Wants=` and `After=` lines name,
both bounds,
the key-loading unit or the sentence that this machine has none,
each of the four other files the plan writes,
and how many datasets under the checkout are `canmount=noauto`.

A missing file,
another text,
an entry that is not a regular file,
a dataset left `canmount` on,
and a gate that lost its provider line or its bound lines are findings in the check's own words.
A path nobody could read stays unknown.

## The corrected clause about a nested dataset's unit

The nested-dataset finding used to close with "whose unit this build's plan already writes".
`SPEC.md` records the truth:
this build writes five files and no nested dataset's unit,
because no reader inventories the datasets whose mountpoint lies inside the checkout.
The clause now says what stands:
this round's command writes no unit for such a dataset,
so nothing mounts it again at boot until a person does.
This round's inventory feeds the finding and not the plan.

## The controls

`machine_route_facts/the_boot_setup_read_tests.rs` drives the release's own gather,
`the_machines_route_facts`,
with a fixture's places and a scripted pool,
and reads the `service-unit` line out of the section `doctor` prints.
No control opens `/dev/zfs` or reads `/etc/systemd/system`.

Each control and the fault it plants:

- `a_gate_standing_as_the_plan_writes_it_passes`:
  the fixture writes the plan's own text at each install path,
  and the line must pass while naming the gate,
  the provider and both bounds.
- `the_pass_names_every_file_the_plan_writes`:
  every path the plan writes must stand in the pass.
- `a_file_beside_the_gate_that_differs_is_a_finding`:
  a drop-in is rewritten with another text,
  and the line must be a finding naming that path.
- `a_file_beside_the_gate_that_is_absent_is_a_finding`:
  a planned drop-in is removed,
  and the line must be a finding naming that path.
- `a_machine_with_a_key_loading_unit_names_it`:
  the checkout dataset's reply names an encryption root,
  and the line must name the generator's unit and say the gate requires it.
- `a_machine_with_no_key_loading_unit_says_so`:
  a checkout whose reply says `encryption` is `off` must read as a machine with none.
- `a_reply_that_names_no_encryption_root_reads_as_no_key_unit`:
  the reply the guest really gives an unencrypted dataset,
  which carries neither property,
  must read the same way.
- `an_encrypted_reply_without_a_root_stays_unknown`:
  a reply that names a cipher and no root must answer unknown,
  because a unit nobody can name would pass a gate that might never run.
- `a_dataset_under_the_checkout_set_noauto_passes`:
  a dataset a direct child of the checkout with `canmount=noauto` must be counted.
- `a_dataset_under_the_checkout_left_canmount_on_is_a_finding`:
  a dataset four components down with `canmount=on` must answer the finding that names the command.

## The guest arm

The migration arm's "Write the units" step ran no writer,
so the units on the guest were the ones the boot arm had installed for another checkout.
The step now runs the page's own command,
`zfs-root write-boot-units --checkout <the migrated checkout>`,
with `--replace` because this guest's unit folder already holds that other plan.
The reading that follows holds the boot setup's line as a pass naming the provider,
the two bounds and the files.

The executable's own guest group installs none of the plan's files.
Its `service-unit` line is therefore the finding that names each absent install path,
and the group asserts that rather than an unknown.

## What this round did not run

The boot arm that reboots a guest,
and the plan's own inventory as an input to `write-boot-units`.
This round adds no file to the plan,
so `write-boot-units` still writes five files and no nested dataset's unit.
