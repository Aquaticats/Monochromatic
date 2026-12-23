import { join, } from 'node:path';

import {
  CACHYOS_DEV_TOOLS_IMAGES,
  CACHYOS_PLAIN_IMAGES,
  cachyosDevToolsImageForHost,
  cachyosPlainImageForHost,
} from './cachyos-server-edition.ts';
import {
  DATA_IMAGES_DIR,
  WINDOWS_DESKTOP_DISK_SIZE,
} from './config.ts';
import type { DevToolsSystem, } from './dev-tools-recipe-systems.ts';
import { pathExists, } from './path-exists.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from './plain-cachyos-image-name.ts';

//region OS family and guest config types

/**
 Top-level OS family discriminant for guest configuration dispatch.
 Determines which provisioning, exec, and domain XML paths are used.
 
 @example
 ```ts
 const family: OsFamily = 'windows';
 ```
 */
export type OsFamily = 'linux' | 'reactos' | 'windows';

/**
 Init system used by a Linux guest OS, determines how services are managed
 in cloud-init runcmd directives.
 
 @example
 ```ts
 const system: InitSystem = 'systemd';
 ```
 */
export type InitSystem = 'openrc' | 'systemd';

/**
 Linux guest OS configuration for cloud-init provisioning.
 Discriminated from {@link WindowsGuestConfig} by `osFamily: 'linux'`.
 
 @example
 ```ts
 const guest: LinuxGuestConfig = {
   osFamily: 'linux',
   defaultUser: 'ubuntu',
   initSystem: 'systemd',
   shell: '/bin/bash',
 };
 ```
 */
export type LinuxGuestConfig = {
  /**
   Discriminant identifying this as a Linux guest.
   */
  readonly osFamily: 'linux';
  /**
   Default login user created by cloud-init for this distro.
   */
  readonly defaultUser: string;
  /**
   Whether the guest's own SELinux policy confines the QEMU guest agent.
   Fedora labels the agent `virt_qemu_ga_t`,
   a domain that may not read the virtiofs share,
   write the guest's files outside the agent's own `/var/tmp` labels,
   execute what it writes,
   or open a TCP connection,
   which leaves `mvm push`,
   `mvm exec` and `mvm pull` refused.
   Such a guest starts the agent through `/usr/bin/env`,
   which the policy gives a domain that may;
   `cloud-init-init-systems.ts` writes that systemd drop-in.
   */
  readonly guestAgentIsSelinuxConfined?: boolean;
  /**
   Init system for service management (systemd or openrc).
   */
  readonly initSystem: InitSystem;
  /**
   Login shell path for the default user.
   */
  readonly shell: string;
};

/**
 Windows guest OS configuration for unattended provisioning.
 Discriminated from {@link LinuxGuestConfig} by `osFamily: 'windows'`.
 Windows guests use the QEMU guest agent for post-boot hostname configuration
 instead of cloud-init.
 
 @example
 ```ts
 const guest: WindowsGuestConfig = {
   osFamily: 'windows',
   defaultUser: 'Administrator',
   shell: 'powershell.exe',
 };
 ```
 */
export type WindowsGuestConfig = {
  /**
   Discriminant identifying this as a Windows guest.
   */
  readonly osFamily: 'windows';
  /**
   Default admin user created during unattended install.
   */
  readonly defaultUser: string;
  /**
   Shell executable for guest-exec commands (powershell.exe or cmd.exe).
   */
  readonly shell: string;
  /**
   Disk size this image's guests are made with, in `qemu-img`'s spelling, or
   omitted for the Windows family's default size. The desktop image is larger
   than Server Core because its installed image is larger.
   */
  readonly diskSize?: string;
};

/**
 ReactOS guest configuration.
 Discriminated from the other families by `osFamily: 'reactos'`.
 ReactOS has no PowerShell and no cloud-init, so a command reaches it as a
 `cmd.exe` command file the guest agent writes and runs
 (`reactos-command-file.ts`).

 @example
 ```ts
 const guest: ReactosGuestConfig = {
   osFamily: 'reactos',
   defaultUser: 'Administrator',
   shell: 'cmd.exe',
 };
 ```
 */
export type ReactosGuestConfig = {
  /**
   Discriminant identifying this as a ReactOS guest.
   */
  readonly osFamily: 'reactos';
  /**
   Account the unattended install logs on as, and which starts the guest agent.
   */
  readonly defaultUser: string;
  /**
   Interpreter of the command file every guest command is written into.
   */
  readonly shell: 'cmd.exe';
};

/**
 Discriminated union of guest OS configurations.
 Check `osFamily` to narrow to the correct variant.
 
 @example
 ```ts
 function getShell(guest: GuestConfig): string {
   if (guest.osFamily === 'linux') {
     return guest.shell; // LinuxGuestConfig
   }
   return guest.shell; // WindowsGuestConfig
 }
 ```
 */
export type GuestConfig = LinuxGuestConfig | ReactosGuestConfig | WindowsGuestConfig;

//endregion OS family and guest config types

//region Image spec types

/**
 Linux cloud image specification for download, caching, and template baking.
 The `fileName` refers to a qcow2 cloud image downloaded from `url`.
 
 @example
 ```ts
 const spec: LinuxImageSpec = IMAGES['ubuntu'] as LinuxImageSpec;
 spec.initSystem; // => 'systemd'
 ```
 */
export type LinuxImageSpec = LinuxGuestConfig & {
  /**
   Whether this image carries the repository's dev tools (`devToolsRecipeOf`),
   named by a dated template that also carries the recipe digest, and falls
   back to the plain image when no `chromapm.lock.json` is found.
   */
  readonly devTools?: boolean;
  /**
   System the repository's dev-tools recipe prepares for this image: Ubuntu when
   omitted, so a CachyOS image names `cachyos` and the same dev-tools path
   installs pacman packages and cleans pacman caches.
   */
  readonly devToolsSystem?: DevToolsSystem;
  /**
   Match a fixed release, the exact filename in Ubuntu's current SHA256SUMS, or
   the exact filename in CachyOS Server Edition's release SHA256SUMS.
   */
  readonly integrity: ImageDigest | 'cachyos-sha256sums' | 'ubuntu-sha256sums';
  /**
   Cached qcow2 cloud image filename under the images folder of the account's
   cache.
   */
  readonly fileName: string;
  /**
   Undated template filename of this image, `template-ubuntu.qcow2` for example:
   the name an earlier mvm baked, which counts as the oldest beside dated ones.
   */
  readonly templateFileName: string;
  /**
   Remote URL to download the cloud image from.
   */
  readonly url: string;
};

/**
 Windows image specification for ISO-based unattended template baking.
 The `fileName` refers to a Windows evaluation ISO downloaded from `url`.
 Template creation installs Windows from the ISO using an autounattend answer file.
 
 @example
 ```ts
 const spec: WindowsImageSpec = IMAGES['windows'] as WindowsImageSpec;
 spec.imageIndex; // => 1 (Server Core)
 ```
 */
export type WindowsImageSpec = WindowsGuestConfig & {
  /**
   Approved digest of the evaluation image, independent of any download redirect.
   */
  readonly integrity: ImageDigest;
  /**
   Whether a bake adds the repository's dev tools as a layer over the newest
   plain Windows template instead of installing Windows again.
   */
  readonly devToolsLayer?: boolean;
  /**
   Cached ISO filename under the images folder of the account's cache.
   */
  readonly fileName: string;
  /**
   Registry name of the plain image whose template a dev-tools layer stands on,
   set only for a dev-tools layer image.
   */
  readonly plainImageName?: string;
  /**
   Undated template filename of this image, `template-windows.qcow2` for example:
   the name an earlier mvm baked, which counts as the oldest beside dated ones.
   */
  readonly templateFileName: string;
  /**
   Whether a dated template name carries the recipe digest before its bake
   stamp, as a dev-tools layer does so a second bake for the same digest is
   recognised without booting a guest.
   */
  readonly templateNameCarriesDigest?: boolean;
  /**
   Remote URL to download the evaluation ISO from.
   */
  readonly url: string;
  /**
   WIM image index for unattended install (1-based, selects the OS edition).
   */
  readonly imageIndex: number;
  /**
   Whether the selected edition has the Windows desktop (Desktop Experience),
   which needs the desktop unattended settings and an ordinary local user.
   */
  readonly desktopExperience?: boolean;
};

/**
 ReactOS image specification: no fixed file, because the image is the newest
 nightly build of ReactOS's `master` branch at the time of each create, and its
 template is named after that build (`reactos-templates.ts`).

 @example
 ```ts
 const spec = IMAGES['reactos'] as ReactosImageSpec;
 spec.buildFlavour; // => 'x64-msvc-win-dbg'
 ```
 */
export type ReactosImageSpec = ReactosGuestConfig & {
  /**
   Ending of the build names this image takes, which picks the processor,
   compiler and build type: the owner chose the 64-bit debug build on 2026-12-18
   (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).
   */
  readonly buildFlavour: string;
  /**
   Start of the name of every template baked from a build; the build's own name
   follows it.
   */
  readonly templateFilePrefix: string;
};

/**
 Discriminated union of image specifications.
 Linux images are qcow2 cloud images; Windows images are evaluation ISOs;
 the ReactOS image is a nightly build chosen at each create.
 Check `osFamily` to narrow to the correct variant.
 
 @example
 ```ts
 const spec = IMAGES['ubuntu'];
 if (spec.osFamily === 'linux') {
   spec.initSystem; // narrowed to LinuxImageSpec
 }
 ```
 */
export type ImageSpec = LinuxImageSpec | ReactosImageSpec | WindowsImageSpec;

/**
 An image with one fixed file to download and one template to bake from it: every
 registry image but ReactOS.

 @example
 ```ts
 const fixed: FixedImageSpec = IMAGES['ubuntu'] as FixedImageSpec;
 ```
 */
export type FixedImageSpec = LinuxImageSpec | WindowsImageSpec;

//endregion Image spec types

//region Virtio-win shared resource

/**
 Versioned Fedora archive containing Windows storage and network drivers and the guest agent.
 The exact release matches {@link VIRTIO_WIN_DIGEST} and the serial drivers used by ReactOS.
 */
export const VIRTIO_WIN_URL =
  'https://fedorapeople.org/groups/virt/virtio-win/direct-downloads/archive-virtio/virtio-win-0.1.302-1/virtio-win-0.1.302.iso';

/**
 Lowercase digest of the exact bytes passed to a guest or unpacker.
 */
export type ImageDigest = {
  /**
   Digest algorithm published for the artifact.
   */
  readonly algorithm: 'sha256' | 'sha512';
  /**
   Complete hexadecimal fingerprint.
   */
  readonly hex: string;
};

/**
 The 2026-12-21 HTTPS download matched the cached 0.1.302 ISO byte for byte.
 Changing this image also calls for checking the serial driver fingerprints in reactos-guest-files.ts.
 */
export const VIRTIO_WIN_DIGEST: ImageDigest = {
  algorithm: 'sha256',
  hex: '303f7ae40dad495d6ae474fdc571df58958a4dbc5c37a522d80f9a203867949d',
};

/**
 Cached filename for the virtio-win ISO under the images folder of the account's
 cache (`IMAGES_DIR` in `config.ts`).
 */
export const VIRTIO_WIN_FILENAME = 'virtio-win.iso';

//endregion Virtio-win shared resource

//region Files mvm caches beside the images

/**
 Cached filename for the WinFsp installer, which a Windows guest needs to mount
 the virtiofs share as a drive letter.
 */
export const WINFSP_FILENAME = 'winfsp.msi';

//region Built-in image registry

/**
 The ReactOS image: the newest 64-bit debug nightly build of ReactOS's `master`.
 */
export const REACTOS_IMAGE: ReactosImageSpec = {
  osFamily: 'reactos',
  buildFlavour: 'x64-msvc-win-dbg',
  defaultUser: 'Administrator',
  shell: 'cmd.exe',
  templateFilePrefix: 'template-reactos-',
};

/**
 Built-in registry of supported cloud images.
 Each entry maps a shorthand name to a full image specification.
 Linux entries are qcow2 cloud images; the Windows entry is an evaluation ISO;
 the ReactOS entry is {@link REACTOS_IMAGE}.
 
 @example
 ```ts
 const fedora = IMAGES['fedora'];
 // => { url: 'https://download.fedoraproject.org/...', defaultUser: 'fedora', ... }
 ```
 */
export const IMAGES: Readonly<Record<string, ImageSpec>> = {
  alpine: {
    osFamily: 'linux',
    defaultUser: 'alpine',
    fileName: 'nocloud_alpine-3.23.3-x86_64-bios-cloudinit-r0.qcow2',
    // Alpine's .sha512 beside this exact filename, verified against the cache on 2026-12-21.
    integrity: {
      algorithm: 'sha512',
      hex:
        'b2cd698c8a10cff0886f181551585b0428fee916d28bf16fd37178f68d84c19d06b30a50e2ad0ecdfbe7b401cc125ec446e8b7ed893cb828e50e324ee1dff850',
    },
    initSystem: 'openrc',
    shell: '/bin/ash',
    templateFileName: 'template-alpine.qcow2',
    url:
      'https://dl-cdn.alpinelinux.org/alpine/v3.23/releases/cloud/nocloud_alpine-3.23.3-x86_64-bios-cloudinit-r0.qcow2',
  },
  fedora: {
    osFamily: 'linux',
    defaultUser: 'fedora',
    fileName: 'Fedora-Cloud-Base-Generic-43-1.6.x86_64.qcow2',
    // Fedora-Cloud-43-1.6-x86_64-CHECKSUM, compared with the cached image on 2026-12-21.
    integrity: {
      algorithm: 'sha256',
      hex: '846574c8a97cd2d8dc1f231062d73107cc85cbbbda56335e264a46e3a6c8ab2f',
    },
    guestAgentIsSelinuxConfined: true,
    initSystem: 'systemd',
    shell: '/bin/bash',
    templateFileName: 'template-fedora.qcow2',
    url:
      'https://download.fedoraproject.org/pub/fedora/linux/releases/43/Cloud/x86_64/images/Fedora-Cloud-Base-Generic-43-1.6.x86_64.qcow2',
  },
  reactos: REACTOS_IMAGE,
  ubuntu: {
    devTools: true,
    osFamily: 'linux',
    defaultUser: 'ubuntu',
    fileName: 'noble-server-cloudimg-amd64.img',
    integrity: 'ubuntu-sha256sums',
    initSystem: 'systemd',
    shell: '/bin/bash',
    templateFileName: 'template-ubuntu.qcow2',
    url: 'https://cloud-images.ubuntu.com/noble/current/noble-server-cloudimg-amd64.img',
  },
  'ubuntu-plain': {
    osFamily: 'linux',
    defaultUser: 'ubuntu',
    fileName: 'noble-server-cloudimg-amd64.img',
    integrity: 'ubuntu-sha256sums',
    initSystem: 'systemd',
    shell: '/bin/bash',
    templateFileName: 'template-ubuntu.qcow2',
    url: 'https://cloud-images.ubuntu.com/noble/current/noble-server-cloudimg-amd64.img',
  },
  windows: {
    osFamily: 'windows',
    defaultUser: 'Administrator',
    fileName: 'windows-server-2025-eval.iso',
    // The HTTPS evaluation ISO at this URL matched the cached copy byte for byte on 2026-12-21.
    integrity: {
      algorithm: 'sha256',
      hex: 'd0ef4502e350e3c6c53c15b1b3020d38a5ded011bf04998e950720ac8579b23d',
    },
    devToolsLayer: true,
    imageIndex: 1,
    plainImageName: 'windows-plain',
    shell: 'powershell.exe',
    templateFileName: 'template-windows-dev-tools.qcow2',
    templateNameCarriesDigest: true,
    url:
      'https://software-static.download.prss.microsoft.com/dbazure/888969d5-f34g-4e03-ac9d-1f9786c66749/26100.1742.240906-0331.ge_release_svc_refresh_SERVER_EVAL_x64FRE_en-us.iso',
  },
  'windows-desktop': {
    osFamily: 'windows',
    defaultUser: 'Administrator',
    // WIM image 2 is Server Standard Evaluation with Desktop Experience.
    desktopExperience: true,
    devToolsLayer: true,
    diskSize: WINDOWS_DESKTOP_DISK_SIZE,
    fileName: 'windows-server-2025-eval.iso',
    // Same evaluation ISO as windows; the cached copy matched this digest on 2026-12-21.
    integrity: {
      algorithm: 'sha256',
      hex: 'd0ef4502e350e3c6c53c15b1b3020d38a5ded011bf04998e950720ac8579b23d',
    },
    imageIndex: 2,
    plainImageName: 'windows-desktop-plain',
    shell: 'powershell.exe',
    templateFileName: 'template-windows-desktop-dev-tools.qcow2',
    templateNameCarriesDigest: true,
    url:
      'https://software-static.download.prss.microsoft.com/dbazure/888969d5-f34g-4e03-ac9d-1f9786c66749/26100.1742.240906-0331.ge_release_svc_refresh_SERVER_EVAL_x64FRE_en-us.iso',
  },
};

/**
 The plain Windows images without the dev-tools layer: the templates an earlier
 mvm baked and the ones a dev-tools layer is built over.
 
 @example
 ```ts
 const plain = WINDOWS_PLAIN_IMAGES['windows-plain'];
 ```
 */
export const WINDOWS_PLAIN_IMAGES: Readonly<Record<string, WindowsImageSpec>> = {
  'windows-plain': {
    osFamily: 'windows',
    defaultUser: 'Administrator',
    fileName: 'windows-server-2025-eval.iso',
    // The evaluation ISO the dev-tools layer and plain image share.
    integrity: {
      algorithm: 'sha256',
      hex: 'd0ef4502e350e3c6c53c15b1b3020d38a5ded011bf04998e950720ac8579b23d',
    },
    imageIndex: 1,
    shell: 'powershell.exe',
    templateFileName: 'template-windows.qcow2',
    url:
      'https://software-static.download.prss.microsoft.com/dbazure/888969d5-f34g-4e03-ac9d-1f9786c66749/26100.1742.240906-0331.ge_release_svc_refresh_SERVER_EVAL_x64FRE_en-us.iso',
  },
  'windows-desktop-plain': {
    osFamily: 'windows',
    defaultUser: 'Administrator',
    // WIM image 2 is Server Standard Evaluation with Desktop Experience.
    desktopExperience: true,
    diskSize: WINDOWS_DESKTOP_DISK_SIZE,
    fileName: 'windows-server-2025-eval.iso',
    integrity: {
      algorithm: 'sha256',
      hex: 'd0ef4502e350e3c6c53c15b1b3020d38a5ded011bf04998e950720ac8579b23d',
    },
    imageIndex: 2,
    shell: 'powershell.exe',
    templateFileName: 'template-windows-desktop.qcow2',
    url:
      'https://software-static.download.prss.microsoft.com/dbazure/888969d5-f34g-4e03-ac9d-1f9786c66749/26100.1742.240906-0331.ge_release_svc_refresh_SERVER_EVAL_x64FRE_en-us.iso',
  },
};

/**
 Default image shorthand when `--image` is not specified.
 */
export const DEFAULT_IMAGE = 'ubuntu';

/**
 Fallback guest configuration for custom template images.
 Uses root with systemd since the actual OS is unknown.
 
 @example
 ```ts
 createSeedIso({ name: 'vm', guest: CUSTOM_GUEST_DEFAULTS, vmDir: '...' });
 ```
 */
export const CUSTOM_GUEST_DEFAULTS: LinuxGuestConfig = {
  osFamily: 'linux',
  defaultUser: 'root',
  initSystem: 'systemd',
  shell: '/bin/sh',
};

//endregion Built-in image registry

//region The names mvm itself writes under an images folder

/**
 The file names one registry image brings: the image mvm downloads, and the
 template it bakes from it.

 @param spec - one entry of {@link IMAGES}

 @returns the downloaded file's name and the baked template's name

 @example
 ```ts
 imageFileNamesOf(IMAGES['ubuntu']);
 // => ['noble-server-cloudimg-amd64.img', 'template-ubuntu.qcow2']
 ```
 */
function imageFileNamesOf(spec: ImageSpec,): readonly string[] {
  if (spec.osFamily === 'reactos')
    return [];
  return [
    spec.fileName,
    spec.templateFileName,
  ];
}

/**
 The name of the template mvm bakes from one registry image.

 @param spec - one entry of {@link IMAGES}

 @returns the baked template's file name, or none for the ReactOS image, whose
 templates are named by build

 @example
 ```ts
 templateFileNameOf(IMAGES['ubuntu']); // ['template-ubuntu.qcow2']
 ```
 */
function templateFileNameOf(spec: ImageSpec,): readonly string[] {
  if (spec.osFamily === 'reactos')
    return [];
  return [spec.templateFileName,];
}

/**
 Names of every file mvm downloads or bakes into an images folder: the cloud
 images and installer ISOs of the registry, the undated template each registry
 image had before dated names, and the installers it caches beside them.

 Files outside this set can be templates a person made or artifacts that mvm
 no longer downloads. The migration leaves those files in place (`move-images-into-the-cache-folder.ts`).

 The ReactOS image adds no name here: its files are named by build, and the files
 `reactos-templates.ts` removes from the cache folder are only those whose names
 begin with the prefixes that module writes. No earlier mvm kept a ReactOS file
 in the data folder this set is read against.
 */
export const IMAGE_FILE_NAMES_MVM_MADE: ReadonlySet<string> = new Set([
  ...allFixedImages()
    .flatMap(imageFileNamesOf),
  VIRTIO_WIN_FILENAME,
  WINFSP_FILENAME,
],);

/**
 Names of the undated templates mvm baked before dated names, which a guest's disk
 may record as the file it was made from.

 They are the only files a move leaves a link behind for: a downloaded image is
 the backing file of nothing, and a bake's own disk is temporary
 (`move-images-into-the-cache-folder.ts`). Dated templates are baked directly in
 the cache folder and are never moved from the data folder.
 */
export const TEMPLATE_FILE_NAMES_MVM_BAKES: ReadonlySet<string> = new Set(
  allFixedImages()
    .flatMap(templateFileNameOf),
);

/**
 Every fixed image of this package: the registry entries and the plain Windows
 entries, which stay out of {@link IMAGES} so an update renews the dev-tools
 layer without installing Windows again.

 @returns every fixed image specification

 @example
 ```ts
 allFixedImages(); // [alpine, fedora, ubuntu, windows, windows-desktop, windows-plain, windows-desktop-plain]
 ```
 */
function allFixedImages(): readonly FixedImageSpec[] {
  return [
    ...Object.values(IMAGES,),
    ...Object.values(WINDOWS_PLAIN_IMAGES,),
    ...Object.values(CACHYOS_PLAIN_IMAGES,),
    ...Object.values(CACHYOS_DEV_TOOLS_IMAGES,),
  ].filter(function isFixed(spec,): spec is FixedImageSpec {
    return spec.osFamily !== 'reactos';
  },);
}

//endregion The names mvm itself writes under an images folder

//region Resolution

/**
 Resolves an image identifier to a full image spec.
 Checks the built-in registry first. If not found, looks for a custom template
 file named `<identifier>.qcow2` in the data folder's images directory, which is
 where mvm keeps every template a person built by hand.

 @param identifier - Registry shorthand (e.g. `ubuntu`, `windows`) or custom template name

 @returns Image spec for registry images, or `{ customTemplatePath }` for user-provided templates

 @throws Error when identifier matches neither the registry nor a custom template file

 @example
 ```ts
 const result = await resolveImage('ubuntu');
 // => { kind: 'registry', spec: { url: '...', ... } }

 const win = await resolveImage('windows');
 // => { kind: 'registry', spec: { osFamily: 'windows', imageIndex: 1, ... } }

 const custom = await resolveImage('my-custom');
 // => { kind: 'custom', customTemplatePath: '~/.local/share/mvm/images/my-custom.qcow2' }
 ```
 */
export async function resolveImage(identifier: string,): Promise<ResolvedImage> {
  /**
   Dev-tools CachyOS Server Edition image for this computer's processor level.
   */
  if (identifier === 'cachyos') {
    /**
     Level and dev-tools image this host's glibc loader report picks.
     */
    const choice = await cachyosDevToolsImageForHost();
    return {
      kind: 'registry',
      spec: choice.spec,
    };
  }
  /**
   Plain CachyOS Server Edition image for this computer's processor level.
   */
  if (identifier === PLAIN_CACHYOS_IMAGE_NAME) {
    /**
     Level and image this host's glibc loader report picks.
     */
    const choice = await cachyosPlainImageForHost();
    return {
      kind: 'registry',
      spec: choice.spec,
    };
  }
  /**
   Registry lookup; primary resolution path before the custom-template fallback.
   `Object.hasOwn` keeps names a plain object inherits, such as `toString` and
   `constructor`, out of the registry so they reach the unknown-image refusal.
   */
  const spec = Object.hasOwn(
    IMAGES,
    identifier,
  )
    ? IMAGES[identifier]
    : undefined;
  if (spec !== undefined) {
    return {
      kind: 'registry',
      spec,
    };
  }
  /**
   Plain Windows image lookup, for the templates a dev-tools layer stands on.
   */
  const plainSpec = Object.hasOwn(
    WINDOWS_PLAIN_IMAGES,
    identifier,
  )
    ? WINDOWS_PLAIN_IMAGES[identifier]
    : undefined;
  if (plainSpec !== undefined) {
    return {
      kind: 'registry',
      spec: plainSpec,
    };
  }

  /**
   Candidate path for a template a person made, under the data folder's images
   directory: a file only a person can make again never lands where a cache wipe
   reaches (`DATA_IMAGES_DIR` in `config.ts`).
   */
  const customPath = join(
    DATA_IMAGES_DIR,
    `${identifier}.qcow2`,
  );
  if (await pathExists(customPath,)) {
    return {
      customTemplatePath: customPath,
      kind: 'custom',
    };
  }

  /**
   Listed in the error message so an unknown identifier shows the valid choices.
   */
  const available = [
    ...Object.keys(IMAGES,),
    ...Object.keys(WINDOWS_PLAIN_IMAGES,),
    'cachyos',
    PLAIN_CACHYOS_IMAGE_NAME,
  ].join(', ',);
  throw new Error(
    `unknown image "${identifier}". Built-in images: ${available}. `
      + `For custom images, place a qcow2 template at ${customPath}`,
  );
}

/**
 Discriminated union returned by {@link resolveImage}.
 Registry images go through the download-and-template-bake pipeline.
 Custom images are used directly as backing templates.

 @example
 ```ts
 const resolved = await resolveImage('ubuntu');
 if (resolved.kind === 'registry') {
   resolved.spec.url; // download URL
 }
 ```
 */
export type ResolvedImage =
  | {
    customTemplatePath: string;
    kind: 'custom';
  }
    | {
      kind: 'registry';
      spec: ImageSpec;
    };

//endregion Resolution
