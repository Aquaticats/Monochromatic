/**
 Removing one stored Beam dev-tools template mvm made, after proving its name
 carries mvm's dev-tools prefix. A worktree run-commit template is never
 removed here: it has its own `remove-template` command.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  isBeamDevToolsTemplateName,
} from './stored-image-names.ts';
import {
  listBeamTemplateRecords,
  removeBeamTemplateRecord,
} from './stored-image-store.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Removes one mvm-made Beam dev-tools template by name.

 @param name - template name, as `mvm --backend beam leftovers` prints it

 @throws Error when no mvm dev-tools template of that name exists or the removal
 fails or leaves the template listed

 @example
 ```ts
 await beamRemoveStoredImage({ name: 'mvm-dt-00000001-01234567' });
 ```
 */
export async function beamRemoveStoredImage({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: beamRemoveStoredImage.name,
    l,
  },);
  /**
   Every template this account holds now.
   */
  const templates = await listBeamTemplateRecords();
  /**
   Template standing under the typed name, when one does.
   */
  const found = templates.find(function sameName(template,) {
    return template.name === name;
  },);
  if (found === undefined) {
    throw new Error(`no mvm Beam dev-tools template named ${name} exists; nothing was removed`,);
  }
  if (!isBeamDevToolsTemplateName(name,)) {
    throw new Error(
      `the Beam template ${name} is a run-commit template, not an mvm dev-tools template: nothing was removed; remove it with \`mvm --backend beam remove-template ${name}\``,
    );
  }
  await removeBeamTemplateRecord({ name, },);
  /**
   Templates Beam lists after the removal, to confirm it went.
   */
  const after = await listBeamTemplateRecords();
  if (after.some(function stillListed(template,) {
    return template.name === name;
  },)) {
    throw new Error(`removing the Beam dev-tools template ${name} left it listed by Beam`,);
  }
  rl.info(`removed the Beam dev-tools template ${name}`,);
}
