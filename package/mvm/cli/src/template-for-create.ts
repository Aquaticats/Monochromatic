/**
 The template a create makes its guest's disk over: a registry image's baked
 template, the ReactOS build a create chose, or a person's own template file.

 @module
 */

import { reactosTemplateForCreate, } from './reactos-templates.ts';
import type { ResolvedImage, } from './registry.ts';
import { ensureTemplate, } from './template.ts';

//region Choice

/**
 The template a create makes its guest's disk over, and what the create should say
 about it: a registry image's baked template, the ReactOS build a create chose
 (`reactos-templates.ts`), or a person's own template file.

 @param resolved - the image as `resolveImage` answered it

 @returns the template's path and the sentences to print about it

 @throws Error when a template cannot be had

 @example
 ```ts
 const { notes, templatePath } = await templateForCreate(await resolveImage('reactos'));
 ```
 */
export async function templateForCreate(resolved: ResolvedImage,): Promise<{
  readonly notes: readonly string[];
  readonly templatePath: string;
}> {
  if (resolved.kind === 'custom') {
    return {
      notes: [],
      templatePath: resolved.customTemplatePath,
    };
  }
  if (resolved.spec
    .osFamily
    === 'reactos')
    return await reactosTemplateForCreate({ spec: resolved.spec, },);
  return {
    notes: [],
    templatePath: await ensureTemplate(resolved.spec,),
  };
}

//endregion Choice
