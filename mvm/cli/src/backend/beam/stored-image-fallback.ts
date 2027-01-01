/**
 Falling back from a refused stored dev-tools template to Beam's plain Ubuntu
 image during one Beam create: records why, discards anything the refused
 attempt left, and clears the stored template so the same tier is tried on the
 plain image.

 @module
 */

import { discardFailedCreate, } from './create-failure.ts';
import { beamFailureText, } from './failure.ts';
import type { BeamLog, } from './machine-presence.ts';
import { isBeamTemplateRefusal, } from './stored-image-refusal.ts';
import type { BeamAnswer, } from './runner.ts';

//region Shapes

/**
 The template one create is currently booting, mutable so a refused stored
 template can give way to the plain image partway through its attempts.

 @example
 ```ts
 const state: BeamBootTemplateState = { fellBackFromStoredTemplate: false, template: 'mvm-dt-x' };
 ```
 */
export type BeamBootTemplateState = {
  /**
   Template passed to `--template`, or empty text for Beam's plain image.
   */
  template: string;
  /**
   Whether a stored template was refused and the plain image took over.
   */
  fellBackFromStoredTemplate: boolean;
  /**
   Starts one bake beside this create, set when this create may choose a stored
   template.
   */
  startBakeBeside?: () => Promise<void>;
  /**
   Whether this create already started or requested one bake beside itself.
   */
  bakeRequested?: boolean;
};

//endregion Shapes

//region Fallback

/**
 Handles a create answer that refused the stored dev-tools template: says why,
 removes anything the refused attempt left, and clears the template so the
 plain image is tried next.

 @param state - mutable boot-template state of this create

 @param answer - what the failed create answered

 @param fullName - full machine name with mvm's prefix

 @param name - requested machine name without mvm's prefix, for the destroy command

 @param rl - logger the fallback reports through

 @returns whether the caller should retry on the plain image

 @example
 ```ts
 if (await fallBackFromRefusedBeamTemplate({ answer, fullName: 'mvm-dev', name: 'dev', rl, state })) continue;
 ```
 */
export async function fallBackFromRefusedBeamTemplate({
  answer,
  fullName,
  name,
  rl,
  state,
}: {
  readonly answer: BeamAnswer;
  readonly fullName: string;
  readonly name: string;
  readonly rl: BeamLog;
  readonly state: BeamBootTemplateState;
},): Promise<boolean> {
  if (state.template === '')
    return false;
  if (state.fellBackFromStoredTemplate)
    return false;
  if (!isBeamTemplateRefusal({
    answer,
    templateName: state.template,
  },))
    return false;
  /**
   Why the create refused the stored template, masked.
   */
  const reason = beamFailureText(answer,);
  rl.info(`the stored Beam dev-tools template ${state.template} was refused (${reason}); booting Beam's plain Ubuntu image instead`,);
  /**
   What removing any machine the refused attempt left came to.
   */
  const removed = await discardFailedCreate({
    fullName,
    name,
    rl,
  },);
  state.template = '';
  state.fellBackFromStoredTemplate = true;
  if ((state.bakeRequested !== true) && (state.startBakeBeside !== undefined)) {
    state.bakeRequested = true;
    await state.startBakeBeside();
  }
  rl.info(`the plain Beam image is retried for ${fullName}${removed === '' ? '' : `;${removed}`}`,);
  return true;
}

//endregion Fallback
