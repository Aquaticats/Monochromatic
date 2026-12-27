/**
 Bounds and guest sizes the Windows dev-tools base bake uses.

 @module
 */

import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';

import { WINDOWS_INSTALL_VCPUS, } from './windows-base-progress.ts';

//region Constants

/**
 Milliseconds in one second.
 */
export const MS_PER_SECOND: number = 1_000;

/**
 Memory the dev-tools bake guest gets in gibibytes: the local Windows layer's
 bake guest is capped at 6 GiB in `windows-dev-tools-template-definition.ts`
 (`WINDOWS_DEV_TOOLS_BAKE_MEMORY_MIB`), where its archive extraction completed.
 */
export const WINDOWS_TOOLS_BAKE_MEMORY_GIB: number = 6;

/**
 Processors the dev-tools bake guest gets: the local Windows layer's bake guest
 gets 4 (`WINDOWS_DEV_TOOLS_BAKE_VCPUS`).
 */
export const WINDOWS_TOOLS_BAKE_VCPUS: number = WINDOWS_INSTALL_VCPUS;

/**
 Minutes the Windows dev-tools install script may run inside the guest.
 */
const WINDOWS_TOOLS_INSTALL_TIMEOUT_MINUTES = 30;

/**
 Longest the shared dev-tools install script may run inside the guest before the
 bake stops: the local Windows layer allows its script 30 minutes
 (`WINDOWS_DEV_TOOLS_INSTALL_TIMEOUT_MS`).
 */
export const WINDOWS_TOOLS_INSTALL_TIMEOUT_MS: number = WINDOWS_TOOLS_INSTALL_TIMEOUT_MINUTES * MS_PER_MINUTE;

/**
 Extra time the host call that runs the install script gets past the script's own
 bound, for PowerShell Direct's session and the guest's shutdown request.
 */
const WINDOWS_TOOLS_INSTALL_SLACK_MINUTES = 5;

/**
 Extra time the host call gets past the script's own bound, in milliseconds.
 */
const WINDOWS_TOOLS_INSTALL_SLACK_MS = WINDOWS_TOOLS_INSTALL_SLACK_MINUTES * MS_PER_MINUTE;

/**
 Bound of the host call that pushes and runs the install script: the script's own
 bound plus the session's slack, so the call outlives every script it runs.
 */
export const WINDOWS_TOOLS_INSTALL_HOST_DEADLINE_MS: number = WINDOWS_TOOLS_INSTALL_TIMEOUT_MS
  + WINDOWS_TOOLS_INSTALL_SLACK_MS;

/**
 Seconds the guest may take to shut down cleanly after installing the tools.
 */
export const WINDOWS_TOOLS_SHUTDOWN_SECONDS: number = 180;

/**
 Characters of install output kept in the failure sentence.
 */
export const INSTALL_OUTPUT_TAIL_CHARS: number = 2_000;

//endregion Constants
