/**
 Removing one kept Beam `run-commit` template, after proving the name is a
 template this account holds and that no machine still uses it.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { validateBeamTemplateName, } from './config.ts';
import { listBeamMachines, } from './machine-presence.ts';
import {
  listBeamTemplates,
  removeBeamTemplate,
} from './run-commit-template.ts';
import { isBeamDevToolsTemplateName, } from './stored-image-names.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 The unprefixed machine name a destroy command takes.

 @param fullName - machine name Beam lists

 @returns the name without mvm's prefix, or the full name when it carries none
 */
function unprefixedMachineName(fullName: string,): string {
  return fullName
    .startsWith(VM_PREFIX,)
    ? fullName
      .slice(VM_PREFIX.length,)
    : fullName;
}

/**
 Removes one kept Beam `run-commit` template that no machine uses.

 @param name - Beam template name

 @throws Error when the name is not a template this account holds, when a
 machine still names it as its template, or when Beam refuses the removal or
 leaves the template listed

 @example
 ```ts
 await beamRemoveCommitTemplate({ name: 'wt-0123456789ab' });
 ```
 */
export async function beamRemoveCommitTemplate({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  validateBeamTemplateName(name,);
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: beamRemoveCommitTemplate.name,
    l,
  },);
  /**
   Templates this account holds and machines Beam lists, read together.
   */
  const [templates, machines] = await Promise.all([
    listBeamTemplates(),
    listBeamMachines(),
  ],);
  if (!templates.includes(name,)) {
    /**
     Command that removes a dev-tools template, when the typed name is one.
     */
    if (isBeamDevToolsTemplateName(name,)) {
      throw new Error(
        `no kept run-commit template named ${name} exists on Beam: the name is an mvm dev-tools template, so nothing was removed; remove it with \`mvm --backend beam remove-image ${name}\``,
      );
    }
    /**
     Machine standing under the typed name, if any.
     */
    const machine = machines.find(function sameMachine(candidate,) {
      return (candidate.fullName === `${VM_PREFIX}${name}`)
        || (candidate.fullName === name);
    },);
    if (machine !== undefined) {
      throw new Error(
        `no kept run-commit template named ${name} exists on Beam: a machine named ${machine.fullName} stands instead, not a run-commit template, so nothing was removed; end that machine with \`mvm --backend beam destroy ${unprefixedMachineName(machine.fullName,)}\``,
      );
    }
    throw new Error(
      `no kept run-commit template named ${name} exists on Beam; nothing was removed`,
    );
  }
  if (isBeamDevToolsTemplateName(name,)) {
    throw new Error(
      `the Beam template ${name} is an mvm dev-tools template, not a run-commit template: nothing was removed; remove it with \`mvm --backend beam remove-image ${name}\``,
    );
  }
  /**
   Machines whose record names this template as the one they booted from.
   */
  const users = machines.filter(function usesTemplate(machine,) {
    return (machine.templateName === name)
      || (machine.templateName === `${VM_PREFIX}${name}`);
  },);
  if (users.length > 0) {
    /**
     Unprefixed names of the machines using the template, for the destroy command.
     */
    const userNames = users.map(function unlvm(machine,) {
      return unprefixedMachineName(machine.fullName,);
    },);
    /**
     Full names of the machines using the template, joined for the refusal.
     */
    const fullNames = users.map(function fullNameOf(machine,) {
      return machine.fullName;
    },);
    throw new Error(
      `the run-commit template ${name} is still used by Beam machine(s) ${fullNames.join(', ',)}: nothing was removed; end ${userNames.length === 1 ? 'that machine' : 'those machines'} with \`mvm --backend beam destroy <name>\` first`,
    );
  }
  await removeBeamTemplate({ name, },);
  /**
   Templates Beam lists after the removal, to confirm it went.
   */
  const after = await listBeamTemplates();
  if (after.includes(name,)) {
    throw new Error(
      `removing the Beam run-commit template ${name} left it listed by Beam`,
    );
  }
  rl.info(`removed the Beam run-commit template ${name}`,);
}
