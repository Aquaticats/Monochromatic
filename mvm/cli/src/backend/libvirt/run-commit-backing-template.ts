/**
 Prepares the hidden backing link one local `run-commit` machine boots through
 when its worktree template stands.
 
 @module
 */

import {
  access,
  constants as fsConstants,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { RunCommitCreateRequest, } from '../run-commit/port.ts';
import {
  linkRunCommitTemplate,
  localRunCommitBackingLinkPath,
  localRunCommitTemplatePath,
} from './run-commit-templates.ts';

/**
 The hidden backing link one create made for its machine, when the template
 existed, so a replacement of the template's name leaves that machine's base
 whole.
 */
export type BackingTemplate = {
  readonly backingTemplatePath?: string;
  readonly linkPath?: string;
};

/**
 Links the worktree template into a hidden private backing name for one machine,
 or answers no backing link on the first run before any template exists.

 @param request - create request the core handed the port

 @param templatesDirectory - folder holding worktree templates

 @returns the create's backing template argument and the link to remove later

 @throws Error when the listed template file cannot be read or linked

 @example
 ```ts
 const backing = await prepareBackingTemplate({ request, templatesDirectory });
 ```
 */
export async function prepareBackingTemplate({
  request,
  templatesDirectory,
}: {
  readonly request: RunCommitCreateRequest;
  readonly templatesDirectory: string;
},): Promise<BackingTemplate> {
  if (!request.templatePresent)
    return {};
  /**
   Template path this run boots from.
   */
  const templatePath = localRunCommitTemplatePath({
    dir: templatesDirectory,
    templateName: request.templateName,
  },);
  try {
    await access(
      templatePath,
      fsConstants.R_OK,
    );
  }
  catch (error: unknown) {
    throw new Error(
      `the local run-commit template ${request.templateName} was listed but its qcow2 file ${templatePath} cannot be read: ${caughtValueText(error,)}; remove the file or run again to prepare a fresh template`,
      { cause: error, },
    );
  }
  /**
   Hidden backing link this run's overlay names.
   */
  const linkPath = localRunCommitBackingLinkPath({
    dir: templatesDirectory,
    machineName: request.name,
    templateName: request.templateName,
  },);
  await linkRunCommitTemplate({
    backingLinkPath: linkPath,
    templatePath,
  },);
  return {
    backingTemplatePath: linkPath,
    linkPath,
  };
}
