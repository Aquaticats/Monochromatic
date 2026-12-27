/**
 Tells a target of `Remove-Item` that is no file.

 PowerShell shows its variables, functions and aliases as drives,
 and `Remove-Item Env:NAME` takes a variable away.
 Nothing on a disk goes with it,
 so a computed name is no danger there,
 and every hook that cleans up after itself writes such a line.

 @module
 */

//region Constants

/**
 Drives of PowerShell that hold no files, lower-cased and with their colon.
 */
const POWERSHELL_DRIVES_WITHOUT_FILES: readonly string[] = [
  'alias:',
  'env:',
  'function:',
  'variable:',
];

//endregion Constants

//region Reads

/**
 Reports whether a target of `Remove-Item` stands on a drive that holds no files.

 The drive has to be written out:
 `$drive:name` or `$path` can be a file and stays a target.

 @param text - target without its quotes

 @returns whether nothing on a disk can be deleted by it

 @example
 ```ts
 isOnADriveWithoutFiles('Function:$name'); // true
 isOnADriveWithoutFiles('C:/$name'); // false
 ```
 */
function isOnADriveWithoutFiles(text: string,): boolean {
  /**
   Target lower-cased, because PowerShell reads drive names that way.
   */
  const lowered = text.toLowerCase();
  return POWERSHELL_DRIVES_WITHOUT_FILES.some(function startsTheTarget(drive,): boolean {
    return lowered.startsWith(drive,);
  },);
}

//endregion Reads

export { isOnADriveWithoutFiles, };
