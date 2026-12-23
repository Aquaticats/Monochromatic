/**
 The plain Windows template a dev-tools layer stands on: reused when one is
 cached, installed from the evaluation ISO when none is here.

 @module
 */

import {
  newestFixedImageTemplate,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import type { WindowsImageSpec, } from './registry.ts';
import { ensureWindowsTemplate, } from './template-windows.ts';

/**
 The plain Windows template of a dev-tools layer, reusing the newest one or
 baking it from the evaluation ISO when none is here.

 @param plainSpec - the plain image specification

 @returns path of the plain template

 @throws Error when the plain template must be installed and that fails

 @example
 ```ts
 const plainPath = await plainWindowsTemplateOf(plainWindowsSpecOf({ spec: IMAGES.windows }));
 ```
 */
export async function plainWindowsTemplateOf(
  plainSpec: WindowsImageSpec,
): Promise<string> {
  /**
   Newest plain template already in the images folder.
   */
  const existing = await newestFixedImageTemplate(plainSpec,);
  if (existing !== NO_FIXED_IMAGE_TEMPLATE)
    return existing;
  return await ensureWindowsTemplate(plainSpec,);
}
