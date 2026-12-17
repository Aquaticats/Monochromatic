#!/usr/bin/env node
/**
 Build the dev VM image without converting disks or replacing a libvirt VM.
 */

import {
  findRootCached,
  MISE_MONOREPO,
  packageNamed,
} from '@monochromatic-dev/fs-path-core/ts';

import { buildDevVmImage, } from './dev-vm-image.ts';

/**
 Resolved absolute path to the vm-builder package directory.
 */
const PACKAGE_DIR = await findRootCached({
  cwd: import.meta.dirname,
  marker: packageNamed('@monochromatic-dev/vm-builder-cli',),
},);

/**
 Absolute path to the monorepo root whose dotfiles the Containerfile copies.
 */
const MONOREPO_ROOT = await findRootCached({ marker: MISE_MONOREPO, },);

await buildDevVmImage({
  packageDirectory: PACKAGE_DIR,
  repoRoot: MONOREPO_ROOT,
},);
