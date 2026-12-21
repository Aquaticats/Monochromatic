/**
 Private runtime directory for the controller's sockets and session records.
 Only a real directory owned by this login can contain the acknowledgement channel.
 */

import {
  lstatSync,
  mkdirSync,
} from 'node:fs';
import {
  isAbsolute,
  join,
} from 'node:path';
import { ResourceSetupError, } from './cgroup.ts';

//region Private storage

/**
 Owner access alone, as specified for runtime files in issue 470.
 */
export const OWNER_DIRECTORY = 0o700;

/**
 All access bits for accounts outside the owning user.
 */
const OTHER_ACCOUNTS = 0o077;

/**
 Validate a runtime path before making a socket or trusting a launch marker.

 @param directory - candidate private directory

 @throws ResourceSetupError if the path is relative, shared or owned by another user
 */
export function requirePrivateDirectory(directory: string,): void {
  if (!isAbsolute(directory,))
    throw new ResourceSetupError('XDG_RUNTIME_DIR must name an absolute directory for this login.',);
  /**
   lstat rejects a link even when its target would have acceptable permissions.
   */
  const facts = lstatSync(directory,);
  if (!facts.isDirectory() || (facts.uid !== process.getuid?.()) || ((facts.mode & OTHER_ACCOUNTS) !== 0))
    throw new ResourceSetupError(`${directory} must be a private directory owned by this user. Check XDG_RUNTIME_DIR and its permissions.`,);
}

/**
 Share only the top directory. Every session and call has a unique identifier.

 @param directory - runtime directory of the current user manager

 @returns verified directory for one login

 @throws ResourceSetupError when the caller has no private runtime location
 */
export function runtimeDirectory(directory: string | undefined,): string {
  if (!directory)
    throw new ResourceSetupError('XDG_RUNTIME_DIR is missing. Start Pi in a login with a systemd user manager.',);
  requirePrivateDirectory(directory,);
  /**
   Keep the path short enough for Unix domain sockets.
   */
  const root = join(directory, 'pi-resource',);
  mkdirSync(root, { mode: OWNER_DIRECTORY, recursive: true, },);
  requirePrivateDirectory(root,);
  return root;
}

//endregion Private storage
