# cli-vmsync

Multi-hypervisor VM image manager with incremental block-level sync.
Manages disk images across KVM (qcow2) and Hyper-V (vhdx) formats,
automatically syncing changes after each boot session.

## What it does

The recordings use invented small disk image files and a pre-made VM at the invented home folder.
Before the first prompt,
the scenario's `.bashrc` sample puts labelled stand-ins for `qemu-img`,
`qemu-nbd`,
`fdisk`,
`modprobe` and `dd` first on `PATH`;
they answer with sample data.

Import an existing disk image as a managed VM:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/vmsync/cli/asset/readme/import-an-image.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/import-an-image-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/import-an-image-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/import-an-image-still-light.svg">
<img src="asset/readme/import-an-image-animated-light.svg" width="1024" height="420" alt="Terminal recording: vmsync imports an invented qcow2 disk image as a new VM named alpine, reporting each step and printing the import result.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

List a VM,
change its boot settings and show its new status:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/vmsync/cli/asset/readme/update-boot-settings.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/update-boot-settings-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/update-boot-settings-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/update-boot-settings-still-light.svg">
<img src="asset/readme/update-boot-settings-animated-light.svg" width="1024" height="442" alt="Terminal recording: vmsync lists the invented alpine VM, updates its memory and CPU count, and shows the updated status.">
</picture>
</a>

Sync changed blocks from a KVM boot overlay into the VHDX image:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/vmsync/cli/asset/readme/sync-changed-blocks.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/sync-changed-blocks-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/sync-changed-blocks-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/sync-changed-blocks-still-light.svg">
<img src="asset/readme/sync-changed-blocks-animated-light.svg" width="1024" height="398" alt="Terminal recording: vmsync syncs changed blocks from the invented KVM overlay into the VHDX image and commits the overlay to the qcow2 base image.">
</picture>
</a>

**Known issue**:
when the `/sys/block/nbdN/size` files cannot be read,
sync treats every NBD device as free and connects both the overlay and the VHDX image to `/dev/nbd0`
([issue 7240](https://github.com/Aquaticats/Monochromatic/issues/7240)).

**Known issue**:
every subcommand writes tagged `[info]` log lines to standard output before and after its result,
and the recordings show them as they are
([issue 7233](https://github.com/Aquaticats/Monochromatic/issues/7233)).

**Known issue**:
the shared logger's `logger file sink:` notice appears in a folder with no `node_modules` in it or above it,
and nothing is wrong when you see it
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

**Known issue**:
`vmsync boot` does not find the OVMF firmware that `edk2-ovmf` installs on CachyOS and Arch,
so boot stops before launching the VM and leaves the overlay it created behind
([issue 7238](https://github.com/Aquaticats/Monochromatic/issues/7238)).

**Known issue**:
a failing subcommand prints an uncaught Node.js stack trace from the built bundle instead of a short message
([issue 7239](https://github.com/Aquaticats/Monochromatic/issues/7239)).

## Usage

```bash
# Import an existing disk image (any format qemu-img supports)
vmsync import alpine-3.21-cloud.qcow2 --name alpine
vmsync import fedora-server.raw --name fedora-dev

# Boot a VM (auto-detects KVM on Linux, Hyper-V on Windows)
vmsync boot alpine

# Manually sync if boot was interrupted
vmsync sync alpine

# Inspect VM state
vmsync status alpine
vmsync list

# Update boot settings
vmsync config alpine --memory 8G --cpus 8
```

Every command that takes a machine name (`boot`,
`sync`,
`status`,
`config`,
and `import --name`) refuses a name that does not start with an ASCII letter or digit,
or that contains anything other than letters,
digits,
hyphens,
or underscores,
before it builds a path or a PowerShell script from it.
The exported `vmDir` and `vmConfigPath` helpers apply the same validation and
keep the resolved directory beneath `~/.local/share/vmsync`,
so a direct caller cannot escape the managed root either.
The refusal names the bad value and says what a valid name looks like.

## How it works

### Import

1. Refuses a name whose VM directory already exists,
   before reading the source image,
   so another VM's images and overlay are never overwritten
2. Detects the source image format via `qemu-img info`
3. Validates the image contains an EFI System Partition (UEFI-only requirement)
4. Converts to both `base.qcow2` (KVM) and `base.vhdx` (Hyper-V)
5. Stores both formats in `~/.local/share/vmsync/<name>/` with a `vmsync.jsonc` config

### Boot + incremental sync

**On Linux (KVM):
**

1. Creates a qcow2 overlay backed by `base.qcow2`
2. QEMU boots from the overlay;
    all writes go to the overlay,
    reads fall through to the base
3. After shutdown,
    the overlay contains only changed blocks
4. `qemu-img map` identifies which blocks were written (depth 0 in the overlay)
5. Changed blocks are copied to `base.vhdx` via NBD block-level patching
6. The overlay is committed back into `base.qcow2` and deleted

If a previous boot left `overlay.qcow2` in place,
`vmsync boot` refuses to start and names `vmsync sync <name>`,
so guest writes in the old overlay are never overwritten.

For a 100 GB disk with 2 GB of changes,
sync takes ~4 seconds instead of ~5 minutes.

**On Windows (Hyper-V):
**

1. Creates a temporary Gen2 VM pointing to `base.vhdx`
2. Hyper-V boots and writes directly to the vhdx
3. After shutdown,
    the vhdx is compared by checksum
4. If changed,
    a full conversion to qcow2 is performed

Hyper-V checkpoint-based differencing (`.avhdx`) for incremental sync is a future optimization.

### Architecture constraints

- **UEFI only**:
   images must contain an EFI System Partition.
   BIOS/Gen1 is not supported.
- **NAT networking**:
   user-mode networking on KVM (`-netdev user`),
   Default Switch on Hyper-V.
- **Virtio devices**:
   GPU,
   NIC,
   keyboard,
   and mouse use virtio drivers on KVM.
- **Generation 2**:
   Hyper-V VMs are created as Gen2 with Secure Boot disabled.

## Data layout

```text
~/.local/share/vmsync/
  alpine/
    vmsync.jsonc       # config and sync state
    base.qcow2         # KVM-ready image
    base.vhdx          # Hyper-V-ready image
    overlay.qcow2      # transient, exists only during KVM boot
```

## Dependencies

- `qemu-img`,
   `qemu-system-x86_64`,
   `qemu-nbd`:
   image conversion,
   KVM boot,
   block patching
- `nbd` kernel module:
   Linux block device access for incremental sync
- `fdisk`:
   UEFI validation at import time
- `sha256sum` (Linux) / `certutil` (Windows):
   checksum computation
- `powershell`:
   Hyper-V VM management on Windows
- OVMF firmware (`edk2-ovmf` or equivalent):
   UEFI boot on KVM

## Configuration

`vmsync.jsonc` supports JSONC (JSON with `//` and `/* */` comments),
parsed by `@monochromatic-dev/jsonc-edit-core-ts`,
the repository's JSONC owner:

```jsonc
{
  // VM identity
  "name": "alpine",
  "importedFrom": "/tmp/alpine-3.21-cloud.qcow2",
  "importedAt": "2026-03-27T12:00:00.000Z",

  // Disk geometry
  "diskSizeBytes": 2147483648,

  // Boot settings (shared across hypervisors)
  "boot": {
    "memory": "4G",
    "cpus": 4,
  },

  // Managed by the CLI -- do not edit manually
  "state": {
    "lastBootHypervisor": "kvm",
    "lastBootAt": "2026-03-27T14:30:00.000Z",
    "synced": true,
    "checksums": {
      "qcow2": "sha256:abc...",
      "vhdx": "sha256:def...",
    },
  },
}
```

A config whose text is not valid JSONC,
or whose fields do not match the shape above,
is refused with an error naming the config file and field.
`vmsync list` warns about such a VM and still lists every readable VM.

## Owner answers of 2026-11-10

- Asked what `vmsync` should do with a name that starts badly (issue 1243),
  the owner answered at 2026-11-10T08:10:46-05:00:
  "Keep refusing,
  explain (Recommended)".
  So the refusal stays and its message says what a valid name looks like.
- Asked whether `vmsync` should adopt the shared JSONC parser (issue 1242),
  the owner answered at 2026-11-10T08:10:46-05:00:
  "Adopt the shared parser (Recommended)".
  So `vmsync` reads its configuration through the shared parser.
