/**
 Installing and uninstalling the Plasma 6.8 System Tray two-row helper
 plasmoid.

 The helper lives in this package as a pure-QML KPackage and is symlinked into
 `~/.local/share/plasma/plasmoids`, then attached to every Plasma panel that
 hosts `org.kde.plasma.systemtray` through Plasma's scripting interface.
 Nothing here writes outside the caller-supplied home directory, so tests run
 every step against disposable homes.

 @module
 */

import {
  lstat,
  mkdir,
  readlink,
  rm,
  symlink,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { InstallError, } from './errors.ts';

//region Logging

/**
 Logger for this module, re-tagged with the enclosing function name at each
 boundary.
 */
const installLogger = tagged({ tag: 'plasma-systemtray-two-rows-install', },);

//endregion Logging

//region Constants

/**
 Plugin identifier declared in `plasmoid/metadata.json`.
 */
export const PLASMOID_ID = 'org.monochromatic.plasma.systemtray-two-rows';

/**
 Plugin identifier of Plasma's built-in System Tray containment widget.
 */
export const SYSTEM_TRAY_PLUGIN_ID = 'org.kde.plasma.systemtray';

/**
 Directory, relative to the home directory, where Plasma loads user plasmoids.
 */
const PLASMOIDS_DIRECTORY = '.local/share/plasma/plasmoids';

/**
 Directory inside this package holding the KPackage `metadata.json` and QML.
 */
const PLASMOID_SOURCE_DIRECTORY = 'plasmoid';

/**
 Filesystem error code naming a path that does not exist.
 */
const MISSING_FILE_CODE = 'ENOENT';

//endregion Constants

//region Helpers

/**
 Whether a failed filesystem call means the target path does not exist.

 Only `ENOENT` counts as absent; permission failures or non-directory parent
 components must surface to the caller.

 @param error - Value a `node:fs/promises` call rejected with

 @returns True only when the error reports a missing path

 @example
 ```ts
 isMissingEntry(Object.assign(new Error('absent'), { code: 'ENOENT' }));
 ```
 */
function isMissingEntry(error: unknown,): boolean {
  return Error.isError(error,)
    && ('code' in error)
    && (error.code === MISSING_FILE_CODE);
}

//endregion Helpers

//region Plasma scripting

/**
 Build the PlasmaShell JavaScript snippet that adds the helper widget to every
 panel hosting `org.kde.plasma.systemtray` if it is not already on that panel.

 @param plasmoidId - KPlugin `Id` of the helper widget to add

 @returns PlasmaShell script text ready for `org.kde.PlasmaShell.evaluateScript`

 @example
 ```ts
 const script = buildAddWidgetScript({ plasmoidId: PLASMOID_ID });
 ```
 */
export function buildAddWidgetScript({
  plasmoidId = PLASMOID_ID,
}: {
  readonly plasmoidId?: string;
} = {},): string {
  /**
   JSON-encoded helper widget identifier safe to embed in Plasma JS source.
   */
  const encodedPlasmoidId = JSON.stringify(plasmoidId,);
  /**
   JSON-encoded built-in System Tray identifier safe to embed in Plasma JS source.
   */
  const encodedSystemTrayId = JSON.stringify(SYSTEM_TRAY_PLUGIN_ID,);
  return [
    `const helperId = ${encodedPlasmoidId};`,
    `const trayId = ${encodedSystemTrayId};`,
    'const list = panels();',
    'let added = 0;',
    'let skipped = 0;',
    'for (let i = 0; i < list.length; i += 1) {',
    '  const panel = list[i];',
    '  const ids = panel.widgetIds;',
    '  let hasTray = false;',
    '  let hasHelper = false;',
    '  for (let j = 0; j < ids.length; j += 1) {',
    '    const widget = panel.widgetById(ids[j]);',
    '    if (widget.type === trayId) { hasTray = true; }',
    '    if (widget.type === helperId) { hasHelper = true; }',
    '  }',
    '  if (hasTray && !hasHelper) {',
    '    panel.addWidget(helperId);',
    '    added += 1;',
    '  } else if (hasTray && hasHelper) {',
    '    skipped += 1;',
    '  }',
    '}',
    'print("added=" + added + " skipped=" + skipped);',
  ].join('\n',);
}

/**
 Build the PlasmaShell JavaScript snippet that removes every instance of the
 helper widget from all panels.

 @param plasmoidId - KPlugin `Id` of the helper widget to remove

 @returns PlasmaShell script text ready for `org.kde.PlasmaShell.evaluateScript`

 @example
 ```ts
 const script = buildRemoveWidgetScript({ plasmoidId: PLASMOID_ID });
 ```
 */
export function buildRemoveWidgetScript({
  plasmoidId = PLASMOID_ID,
}: {
  readonly plasmoidId?: string;
} = {},): string {
  /**
   JSON-encoded helper widget identifier safe to embed in Plasma JS source.
   */
  const encodedPlasmoidId = JSON.stringify(plasmoidId,);
  return [
    `const helperId = ${encodedPlasmoidId};`,
    'const list = panels();',
    'let removed = 0;',
    'for (let i = 0; i < list.length; i += 1) {',
    '  const panel = list[i];',
    '  const ids = panel.widgetIds;',
    '  for (let j = 0; j < ids.length; j += 1) {',
    '    const widget = panel.widgetById(ids[j]);',
    '    if (widget.type === helperId) {',
    '      widget.remove();',
    '      removed += 1;',
    '    }',
    '  }',
    '}',
    'print("removed=" + removed);',
  ].join('\n',);
}

//endregion Plasma scripting

//region Symlink management

/**
 Ensure `linkPath` is a symlink pointing to `plasmoidTarget`, replacing any
 stale symlink or other entry at `linkPath`.

 @param linkPath - Destination path inside `~/.local/share/plasma/plasmoids`

 @param plasmoidTarget - Absolute path of this package's `plasmoid/` directory

 @throws {@link InstallError} when `linkPath` cannot be inspected for a reason
 other than absence

 @example
 ```ts
 await reconcilePlasmoidLink({ linkPath, plasmoidTarget });
 ```
 */
export async function reconcilePlasmoidLink({
  linkPath,
  plasmoidTarget,
}: {
  readonly linkPath: string;
  readonly plasmoidTarget: string;
},): Promise<void> {
  /**
   Function-scoped logger for symlink reconciliation diagnostics.
   */
  const log = tagged({
    tag: reconcilePlasmoidLink.name,
    l: installLogger,
  },);
  try {
    /**
     Existing filesystem entry occupying `linkPath`, if any.
     */
    const existing = await lstat(linkPath,);
    if (existing.isSymbolicLink() && ((await readlink(linkPath,)) === plasmoidTarget)) {
      log.info(`link already correct: ${linkPath}`,);
      return;
    }
    await rm(
      linkPath,
      {
        recursive: true,
        force: true,
      },
    );
  } catch (error) {
    if (!isMissingEntry(error,)) {
      log.error(`failed to inspect ${linkPath}: ${caughtValueText(error,)}`,);
      throw new InstallError(`cannot inspect ${linkPath}: ${caughtValueText(error,)}`,);
    }
  }
  await symlink(
    plasmoidTarget,
    linkPath,
  );
  log.info(`linked ${linkPath} -> ${plasmoidTarget}`,);
}

/**
 Remove the plasmoid symlink at `linkPath` if present.

 @param linkPath - Path of the installed symlink to remove

 @throws {@link InstallError} when `linkPath` cannot be inspected for a reason
 other than absence

 @example
 ```ts
 await removePlasmoidLink({ linkPath });
 ```
 */
export async function removePlasmoidLink({
  linkPath,
}: {
  readonly linkPath: string;
},): Promise<void> {
  /**
   Function-scoped logger for symlink removal diagnostics.
   */
  const log = tagged({
    tag: removePlasmoidLink.name,
    l: installLogger,
  },);
  try {
    await lstat(linkPath,);
  } catch (error) {
    if (isMissingEntry(error,)) {
      log.info(`link already absent: ${linkPath}`,);
      return;
    }
    log.error(`failed to inspect ${linkPath}: ${caughtValueText(error,)}`,);
    throw new InstallError(`cannot inspect ${linkPath}: ${caughtValueText(error,)}`,);
  }
  await rm(
    linkPath,
    {
      recursive: true,
      force: true,
    },
  );
  log.info(`removed ${linkPath}`,);
}

//endregion Symlink management

//region Install and uninstall

/**
 Symlink the plasmoid into `homeDirectory` and register it on every panel
 hosting `org.kde.plasma.systemtray`.

 @param homeDirectory - Home directory receiving `~/.local/share/plasma/plasmoids`

 @param packageDirectory - Absolute path of this package directory

 @param evaluatePlasmaScript - Runs a PlasmaShell script and returns its output

 @returns Output reported by `evaluatePlasmaScript`

 @example
 ```ts
 await installPlasmoid({ homeDirectory, packageDirectory, evaluatePlasmaScript });
 ```
 */
export async function installPlasmoid({
  homeDirectory,
  packageDirectory,
  evaluatePlasmaScript,
}: {
  readonly homeDirectory: string;
  readonly packageDirectory: string;
  readonly evaluatePlasmaScript: (args: { readonly script: string; },) => string;
},): Promise<string> {
  /**
   Function-scoped logger for install progress diagnostics.
   */
  const log = tagged({
    tag: installPlasmoid.name,
    l: installLogger,
  },);
  /**
   User-local directory where Plasma discovers installed KPackage plasmoids.
   */
  const plasmoidsDirectory = join(
    homeDirectory,
    PLASMOIDS_DIRECTORY,
  );
  await mkdir(
    plasmoidsDirectory,
    { recursive: true, },
  );
  await reconcilePlasmoidLink({
    linkPath: join(
      plasmoidsDirectory,
      PLASMOID_ID,
    ),
    plasmoidTarget: resolve(
      packageDirectory,
      PLASMOID_SOURCE_DIRECTORY,
    ),
  },);
  /**
   PlasmaShell script that attaches the helper to every System Tray panel.
   */
  const script = buildAddWidgetScript({ plasmoidId: PLASMOID_ID, },);
  /**
   Status output returned by `evaluatePlasmaScript`.
   */
  const output = evaluatePlasmaScript({ script, },);
  log.info(`plasma script output: ${output.trim()}`,);
  return output;
}

/**
 Remove the helper widget from all Plasma panels and delete its symlink.

 The panel script runs before unlinking so the running widget's
 `Component.onDestruction` hook can restore stock System Tray behavior cleanly.

 @param homeDirectory - Home directory containing `~/.local/share/plasma/plasmoids`

 @param evaluatePlasmaScript - Runs a PlasmaShell script and returns its output

 @returns Output reported by `evaluatePlasmaScript`

 @example
 ```ts
 await uninstallPlasmoid({ homeDirectory, evaluatePlasmaScript });
 ```
 */
export async function uninstallPlasmoid({
  homeDirectory,
  evaluatePlasmaScript,
}: {
  readonly homeDirectory: string;
  readonly evaluatePlasmaScript: (args: { readonly script: string; },) => string;
},): Promise<string> {
  /**
   Function-scoped logger for uninstall progress diagnostics.
   */
  const log = tagged({
    tag: uninstallPlasmoid.name,
    l: installLogger,
  },);
  /**
   PlasmaShell script that removes the helper from every panel.
   */
  const script = buildRemoveWidgetScript({ plasmoidId: PLASMOID_ID, },);
  /**
   Status output returned by `evaluatePlasmaScript`.
   */
  const output = evaluatePlasmaScript({ script, },);
  log.info(`plasma script output: ${output.trim()}`,);
  await removePlasmoidLink({
    linkPath: join(
      homeDirectory,
      PLASMOIDS_DIRECTORY,
      PLASMOID_ID,
    ),
  },);
  return output;
}

//endregion Install and uninstall
