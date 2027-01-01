/**
 Staging `async-prompt`, the prompt every recorded shell shows.
 */

import {
  chmod,
  copyFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  builtProgramInCheckout,
  type RepositoryProgram,
} from './built-program-in-checkout.ts';
import {
  STAGED_COMMAND_MODE,
  type EnvironmentRecordingRequest,
} from './environment-arguments.ts';

/**
 Name the start files of every shell call the prompt by.
 */
const PROMPT_COMMAND_NAME = 'async-prompt';

/**
 The prompt every recorded shell shows.
 */
const PROMPT_PROGRAM: RepositoryProgram = {
  path: 'package/async-prompt/cli/target/release/async-prompt',
  buildCommand: 'pants --no-pantsd export-codegen //package/async-prompt/cli:build',
};

/**
 Copies the built prompt beside the recorded program, unless that program is
 the prompt itself.

 @param request - recording request, which may name another built prompt

 @param stagedNames - names the recorded program is staged under

 @param binDirectory - folder of the staged programs

 @throws RecordingBuildError when the prompt is not built

 @example
 ```ts
 await stagePromptProgram({ request, stagedNames: ['demo'], binDirectory });
 ```
 */
export async function stagePromptProgram({
  request,
  stagedNames,
  binDirectory,
}: {
  readonly request: EnvironmentRecordingRequest;
  readonly stagedNames: readonly string[];
  readonly binDirectory: string;
},): Promise<void> {
  if (stagedNames.includes(PROMPT_COMMAND_NAME,))
    return;
  /**
   Path the start files find the prompt at.
   */
  const stagedPrompt = join(
    binDirectory,
    PROMPT_COMMAND_NAME,
  );
  await copyFile(
    request.promptProgramPath ?? await builtProgramInCheckout({
      checkoutFilePath: request.recorderBundlePath,
      program: PROMPT_PROGRAM,
    },),
    stagedPrompt,
  );
  await chmod(
    stagedPrompt,
    STAGED_COMMAND_MODE,
  );
}
