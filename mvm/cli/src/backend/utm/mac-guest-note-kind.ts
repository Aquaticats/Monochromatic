/**
 The folder prefix that tells a macOS machine from a Windows for Arm machine in
 mvm's notes on the Mac: the machine's attempt folder carries the guest kind
 before its name, so clean-up, listing, and reach find the starter and address
 of the right guest.

 @module
 */

import { randomUUID, } from 'node:crypto';

import { utmBaseFolder, } from './config.ts';
import type { MacGuestKind, } from './mac-guest-starter.ts';

//region Folders and kind

/**
 Folder chosen for one Mac guest attempt, below mvm's folder on the external
 drive, marked with the guest kind so a note tells a macOS machine from a
 Windows for Arm machine.

 @param kind - guest kind

 @param name - machine name

 @returns attempt folder path

 @example
 ```ts
 const folder = macGuestAttemptFolder({ kind: 'windows', name: 'win-1' });
 ```
 */
export function macGuestAttemptFolder({
  kind,
  name,
}: {
  readonly kind: MacGuestKind;
  readonly name: string;
},): string {
  return `${utmBaseFolder()}/${kind}-${name}-${randomUUID()}`;
}

/**
 Folder chosen for one macOS attempt.

 @param name - machine name

 @returns attempt folder path

 @example
 ```ts
 macosAttemptFolder({ name: 'mac-1' });
 ```
 */
export function macosAttemptFolder({ name, }: { readonly name: string; },): string {
  return macGuestAttemptFolder({
    kind: 'macos',
    name,
  },);
}

/**
 Reads the guest kind a note names from its attempt folder's name.

 @param note - host note

 @returns the guest kind, or 'none' when the folder carries neither prefix

 @example
 ```ts
 macGuestKindOfNote({ folder: '/Volumes/MacData/mvm/windows-win-1-abc' }); // 'windows'
 ```
 */
export function macGuestKindOfNote(note: { readonly folder: string; },): MacGuestKind | 'none' {
  /**
   Last path part of the attempt folder.
   */
  const base = note.folder
    .slice(note.folder
      .lastIndexOf('/',)
      + 1,);
  if (base.startsWith('macos-',))
    return 'macos';
  if (base.startsWith('windows-',))
    return 'windows';
  return 'none';
}

/**
 Whether a note names a macOS machine.

 @param note - host note

 @returns whether it is a macOS machine's note

 @example
 ```ts
 isMacosNote({ folder: '/Volumes/MacData/mvm/macos-mac-1-abc' }); // true
 ```
 */
export function isMacosNote(note: { readonly folder: string; },): boolean {
  return macGuestKindOfNote(note,) === 'macos';
}

/**
 Whether a note names a Windows for Arm machine.

 @param note - host note

 @returns whether it is a Windows machine's note

 @example
 ```ts
 isWindowsNote({ folder: '/Volumes/MacData/mvm/windows-win-1-abc' }); // true
 ```
 */
export function isWindowsNote(note: { readonly folder: string; },): boolean {
  return macGuestKindOfNote(note,) === 'windows';
}

/**
 Whether a note names a machine run by mvm's own starter rather than UTM's
 Linux machine listing.

 @param note - host note

 @returns whether it is a macOS or Windows for Arm machine's note

 @example
 ```ts
 isMacStarterNote({ folder: '/Volumes/MacData/mvm/windows-win-1-abc' }); // true
 ```
 */
export function isMacStarterNote(note: { readonly folder: string; },): boolean {
  return macGuestKindOfNote(note,) !== 'none';
}

//endregion Folders and kind
