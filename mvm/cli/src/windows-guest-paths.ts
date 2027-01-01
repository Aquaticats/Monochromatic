/**
 Windows guest paths shared by the dev-tools bake, the Windows run-commit
 scripts and their test stand-in: the dev-tools install script and marker, and
 the run-commit setup and command scripts.

 It imports nothing, so a stand-in reads them without loading the built program.

 @module
 */

//region Dev tools paths

/**
 Marker file naming the image's digest and every release it holds.
 */
export const WINDOWS_DEV_TOOLS_MANIFEST_PATH: string = String.raw`C:\mvm-dev-tools\manifest`;

/**
 Guest path the bake pushes its install script to.
 */
export const WINDOWS_DEV_TOOLS_INSTALL_SCRIPT_PATH: string = String.raw`C:\mvm-dev-tools-install.ps1`;

/**
 Bare repository the bake fills with the objects of one commit of the repository.
 */
export const WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH: string = String.raw`C:\mvm-dev-tools\repository.git`;

/**
 File naming the remote address the stored repository objects came from.
 */
export const WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH: string = String.raw`C:\mvm-dev-tools\repository-url`;

//endregion Dev tools paths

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
