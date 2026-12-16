#!/usr/bin/env node
/**
 Orchestrates the full VM build pipeline:
 1. Build OCI container image from Containerfile (rootful podman, for bootc-image-builder compatibility)
 2. Convert to qcow2 via bootc-image-builder (rootful podman, privileged) into a staging directory of this run's own
 3. Hand the account's cache folder back to the account after the root-privileged steps
 4. Promote the built image, by rename, onto the path `:import` reads
 5. Remove existing libvirt domain of the same name if present
 6. Import the qcow2 as a new libvirt domain accessible from virt-manager
 
 The output lives in the account's cache folder, in a folder named for this package, so a run from any checkout or
 worktree writes the same place and no checkout grows by several gigabytes. The record is the owner's answer of
 2026-11-29 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The VM builder's output"), and the README's section "Where the build's output lives" says what a cache wipe costs.
 
 Cosign signing is a separate step (`mise run ...:push`) because `cosign sign`
 pushes signatures to a registry. For local-only builds there is no registry;
 signing is only needed before `podman push` to GHCR.
 
 Prerequisites on the host:
 - podman (rootful via sudo, for both image build and conversion)
 - virsh (libvirt-client package)
 
 Run: mise run //package/vm-builder/cli:run
 */
import {
  findRootCached,
  MISE_MONOREPO,
  packageNamed,
} from '@monochromatic-dev/fs-path-core/ts';
import { mkdir, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  createStagingDirectory,
  discardFailedBuild,
  promoteBuiltImage,
} from './build-staging.ts';
import {
  packageCacheDirectory,
  resolveCacheHome,
} from './cache-directory.ts';
import {
  bootcConverterArguments,
  imageBuildArguments,
} from './container-arguments.ts';
import {
  DEV_VM_IMAGE_TAG,
  DEV_VM_MEMORY_MIB,
  DEV_VM_NAME,
  DEV_VM_VCPUS,
  devVmDiskPaths,
  LIBVIRT_IMAGES_DIRECTORY,
  LIBVIRT_SESSION_URI,
} from './dev-vm.ts';
import { undefineVmIfExists, } from './domain-removal.ts';
import { execStreaming, } from './exec.ts';
import {
  copyDiskImageIntoLibvirt,
  grantFlatpakAccess,
  installDomainIntoLibvirt,
} from './libvirt-import.ts';
import {
  handBackCacheFolder,
  resolveCurrentUser,
} from './output-ownership.ts';

/**
 Resolved absolute path to the vm-builder package directory:
 the nearest ancestor of this file whose manifest names this package.
 */
const PACKAGE_DIR = await findRootCached({
  cwd: import.meta.dirname,
  marker: packageNamed('@monochromatic-dev/vm-builder-cli',),
},);

/**
 Absolute path to the monorepo root.
 Used as the podman build context so the Containerfile can COPY from
 sibling packages (e.g. `package/config/dotfiles/`).
 */
const MONOREPO_ROOT = await findRootCached({ marker: MISE_MONOREPO, },);

/**
 Artifact paths of this run, resolved from the account's cache folder rather than from the checkout this script was
 started in.
 */
const DISK_PATHS = devVmDiskPaths({
  cacheDirectory: packageCacheDirectory({
    cacheHome: resolveCacheHome({
      env: process.env,
      homeDirectory: homedir(),
    },),
  },),
  packageDirectory: PACKAGE_DIR,
  libvirtImagesDirectory: LIBVIRT_IMAGES_DIRECTORY,
},);

/**
 Login name that owns the build output after the root-privileged steps, resolved once by the package's one owner rule.
 */
const CURRENT_USER = resolveCurrentUser({ env: process.env, },);

/**
 Builds the OCI container image from Containerfile using rootful podman.
 Rootful is required because bootc-image-builder in the next step resolves images
 from rootful storage (`/var/lib/containers/storage`), not user storage.
 
 Build context is the monorepo root so the Containerfile can COPY from
 sibling packages (e.g. `package/config/dotfiles/`).
 
 The resulting image is tagged as {@link DEV_VM_IMAGE_TAG} in the rootful container store.
 */
async function buildImage(): Promise<void> {
  console.log('[vm-builder] building container image (rootful)...',);
  await execStreaming({
    cmd: 'sudo',
    args: [
      ...imageBuildArguments({
        imageTag: DEV_VM_IMAGE_TAG,
        containerfile: join(
          PACKAGE_DIR,
          'Containerfile',
        ),
        ignorefile: join(
          PACKAGE_DIR,
          '.containerignore',
        ),
        contextDirectory: MONOREPO_ROOT,
      },),
    ],
  },);
}

/**
 Converts the container image to a qcow2 disk image using bootc-image-builder.
 
 Runs as root (sudo podman) because bootc-image-builder requires:
 - `--privileged` for device access during disk partitioning
 - Access to `/var/lib/containers/storage` (the rootful podman image store)
 
 Disk layout is controlled by `disk_config/disk.toml`.
 The image is written into this run's staging directory at `qcow2/disk.qcow2`, and promoted once ownership is
 handed back, so two runs from two checkouts never write the same file.
 
 @param stagingDirectory - directory of this run's own the converter writes into
 */
async function convertToQcow2(
  { stagingDirectory, }: { readonly stagingDirectory: string; },
): Promise<void> {
  console.log(`[vm-builder] converting to qcow2 with bootc-image-builder into ${stagingDirectory}...`,);
  /**
   Host path mounted into the bootc-image-builder container at `/config` for `--config /config/disk.toml`.
   */
  const diskConfigDir = join(
    PACKAGE_DIR,
    'disk_config',
  );
  await execStreaming({
    cmd: 'sudo',
    args: [
      ...bootcConverterArguments({
        outputDirectory: stagingDirectory,
        diskConfigDirectory: diskConfigDir,
        imageTag: DEV_VM_IMAGE_TAG,
      },),
    ],
  },);
}

await mkdir(
  DISK_PATHS.stagingParentDirectory,
  { recursive: true, },
);
await buildImage();
/**
 Directory this run converts into; the cache folder stays free of partial images.
 */
const STAGING_DIRECTORY = await createStagingDirectory({ stagingParentDirectory: DISK_PATHS.stagingParentDirectory, },);
try {
  await convertToQcow2({ stagingDirectory: STAGING_DIRECTORY, },);
}
catch (error) {
  // A failed rootful step leaves root-owned files the account cannot remove without sudo, so the folder is handed
  // back and this run's staging directory removed before the failure is reported.
  await discardFailedBuild({
    stagingDirectory: STAGING_DIRECTORY,
    cacheDirectory: DISK_PATHS.cacheDirectory,
    owner: CURRENT_USER,
  },);
  throw error;
}
await handBackCacheFolder({
  cacheDirectory: DISK_PATHS.cacheDirectory,
  owner: CURRENT_USER,
},);
await promoteBuiltImage({
  stagingDirectory: STAGING_DIRECTORY,
  outputDirectory: DISK_PATHS.outputDirectory,
},);
console.log(`[vm-builder] built image is at ${DISK_PATHS.builderQcow2Path}`,);
await undefineVmIfExists({
  name: DEV_VM_NAME,
  uri: LIBVIRT_SESSION_URI,
},);
await copyDiskImageIntoLibvirt({
  sourcePath: DISK_PATHS.builderQcow2Path,
  destinationPath: DISK_PATHS.libvirtQcow2Path,
  env: process.env,
},);
await installDomainIntoLibvirt({
  name: DEV_VM_NAME,
  memoryMib: DEV_VM_MEMORY_MIB,
  vcpus: DEV_VM_VCPUS,
  uri: LIBVIRT_SESSION_URI,
  qcow2Path: DISK_PATHS.libvirtQcow2Path,
  outputDirectory: DISK_PATHS.outputDirectory,
},);
await grantFlatpakAccess({
  outputDirectory: DISK_PATHS.outputDirectory,
  retiredOutputDirectory: DISK_PATHS.retiredOutputDirectory,
},);

console.log(
  `[vm-builder] done. Start the VM with: virsh --connect ${LIBVIRT_SESSION_URI} start ${DEV_VM_NAME}\n  or open virt-manager and double-click ${DEV_VM_NAME}`,
);
