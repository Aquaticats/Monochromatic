# A destroyed `mvm` machine leaves its folder under the vms directory

Status:
unapproved and non-final.
A Pi round wrote this on 2026-11-29
and the owner declares completion.
What is done:
the source read of what makes a machine's folder and what removes it,
the fold into each backend's destroy,
the cases over stand-in backends that hold it,
and the command that names folders already left.
What is checked:
the build,
both lints,
the package's unit suite,
and the cases `package/mvm/cli/src/destroy-leaves-no-folder.unit.test.ts` holds,
with one control for each backend and each early ending.
What is open:
the owner's veto on what a destroy does with files in a shared folder,
and the folders this host already holds,
which this round named and did not remove.

## Symptom

A folder named for a machine that no longer exists stood under `~/.local/share/mvm/vms`:

```text
$ ls --almost-all --human-readable --time-style=full-iso ~/.local/share/mvm/vms
drwxr-xr-x 3 user user 4.0K 2026-11-29 01:43:22 fm-s1
drwxr-xr-x 3 user user 4.0K 2026-11-18 19:48:15 zfs-nested-checkout-probe
```

`fm-s1` was made on the `ovh` backend on 2026-11-28.
Its round destroyed it by its own name,
and the project's listing afterwards answered `no VMs found`
(`gh issue view 6717 --repo Aquaticats/Monochromatic`).
It held one `shared/` folder with the three files its round had pushed and written:

```text
$ find ~/.local/share/mvm/vms/fm-s1
…/fm-s1
…/fm-s1/shared
…/fm-s1/shared/guest-crate-build.log.launch.sh
…/fm-s1/shared/guest-crate-build.log.step.sh
…/fm-s1/shared/subject.tar.gz
```

`zfs-nested-checkout-probe` is the older one.
It came from the `libvirt` backend,
and its folder is empty.

## What makes the folder, and what was meant to remove it

A machine's folder is `$VMS_DIR/<name>`.
`VMS_DIR` is `$HOME/.local/share/mvm/vms`,
made by `DATA_DIR` and `VMS_DIR` in `package/mvm/cli/src/config.ts`,
and the folder belongs to the local backend:

- `create` makes it before anything else.
  In `package/mvm/cli/src/create.ts` that is the `mkdir` of `vmDir` that follows `resolveImage`.
  The same create makes `<folder>/shared` where libvirt can serve a virtiofs share;
- `create --from` makes the destination folder the same way,
  in `package/mvm/cli/src/clone.ts`;
- `push` made `<folder>/shared` for any name a caller gave it.
  That is because `readVmMeta` falls back to defaults where `meta.json` is absent,
  in `package/mvm/cli/src/meta.ts`,
  which is how a cloud machine's name got a folder here;
- the template bake keeps its own folder,
  `template-setup`,
  from `TEMPLATE_VM_NAME` in `package/mvm/cli/src/template-shared.ts`.
  Changed on 2026-12-23:
  each bake has a folder of its own,
  `template-bake-<image>-pid<process>-<random>`,
  made by `package/mvm/cli/src/template-bake-machine.ts`.

`mvm destroy <name>` removed the folder on the local backend.
It did so only after `undefineVm` returned,
in `package/mvm/cli/src/destroy.ts`.
So a machine libvirt never defined ended the command before the removal,
and the folder stayed.
The cloud backends never named `VMS_DIR` at all.
`rg -n 'VMS_DIR' package/mvm/cli/src/backend/ovh package/mvm/cli/src/backend/hetzner`
answered nothing for them before this round.
An `ovh` or `hetzner` destroy could not therefore remove a folder even in principle.

The record already held both failures from before this round:

- `doc/handover/mvm-flatpak-libvirt.md`:
  "The failed clone left an empty directory `~/.local/share/mvm/vms/fp-alpine2c-20261005`,
  which `mvm destroy` could not remove because no such domain existed;
  it was removed by hand."
- `doc/planning/cli-git-zfs-clones-mounted-under-the-checkout.md`:
  "`mvm create --image ubuntu zfs-nested-checkout-probe` failed its template build with
  `guest agent on template-setup did not respond within 120s`,
  and `mvm destroy` then found no domain to destroy."

## What each early ending left, and what it leaves now

One ending is a machine already gone at the provider.
A person destroys it by its name:

- before:
  `libvirt` refused at `undefine`,
  so the folder stayed.
  `ovh` and `hetzner` raised `no mvm-managed … named <name>`,
  so the folder stayed.
  This is `fm-s1`'s ending;
- now:
  the listing is read first.
  A name libvirt no longer defines,
  and a project that no longer holds the instance,
  are not a failure of the destroy.
  What the host kept under that name is what the destroy came to end,
  and it goes.
  A name neither listed nor on disk is still refused.

A destroy by `--all`:

- before:
  `libvirt` swept the domains its listing carried,
  so a folder no domain accounted for survived it.
  The cloud backends swept their instances and their snapshots only;
- now:
  `libvirt` still removes the folder of every domain it destroys.
  It leaves a folder no domain accounts for,
  which `leftovers` names.
  An `ovh` or `hetzner` sweep also removes the folders of the machines it deleted,
  and the folders no instance or server carries.
  It never removes one that holds a local machine's records.

Another ending is a create the kernel or the round ended,
a create whose bound ran out.

- before:
  the folder stayed,
  because the domain was never defined and the destroy refused;
- now:
  a create that stops before `defineVm` removes the folder it made.
  One that stops after it leaves both,
  and says which command ends them,
  because the definition still points at the disk inside.

A clone:

- before:
  the destination folder was made before the source was read,
  so a source with no disk left an empty folder forever;
- now:
  the same guard removes it.
  A clone that stopped after `defineVm` names the destroy that ends both.

## What a destroy does with a shared folder holding files

The shared directory is where a guest's files land.
`mvm push` copies the host file into it,
and `mvm pull` reads from it,
as `package/mvm/cli/README.md` says under "What a destroy does with the shared directory".
The folder a machine keeps is described in the source as a scratch directory,
by the comment on the destination folder in `package/mvm/cli/src/create.ts`:
"Per-VM scratch directory under {@link VMS_DIR};
holds disk,
seed ISO,
and shared dir.".

Chosen:
a destroy removes the whole folder,
the files in `shared/` included,
and says how many files went before they go.
Its cost:
a file a person still wanted is gone,
and the only warning is the line the destroy prints.
The way not taken:
keep a folder whose `shared/` holds anything,
print where it stands,
and let a person remove it.
Its cost is the defect this round closes.
`fm-s1`'s folder holds three files,
so under that rule it would stand here today,
and every guest script that writes a log into its shared folder would leave one more.
The owner's veto on the pick is open.

## The command that names folders already left

```sh
mvm --backend libvirt leftovers
mvm --backend ovh leftovers
mvm --backend hetzner leftovers
```

It prints the name and absolute path of every folder under `VMS_DIR`
that the chosen backend's listing does not carry,
prints nothing else,
and removes nothing.
A cloud backend leaves out a folder that holds a local machine's records,
because that machine is the libvirt backend's to end.
`mvm destroy <name>` ends one name's remains,
and on this host on 2026-11-29 it names these:

```text
fm-s1                      (ovh, no instance of that name, so a destroy removes the folder)
zfs-nested-checkout-probe  (libvirt, no domain of that name, so a destroy removes the folder)
stand-in-…                 (the six folders stand-in guests left)
```

## How it was checked

`package/mvm/cli/src/destroy-leaves-no-folder.unit.test.ts` drives the built CLI.
It runs over a stand-in `virsh` with a disposable `HOME`,
and over a stand-in cloud API loaded into the child by `NODE_OPTIONS`.
No libvirt domain and no cloud instance exists in any case,
and no provider request is made.

Each removal has its control,
a run with that one call made unreachable by `if (false) await removeMachineFolder({ … })`.
The cases it protects went red while the others stayed green:

- the libvirt destroy's removal:
  the three libvirt destroy cases went red;
- the create's removal for a create that stopped early:
  that case went red;
- the clone's removal:
  that case went red;
- the cloud named destroy's removal:
  both cloud backends' destroy cases went red;
- the cloud sweep's removal:
  both `destroy --all` cases went red.

A case over a folder made and left empty read as nothing at all,
so the create and clone cases read the `vms` directory rather than the folder.
That was found by the control staying green and is fixed.

## Folders already left, on this host

This round removed nothing under `~/.local/share/mvm`.
Reading the folder named these on 2026-11-29:

- `fm-s1` of the `ovh` backend,
  made 2026-11-29T01:43:22-05:00,
  holding one `shared/` with three files;
- `zfs-nested-checkout-probe` of the `libvirt` backend,
  made 2026-11-18T19:48:15-05:00,
  empty;
- `stand-in-failing-build`,
  `stand-in-mount-git-worktree-clone-datasets-guest`,
  `stand-in-removal-lineage-proof-guest`,
  `stand-in-settling-command-guest`,
  `stand-in-start-probe-guest`,
  and `stand-in-zfs-step-22-measurements-guest`,
  all of 2026-11-27,
  each a `shared/` with guest logs.

`mvm --backend libvirt leftovers` names them,
and `mvm --backend libvirt destroy <name>` removes one.
The six stand-in folders need `rm --recursive` on their paths where their logs are not wanted,
which is what a person runs after reading them.

## What this does not cover

- A folder a machine on a cloud backend keeps **while it runs**.
  Nothing here made one for a cloud machine,
  and the `leftovers` listing names a cloud machine's name only once the project no longer holds it,
  so a folder under a running instance's name is neither named nor removed;
- the template bake's folder after an `mvm update` that failed.
  `leftovers` names it,
  and no command of this round removes it;
- macOS and Windows hosts,
  neither of which is in scope for this repository yet.
