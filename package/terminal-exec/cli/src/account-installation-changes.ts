/**
 Describing the changes one account launcher installation run makes.

 @module
 */

import {
  ACCOUNT_LINK_TARGET,
} from './account-installation-constants.ts';
import type {
  PlannedFile,
  PlannedLink,
} from './account-installation-types.ts';

/**
 Describes every change one installation run makes.

 @param filePlans - planned actions for the built modules

 @param manifestPath - absolute manifest path

 @param manifestExists - whether a manifest was already present

 @param writeManifest - whether the manifest text changes

 @param linkPlans - planned actions for the account links

 @returns one user-facing line per change, empty when nothing changes

 @example
 ```ts
 describeChanges({
   filePlans: [],
   manifestPath: '/home/example/.local/bin/.terminal-launches/.terminal-exec-build.json',
   manifestExists: true,
   writeManifest: false,
   linkPlans: [],
 });
 ```
 */
export function describeChanges({
  filePlans,
  manifestPath,
  manifestExists,
  writeManifest,
  linkPlans,
}: {
  readonly filePlans: readonly PlannedFile[];
  readonly manifestPath: string;
  readonly manifestExists: boolean;
  readonly writeManifest: boolean;
  readonly linkPlans: readonly PlannedLink[];
},): readonly string[] {
  /**
   File lines for created and replaced modules.
   */
  const fileChanges = filePlans.flatMap(function fileChange(plan,) {
    if (plan.action === 'create')
      return [`created ${plan.target}`,];
    if (plan.action === 'replace')
      return [`replaced ${plan.target}`,];
    return [];
  },);
  /**
   Manifest line, or none when its text already matches.
   */
  const manifestChanges = writeManifest
    ? [`${manifestExists ? 'replaced' : 'created'} ${manifestPath}`,]
    : [];
  /**
   Link lines for newly created links.
   */
  const linkChanges = linkPlans
    .filter(function creates(plan,) {
      return plan.action === 'create';
    },)
    .map(function linkChange(plan,) {
      return `created ${plan.linkPath} -> ${ACCOUNT_LINK_TARGET}`;
    },);
  return [
    ...fileChanges,
    ...manifestChanges,
    ...linkChanges,
  ];
}
