/**
 Small helpers and log parsing for one Hyper-V Windows dev-tools base bake.

 @module
 */

export {
  fileNameOf,
  newestWholeFirst,
} from './windows-base-listing.ts';

//region Constants

/**
 Returned when the install host script printed no exit status.
 */
export const NO_TOOLS_INSTALL_EXIT: unique symbol = Symbol('the install host script printed no exit status',);

//endregion Constants

//region Parsing

/**
 Reads the exit status the install host script printed.

 @param stdout - host script output

 @returns exit status, or {@link NO_TOOLS_INSTALL_EXIT} when no line named it

 @example
 ```ts
 parseToolsInstallExit('MVM_BAKE_INSTALL_EXIT 0\n'); // 0
 ```
 */
export function parseToolsInstallExit(stdout: string,): number | typeof NO_TOOLS_INSTALL_EXIT {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('MVM_BAKE_INSTALL_EXIT ',))
      continue;
    /**
     Numeric status after the marker.
     */
    const status = Number(trimmed.slice('MVM_BAKE_INSTALL_EXIT '.length,),);
    if (Number.isInteger(status,))
      return status;
  }
  return NO_TOOLS_INSTALL_EXIT;
}

/**
 The text a status reads as in a failure sentence.

 @param status - parsed status, or its absent sentinel

 @returns decimal status, or `missing`

 @example
 ```ts
 toolsInstallExitText(NO_TOOLS_INSTALL_EXIT); // 'missing'
 ```
 */
export function toolsInstallExitText(status: number | typeof NO_TOOLS_INSTALL_EXIT,): string {
  return (typeof status) === 'number'
    ? String(status,)
    : 'missing';
}

//endregion Parsing
