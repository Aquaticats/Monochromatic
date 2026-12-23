/**
 The Beam template a `run-commit` worktree keeps between machines.

 A template is Beam's immutable saved VM root: it carries the pinned
 toolchain, the checkout and its ignored build folders without keeping a
 machine alive. A run boots a fresh machine from it, updates it with what the
 run built, and destroys the machine.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { fullBeamNameOf, } from '../run-commit/commit-source.ts';
import {
  maskBeamText,
  runBeam,
} from './runner.ts';
import { listBeamTemplateRecords, } from './stored-image-store.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest one template listing, removal or creation may take before mvm stops
 it.

 A template creation of a prepared root measured 14.7 s on 2026-12-17; five
 minutes leaves room for a slow provider.
 */
const TEMPLATE_TIMEOUT_MS = 300_000;

//endregion Constants

//region Errors

/**
 Formats one failed template command's masked words.

 @param answer - failed answer

 @param what - operation named in the message

 @returns the refusal text
 */
function templateFailureText({
  answer,
  what,
}: {
  readonly answer: {
    readonly status?: number;
    readonly stderr: string;
    readonly stdout: string;
    readonly timedOut: boolean;
  };
  readonly what: string;
},): string {
  /**
   The command's own words, masked.
   */
  const said = maskBeamText(`${answer.stderr}${answer.stdout}`.trim(),);
  if (answer.timedOut)
    return `the beam command for ${what} did not finish before its deadline${(said === '') ? '' : `; it said: ${said}`}`;
  return `the beam command for ${what} exited ${String(answer.status,)}${(said === '') ? '' : `: ${said}`}`;
}

//endregion Errors

//region Operations

/**
 Lists the names of the private templates this account holds without removing
 any template; a listing other than a create or update keeps every template,
 expired dev-tools templates included.

 @returns template names, in the order Beam lists them

 @throws Error when the listing fails or does not carry a list of records

 @example
 ```ts
 const names = await listBeamTemplates();
 ```
 */
export async function listBeamTemplates(): Promise<readonly string[]> {
  return (await listBeamTemplateRecords()).map(function nameOf(record,) {
    return record.name;
  },);
}

/**
 Removes one private template this account holds.

 @param name - template name

 @throws Error when Beam refuses the removal

 @example
 ```ts
 await removeBeamTemplate({ name: 'wt-0123456789ab' });
 ```
 */
export async function removeBeamTemplate({ name, }: { readonly name: string; },): Promise<void> {
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: removeBeamTemplate.name,
    l,
  },);
  rl.info(`removing the Beam template ${name}`,);
  /**
   What `beam vm template rm` answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'template',
      'rm',
      name,
    ],
    deadlineMs: TEMPLATE_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(templateFailureText({
      answer,
      what: `removing template ${name}`,
    },),);
  }
}

/**
 Saves one machine's root as the named private template.

 @param description - description Beam stores with the template

 @param machineName - ephemeral machine name without mvm's prefix

 @param templateName - template name to save

 @throws Error when Beam refuses the creation

 @example
 ```ts
 await createBeamTemplate({ machineName: 'wt-e1a2b3c4', templateName: 'wt-0123456789ab' });
 ```
 */
export async function createBeamTemplate({
  description = '',
  machineName,
  templateName,
}: {
  readonly description?: string;
  readonly machineName: string;
  readonly templateName: string;
},): Promise<void> {
  /**
   Logger scoped to this creation.
   */
  const rl = tagged({
    tag: createBeamTemplate.name,
    l,
  },);
  rl.info(`saving the Beam template ${templateName}`,);
  /**
   Full machine name Beam knows the machine by.
   */
  const fullName = fullBeamNameOf(machineName,);
  /**
   What `beam vm template create` answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'template',
      'create',
      fullName,
      templateName,
      ...((description === '') ? [] : [
        '--description',
        description,
      ]),
    ],
    deadlineMs: TEMPLATE_TIMEOUT_MS,
  },);
  if (answer.timedOut || (answer.status !== 0)) {
    throw new Error(templateFailureText({
      answer,
      what: `saving template ${templateName} from ${fullName}`,
    },),);
  }
}

//endregion Operations
