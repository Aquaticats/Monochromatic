/**
 Windows guest paths shared by the dev-tools bake, the Windows run-commit
 scripts and their test stand-in: the dev-tools install script and marker, and
 the run-commit setup and command scripts.

 It imports nothing, so a stand-in reads them without loading the built program.

 @module
 */

export {
  WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH,
  WINDOWS_DEV_TOOLS_MANIFEST_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-paths.ts';

//region Run commit script paths

/**
 Guest path the setup script is pushed to and runs from.
 */
export const WINDOWS_RUN_COMMIT_SETUP_PATH: string = String.raw`C:\s.ps1`;

/**
 Guest path the command script is pushed to and runs from.
 */
export const WINDOWS_RUN_COMMIT_COMMAND_PATH: string = String.raw`C:\c.ps1`;

//endregion Run commit script paths
