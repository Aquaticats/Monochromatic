# `mvm --backend gcloud run-commit --needs-vm kvm` gives a machine without `/dev/kvm`

**Repaired on 2026-12-25**:
`--needs-vm kvm` asks Google Cloud for nested virtualization on a machine series that has it
([which ones](../../package/mvm/cli/doc/which-google-machines-can-run-virtual-machines-inside.md)).
The rest of this page is what was found before.

## Symptom

A run that declares the need `kvm` gets a machine on which no guest can be started:

```text
# on the rented machine
ls: cannot access '/dev/kvm': No such file or directory
modprobe: ERROR: could not insert 'kvm_intel': Operation not supported
```

`grep -c -E "vmx|svm" /proc/cpuinfo` answers 0.

## Root cause

A Google Cloud machine shows its guest the processor's virtualization only when it is asked for at creation
(nested virtualization),
and only on the machine families that offer it.
A search of `package/mvm/cli/src/backend/gcloud` on 2026-12-24 found no argument that asks for it.
`--needs-vm kvm` only keeps the job on virtual machines
(`package/mvm/cli/src/backend/machine-kind.ts`),
it changes nothing about the machine.

## Verification

```sh
# the root of a worktree whose commit is pushed
./node_modules/.bin/launcher exec -- mvm --backend gcloud run-commit \
  --needs-vm kvm --vcpus 8 --memory 32 -- 'ls -l /dev/kvm'
```

Seen on 2026-12-24 on an `n2-standard-8` machine with Ubuntu 24.04.5,
asked with these options.
The command as written here,
with its `ls` as the whole command line,
was not run;
the three readings were taken inside such a machine with `mvm exec`.
Other machine families were not tried.

## Workarounds

- Run the guest on this computer's libvirt backend,
  with the little memory it can spare.
  Tradeoff:
  it loads this computer.
- Emulate the processor in the guest (QEMU's TCG).
  Not tried;
  it is many times slower.

## What does not work

Loading `kvm_intel` by hand:
the processor offers no virtualization to load it for.

## Upstream filing decision

Nothing to file upstream:
`mvm` is this repository's own,
and Google Cloud behaves as it documents.
The mend belongs in `package/mvm/cli`,
which either asks for nested virtualization and picks a family that has it,
or refuses `kvm` on this backend.
Neither was made here,
and no issue was opened.
