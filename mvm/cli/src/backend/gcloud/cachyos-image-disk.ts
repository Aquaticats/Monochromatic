/**
 What the CachyOS images at Google Cloud are on disk: the size of the disk
 CachyOS is written onto, and the features Compute Engine is told both images
 support.

 @module
 */

//region Constants

/**
 Size of the disk CachyOS is written onto, the boot disk of the machine the
 dev-tools image is baked on, and so the smallest boot disk either image fits: 10 GB, the smallest balanced Persistent Disk. The published raw
 image of 2026-11-30 is smaller, and `cloud-init` grows the root partition to
 the boot disk a create asks for
 (`growpart` in CachyOS/Server-Edition's `99-cachyos.cfg`).
 */
export const CACHYOS_DISK_SIZE_GB: number = 10;

/**
 Features Compute Engine is told the image supports: UEFI boot, and gVNIC,
 which the third and later machine series require
 (`https://docs.cloud.google.com/compute/docs/networking/using-gvnic`, read
 2026-12-23). The image's GRUB boots UEFI and BIOS, and its kernel builds the
 `gve` driver.
 */
export const CACHYOS_GUEST_OS_FEATURES: string = 'UEFI_COMPATIBLE,GVNIC';

//endregion Constants
