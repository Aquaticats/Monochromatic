/**
 Telling a create refusal that names the stored dev-tools template apart from a
 capacity, quota or name refusal, so a create can fall back to the plain Ubuntu
 image instead of failing because of a stored template.

 @module
 */

import type { BeamAnswer, } from './runner.ts';

//region Classification

/**
 Whether a failed create refused the stored template it was asked to boot.

 Only called when the create booted a stored template, so any answer naming the
 template, the `template` resource or a missing or invalid template falls back
 to the plain image. A timeout, a capacity refusal, a quota refusal and a name
 conflict are not template refusals.

 @param answer - what the failed create answered

 @param templateName - name of the stored template the create booted

 @returns whether the refusal names the template or a template resource

 @example
 ```ts
 isBeamTemplateRefusal({ answer, templateName: 'mvm-dt-00000001-01234567' }); // true for a not-found answer
 ```
 */
export function isBeamTemplateRefusal({
  answer,
  templateName,
}: {
  readonly answer: BeamAnswer;
  readonly templateName: string;
},): boolean {
  if (answer.timedOut)
    return false;
  if ((answer.status !== undefined) && (answer.status === 0))
    return false;
  /**
   Both streams lower-cased, read only here and never quoted.
   */
  const text = `${answer.stderr}${answer.stdout}`.toLowerCase();
  if (text.includes(templateName.toLowerCase(),))
    return true;
  /**
   Whether the output names a template failure rather than a capacity or quota
   refusal.
   */
  const namesRefusal = text.includes('not found')
    || text.includes('invalid')
    || text.includes('unknown')
    || text.includes('no such')
    || text.includes('does not exist')
    || text.includes('missing')
    || text.includes('failed')
    || text.includes('error');
  return text.includes('template',) && namesRefusal;
}

//endregion Classification
