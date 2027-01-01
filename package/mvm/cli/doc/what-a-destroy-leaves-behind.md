# What a destroy leaves behind

## Folders a machine left behind

Every machine libvirt makes has one folder under `~/.local/share/mvm/vms/`,
named for the machine.
That folder holds its disk,
its seed ISO,
its domain XML,
its `meta.json`,
and the `shared/` directory its files travel through where the guest has a share.
A destroy removes the folder with the machine.
A destroy that stopped before that point says which step failed and what it left;
see [When a destroy stops part-way](#when-a-destroy-stops-part-way).
A create or a clone that stopped before the domain was defined removes what it made.
So a folder that is still there names one of these:

- a machine a destroy could not undefine,
  which the destroy then leaves for a person to read;
- a machine whose create or clone the kernel ended,
  a signal that runs no cleanup;
- a folder a cloud machine's name has on this host,
  which a `push` naming the local backend for a cloud machine used to make;
- a template bake's own folder,
  `template-bake-<image>-pid<process>-<random>`,
  of a bake that is running or was killed;
  see [The machine a template is baked in](the-images-and-how-they-are-baked.md#the-machine-a-template-is-baked-in).

`mvm leftovers` names them and removes nothing:

```sh
# package/mvm/cli/doc/what-a-destroy-leaves-behind.md
mvm --backend libvirt leftovers
```

It prints one line per leftover,
the name and the absolute path for a folder,
or the kept run-commit template's place,
and each line ends with the command that removes its kind
(`destroy <name>` for a folder,
`remove-template <name>` for a kept template),
and says so when there is none.
A name is accounted for when the backend's listing carries it,
so a folder is named only where nothing of that backend is behind it:

- On `libvirt` the folder is one no domain in `virsh list --all` carries.
  That is what a create whose guest agent never answered leaves,
  measured on this host on 2026-11-18 as `zfs-nested-checkout-probe`
  (`doc/planning/cli-git-zfs-clones-mounted-under-the-checkout.md`);
- On `ovh` and `hetzner` the folder is one no instance or server of the project carries,
  and one that holds no local machine's records.
  Such a folder is named by the libvirt backend's own list where a libvirt machine holds it,
  because a cloud backend could not remove it anyway;
- On every backend a folder names a machine only when that backend's listing holds the name.
  So a folder named for a machine on a different backend is a leftover to every backend that does not hold it.

A person reads the folder before removing anything,
because the shared directory is where a guest's files land:

```sh
# package/mvm/cli/doc/what-a-destroy-leaves-behind.md
ls ~/.local/share/mvm/vms/fm-s1/shared
mvm --backend ovh destroy fm-s1
```

`mvm destroy [--by id|name] <word>` is the command that ends one name's remains,
on the backend whose machine it was;
given the name of a kept run-commit template it refuses,
says it is a template,
and names `mvm --backend <backend> remove-template <name>`:


- On `libvirt` a name libvirt no longer defines still has its folder removed,
  and a name neither defined nor on disk is refused,
  so a mistyped name still says so;
- On a cloud backend a name the project no longer holds still has its folder removed,
  a name neither the project nor the disk has is refused,
  naming the folder,
  and a folder that holds a local machine's records is refused,
  naming `mvm --backend libvirt destroy <name>`,
  because that definition still points at the disk inside it;
- On `ovh` the folder belongs to the name and not to one machine of it,
  so `destroy --by id` of one of two machines of a name keeps the folder,
  and says so,
  and the folder goes once the listing that let the deletes go holds no machine of that name;
- `destroy --all --no-enforce-one-round` removes the folder of every machine it destroys,
  and on a cloud backend the folders no instance or server carries any more.
  It never removes a folder that holds another backend's machine.
  A listed name that is not a valid mvm name is left alone:
  its machine is not destroyed,
  its folder is not touched,
  the command says which name it left and why,
  and the other machines are still destroyed.
  The command then exits with status 1 because that machine was not ended.

## When a destroy stops part-way

A destroy on the libvirt backend asks libvirt to switch the machine off,
asks it to remove the definition and the storage the definition names,
and then removes the folder this host kept for it.
When one of those steps fails,
the command names the machine as you typed it,
the step that stopped,
what is certainly still there and what is not known,
and the command to run next,
and it exits with status 1.
What libvirt or the operating system answered comes after those lines,
indented under a label naming the call.
Those words name the volume or the permission a person still has to deal with,
and a first line holding only a command line would say nothing about what is left.

### The force-stop

The force-stop switches the machine off.
A failure leaves the guest up,
with its libvirt definition and its disk,
whenever libvirt reports the domain in any state but `shut off` or `crashed`,
and the folder `~/.local/share/mvm/vms/<name>/` is untouched.
The sentence names the state libvirt reported and the disk's path.
A domain libvirt reports as already stopped is not a failure:
the destroy carries on to the undefine.

### The undefine

The undefine removes libvirt's definition and the storage it names.
While libvirt still defines the machine,
the sentence names the definition,
the disk at `~/.local/share/mvm/vms/<name>/disk.qcow2`,
and the folder,
and says nothing of the machine was removed.

Libvirt can also drop the definition,
then fail to delete a volume it names,
as it does when a volume is in use.
Nothing points at the folder any more,
so mvm still removes it,
and the destroy exits with status 1,
naming the volume that may be left and the path libvirt's own line gives,
because the machine's storage was not all removed.

### The listing after a failed undefine

When the undefine fails,
mvm asks libvirt which machines it still defines,
and that listing decides whether the folder may go.
When the listing fails too,
nothing on this host says what is left,
so the sentence says so,
names both calls,
and `mvm --backend libvirt list` is the next command.

### The folder removal

The folder removal is the last step.
A failure leaves the folder and everything in it,
including files a guest wrote into its shared folder,
after libvirt holds nothing of the machine.

A destroy that found nothing to do is not one of these failures:
a name whose folder libvirt never defined has the folder removed and exits 0,
and a name neither libvirt nor the disk has is refused,
naming the folder.
