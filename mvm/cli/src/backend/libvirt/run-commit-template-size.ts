/**
 Whether a kept local `run-commit` qcow2 template is at least as large as the
 disk size a run asks for.
 
 @module
 */

import { qcow2VirtualSizeBytes, } from '../../qcow2-virtual-size.ts';
import {
  localRunCommitTemplatePath,
} from './run-commit-templates.ts';

//region Constants

/**
 Bytes in one gibibyte, turning a qcow2 template's virtual size into the unit a
 disk request uses.
 */
const BYTES_PER_GIBIBYTE = 1_073_741_824;

//endregion Constants

//region Checking a template

/**
 What checking one kept template against a disk size came to.
 */
export type KeptTemplateSizeCheck = {
  /**
   Whether the kept template may be used for the disk asked.
   */
  readonly fits: boolean;
  /**
   Line saying why a smaller kept template is not used, or empty text.
   */
  readonly note: string;
};

/**
 Checks whether a kept local template is at least as large as the disk size
 asked, and builds the line saying so when it is not.

 @param diskGiB - disk size asked, or omitted when none was asked

 @param templateName - worktree template name

 @param templatesDirectory - folder holding templates

 @returns whether the template fits and the line to print when it does not

 @example
 ```ts
 const check = await keptTemplateSizeCheck({ diskGiB: 100, templateName: 'wt-a', templatesDirectory: dir });
 ```
 */
export async function keptTemplateSizeCheck({
  diskGiB,
  templateName,
  templatesDirectory,
}: {
  readonly diskGiB?: number;
  readonly templateName: string;
  readonly templatesDirectory: string;
},): Promise<KeptTemplateSizeCheck> {
  if (diskGiB === undefined) {
    return {
      fits: true,
      note: '',
    };
  }
  /**
   Template path this run would boot from.
   */
  const templatePath = localRunCommitTemplatePath({
    dir: templatesDirectory,
    templateName,
  },);
  /**
   Virtual disk size the kept template carries, in bytes.
   */
  const templateBytes = await qcow2VirtualSizeBytes(templatePath,);
  if (templateBytes >= (diskGiB * BYTES_PER_GIBIBYTE)) {
    return {
      fits: true,
      note: '',
    };
  }
  return {
    fits: false,
    note: `the kept run-commit template ${templateName} is ${String(templateBytes / BYTES_PER_GIBIBYTE,)} GiB, smaller than the ${String(diskGiB,)} GiB asked for, so it is not used and a larger one is made`,
  };
}

//endregion Checking a template
