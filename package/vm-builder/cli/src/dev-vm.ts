/**
 Identity and disk paths of the development VM the build pipeline produces.

 Three entry scripts resolve the same names and the same paths, so the domain name, the guest size and every artifact
 path live here once, and a unit test checks them without a hypervisor or a container runtime.
 */
import { join, } from 'node:path';

//region Identity

/**
 Libvirt domain name, and the base name of the qcow2 copy QEMU opens.

 Fixed because the `mise` tasks and the README address the domain by this name.
 */
export const DEV_VM_NAME = 'monochromatic-dev';

/**
 Tag the rootful image build writes into the local container store.
 */
export const DEV_VM_IMAGE_TAG = 'localhost/monochromatic-dev:latest';

/**
 The same image as {@link DEV_VM_IMAGE_TAG} under the registry account the push step publishes to.
 */
export const DEV_VM_REGISTRY_IMAGE_TAG = 'ghcr.io/aquaticats/monochromatic-dev:latest';

/**
 Guest memory in MiB: the 16 GiB the README documents.
 */
export const DEV_VM_MEMORY_MIB = '16384';

/**
 Guest vCPU count, which the README documents beside the memory.
 */
export const DEV_VM_VCPUS = '8';

/**
 libvirt connection URI: the user's session daemon, so `virsh` needs no root connection.
 */
export const LIBVIRT_SESSION_URI = 'qemu:///session';

/**
 Directory QEMU may open a disk image from.

 `/var/lib/libvirt/images/` carries the SELinux context `virt_image_t`, which QEMU (`svirt_t`) reads and writes, while a
 file under a home directory carries `user_home_t`, which it cannot open.
 */
export const LIBVIRT_IMAGES_DIRECTORY = '/var/lib/libvirt/images';

//endregion Identity

//region Disk paths

/**
 Path of the qcow2 inside the directory bootc-image-builder writes, which is the same below the cache folder and
 below the checkout folder older versions wrote.

 Owned here so the converter's output layout and the promotion of a staged build cannot drift apart.
 */
export const BUILT_QCOW2_RELATIVE_PATH: string = join(
  'qcow2',
  'disk.qcow2',
);

/**
 Name of the manifest bootc-image-builder leaves beside the qcow2, promoted with it so a reader sees a manifest
 for an image it can name.
 */
export const BUILDER_MANIFEST_FILE_NAME = 'manifest-qcow2.json';

/**
 Folder inside the cache folder that holds builds still being made, one folder per run.

 `bootc-image-builder` writes into this folder and the run promotes the finished image out of it, so two builds at
 once never write the same file, and a build that fails leaves nothing under the path `:import` reads.
 */
export const BUILDING_FOLDER_NAME = 'building';

/**
 Where one run keeps the artifacts it builds and the copy libvirt boots.
 */
export type DevVmDiskPaths = {
  /**
   Folder this package owns under the account's cache folder, and the folder a run hands back to the account
   after the rootful steps.
   */
  readonly cacheDirectory: string;
  /**
   Directory the promoted artifacts are kept in, and the one the domain document is written into.
   */
  readonly outputDirectory: string;
  /**
   Folder a run makes one staging directory in, named {@link BUILDING_FOLDER_NAME}.
   */
  readonly stagingParentDirectory: string;
  /**
   Qcow2 the converter produced, promoted to here, before it is copied for QEMU.
   */
  readonly builderQcow2Path: string;
  /**
   Copy QEMU opens, carrying the SELinux context of its directory.
   */
  readonly libvirtQcow2Path: string;
  /**
   Document `virsh define` reads; `virsh` takes a path, not stdin.
   */
  readonly domainXmlPath: string;
  /**
   Folder older versions of this package wrote into, which is a checkout's `output` directory and is no longer
   written; kept so a stale Flatpak grant for it can be retired and an older image can be named.
   */
  readonly retiredOutputDirectory: string;
  /**
   Qcow2 an older version of this package left in a checkout, named in the message `:import` gives when the cache
   folder holds no image. Never read, moved or deleted by this package.
   */
  readonly retiredBuilderQcow2Path: string;
};

/**
 Resolves the artifact paths of one run, from any checkout or worktree.

 @param cacheDirectory - folder this package owns under the account's cache folder, from `packageCacheDirectory`

 @param packageDirectory - absolute path of this package, named only for the retired `output` folder an older version wrote

 @param libvirtImagesDirectory - directory the copy QEMU opens is written into

 @returns Paths the converter, the promotion, the copy and `virsh define` are given

 @example
 ```ts
 const paths = devVmDiskPaths({
   cacheDirectory: '/home/user/.cache/monochromatic-dev/vm-builder',
   packageDirectory: '/repo/package/vm-builder/cli',
   libvirtImagesDirectory: LIBVIRT_IMAGES_DIRECTORY,
 },);
 ```
 */
export function devVmDiskPaths(
  {
    cacheDirectory,
    packageDirectory,
    libvirtImagesDirectory,
  }: {
    readonly cacheDirectory: string;
    readonly packageDirectory: string;
    readonly libvirtImagesDirectory: string;
  },
): DevVmDiskPaths {
  /**
   Directory every artifact of this package is promoted into, shared by every checkout and worktree.
   */
  const outputDirectory = join(
    cacheDirectory,
    'output',
  );
  /**
   Folder an older version of this package wrote into, which is this checkout's own.
   */
  const retiredOutputDirectory = join(
    packageDirectory,
    'output',
  );
  return {
    cacheDirectory,
    outputDirectory,
    stagingParentDirectory: join(
      cacheDirectory,
      BUILDING_FOLDER_NAME,
    ),
    builderQcow2Path: join(
      outputDirectory,
      BUILT_QCOW2_RELATIVE_PATH,
    ),
    libvirtQcow2Path: join(
      libvirtImagesDirectory,
      `${DEV_VM_NAME}.qcow2`,
    ),
    domainXmlPath: join(
      outputDirectory,
      'domain.xml',
    ),
    retiredOutputDirectory,
    retiredBuilderQcow2Path: join(
      retiredOutputDirectory,
      BUILT_QCOW2_RELATIVE_PATH,
    ),
  };
}

//endregion Disk paths
