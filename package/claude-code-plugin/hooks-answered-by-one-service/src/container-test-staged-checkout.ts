/**
 The fake main checkout the container proof stages on the host and copies into the container, holding the package's unit
 templates, its two bundles and an empty notification program.

 @module
 */

import {
  cp,
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

/**
 The account home inside the container.
 */
export const CONTAINER_HOME = '/root';

/**
 The fake main checkout inside the container, holding the package's templates and bundles.
 */
export const CONTAINER_CHECKOUT = '/root/checkout';

/**
 The package folder inside the fake main checkout.
 */
export const CONTAINER_PACKAGE: string = `${CONTAINER_CHECKOUT}/package/claude-code-plugin/hooks-answered-by-one-service`;

/**
 The unit names whose templates are copied into the fake checkout.
 */
const UNIT_NAMES: readonly string[] = [
  'claude-code-hooks.socket',
  'claude-code-hooks.service',
  'claude-code-hooks-alert@.service',
];

/**
 The bundle files copied into the fake checkout.
 */
const BUNDLE_FILES: readonly string[] = [
  'index.mjs',
  'install-the-hooks-service.mjs',
];

/**
 Stages the fake main checkout under a folder and answers its path.

 @param folder - the proof's scratch folder

 @param packageFolder - this package's folder in the checkout

 @returns the staged checkout's path

 @example
 ```ts
 const staged = await stagedCheckoutOf({ folder, packageFolder, });
 ```
 */
export async function stagedCheckoutOf({
  folder,
  packageFolder,
}: {
  readonly folder: string;
  readonly packageFolder: string;
},): Promise<string> {
  /**
   The staged checkout's folder.
   */
  const stagedCheckout = join(
    folder,
    'checkout',
  );
  await mkdir(
    join(
      stagedCheckout,
      '.git',
    ),
    { recursive: true, },
  );
  /**
   The staged package folder.
   */
  const stagedPackage = join(
    stagedCheckout,
    'package',
    'claude-code-plugin',
    'hooks-answered-by-one-service',
  );
  await mkdir(
    join(
      stagedPackage,
      'systemd',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      stagedPackage,
      'bundle',
      'node',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      stagedCheckout,
      'package',
      'desktop-notification',
      'core',
      'src',
      'bin',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      stagedCheckout,
      'package',
      'desktop-notification',
      'core',
      'src',
      'bin',
      'post-notification.ts',
    ),
    '',
    'utf8',
  );
  await Promise.all(UNIT_NAMES.map(async function copyUnit(unitName,) {
    await cp(
      join(
        packageFolder,
        'systemd',
        unitName,
      ),
      join(
        stagedPackage,
        'systemd',
        unitName,
      ),
    );
  },),);
  await Promise.all(BUNDLE_FILES.map(async function copyBundle(fileName,) {
    await cp(
      join(
        packageFolder,
        'bundle',
        'node',
        fileName,
      ),
      join(
        stagedPackage,
        'bundle',
        'node',
        fileName,
      ),
    );
  },),);
  return stagedCheckout;
}
