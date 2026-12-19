/**
 The files a ReactOS template carries beyond ReactOS itself: the QEMU guest agent
 and the VirtIO serial driver it answers through.

 The guest agent on the current `virtio-win.iso` does not start on ReactOS: it
 imports `CM_Get_DevNode_PropertyW`, which ReactOS's `CFGMGR32.dll` lacks, and
 API sets Windows 8 added
 (`doc/troubleshooting/qemu-ga-in-current-virtio-win-does-not-start-on-reactos.md`), so the
 agent comes from Fedora's archive at version 7.6.2, which ran on ReactOS on 2026-12-18. The owner chose it
 that day (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).
 Both are checked against the fingerprints below, because neither address
 promises the same bytes forever and `virtio-win.iso` is not pinned at all.

 Everything is unpacked with `bsdtar`, the program the owner chose for ReactOS's
 own archives.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  mkdir,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { IMAGES_DIR, } from './config.ts';
import { downloadIfMissing, } from './image.ts';
import { spawn, } from './spawn.ts';

//region What is fetched

/**
 Fedora's archived 64-bit agent package of version 7.6.2.
 */
export const REACTOS_AGENT_PACKAGE = {
  fileName: 'qemu-ga-x64-7.6.2.msi',
  // `sha256sum` of the file downloaded from `url` on 2026-12-18.
  sha256: '5b511e99353771a98209a965d829d72a6a12ff67766be740133ba996073111b0',
  url: 'https://fedorapeople.org/groups/virt/virtio-win/direct-downloads/archive-qemu-ga/qemu-ga-win-7.6.2-2.el7ev/qemu-ga-x64.msi',
} as const;

/**
 The agent package's files, by their names in its cabinet, with the names the
 agent loads them by. `libgcc_arch_lib` is the GCC runtime `qemu_ga.exe` imports as
 `libgcc_s_seh-1.dll`, read with `objdump -p` on 2026-12-18.
 */
const AGENT_FILE_NAMES: Readonly<Record<string, string>> = {
  'gspawn-win64-helper-console.exe': 'gspawn-win64-helper-console.exe',
  'gspawn-win64-helper.exe': 'gspawn-win64-helper.exe',
  'iconv.dll': 'iconv.dll',
  libgcc_arch_lib: 'libgcc_s_seh-1.dll',
  'libglib_2.0_0.dll': 'libglib-2.0-0.dll',
  'libintl_8.dll': 'libintl-8.dll',
  'libssp_0.dll': 'libssp-0.dll',
  'libwinpthread_1.dll': 'libwinpthread-1.dll',
  'qemu_ga.exe': 'qemu-ga.exe',
};

/**
 The serial driver's files in `virtio-win.iso`, with their fingerprints. The
 Server 2003 amd64 files are the ones tried, and `bsdtar` reads them as hard links
 to these XP ones, which hold the same bytes (`sha256sum` of both on 2026-12-18).
 */
const SERIAL_DRIVER_FILES: readonly {
  readonly isoPath: string;
  readonly name: string;
  readonly sha256: string;
}[] = [
  {
    isoPath: 'vioserial/xp/amd64/vioser.inf',
    name: 'vioser.inf',
    sha256: '7279def9d2d002dc578df745b994ab38478586d9724da9f4f0f2187ee7290bf3',
  },
  {
    isoPath: 'vioserial/xp/amd64/vioser.sys',
    name: 'vioser.sys',
    sha256: '437ba2b7eed72d2fb7a46bd3e65f9f201a33ee5942ee2acf06d5eafaaf5d7e85',
  },
  {
    isoPath: 'vioserial/xp/amd64/WdfCoInstaller01009.dll',
    name: 'WdfCoInstaller01009.dll',
    sha256: '18487b4ff94edccc98ed59d9fca662d4a1331c5f1e14df8db3093256dd9f1c3e',
  },
];

/**
 Bytes a cabinet starts with.
 */
const CABINET_SIGNATURE = 'MSCF';

/**
 Offset of a cabinet's own length in its header (`cbCabinet`).
 */
const CABINET_LENGTH_OFFSET = 8;

//endregion What is fetched

//region Checks

/**
 One file the template carries, under the name it gets in the guest.

 @example
 ```ts
 const file: CarriedFile = { hostPath: '/home/user/.local/share/mvm/vms/bake/agent/qemu-ga.exe', name: 'qemu-ga.exe' };
 ```
 */
export type CarriedFile = {
  readonly hostPath: string;
  readonly name: string;
};

/**
 The SHA-256 of some bytes, in lower-case hexadecimal.

 @param bytes - what is fingerprinted

 @returns the fingerprint

 @example
 ```ts
 sha256Of(Buffer.from('')); // => 'e3b0c442...'
 ```
 */
function sha256Of(bytes: Uint8Array,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 Refuses a file whose fingerprint is not the one pinned.

 @param bytes - the file's bytes

 @param expected - the pinned fingerprint

 @param what - the file, named in the refusal

 @throws Error when the fingerprints differ

 @example
 ```ts
 refuseUnlessFingerprint({ bytes, expected: REACTOS_AGENT_PACKAGE.sha256, what: 'the agent package' });
 ```
 */
function refuseUnlessFingerprint({
  bytes,
  expected,
  what,
}: {
  readonly bytes: Uint8Array;
  readonly expected: string;
  readonly what: string;
},): void {
  /**
   The fingerprint the bytes have.
   */
  const actual = sha256Of(bytes,);
  if (actual !== expected) {
    throw new Error(
      `${what} has the SHA-256 ${actual}, but mvm was built against ${expected}; the file changed where mvm reads it from, so no ReactOS template is made from it. Report it, so the new file can be tried and pinned`,
    );
  }
}

//endregion Checks

//region The agent

/**
 Downloads the agent package into the images folder when it is not there, and
 checks its fingerprint either way.

 @returns the package's path

 @throws Error when the download fails or the file is not the pinned one

 @example
 ```ts
 const msi = await ensureReactosAgentPackage();
 ```
 */
export async function ensureReactosAgentPackage(): Promise<string> {
  /**
   Where the package is kept.
   */
  const path = await downloadIfMissing({
    destPath: join(
      IMAGES_DIR,
      REACTOS_AGENT_PACKAGE.fileName,
    ),
    refresh: false,
    tag: ensureReactosAgentPackage.name,
    url: REACTOS_AGENT_PACKAGE.url,
  },);
  refuseUnlessFingerprint({
    bytes: await readFile(path,),
    expected: REACTOS_AGENT_PACKAGE.sha256,
    what: path,
  },);
  return path;
}

/**
 Unpacks the agent from its package with `bsdtar` and names its files as the
 agent loads them.

 The package stores its one cabinet whole, starting at its first `MSCF`: true of
 the pinned package, whose fingerprint keeps it true, so the cabinet is cut out
 by the length its own header gives and no reader of Windows Installer packages
 is needed.

 @param folder - an empty folder of the bake's own

 @param packagePath - the checked agent package

 @returns the agent's files under their guest names

 @throws Error when the package holds no cabinet or `bsdtar` fails

 @example
 ```ts
 const files = await unpackReactosAgent({ folder: '/vms/bake/agent', packagePath: msi });
 ```
 */
export async function unpackReactosAgent({
  folder,
  packagePath,
}: {
  readonly folder: string;
  readonly packagePath: string;
},): Promise<readonly CarriedFile[]> {
  /**
   The package's bytes.
   */
  const bytes = await readFile(packagePath,);
  /**
   Where the cabinet starts.
   */
  const start = bytes.indexOf(CABINET_SIGNATURE,);
  if (start === (-1))
    throw new Error(`${packagePath} holds no cabinet, so the guest agent cannot be unpacked from it`,);
  /**
   The cabinet's own length.
   */
  const length = bytes.readUInt32LE(start + CABINET_LENGTH_OFFSET,);
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Where the cabinet is written to be unpacked.
   */
  const cabinetPath = join(
    folder,
    'agent.cab',
  );
  await writeFile(
    cabinetPath,
    bytes.subarray(
      start,
      start + length,
    ),
  );
  await spawn({
    args: [
      '-xf',
      cabinetPath,
      '-C',
      folder,
      ...Object.keys(AGENT_FILE_NAMES,),
    ],
    command: 'bsdtar',
    notFoundRemedy: BSDTAR_REMEDY,
  },);
  return await Promise.all(
    Object.entries(AGENT_FILE_NAMES,)
      .map(async function nameAsLoaded([inCabinet, guestName,]: readonly [
        string,
        string,
      ],): Promise<CarriedFile> {
        /**
         The file under its guest name.
         */
        const hostPath = join(
          folder,
          guestName,
        );
        if (inCabinet !== guestName)
          await rename(
            join(
              folder,
              inCabinet,
            ),
            hostPath,
          );
        return {
          hostPath,
          name: guestName,
        };
      },),
  );
}

//endregion The agent

//region The serial driver

/**
 What a host without `bsdtar` is told.
 */
export const BSDTAR_REMEDY =
  'mvm unpacks ReactOS builds and the files its guests carry with `bsdtar`, which libarchive provides; install the host package that provides it (on CachyOS and Arch Linux, `libarchive`)';

/**
 Unpacks the serial driver from `virtio-win.iso` and checks each file's
 fingerprint.

 @param folder - an empty folder of the bake's own

 @param virtioWinIsoPath - the cached `virtio-win.iso`

 @returns the driver's files under their guest names

 @throws Error when `bsdtar` fails or a file is not the pinned one

 @example
 ```ts
 const files = await unpackSerialDriver({ folder: '/vms/bake/driver', virtioWinIsoPath });
 ```
 */
export async function unpackSerialDriver({
  folder,
  virtioWinIsoPath,
}: {
  readonly folder: string;
  readonly virtioWinIsoPath: string;
},): Promise<readonly CarriedFile[]> {
  await mkdir(
    folder,
    { recursive: true, },
  );
  await spawn({
    args: [
      '-xf',
      virtioWinIsoPath,
      '-C',
      folder,
      ...SERIAL_DRIVER_FILES.map(function isoPathOf(file,) {
        return file.isoPath;
      },),
    ],
    command: 'bsdtar',
    notFoundRemedy: BSDTAR_REMEDY,
  },);
  return await Promise.all(SERIAL_DRIVER_FILES.map(async function checked(file,): Promise<CarriedFile> {
    /**
     Where `bsdtar` put it.
     */
    const hostPath = join(
      folder,
      file.isoPath,
    );
    refuseUnlessFingerprint({
      bytes: await readFile(hostPath,),
      expected: file.sha256,
      what: `${file.isoPath} in ${virtioWinIsoPath}`,
    },);
    return {
      hostPath,
      name: file.name,
    };
  },),);
}

//endregion The serial driver
