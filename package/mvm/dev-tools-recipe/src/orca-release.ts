/**
 The Orca release the dev-tools recipe installs for the desktop need when the
 distribution's own Orca is older, and the release the GitHub Rust tests check
 builds.

 @module
 */

//region Constants

/**
 Major version of the D-Bus interface the nested compositor's `orca` control
 commands speak.
 */
export const ORCA_MAJOR = 51;

/**
 Release GNOME publishes for that major version: the version the package is
 developed and tested with.
 */
export const ORCA_RELEASE = '51.2';

/**
 Folder the built Orca is installed under, whose `bin` comes before `/usr/bin` on `PATH`.
 */
export const ORCA_INSTALL_PREFIX = '/usr/local';

/**
 Address of the release's archive.
 */
export const ORCA_ARCHIVE_URL: string =
  `https://download.gnome.org/sources/orca/${String(ORCA_MAJOR,)}/orca-${ORCA_RELEASE}.tar.xz`;

/**
 Sha256 of the release's archive, matching the checksums file GNOME publishes
 beside it.
 */
export const ORCA_ARCHIVE_SHA256 = '5051c84a2892d80ded876404dbb712b7dbf7b9276ee56fedffdf66df40f0e2d2';

//endregion Constants
