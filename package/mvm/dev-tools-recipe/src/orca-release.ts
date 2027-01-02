/**
 The Orca release the dev-tools recipe installs for the desktop need when the
 distribution's own Orca is older, and the release the GitHub Rust tests check
 builds. The version, address and digest stand in `orca-release.json` alone.

 @module
 */

import orcaRelease from './orca-release.json' with { type: 'json', };

//region Constants

/**
 Major version of the D-Bus interface the nested compositor's `orca` control
 commands speak.
 */
export const ORCA_MAJOR: number = orcaRelease.major;

/**
 Release GNOME publishes for that major version: the version the package is
 developed and tested with.
 */
export const ORCA_RELEASE: string = orcaRelease.release;

/**
 Folder the built Orca is installed under, whose `bin` comes before `/usr/bin` on `PATH`.
 */
export const ORCA_INSTALL_PREFIX = '/usr/local';

/**
 Address of the release's archive.
 */
export const ORCA_ARCHIVE_URL: string = orcaRelease.url;

/**
 Sha256 of the release's archive, matching the checksums file GNOME publishes
 beside it.
 */
export const ORCA_ARCHIVE_SHA256: string = orcaRelease.sha256;

//endregion Constants
