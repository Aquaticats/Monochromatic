import { join, } from 'node:path';

import { DATA_IMAGES_DIR, } from './config.ts';
import { pathExists, } from './path-exists.ts';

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
   Cached ISO filename under the images folder of the account's cache.
   */
  readonly fileName: string;
  /**
   Undated template filename of this image, `template-windows.qcow2` for example:
   the name an earlier mvm baked, which counts as the oldest beside dated ones.
   */
  readonly templateFileName: string;
  /**
   Remote URL to download the evaluation ISO from.
   */
  readonly url: string;
  /**
   WIM image index for unattended install (1-based, selects the OS edition).
   */
  readonly imageIndex: number;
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
 Stable download URL for the latest virtio-win ISO from the Fedora project.
 Contains VirtIO storage/network drivers and the QEMU guest agent installer
 for Windows guests. Redirects to the latest versioned filename on download.
 */
export const VIRTIO_WIN_URL =
  'https://fedorapeople.org/groups/virt/virtio-win/direct-downloads/stable-virtio/virtio-win.iso';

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

/**
 Cached filename for `mise.exe`, which the Windows guest images carry for the
 lifecycle tests.
 */
export const WINDOWS_TOOL_RUNNER_FILENAME = 'mise.exe';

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
    guestAgentIsSelinuxConfined: true,
    initSystem: 'systemd',
    shell: '/bin/bash',
    templateFileName: 'template-fedora.qcow2',
    url:
      'https://download.fedoraproject.org/pub/fedora/linux/releases/43/Cloud/x86_64/images/Fedora-Cloud-Base-Generic-43-1.6.x86_64.qcow2',
  },
  reactos: REACTOS_IMAGE,
  ubuntu: {
    osFamily: 'linux',
    defaultUser: 'ubuntu',
    fileName: 'noble-server-cloudimg-amd64.img',
    initSystem: 'systemd',
    shell: '/bin/bash',
    templateFileName: 'template-ubuntu.qcow2',
    url: 'https://cloud-images.ubuntu.com/noble/current/noble-server-cloudimg-amd64.img',
  },
  windows: {
    osFamily: 'windows',
    defaultUser: 'Administrator',
    fileName: 'windows-server-2025-eval.iso',
    imageIndex: 1,
    shell: 'powershell.exe',
    templateFileName: 'template-windows.qcow2',
    url:
      'https://go.microsoft.com/fwlink/?linkid=2293312&clcid=0x409&culture=en-us&country=us',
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

 A file in an images folder whose name is not one of these was neither downloaded
 nor baked by mvm, so it can only be a template a person made, and nothing mvm
 does may remove it (`move-images-into-the-cache-folder.ts`).

 The ReactOS image adds no name here: its files are named by build, and the files
 `reactos-templates.ts` removes from the cache folder are only those whose names
 begin with the prefixes that module writes. No earlier mvm kept a ReactOS file
 in the data folder this set is read against.
 */
export const IMAGE_FILE_NAMES_MVM_MADE: ReadonlySet<string> = new Set([
  ...Object.values(IMAGES,)
    .flatMap(imageFileNamesOf),
  VIRTIO_WIN_FILENAME,
  WINFSP_FILENAME,
  WINDOWS_TOOL_RUNNER_FILENAME,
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
  Object.values(IMAGES,)
    .flatMap(templateFileNameOf),
);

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
 // => { kind: 'custom', customTemplatePath: '/home/user/.local/share/mvm/images/my-custom.qcow2' }
 ```
 */
export async function resolveImage(identifier: string,): Promise<ResolvedImage> {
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
  const available = Object.keys(IMAGES,)
    .join(', ',);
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
