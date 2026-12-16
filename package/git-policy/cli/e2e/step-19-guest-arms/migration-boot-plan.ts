/**
 Save what the disposable guest served before migration and check what systemd loaded on rollback.
 The two layouts have different mount unit names.
 Restoring the checkout record alone leaves systemd trying to mount the migrated path.
 */

import { basename, } from 'node:path/posix';

import {
  checkoutPath,
  fixtureRoot,
} from './fixture.ts';
import {
  checkoutRecord,
  configurationPath,
} from './layout.ts';
import { migrationCheckout, } from './migration-layout-names.ts';

//region State the migration changes on a guest with the boot plan already installed

/**
 The boot plan owns the shared services.
 The migration adds its own mount drop-in and leaves the boot checkout's drop-in in place.
 */
const gate = 'reconcile-git-worktree-clone-mounts.service';

/**
 Keep the original files on the guest's root disk, outside both pools.
 */
const backup = `${fixtureRoot}/before-checkout-migration`;

/**
 The checkout-independent drop-ins have the same bytes in both plans.
 */
const replacedFiles = [
  configurationPath,
  checkoutRecord,
  `/etc/systemd/system/${gate}`,
  '/etc/systemd/system/checkout-propagation.service',
] as const;

/**
 Ask the guest's manager to escape the path exactly as it names the mount.
 */
const migrationDropIn = [
  `mounted_unit=$(systemd-escape --path --suffix=mount ${migrationCheckout})`,
  'drop_in="/etc/systemd/system/$mounted_unit.d/10-upholds-propagation.conf"',
] as const;

/**
 Check the live dependency as well as the file that carries it.
 */
const readPropagation = 'systemctl show --value --property=BindsTo checkout-propagation.service';

/**
 Preserve the already loaded boot plan and refuse a drop-in that this run did not create.
 */
export const saveBootPlan: readonly string[] = [
  ...migrationDropIn,
  'test ! -e "$drop_in" && test ! -L "$drop_in" || { echo "Keeping existing drop-in $drop_in" >&2; exit 1; }',
  `mkdir --mode=0700 ${backup}`,
  `cp --preserve=mode,ownership,timestamps -- ${replacedFiles.join(' ',)} ${backup}/`,
  `${readPropagation} > ${backup}/boot-mount`,
  `test -s ${backup}/boot-mount`,
];

//endregion State the migration changes on a guest with the boot plan already installed

//region Restore the original checkout before tearing down the temporary mount

/**
 Restore each file and compare it before asking the manager to reload.
 Retain the temporary drop-in alongside the evidence, away from the manager's search path.
 */
export const restoreBootPlan: readonly string[] = [
  ...migrationDropIn,
  `mv --no-clobber -- "$drop_in" ${backup}/`,
  'test ! -e "$drop_in"',
  'test ! -L "$drop_in"',
  ...replacedFiles.flatMap(function restore(path,) {
    /**
     Every saved file has a distinct name.
     */
    const saved = `${backup}/${basename(path,)}`;
    return [
      `cp --remove-destination --preserve=mode,ownership,timestamps -- ${saved} ${path}`,
      `cmp ${saved} ${path}`,
    ];
  },),
  'systemctl daemon-reload',
  `${readPropagation} > ${backup}/restored-mount`,
  `cmp ${backup}/boot-mount ${backup}/restored-mount`,
  `test -f ${checkoutPath}/.git/HEAD`,
];

//endregion Restore the original checkout before tearing down the temporary mount
