/**
 Reads why a PowerShell deletion target collapsed to a broader path.
 
 Windows drive roots are checked here alongside the shared collapse rules,
 with both separator kinds normalized.
 
 @module
 */

import {
  type CollapsedTargetReason,
  collapsedTargetReason,
  NOT_COLLAPSED,
} from './deletion-target-collapse.ts';

//region Target collapse

/**
 Root separator used after normalizing Windows separators.
 */
const SEPARATOR = '/';

/**
 ASCII letters that may name a Windows drive.
 */
const ASCII_LETTERS = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz';

/**
 Offset of the colon in a Windows drive path.
 */
const DRIVE_COLON_OFFSET = 'C:'.indexOf(':',);

/**
 Length of a bare Windows drive such as `C:`.
 */
const DRIVE_ROOT_LENGTH = 'C:'.length;

/**
 Length of a Windows drive root with its separator such as `C:/`.
 */
const DRIVE_ROOT_WITH_SEPARATOR_LENGTH = 'C:/'.length;

/**
 Reports whether one character is an ASCII drive letter.
 
 @param character - single character at the drive letter position
 
 @returns whether the character is an uppercase or lowercase ASCII letter
 
 @example
 ```ts
 isAsciiLetter('C'); // true
 ```
 */
function isAsciiLetter(character: string,): boolean {
  if (character.length === 0)
    return false;
  return ASCII_LETTERS.includes(character,);
}

/**
 Reports whether a normalized path is a Windows drive root.
 
 @param value - path with backslashes already changed to forward slashes
 
 @returns whether the path is `C:`, `C:/` or another drive's root
 
 @example
 ```ts
 isWindowsDriveRoot('C:/'); // true
 ```
 */
function isWindowsDriveRoot(value: string,): boolean {
  if ((value.length < DRIVE_ROOT_LENGTH)
    || (!value.startsWith(
      ':',
      DRIVE_COLON_OFFSET
    ))
    || (!isAsciiLetter(value.slice(
      0,
      DRIVE_COLON_OFFSET,
    ),)))
    return false;
  return (value.length === DRIVE_ROOT_LENGTH)
    || ((value.length === DRIVE_ROOT_WITH_SEPARATOR_LENGTH)
      && value.endsWith(SEPARATOR,));
}

/**
 Folders right under a Windows drive that hold Windows itself, its programs or every person's files, in lower case.
 Another folder there may be any small folder of a person, so it is not among them.
 */
const FOLDERS_OF_WINDOWS: ReadonlySet<string> = new Set([
  'program files',
  'program files (x86)',
  'programdata',
  'users',
  'windows',
],);

/**
 Reports whether a normalized path is a folder of Windows right under a drive, in any case and with or without a
 separator at its end.

 @param value - path with forward slashes

 @returns true for a folder such as `C:/Users`

 @example
 ```ts
 isFolderOfWindows('c:/users/'); // true
 ```
 */
function isFolderOfWindows(value: string,): boolean {
  if (!isWindowsDriveRoot(value.slice(
    0,
    DRIVE_ROOT_WITH_SEPARATOR_LENGTH,
  ),))
    return false;
  /**
   What follows the drive root, in lower case, because Windows does not tell the cases apart.
   */
  const below = value.slice(DRIVE_ROOT_WITH_SEPARATOR_LENGTH,)
    .toLowerCase();
  return FOLDERS_OF_WINDOWS.has(below.endsWith(SEPARATOR,)
    ? below.slice(
      0,
      -SEPARATOR.length,
    )
    : below,);
}

/**
 Reads why a PowerShell deletion target names more than the path it looks like.
 
 @param value - target value after quote removal
 
 @param homeFolder - account home folder for the comparison
 
 @returns why the target collapsed, or {@link NOT_COLLAPSED} for one readable path
 
 @example
 ```ts
 powerShellCollapsedTargetReason({ value: 'C:/', homeFolder: 'C:/Users/me' });
 ```
 */
export function powerShellCollapsedTargetReason({
  value,
  homeFolder,
}: {
  readonly value: string;
  readonly homeFolder: string;
},): CollapsedTargetReason | typeof NOT_COLLAPSED {
  /**
   Path with both separator kinds made forward slashes.
   */
  const normalized = value.replaceAll(
    '\\',
    SEPARATOR,
  );
  /**
   Home folder in the same normalized spelling.
   */
  const normalizedHome = homeFolder.replaceAll(
    '\\',
    SEPARATOR,
  );
  if (isWindowsDriveRoot(normalized,))
    return 'the filesystem root';
  if (isFolderOfWindows(normalized,))
    return 'a top-level folder';
  /**
   Existing collapse rules applied to the normalized path.
   */
  const sharedReason = collapsedTargetReason({
    value: normalized,
    homeFolder: normalizedHome,
  },);
  if (sharedReason !== NOT_COLLAPSED)
    return sharedReason;
  return NOT_COLLAPSED;
}

//endregion Target collapse
