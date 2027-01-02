/**
 The starters mvm builds and signs on the Mac for macOS and Windows for Arm
 guests: each source lives in the package and the Mac keeps the binary below
 mvm's folder on the external drive. A starter is built again when its binary
 is missing or older than its source.

 @module
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runOnHost, } from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import {
  MACOS_GUEST_HELPER_ENTITLEMENTS,
  MACOS_GUEST_HELPER_SWIFT_SOURCE,
} from './macos-guest-virtualization-helper-source.ts';
import {
  WINDOWS_GUEST_QEMU_STARTER_C_SOURCE,
  WINDOWS_GUEST_QEMU_STARTER_ENTITLEMENTS,
} from './windows-guest-qemu-starter-source.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Types

/**
 The two guest kinds on the Mac that mvm runs through its own starter.
 */
export type MacGuestKind = 'macos' | 'windows';

//endregion Types

//region Constants

/**
 Name of mvm's macOS helper folder directly below its own folder on the Mac.
 */
export const MACOS_HELPER_FOLDER_NAME = 'macos-helper';

/**
 Name of mvm's Windows starter folder directly below its own folder on the Mac.
 */
export const WINDOWS_STARTER_FOLDER_NAME = 'windows-starter';

//endregion Constants

//region Paths

/**
 Folder on the Mac holding the built starter and its source of one guest kind.

 @param kind - guest kind

 @returns folder path

 @example
 ```ts
 macStarterFolder('macos'); // '/Volumes/MacData/mvm/macos-helper'
 ```
 */
export function macStarterFolder(kind: MacGuestKind,): string {
  /**
   Folder name of this kind's starter.
   */
  const name = (kind === 'macos') ? MACOS_HELPER_FOLDER_NAME : WINDOWS_STARTER_FOLDER_NAME;
  return `${utmBaseFolder()}/${name}`;
}

/**
 Path of the starter binary on the Mac.

 @param kind - guest kind

 @returns binary path

 @example
 ```ts
 macStarterBinary('windows');
 ```
 */
export function macStarterBinary(kind: MacGuestKind,): string {
  /**
   Binary file name inside the starter folder.
   */
  const name = (kind === 'macos') ? 'macos-guest-helper' : 'windows-guest-starter';
  return `${macStarterFolder(kind,)}/${name}`;
}

/**
 Path of the starter source file on the Mac.

 @param kind - guest kind

 @returns source path
 */
function macStarterSourcePath(kind: MacGuestKind,): string {
  /**
   Source file name inside the starter folder.
   */
  const name = (kind === 'macos') ? 'macos-guest-helper.swift' : 'windows-guest-starter.c';
  return `${macStarterFolder(kind,)}/${name}`;
}

/**
 Folder on the Mac holding the built macOS helper and its source.

 @returns folder path

 @example
 ```ts
 macosHelperFolder(); // '/Volumes/MacData/mvm/macos-helper'
 ```
 */
export function macosHelperFolder(): string {
  return macStarterFolder('macos',);
}

/**
 Path of the macOS helper binary on the Mac.

 @returns binary path

 @example
 ```ts
 macosHelperBinary();
 ```
 */
export function macosHelperBinary(): string {
  return macStarterBinary('macos',);
}

//endregion Paths

//region Building

/**
 Makes sure the starter binary of one guest kind stands on the Mac and is newer
 than its source, building and signing it when missing or older, and saying so
 in one line.

 @param alias - SSH alias of the Mac

 @param kind - guest kind

 @returns path of the starter binary on the Mac

 @throws Error when the build or signature fails

 @example
 ```ts
 const helper = await ensureMacStarter({ alias: 'm1', kind: 'macos' });
 ```
 */
export async function ensureMacStarter({
  alias,
  kind,
}: {
  readonly alias: string;
  readonly kind: MacGuestKind;
},): Promise<string> {
  /**
   Folder holding the source, binary and temporary files.
   */
  const folder = macStarterFolder(kind,);
  /**
   Source path on the Mac.
   */
  const sourcePath = macStarterSourcePath(kind,);
  /**
   Binary path on the Mac.
   */
  const binaryPath = macStarterBinary(kind,);
  /**
   Source text of this kind's starter.
   */
  const sourceText = (kind === 'macos')
    ? MACOS_GUEST_HELPER_SWIFT_SOURCE
    : WINDOWS_GUEST_QEMU_STARTER_C_SOURCE;
  /**
   Entitlements text of this kind's starter.
   */
  const entitlementsText = (kind === 'macos')
    ? MACOS_GUEST_HELPER_ENTITLEMENTS
    : WINDOWS_GUEST_QEMU_STARTER_ENTITLEMENTS;
  /**
   Source encoded so no quoting crosses the host shell.
   */
  const encodedSource = Buffer.from(
    sourceText,
    'utf8',
  )
    .toString('base64',);
  /**
   Entitlements encoded the same way.
   */
  const encodedEntitlements = Buffer.from(
    entitlementsText,
    'utf8',
  )
    .toString('base64',);
  /**
   Compiler line of this kind's starter.
   */
  const buildLine = (kind === 'macos')
    ? 'swiftc -o "$bin" "$src"'
    : 'clang -o "$bin" "$src" -framework CoreFoundation -Wl,-rpath,/Applications/UTM.app/Contents/Frameworks';
  /**
   Script that writes the source only when it differs, then builds and signs
   when the binary is missing or older than the source.
   */
  const script = `set -e
folder=${shellQuote(folder,)}
mkdir -p "$folder"
src=${shellQuote(sourcePath,)}
tmp="$folder/.source.$$"
printf %s ${shellQuote(encodedSource,)} | base64 -d > "$tmp"
if [ -f "$src" ] && cmp -s "$tmp" "$src"; then
  rm -f -- "$tmp"
else
  mv -- "$tmp" "$src"
fi
bin=${shellQuote(binaryPath,)}
if [ ! -x "$bin" ] || [ "$src" -nt "$bin" ]; then
  ent="$folder/.entitlements.$$"
  printf %s ${shellQuote(encodedEntitlements,)} | base64 -d > "$ent"
  ${buildLine}
  codesign --force --sign - --entitlements "$ent" "$bin"
  rm -f -- "$ent"
  printf BUILT
else
  printf READY
fi`;
  /**
   What the build script answered.
   */
  const answer = await runOnHost({
    alias,
    deadlineMs: 180_000,
    words: [
      'sh',
      '-c',
      shellQuote(script,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`building the ${kind} guest starter on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr
      .trim()
      || answer.stdout
        .trim()
      || 'no output')}`,);
  }
  if (answer.stdout
    .includes('BUILT',)) {
    tagged({
      tag: ensureMacStarter.name,
      l,
    },)
      .info(`built and signed the ${kind} guest starter on host ${alias} at ${binaryPath}`,);
  }
  return binaryPath;
}

/**
 Makes sure the macOS guest helper stands on the Mac.

 @param alias - SSH alias of the Mac

 @returns path of the helper binary on the Mac

 @example
 ```ts
 await ensureMacosGuestHelper({ alias: 'm1' });
 ```
 */
export async function ensureMacosGuestHelper({ alias, }: {
  readonly alias: string;
},): Promise<string> {
  return await ensureMacStarter({
    alias,
    kind: 'macos',
  },);
}

/**
 Makes sure the Windows for Arm guest starter stands on the Mac.

 @param alias - SSH alias of the Mac

 @returns path of the starter binary on the Mac

 @example
 ```ts
 await ensureWindowsGuestStarter({ alias: 'm1' });
 ```
 */
export async function ensureWindowsGuestStarter({ alias, }: {
  readonly alias: string;
},): Promise<string> {
  return await ensureMacStarter({
    alias,
    kind: 'windows',
  },);
}

//endregion Building
