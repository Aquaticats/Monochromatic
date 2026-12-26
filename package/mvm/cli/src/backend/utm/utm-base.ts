/**
 The base of the UTM backend: one finished Ubuntu 24.04 arm64 cloud image on the
 external drive, checked against Canonical's checksum, turned into a raw disk
 with UTM's own `qemu-img`, given an EFI variable store and a NoCloud seed,
 started once, prepared so a copy gets an address of its own (its netplan names
 no hardware address), shut down cleanly and never started again.

 The two small programs of ours this needs (the EFI variable store and the
 `qemu-img` dlopen helper) carry their source here, are built on the Mac once,
and the hash of each source is kept beside the built binary.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  readHostText,
  runOnHost,
  writeHostText,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import {
  posixQuote,
  runUtmctl,
} from './utmctl.ts';
import {
  newUtmUuid,
  utmConfigPlist,
} from './utm-bundle.ts';
import {
  baseKeyDir,
  ensureKeypair,
  guestSshArgs,
  utmSshCommand,
  waitForGuestSsh,
} from './utm-ssh.ts';
import { spawn, } from '../../spawn.ts';

//region Sources the Mac builds once

/**
 Source of the Swift program that makes an EFI variable store with
 `VZEFIVariableStore(creatingVariableStoreAt:)`, as the trial ran it.
 */
export const EFI_STORE_SWIFT_SOURCE = `import Foundation
import Virtualization

let path = CommandLine.arguments[1]
let url = URL(fileURLWithPath: path)
do {
    let store = try VZEFIVariableStore(creatingVariableStoreAt: url)
    print("created \\(type(of: store))")
} catch {
    fputs("error: \\(error)\\n", stderr)
    exit(1)
}
`;

/**
 Entitlements the ad-hoc signature of the EFI helper carries, as the trial signed
 it.
 */
export const EFI_ENTITLEMENTS = `<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>com.apple.security.virtualization</key><true/>
  <key>com.apple.security.cs.disable-library-validation</key><true/>
</dict>
</plist>
`;

/**
 Source of the small dlopen helper that calls UTM's own `qemu-img` in its
 frameworks, as the trial compiled it.
 */
export const QEMU_IMG_HELPER_C_SOURCE = `#include <dlfcn.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    void *h = dlopen("/Applications/UTM.app/Contents/Frameworks/qemu-img.framework/qemu-img", RTLD_NOW | RTLD_LOCAL);
    if (!h) {
        fprintf(stderr, "dlopen: %s\\n", dlerror());
        return 111;
    }
    int (*m)(int, char **) = (int (*)(int, char **))dlsym(h, "main");
    if (!m) {
        fprintf(stderr, "dlsym main: %s\\n", dlerror());
        return 112;
    }
    return m(argc, argv);
}
`;

//endregion Sources the Mac builds once

//region Host helper

/**
 Runs one bounded POSIX shell script on the Mac.

 @param alias - SSH alias of the Mac

 @param script - script text

 @param deadlineMs - milliseconds the call may take

 @returns what the script printed

 @throws Error when the script ended nonzero
 */
async function runMac({
  alias,
  deadlineMs = 600_000,
  script,
}: {
  readonly alias: string;
  readonly deadlineMs?: number;
  readonly script: string;
},): Promise<string> {
  /**
   Answer of the call.
   */
  const answer = await runOnHost({
    alias,
    deadlineMs,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`script on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr.trim() || answer.stdout.trim() || 'no output')}`,);
  }
  return answer.stdout;
}

//endregion Host helper

//region The base

/**
 What the base record on the Mac holds.
 */
export type UtmBaseRecord = {
  readonly state: 'ready';
  readonly uuid: string;
  readonly folder: string;
  readonly bundle: string;
  readonly imageSha256: string;
  readonly efiSourceSha256: string;
  readonly qemuImgSourceSha256: string;
};

/**
 Makes sure the base stands on the Mac, building it once when absent, and
 refuses when the external drive is not there.

 @param alias - SSH alias of the Mac

 @returns the base record

 @throws Error when `/Volumes/MacData` is not there or a step of the build fails

 @example
 ```ts
 const base = await ensureUtmBase({ alias: 'm1' });
 ```
 */
export async function ensureUtmBase({ alias, }: { readonly alias: string; },): Promise<UtmBaseRecord> {
  /**
   Root folder mvm keeps its files in on the Mac.
   */
  const root = utmBaseFolder();
  /**
   Folder holding the base bundle and its build record.
   */
  const folder = `${root}/base`;
  /**
   Bundle path of the base.
   */
  const bundle = `${folder}/mvm-base.utm`;
  /**
   Whether the external drive stands there.
   */
  const driveThere = (await runMac({
    alias,
    script: 'if [ -d /Volumes/MacData ]; then printf YES; else printf NO; fi',
  },)).trim()
    === 'YES';
  if (!driveThere) {
    throw new Error(`the external drive /Volumes/MacData is not there on host ${alias}; nothing is made on the internal disk`,);
  }
  /**
   Build record already standing on the Mac.
   */
  const recordText = await readHostText({
    alias,
    os: 'macos',
    path: `${folder}/base.json`,
  },);
  if (recordText.trim() !== '') {
    /**
     Parsed record.
     */
    const record = JSON.parse(recordText,) as UtmBaseRecord;
    if (record.state === 'ready') {
      /**
       Whether the base bundle still stands.
       */
      const bundleThere = (await runMac({
        alias,
        script: `if [ -d ${posixQuote(record.bundle,)} ]; then printf YES; else printf NO; fi`,
      },)).trim()
        === 'YES';
      if (bundleThere)
        return record;
    }
  }
  /**
   Hash of the EFI helper source.
   */
  const efiSourceSha256 = createHash('sha256',)
    .update(EFI_STORE_SWIFT_SOURCE,)
    .digest('hex',);
  /**
   Hash of the qemu-img helper source.
   */
  const qemuImgSourceSha256 = createHash('sha256',)
    .update(QEMU_IMG_HELPER_C_SOURCE,)
    .digest('hex',);
  /**
   Keypair the base carries, kept on this computer.
   */
  const baseKey = await ensureKeypair({ dir: baseKeyDir(), },);
  /**
   UUID of the base bundle.
   */
  const uuid = newUtmUuid();
  /**
   Scripts and seed sources written before the build script runs.
   */
  await writeHostText({
    alias,
    os: 'macos',
    path: `${folder}/efi-store.swift`,
    text: EFI_STORE_SWIFT_SOURCE,
  },);
  await writeHostText({
    alias,
    os: 'macos',
    path: `${folder}/efi-entitlements.plist`,
    text: EFI_ENTITLEMENTS,
  },);
  await writeHostText({
    alias,
    os: 'macos',
    path: `${folder}/qemu-img-helper.c`,
    text: QEMU_IMG_HELPER_C_SOURCE,
  },);
  await writeHostText({
    alias,
    os: 'macos',
    path: `${folder}/seed/user-data`,
    text: `#cloud-config
users:
  - name: mvm
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
    lock_passwd: false
    ssh_authorized_keys:
      - ${baseKey.publicKey}
ssh_pwauth: false
package_update: false
`,
  },);
  await writeHostText({
    alias,
    os: 'macos',
    path: `${folder}/seed/meta-data`,
    text: 'instance-id: mvm-base\nlocal-hostname: mvm-base\n',
  },);
  await writeHostText({
    alias,
    os: 'macos',
    path: `${bundle}/config.plist`,
    text: utmConfigPlist({
      cpus: 2,
      diskPath: 'disk.raw',
      efiVariableStorePath: 'efi_vars.fd',
      macAddress: '02:6d:76:6d:00:01',
      memoryMiB: 2_048,
      name: 'mvm-base',
      network: 'shared',
      seedIsoPath: 'seed.iso',
      uuid,
    },),
  },);
  /**
   Image file name Canonical publishes for Ubuntu 24.04 arm64.
   */
  const imageName = 'noble-server-cloudimg-arm64.img';
  /**
   Download, checksum, build helpers once with source hashes, convert and make the bundle data.
   */
  const imageSha256 = (await runMac({
    alias,
    deadlineMs: 1_800_000,
    script: `set -e
mkdir -p ${posixQuote(`${bundle}/Data`,)}
cd ${posixQuote(folder,)}
if [ ! -f ${imageName} ]; then
  curl -fL -o ${imageName} https://cloud-images.ubuntu.com/noble/current/${imageName}
  curl -fL -o SHA256SUMS https://cloud-images.ubuntu.com/noble/current/SHA256SUMS
fi
expected="$(awk -v name=${imageName} '$2 == name || $2 == "*" name { print $1 }' SHA256SUMS)"
actual="$(shasum -a 256 ${imageName} | awk '{ print $1 }')"
if [ -z "$expected" ] || [ "$expected" != "$actual" ]; then
  echo "checksum mismatch for ${imageName}" >&2
  exit 1
fi
if [ ! -x qimg ] || [ "$(cat qimg.source.sha256 2>/dev/null)" != "${qemuImgSourceSha256}" ]; then
  clang -o qimg qemu-img-helper.c -Wl,-rpath,/Applications/UTM.app/Contents/Frameworks
  printf %s ${qemuImgSourceSha256} > qimg.source.sha256
fi
if [ ! -x efi-store ] || [ "$(cat efi-store.source.sha256 2>/dev/null)" != "${efiSourceSha256}" ]; then
  swiftc -o efi-store efi-store.swift
  codesign -s - --entitlements efi-entitlements.plist efi-store
  printf %s ${efiSourceSha256} > efi-store.source.sha256
fi
if [ ! -f ${bundle}/Data/disk.raw ]; then
  ./qimg convert -f qcow2 -O raw -S 4k ${imageName} ${bundle}/Data/disk.raw
fi
if [ ! -f ${bundle}/Data/seed.iso ]; then
  hdiutil makehybrid -iso -joliet -default-volume-name cidata -o ${bundle}/Data/seed.iso seed
fi
if [ ! -f ${bundle}/Data/efi_vars.fd ]; then
  ./efi-store ${bundle}/Data/efi_vars.fd
fi
printf %s "$actual"`,
  },)).trim()
    .split('\n',)
    .at(-1)
    ?.trim()
    ?? '';
  await runMac({
    alias,
    script: `set -e
open -g -a /Applications/UTM.app ${posixQuote(bundle,)}`,
  },);
  /**
   Start answer of the base.
   */
  const started = await runUtmctl({
    alias,
    args: [
      'start',
      uuid,
    ],
  },);
  if (started.status !== 0) {
    throw new Error(`starting the base in UTM failed: ${(started.stderr.trim() || started.stdout.trim() || 'no output')}`,);
  }
  /**
   Address UTM answers for the base.
   */
  let address = '';
  /**
   When the address wait started.
   */
  const addressStarted = Date.now();
  while ((address === '') && ((Date.now() - addressStarted) < 300_000)) {
    // oxlint-disable-next-line no-await-in-loop -- one address question at a time until it answers
    const answer = await runUtmctl({
      alias,
      args: [
        'ip-address',
        uuid,
      ],
    },);
    if (answer.status === 0) {
      /**
       Text after the comma.
       */
      const after = answer.stdout.includes(',',)
        ? answer.stdout.slice(answer.stdout.indexOf(',',) + 1,)
        : '';
      /**
       Trimmed candidate.
       */
      const candidate = after.trim();
      if ((candidate !== '') && (!candidate.startsWith('[',)))
        address = candidate;
    }
    if (address === '') {
      // oxlint-disable-next-line no-await-in-loop -- wait between questions
      await new Promise(function pause(resolve,) {
        setTimeout(
          resolve,
          2_000,
        );
      },);
    }
  }
  if (address === '') {
    throw new Error(`the base on host ${alias} never answered with an address; UTM's list still names ${uuid}`,);
  }
  await waitForGuestSsh({
    address,
    alias,
    deadlineMs: 120_000,
    keyPath: baseKey.privateKeyPath,
  },);
  /**
   Guest command that removes netplan's hardware-address match and set-name
   lines so a copy gets an address of its own, then applies netplan.
   */
  const prepareCommand = `sudo sed -i -e /match:/d -e /macaddress:/d -e /set-name:/d /etc/netplan/50-cloud-init.yaml && sudo netplan apply && echo PREPARED`;
  /**
   Command and leading words of the ssh program.
   */
  const [program, ...leading] = utmSshCommand();
  await spawn({
    args: [
      ...leading,
      ...guestSshArgs({
        address,
        alias,
        command: prepareCommand,
        keyPath: baseKey.privateKeyPath,
      },),
    ],
    command: program,
  },);
  await spawn({
    args: [
      ...leading,
      ...guestSshArgs({
        address,
        alias,
        command: 'sudo shutdown -h now',
        keyPath: baseKey.privateKeyPath,
      },),
    ],
    command: program,
  },);
  /**
   Waits until UTM reports the base stopped, bounded.
   */
  let stopped = false;
  /**
   When the stop wait started.
   */
  const stopStarted = Date.now();
  while ((!stopped) && ((Date.now() - stopStarted) < 120_000)) {
    // oxlint-disable-next-line no-await-in-loop -- one status question at a time until stopped
    const status = await runUtmctl({
      alias,
      args: [
        'status',
        uuid,
      ],
    },);
    if ((status.status === 0) && (status.stdout.trim() === 'stopped'))
      stopped = true;
    else {
      // oxlint-disable-next-line no-await-in-loop -- wait between questions
      await new Promise(function pause(resolve,) {
        setTimeout(
          resolve,
          2_000,
        );
      },);
    }
  }
  /**
   Record written to the Mac.
   */
  const record: UtmBaseRecord = {
    bundle,
    efiSourceSha256,
    folder,
    imageSha256,
    qemuImgSourceSha256,
    state: 'ready',
    uuid,
  };
  await writeHostText({
    alias,
    os: 'macos',
    path: `${folder}/base.json`,
    text: `${JSON.stringify(
      record,
      null,
      2,
    )}\n`,
  },);
  return record;
}

//endregion The base
