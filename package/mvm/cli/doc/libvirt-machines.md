# libvirt machines

## Custom templates

To use an image not in the built-in registry:

1. Boot your image manually (via virt-manager,
    raw qemu,
    or any other method)
2. Install `qemu-guest-agent` inside the guest and enable it to start on boot:
   mvm relies on the guest agent for command execution via `mvm exec`
3. Shut down the guest cleanly
4. Place the resulting qcow2 disk image in `~/.local/share/mvm/images/` with a descriptive name
   (e.g. `my-custom.qcow2`).
   A template you made stays in the data folder,
   beside the guests' disks;
   only what mvm downloads or bakes lives in the cache folder.
5. Create VMs from it with `mvm --backend libvirt create --image my-custom dev-01`

A custom template is the local backend's own:
a cloud backend boots an image from its catalogue instead.

mvm uses the custom template as a qcow2 backing file directly,
skipping the download-and-template-bake pipeline.
The cloud-init seed defaults to `root` with a `/bin/sh` shell for custom images.

## Free page reporting

Every guest's domain carries a virtio memory balloon that reports the pages the guest has freed to the host:

```xml
<!-- package/mvm/cli: the device every domain mvm writes carries -->
<memballoon model="virtio" freePageReporting="on"/>
```

Without that element a guest's freed page stays charged to the host for the guest's whole life,
even though the guest calls the memory free.
With it,
a guest measured after one build was charged 5.52 GiB instead of 7.98 GiB,
and 3.24 GiB once it had dropped its own page cache.
A page the host has already swapped out cannot be returned.
The [decision that turned reporting on](../../../../doc/decision/mvm-guests-report-free-pages.md#why)
records the readings and their limits.
`doc/planning/mvm-guest-memory-held-for-a-rounds-life.md` holds the measurement.

## Architecture

- **Base images** are cached in `~/.cache/mvm/images/`
  (`$XDG_CACHE_HOME/mvm/images` when that variable holds an absolute path)
- **Per-image templates** are stored alongside base images as dated files
  (e.g. `template-ubuntu-<date>.qcow2`),
  with an undated one from an earlier mvm as the oldest
- **A template you build by hand** stays in `~/.local/share/mvm/images/`,
  which is where `--image <name>` looks for it,
  and `doc/where-mvm-keeps-images-and-guests.md` has the two folders and what a cache wipe costs
- **Per-VM storage** lives in `~/.local/share/mvm/vms/<name>/`
  and holds `disk.qcow2`,
   `seed.iso`,
   metadata files,
   and the `shared/` directory its files travel through where the guest has one
- A machine's folder goes with the machine:
  a destroy removes it,
  and a create or a clone that never finished removes what it made.
  `mvm leftovers` names the folders no machine of the chosen backend is behind;
  see [Folders a machine left behind](what-a-destroy-leaves-behind.md#folders-a-machine-left-behind)
  and [What a destroy does with the shared directory](moving-files-in-and-out-of-a-machine.md#what-a-destroy-does-with-the-shared-directory)
- **Disks** use qcow2 backing files from the cached template for fast creation
- **Cloud-init** seed ISOs are generated using a built-in ISO9660 writer (no `genisoimage` needed)
- **Console access** uses `virsh console` with auto-login on ttyS0 (no SSH or keys needed)
- **Networking** uses QEMU user-mode networking (SLIRP) for outbound internet access,
  unless the create names `--network none`,
  which leaves the network device out of the guest's definition altogether
  (`src/network-mode.ts`,
  `src/domain-xml-builders.ts`)
- **Connection** uses `qemu:///session` so no root privileges or polkit prompts are needed
- `virsh` and `qemu-img` run as described in [Host tools](host-tools-and-the-session-daemon.md)
- Files move through a virtiofs shared directory,
  or through the guest agent on hosts without `virtiofsd`
- All VM names are prefixed with `mvm-` in libvirt to avoid collisions

## VM defaults

These are what a libvirt guest gets when the create asks for nothing,
and the two numbers are the same floors every backend gives a create that writes neither `--vcpus` nor `--memory`:
`src/config.ts` derives them from the one place that holds the floors,
`src/backend/size-request.ts`,
so a change to the default cannot make this host's guest disagree with a cloud's machine.
`--vcpus` and `--memory` override them;
a create that writes one of the two is given the other from here,
because a domain is defined with both numbers;
see [Choosing a machine's size](choosing-a-machines-size.md).

- 4 vCPUs
- 8 GiB RAM (8,192 MiB)
- 50 GiB root disk (thin-provisioned via qcow2)
- Serial console auto-login (disconnect with `Ctrl+]`)
- Outbound internet access through QEMU user-mode networking (SLIRP),
  which `--network none` takes away by leaving the network device out of the definition;
  `--network user` names this default and changes nothing.
  The networked default is a pick of the project,
  not a property of the code,
  and it stands with the owner's veto open
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  "Eight saved questions that are not asked,
  and what stands in their place"):
  the owner asked for a built-in way to switch the network off,
  not for guests to start without one,
  and a flipped default would stop the guest recipes that download packages inside the guest.
  Striking it means changing `DEFAULT_NETWORK_MODE` in `src/network-mode.ts`,
  the three definitions the bakes write in `src/template-definition.ts`,
  a rule for a rented machine (where `none` is refused) and for a clone (which takes the user-mode device),
  and these lines.
bash-output-filter:
  output passed the filter's 120000-byte bound,
  forwarding 125406 bytes after it unfiltered
