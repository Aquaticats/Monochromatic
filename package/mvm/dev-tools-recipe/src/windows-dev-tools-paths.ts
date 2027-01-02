/**
 Windows guest paths the dev-tools recipe and its bake share.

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
