/**
 The helper mvm builds and signs on the Mac for macOS guests: its source lives
 in the package, and the Mac keeps the binary below mvm's folder on the external
 drive. It is built again when the binary is missing or older than its source.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { runOnHost, } from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import {
  MACOS_GUEST_HELPER_ENTITLEMENTS,
  MACOS_GUEST_HELPER_SWIFT_SOURCE,
} from './macos-guest-virtualization-helper-source.ts';
import { posixQuote, } from './utmctl.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable naming the macOS base bundle on the Mac, for stand-ins
 and throwaway hosts.
 */
export const MACOS_BASE_BUNDLE_ENV = 'MVM_UTM_MACOS_BASE_BUNDLE';

/**
 Where the kept macOS base bundle stands on the Mac unless the environment
 names another.
 */
const DEFAULT_MACOS_BASE_BUNDLE = '/Volumes/MacData/mvm-probe-macos/base.utm';

/**
 Name of mvm's helper folder directly below its own folder on the Mac.
 */
export const MACOS_HELPER_FOLDER_NAME = 'macos-helper';

/**
 Name of the helper binary inside the helper folder.
 */
const HELPER_BINARY_NAME = 'macos-guest-helper';

/**
 Name of the helper source inside the helper folder, kept beside the binary so
 an older binary is rebuilt when the source changes.
 */
const HELPER_SOURCE_NAME = 'macos-guest-helper.swift';

//endregion Constants

//region Paths

/**
 Path of the macOS base bundle on the Mac.

 @returns base bundle path

 @example
 ```ts
 macosBaseBundle();
 ```
 */
export function macosBaseBundle(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[MACOS_BASE_BUNDLE_ENV] ?? '').trim();
  return (override === '') ? DEFAULT_MACOS_BASE_BUNDLE : override;
}

/**
 Folder on the Mac holding the built helper and its source.

 @returns folder path

 @example
 ```ts
 macosHelperFolder(); // '/Volumes/MacData/mvm/macos-helper'
 ```
 */
export function macosHelperFolder(): string {
  return `${utmBaseFolder()}/${MACOS_HELPER_FOLDER_NAME}`;
}

/**
 Path of the helper binary on the Mac.

 @returns binary path

 @example
 ```ts
 macosHelperBinary();
 ```
 */
export function macosHelperBinary(): string {
  return `${macosHelperFolder()}/${HELPER_BINARY_NAME}`;
}

//endregion Paths

//region Building

/**
 Makes sure the helper binary stands on the Mac and is newer than its source,
 building and signing it when missing or older, and saying so in one line.

 @param alias - SSH alias of the Mac

 @returns path of the helper binary on the Mac

 @throws Error when the build or signature fails

 @example
 ```ts
 const helper = await ensureMacosGuestHelper({ alias: 'm1' });
 ```
 */
export async function ensureMacosGuestHelper({ alias, }: {
  readonly alias: string;
},): Promise<string> {
  /**
   Folder holding the source, binary and temporary files.
   */
  const folder = macosHelperFolder();
  /**
   Source path on the Mac.
   */
  const sourcePath = `${folder}/${HELPER_SOURCE_NAME}`;
  /**
   Binary path on the Mac.
   */
  const binaryPath = macosHelperBinary();
  /**
   Source encoded so no quoting crosses the host shell.
   */
  const encodedSource = Buffer.from(
    MACOS_GUEST_HELPER_SWIFT_SOURCE,
    'utf8',
  )
    .toString('base64',);
  /**
   Entitlements encoded the same way.
   */
  const encodedEntitlements = Buffer.from(
    MACOS_GUEST_HELPER_ENTITLEMENTS,
    'utf8',
  )
    .toString('base64',);
  /**
   Script that writes the source only when it differs, then builds and signs
   when the binary is missing or older than the source.
   */
  const script = `set -e
folder=${posixQuote(folder,)}
mkdir -p "$folder"
src=${posixQuote(sourcePath,)}
tmp="$folder/.source.$$"
printf %s ${posixQuote(encodedSource,)} | base64 -d > "$tmp"
if [ -f "$src" ] && cmp -s "$tmp" "$src"; then
  rm -f -- "$tmp"
else
  mv -- "$tmp" "$src"
fi
bin=${posixQuote(binaryPath,)}
if [ ! -x "$bin" ] || [ "$src" -nt "$bin" ]; then
  ent="$folder/.entitlements.$$"
  printf %s ${posixQuote(encodedEntitlements,)} | base64 -d > "$ent"
  swiftc -o "$bin" "$src"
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
      posixQuote(script,),
    ],
  },);
  if (answer.status !== 0) {
    throw new Error(`building the macOS guest helper on host ${alias} failed with status ${String(answer.status,)}: ${(answer.stderr
      .trim()
      || answer.stdout
        .trim()
      || 'no output')}`,);
  }
  if (answer.stdout
    .includes('BUILT',)) {
    tagged({
      tag: ensureMacosGuestHelper.name,
      l,
    },)
      .info(`built and signed the macOS guest helper on host ${alias} at ${binaryPath}`,);
  }
  return binaryPath;
}

//endregion Building
