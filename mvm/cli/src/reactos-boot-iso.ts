/**
 Turns a ReactOS boot CD into one that installs itself with no key pressed.

 Two text files on the CD decide that: `freeldr.ini`, the boot menu, and
 `amd64/unattend.inf`, setup's answers. Each is overwritten where it lies in the
 ISO, padded to its old length with blank lines, so the ISO is not built again and
 no host tool that writes ISOs is needed. That way of patching installed build
 0.4.17-dev-1443-ga9f9b6b with nothing typed on 2026-12-18
 (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`).

 @module
 */

import {
  mkdir,
  open,
  readdir,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { BSDTAR_REMEDY, } from './reactos-guest-files.ts';
import { spawn, } from './spawn.ts';

//region The answers

/**
 Line ending of the CD's text files.
 */
const CRLF = '\r\n';

/**
 Name the template's ReactOS calls itself until each guest is renamed; at most
 fifteen characters, the longest computer name ReactOS takes.
 */
export const REACTOS_TEMPLATE_COMPUTER_NAME = 'MVMTEMPLATE';

/**
 Path on the CD of setup's answer file for a 64-bit build.
 */
const UNATTEND_PATH_ON_CD = 'amd64/unattend.inf';

/**
 Path on the CD of the boot menu.
 */
const LOADER_MENU_PATH_ON_CD = 'freeldr.ini';

/**
 The boot menu the CD starts with: setup, at once.

 A debug build starts in debug mode and waits on the first serial port for a
 kernel debugger that never comes; `/SIFOPTIONSOVERRIDE` puts these options in
 place of setup's own and `/NODEBUG` turns debugging off
 (`boot/freeldr/freeldr/ntldr/setupldr.c` at commit `a9f9b6b`).

 @returns the menu's text

 @example
 ```ts
 reactosSetupLoaderMenu(); // => '[FREELOADER]\r\nDefaultOS=Setup\r\n...'
 ```
 */
export function reactosSetupLoaderMenu(): string {
  return [
    '[FREELOADER]',
    'DefaultOS=Setup',
    'TimeOut=0',
    '',
    '[Display]',
    'TitleText=ReactOS',
    'MinimalUI=Yes',
    '',
    '[Operating Systems]',
    'Setup="Setup"',
    '',
    '[Setup]',
    'BootType=ReactOSSetup',
    'Options=/SIFOPTIONSOVERRIDE /NODEBUG /FASTDETECT /NOGUIBOOT',
    '',
  ].join(CRLF,);
}

/**
 Setup's answers: install to the whole first disk without asking, log on as the
 administrator, and at the first logon run the command file on whichever CD
 carries `MVMSETUP.CMD` (`reactos-first-logon-cd.ts`).

 @returns the answer file's text

 @example
 ```ts
 reactosUnattendedAnswers(); // => '[Unattend]\r\nSignature = "$ReactOS$"\r\n...'
 ```
 */
export function reactosUnattendedAnswers(): string {
  return [
    '[Unattend]',
    'Signature = "$ReactOS$"',
    'UnattendSetupEnabled = yes',
    'DestinationDiskNumber = 0',
    'DestinationPartitionNumber = 1',
    'InstallationDirectory=ReactOS',
    'BootLoaderLocation=2',
    'FullName="mvm"',
    `ComputerName="${REACTOS_TEMPLATE_COMPUTER_NAME}"`,
    'AdminPassword="mvm"',
    'TimeZoneIndex=85',
    'DisableAutoDaylightTimeSet = 1',
    'FormatPartition=1',
    'AutoPartition = 1',
    'FsType = 0',
    'RappsDownload = no',
    'LocaleID = 409',
    'InstallationType = 0',
    '',
    '[GuiRunOnce]',
    String.raw`%SystemRoot%\system32\cmd.exe /c for %d in (D E F G H) do if exist %d:\MVMSETUP.CMD %d:\MVMSETUP.CMD`,
    '',
    '[Shell]',
    'DefaultThemesOff = yes',
    '',
  ].join(CRLF,);
}

//endregion The answers

//region Patching the ISO

/**
 The bytes that take an old file's place: the new text, then blank lines up to
 the old length.

 @param length - the old file's length

 @param text - the new text

 @param what - the file, named in a refusal

 @returns bytes exactly `length` long

 @throws Error when the new text is longer than the old file

 @example
 ```ts
 paddedReplacement({ length: 10, text: 'a', what: 'x' }); // => 'a\r\n\r\n\r\n\r\n\r' as bytes
 ```
 */
export function paddedReplacement({
  length,
  text,
  what,
}: {
  readonly length: number;
  readonly text: string;
  readonly what: string;
},): Buffer {
  /**
   The new text's bytes.
   */
  const body = Buffer.from(
    text,
    'latin1',
  );
  if (body.length > length) {
    throw new Error(`the new ${what} is ${String(body.length,)} bytes, longer than the ${String(length,)} the CD gives it, so it cannot be written in place`,);
  }
  /**
   Blank lines the length of the old file, the new text written over their start.
   */
  const padded = Buffer.alloc(
    length,
    CRLF,
    'latin1',
  );
  body.copy(padded,);
  return padded;
}

/**
 Where an old file's bytes lie in the ISO: the one place they occur.

 @param iso - the ISO's bytes

 @param original - the old file's bytes

 @param what - the file, named in a refusal

 @returns the offset

 @throws Error when the bytes occur nowhere or more than once

 @example
 ```ts
 onlyOffsetOf({ iso, original, what: 'freeldr.ini' });
 ```
 */
export function onlyOffsetOf({
  iso,
  original,
  what,
}: {
  readonly iso: Buffer;
  readonly original: Buffer;
  readonly what: string;
},): number {
  /**
   First place the bytes occur.
   */
  const first = iso.indexOf(original,);
  if (first === (-1))
    throw new Error(`${what} was not found in the ISO's bytes, so it cannot be replaced in place`,);
  if (iso.includes(
    original,
    first + 1,
  ))
    throw new Error(`${what} occurs more than once in the ISO's bytes, so which copy setup reads is not known`,);
  return first;
}

/**
 Unpacks a build's archive into a folder and patches the ISO in it.

 @param archivePath - the downloaded `.7z` archive

 @param folder - the bake's own folder

 @returns the patched ISO's path

 @throws Error when `bsdtar` fails, the archive holds no ISO, or a file cannot be replaced

 @example
 ```ts
 const iso = await prepareReactosBootIso({ archivePath, folder: '/vms/bake' });
 ```
 */
export async function prepareReactosBootIso({
  archivePath,
  folder,
}: {
  readonly archivePath: string;
  readonly folder: string;
},): Promise<string> {
  /**
   Where the archive is unpacked.
   */
  const unpacked = join(
    folder,
    'boot-cd',
  );
  await mkdir(
    unpacked,
    { recursive: true, },
  );
  await spawn({
    args: [
      '-xf',
      archivePath,
      '-C',
      unpacked,
    ],
    command: 'bsdtar',
    notFoundRemedy: BSDTAR_REMEDY,
  },);
  /**
   The ISO the archive held.
   */
  const isoName = (await readdir(unpacked,)).find(function isIso(name,) {
    return name.endsWith('.iso',);
  },);
  if (isoName === undefined)
    throw new Error(`${archivePath} holds no ISO`,);
  /**
   The ISO's path.
   */
  const isoPath = join(
    unpacked,
    isoName,
  );
  /**
   Where the two files are read out of the ISO.
   */
  const originals = join(
    folder,
    'boot-cd-originals',
  );
  await mkdir(
    originals,
    { recursive: true, },
  );
  await spawn({
    args: [
      '-xf',
      isoPath,
      '-C',
      originals,
      LOADER_MENU_PATH_ON_CD,
      UNATTEND_PATH_ON_CD,
    ],
    command: 'bsdtar',
    notFoundRemedy: BSDTAR_REMEDY,
  },);
  /**
   The ISO's bytes, read once to find both files.
   */
  const iso = await readFile(isoPath,);
  /**
   The ISO, open for writing in place; closed however the patch ends.
   */
  await using handle = await open(
    isoPath,
    'r+',
  );
  for (
    const [path, text,] of [
      [
        LOADER_MENU_PATH_ON_CD,
        reactosSetupLoaderMenu(),
      ],
      [
        UNATTEND_PATH_ON_CD,
        reactosUnattendedAnswers(),
      ],
    ] as const
  ) {
    /**
     The file as the CD holds it.
     */
    // oxlint-disable-next-line no-await-in-loop -- two files, each written where it was found
    const original = await readFile(join(
      originals,
      path,
    ),);
    /**
     Its bytes' new contents.
     */
    const replacement = paddedReplacement({
      length: original.length,
      text,
      what: path,
    },);
    // oxlint-disable-next-line no-await-in-loop -- two files, each written where it was found
    await handle.write(
      replacement,
      0,
      replacement.length,
      onlyOffsetOf({
        iso,
        original,
        what: path,
      },),
    );
  }
  await rm(
    originals,
    {
      force: true,
      recursive: true,
    },
  );
  await rm(
    archivePath,
    { force: true, },
  );
  return isoPath;
}

//endregion Patching the ISO
