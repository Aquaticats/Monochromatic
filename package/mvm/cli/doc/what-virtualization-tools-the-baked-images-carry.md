# What virtualization tools the baked images carry

**Written by Claude**,
2026-12-25,
after the owner wrote that day:
"Make baked images carry virtualization tools where applicable too."
No owner acceptance of the choices is cited.

## Which images

An image carries them when a machine made from it can have `/dev/kvm`:

- Google Cloud's stored dev-tools images,
  Ubuntu and CachyOS,
  whose machines have the device when the job declares `--needs-vm kvm`
  ([which series](which-google-machines-can-run-virtual-machines-inside.md));
- this computer's `libvirt` dev-tools templates,
  Ubuntu and CachyOS,
  whose guests get the real processor.

Without them stay Beam's templates and containers and the Podman images,
because nothing made from them has the device,
and the plain images,
because plain is what they are for.
The Windows images stay without Hyper-V:
Google Cloud does not support it inside its machines,
and no job here asks for it.

## Which tools

QEMU,
UEFI firmware for its guests,
and what `mvm`'s own `libvirt` backend asks a computer for:
`virsh`,
`qemu-img`,
libvirt's daemon,
`virtiofsd` for the shared folder and `bsdtar` for the ReactOS image.
The names per system stand in `package/mvm/cli/src/dev-tools-recipe-pins.ts`,
as `DEV_TOOLS_VIRTUALIZATION_PACKAGES` and `DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES`.
They come from the system's package manager without a pinned version,
like the other system packages of the recipe.

## Why they are no part of the shared recipe

The marker in an image names the shared recipe's digest,
and `run-commit` runs that recipe on every machine:
where the marker differs,
it removes and builds all dev tools anew,
Git and OpenSSH from source among them.
So `withVirtualizationTools` (`package/mvm/cli/src/dev-tools-virtualization.ts`)
puts the installation in front of the shared recipe and leaves the recipe and its marker as they are.
Only the image's own name carries the digest of both.

## What was tried

On 2026-12-25 between 03:47 and 03:50-05:00,
on one spot machine each (`n4-highcpu-2`,
made with `--needs-vm kvm`),
from the plain images:

- Ubuntu 24.04:
  the packages were installed in 25 seconds,
  the package list's download included.
  The ordinary account started the machine's own kernel in QEMU 8.2.2 with `-accel kvm`,
  and that guest said `Hypervisor detected: KVM`.
  `virsh --connect qemu:///session version` answered with libvirt 10.0.0.
- CachyOS:
  36 seconds,
  a system upgrade included.
  The ordinary account's guest ran with QEMU 11.2.0 and `-accel kvm`,
  and `virsh` answered with libvirt 12.10.0.

No libvirt service ran afterwards on either;
`virsh` starts one for the account when it is asked.

## The first image with the tools

On 2026-12-25 at 06:10-05:00 `mvm --backend gcloud bake-stored-image` baked Google's Ubuntu image with them.
It took 16 minutes,
12 of them for the recipe,
which builds Git and OpenSSH from source.
Google lists the image at 2.4 GiB
and the one baked three hours before,
without the tools,
at 2.3 GiB.

A job sent with `mvm --backend gcloud run --needs-vm kvm` then started from that image on an `n2-standard-2`.
It installed nothing,
found QEMU 8.2.2,
libvirt 10.0.0,
`virtiofsd` and the UEFI firmware,
and its ordinary account started a guest that said `Hypervisor detected: KVM`.

## What is open

- Google's CachyOS image and the two `libvirt` templates were not baked with the tools yet.
  The next bake of each does it;
  their package lists were installed only on the plain systems,
  as told under [What was tried](#what-was-tried).
- An image baked before 2026-12-25 at 06:10-05:00 stays in use until it is a day old,
  and has no such tools.
