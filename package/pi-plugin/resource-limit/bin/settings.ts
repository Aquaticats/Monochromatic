#!/usr/bin/env node
/**
 Perform one explicit change to the Pi agent settings. This command never
 installs a home-directory executable. pnpm owns the checkout's pi command.
 Rollback uses the installed record even if a build artifact has vanished.
 */

import { constants, } from 'node:fs';
import {
  access,
  realpath,
  stat,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  getAgentDir,
  VERSION,
} from '@earendil-works/pi-coding-agent';

import { FIRST_ARGUMENT, } from '../src/artifacts.ts';
import { ResourceSetupError, } from '../src/cgroup.ts';
import {
  installSettings,
  rollbackSettings,
} from '../src/install-settings.ts';

//region Installation paths

/**
 Choose only the package containing this command. The current shell's
 working directory may point to a user's project.
 */
const packageDirectory = fileURLToPath(new URL(
  '../',
  import.meta.url,
),);
/**
 Paths passed to activation and rollback must use the same spelling.
 */
const targets = {
  agentDirectory: resolve(getAgentDir(),),
  packageDirectory: resolve(packageDirectory,),
  processShellPath: join(
    packageDirectory,
    'dist',
    'final',
    'node',
    'process-shell.mjs',
  ),
};

/**
 Reject a missing binary or a directory before changing any setting.

 @param path - built entry expected to run directly

 @throws ResourceSetupError if the entry is absent or cannot run
 */
async function checkExecutable(path: string,): Promise<void> {
  try {
    await access(
      path,
      constants.X_OK,
    );
    if ((await stat(path,)).isFile()) return;
    throw new ResourceSetupError(`Expected a regular file at ${path}.`,);
  } catch (error) {
    throw new ResourceSetupError(`Pi cannot use ${path} (${String(error,)}). Run pants --no-pantsd export-codegen //package/pi-plugin/resource-limit:build from the checkout root and check execute permissions.`,);
  }
}

/**
 Refuse to bind the commands to a different installed Pi than the extension uses.

 @throws ResourceSetupError if the required builds or the host peer differ
 */
async function verifyInstallation(): Promise<void> {
  await Promise.all([
    checkExecutable(targets.processShellPath,),
    checkExecutable(join(
      packageDirectory,
      'dist',
      'final',
      'node',
      'session-launcher.mjs',
    ),),
    checkExecutable(join(
      packageDirectory,
      'target',
      'release',
      'pi-resource-monitor',
    ),),
    checkExecutable(join(
      packageDirectory,
      '..',
      '..',
      '..',
      'node_modules',
      '.bin',
      'pi',
    ),),
  ],);
  /**
   Importing the launcher does not start a session.
   */
  const [extension, launcher, expectedPath,] = await Promise.all([
    import('../dist/final/node/index.mjs'),
    import('../dist/final/node/session-launcher.mjs'),
    realpath(
      fileURLToPath(import.meta.resolve('@earendil-works/pi-coding-agent',),),
    ),
  ],);
  /**
   These functions inspect the peer each built entry would run.
   */
  const peers = await Promise.all([
    extension.piIdentity(),
    launcher.piIdentity(),
  ],);
  for (const peer of peers) {
    if ((peer.path !== expectedPath) || (peer.version !== VERSION))
      throw new ResourceSetupError(`Expected Pi ${VERSION} at ${expectedPath}. Found ${peer.version} at ${peer.path}. Reinstall the workspace and rebuild the resource package before activation.`,);
  }
}

//endregion Installation paths

//region Explicit operation

/**
 The script path and executable precede the requested operation.
 */
const [action, extra,] = process.argv
  .slice(FIRST_ARGUMENT,);
if ((extra !== undefined) || ((action !== 'activate') && (action !== 'rollback')
  && (action !== 'verify')))
  throw new ResourceSetupError('Choose exactly one Pi settings operation, activate, rollback or verify. Use PI_CODING_AGENT_DIR to select another agent directory.',);
if (action === 'rollback') await rollbackSettings(targets,);
else {
  await verifyInstallation();
  if (action === 'activate') await installSettings(targets,);
}
console.log(`Pi ${VERSION} settings operation ${action} completed for ${targets.agentDirectory}.`,);

//endregion Explicit operation
