# What a local run-commit keeps between runs

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-20T08:23:15-05:00,
and its report cites no owner acceptance.
What is done:
the local `libvirt` port of the provider-neutral `run-commit` core keeps one
qcow2 template per worktree under `~/.local/share/mvm/run-commit/`,
boots from the Ubuntu base template on a first run and from a hidden backing link to that template on later runs,
replaces the template atomically after stopping the guest,
and reports the kept templates in `leftovers` and `destroy --all --no-enforce-one-round` without deleting a warm cache.
`mvm --backend libvirt remove-template <name>` removes one kept template that no machine still uses,
refuses a name that is not a kept template in that folder or a template a
machine's disk or hidden backing link still uses,
says what it removed,
and exits nonzero when it removed nothing.
What is checked:
the stand-in controls in `src/backend/libvirt/run-commit.unit.test.ts` and `src/run-commit.unit.test.ts`,
the `leftovers` and `destroy --all --no-enforce-one-round` cases in `src/destroy-leaves-no-folder.unit.test.ts`,
the removal and refusal cases in `src/remove-run-commit-template.unit.test.ts`,
the package's build,
`lint.types` and `lint`,
and the real local runs of a small command in a local guest recorded in the round's report,
the first from the base template and the second from the prepared worktree template,
each pulling a named result,
replacing its template and destroying its ephemeral machine.
What is open:
no other host's local guest is measured;
the template grows with whatever ignored files a run leaves in the checkout,
and a person removes one with `mvm --backend libvirt remove-template <name>`.

## The template

One standalone qcow2 file per worktree template stands at `~/.local/share/mvm/run-commit/<template name>.qcow2`.
The template name is the core's worktree hash under `wt-` (or the caller's two-letter prefix),
the same name Beam and Google Cloud use,
so switching provider does not change which caller locks the worktree.

The first run has no template and boots the Ubuntu guest from the same baked
`template-ubuntu.qcow2` base a local create uses.
At the end of the run the machine's disk is converted to a standalone qcow2 and published under the template name.

A later run lists the template and boots its overlay through a hidden hard link to the template's inode,
so replacing the template's own name while the machine stands leaves that machine's base whole.

The name `mvm run-commit` creates for its ephemeral guest is separate from the
template name and is removed by the core's teardown after every run,
including a failed command or an interruption.

## Saving the template

After the guest command and the result pull,
the port stops the guest through the QEMU guest agent and waits for libvirt to report it `shut off`,
so the disk converted is consistent.
It converts the machine's disk with `qemu-img convert -O qcow2` into a hidden
part file beside the template and renames that whole file over the template name.
A failed conversion removes its part file and leaves the old template whole.
A stale part file a killed process left is ignored by every listing and removed by the next save.

The core holds the worktree lock under `~/.local/share/mvm/run-commit-locks/`
before any template operation,
and the local port sets `templateIsReplacedAtomically` so the core does not remove the old template first.

## The local branch of the virtual provider

`mvm --backend auto run-commit` runs the shared preflight once,
measures this workstation with the `LXO` probe,
and adds this workstation's port only while the probe admits it and the local toolchain is usable.
A job that declares no virtual-machine need runs on this workstation's Podman,
not in a libvirt guest;
the libvirt port serves only a job whose `--needs-vm` need selects a virtual machine.
When the `LXO` reading is at or above its threshold the local attempt is not tried,
and the chain moves to the cheapest offer that has a `run-commit` port:
for a container job a virtual machine or Beam's container sandbox,
and for a virtual-machine job a virtual machine.
It does so too when this workstation refuses for local capacity.
Google Cloud Run jobs are passed over with the reason that a job has no standing
filesystem between executions and refuses file push and pull,
and the final refusal names every passed-over offer and suggests `--needs-vm`
when the job needs a virtual machine.
A direct `mvm --backend libvirt run-commit` is an explicit choice of the local virtual machine,
so it makes its guest without the virtual chain's probe.

## Cleanup

The ephemeral guest is destroyed by the core through the local backend's `destroy`,
which confirms the machine gone before the port removes its hidden backing link.
A destroy that fails leaves the link in place and reports the may-still-stand
sentence naming `mvm --backend libvirt destroy <name>`.

`mvm --backend libvirt leftovers` names every kept template with its path and
ends the line with `mvm --backend libvirt remove-template <name>`.
`mvm --backend libvirt destroy --all --no-enforce-one-round` reports each kept template as `keeping`
and deletes none of them,
because a template is a warm cache and not a machine.
`mvm --backend libvirt remove-template <name>` removes one kept template that no machine or live run still uses.
It removes the hidden backing link of a machine that does not exist and that no live run is making,
then removes the template when no standing machine's disk names it and no live run holds its lock.
It refuses while a standing machine uses the template or a live run holds the lock,
naming `mvm --backend libvirt destroy <machine>` for each standing machine and
`mvm --backend libvirt remove-template <name>` once a live run finishes.
A run-owned provider record with a living owner process keeps the link and template of a machine being made,
while a machine name or link age alone keeps neither.
`mvm --backend libvirt leftovers` names only templates `remove-template` can remove.
The background sweep of ended runs and the next `run-commit` of the template
remove a backing link a run killed between linking it and defining its machine left.
`mvm --backend libvirt destroy <name>` given a template's name says it is a
template and names that remove-template command.
