// Which loaded module a worktree-add step checks before it touches its pool.
//
// What:  picks the template module check for a guest prepared from a custom template, and the built module check
//        for a guest that built its own module.

import { loadTheBuiltModuleStep, } from './load-the-built-module-step.ts';
import { loadTheTemplateModuleStep, } from './load-the-template-module-step.ts';
import { thisMachineModuleStep, } from './this-machine-guest.ts';
import { OPENZFS_RELEASE, } from './the-guest-and-openzfs-paths.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The module a worktree-add step loads

/**
 Check the module selected by `prepare` before a worktree test touches its pool.
 A template installs the module as a package and has no files from a guest build under `extra/`.
 On a guest that builds its own module, a plain `modprobe` could load the distribution's version.

 @param options - use the same image choice that determined how the guest was prepared

 @param label - the label the load step prints

 @returns shell lines checking the expected module before the first pool command

 @example
 ```ts
 worktreeAddModuleStep({ options, });
 ```
 */
export function worktreeAddModuleStep({
  options,
  label = 'step 10',
}: {
  readonly options: Options;
  readonly label?: string;
},): readonly string[] {
  if (options.backend
    .local
    === true)
    return thisMachineModuleStep();
  if (options.image !== undefined)
    return loadTheTemplateModuleStep({
      label,
      release: OPENZFS_RELEASE,
    },);
  return loadTheBuiltModuleStep({ label, },);
}

//endregion The module a worktree-add step loads
