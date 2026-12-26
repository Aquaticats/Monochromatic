/**
 Where the kept macOS and Windows for Arm base bundles stand on the Mac and
 how the environment overrides those paths, for stand-ins and throwaway hosts.

 @module
 */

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
 Environment variable naming the Windows for Arm base bundle on the Mac, for
 stand-ins and throwaway hosts.
 */
export const WINDOWS_BASE_BUNDLE_ENV = 'MVM_UTM_WINDOWS_BASE_BUNDLE';

/**
 Where the kept Windows for Arm base bundle of the trial stands on the Mac
 unless the environment names another.
 */
const DEFAULT_WINDOWS_BASE_BUNDLE = '/Volumes/MacData/mvm-probe-windows/machines/mvm-probe-win11.utm';

//endregion Constants

//region Readers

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
 Path of the Windows for Arm base bundle on the Mac.

 @returns base bundle path

 @example
 ```ts
 windowsBaseBundle();
 ```
 */
export function windowsBaseBundle(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[WINDOWS_BASE_BUNDLE_ENV] ?? '').trim();
  return (override === '') ? DEFAULT_WINDOWS_BASE_BUNDLE : override;
}

//endregion Readers
