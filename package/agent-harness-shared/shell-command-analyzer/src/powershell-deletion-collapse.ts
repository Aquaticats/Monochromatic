/**
 Reads why a PowerShell deletion target collapsed to a broader path.
 
 Windows drive roots and drive-level top-level folders are checked here
 alongside the shared collapse rules, with both separator kinds normalized.
 
 @module
 */

import {
  type CollapsedTargetReason,
  collapsedTargetReason,
  NOT_COLLAPSED,
  withoutTrailingSeparators,
} from './deletion-target-collapse.ts';

//region Target collapse

/**
 Root separator used after normalizing Windows separators.
 */
const SEPARATOR = '/';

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
  if ((value.length < 2) || (value[1] !== ':'))
    return false;
  if ((value[0] === undefined) || (value[0] < 'A') || (value[0] > 'Z')) {
    if ((value[0] === undefined) || (value[0] < 'a') || (value[0] > 'z'))
      return false;
  }
  return (value.length === 2)
    || ((value.length === 3) && (value[2] === SEPARATOR));
}

/**
 Reports whether a normalized path is one folder directly under a drive root.
 
 @param value - path without trailing separators
 
 @returns whether the path is such a drive-level folder
 
 @example
 ```ts
 isWindowsDriveTopLevelFolder('C:/Users'); // true
 ```
 */
function isWindowsDriveTopLevelFolder(value: string,): boolean {
  if ((value.length < 4) || (value[1] !== ':') || (value[2] !== SEPARATOR))
    return false;
  /**
   Path text after the drive and its separator.
   */
  const belowDrive = value.slice(3,);
  return (belowDrive.length > 0) && (!belowDrive.includes(SEPARATOR,));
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
  const normalized = value.replaceAll('\\', SEPARATOR,);
  /**
   Home folder in the same normalized spelling.
   */
  const normalizedHome = homeFolder.replaceAll('\\', SEPARATOR,);
  if (isWindowsDriveRoot(normalized,))
    return 'the filesystem root';
  /**
   Existing collapse rules applied to the normalized path.
   */
  const sharedReason = collapsedTargetReason({
    value: normalized,
    homeFolder: normalizedHome,
  },);
  if (sharedReason !== NOT_COLLAPSED)
    return sharedReason;
  if (isWindowsDriveTopLevelFolder(withoutTrailingSeparators(normalized,),))
    return 'a top-level folder';
  return NOT_COLLAPSED;
}

//endregion Target collapse
