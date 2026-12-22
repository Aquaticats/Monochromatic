/**
 Writing a sample file from outside the recorded terminal during a scenario.

 The file lives in the invented home folder, and the caption line is emitted
 through the driver's caption writer so the viewer can see what changed.
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  relative,
  resolve,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  normalizedHomeFilePath,
  UNSAFE_PATH,
} from './relative-file-path.ts';
import { stepFailure, } from './pty-types.ts';
import type {
  Scenario,
  WriteFileStep,
} from './scenario.ts';

/**
 Sink that shows an outside-the-terminal caption line in the recorded
 terminal; the container writer writes it to the recorded pseudo-terminal.
 */
export type ScenarioCaptionWriter = (line: string) => Promise<void>;

/**
 Writes a sample file from outside the recorded terminal and emits the
 caption line before the change so the viewer sees what is about to happen.

 @param homeDirectory - invented home folder path

 @param step - writeFile scenario step

 @param index - zero-based step position

 @param scenario - scenario whose step is running

 @param writeCaption - sink showing the caption line in the recording

 @throws ScenarioStepError when the path leaves home, the caption fails or
   the write fails

 @example
 ```ts
 await writeSampleFileFromOutside({ homeDirectory, step, index, scenario, writeCaption });
 ```
 */
export async function writeSampleFileFromOutside({
  homeDirectory,
  step,
  index,
  scenario,
  writeCaption,
}: {
  readonly homeDirectory: string;
  readonly step: WriteFileStep;
  readonly index: number;
  readonly scenario: Scenario;
  readonly writeCaption?: ScenarioCaptionWriter;
},): Promise<void> {
  /**
   Normalized path inside the invented home folder.
   */
  const path = normalizedHomeFilePath(step.path,);
  if (path === UNSAFE_PATH) {
    throw stepFailure({
      scenario,
      step,
      index,
      detail: `path "${step.path}" leaves the home folder`,
    },);
  }
  /**
   Absolute invented home folder.
   */
  const homeRoot = resolve(homeDirectory,);
  /**
   Destination path of the changed sample file.
   */
  const destination = resolve(
    homeRoot,
    path,
  );
  /**
   Destination relative to the home folder after resolution.
   */
  const inside = relative(
    homeRoot,
    destination,
  );
  if (inside.startsWith('..',) || isAbsolute(inside,)) {
    throw stepFailure({
      scenario,
      step,
      index,
      detail: `path "${step.path}" leaves the home folder`,
    },);
  }
  /**
   Caption line describing the outside change.
   */
  const caption = step.caption ?? `write ${path}`;
  if (writeCaption !== undefined) {
    try {
      await writeCaption(`[outside the terminal] ${caption}`,);
    }
    catch (error) {
      throw stepFailure({
        scenario,
        step,
        index,
        detail: `showing the outside-change caption failed: ${caughtValueText(error,)}`,
      },);
    }
  }
  try {
    await mkdir(
      dirname(destination,),
      { recursive: true, },
    );
    await writeFile(
      destination,
      step.content,
      'utf8',
    );
  }
  catch (error) {
    throw stepFailure({
      scenario,
      step,
      index,
      detail: `writing sample file "${step.path}" failed: ${caughtValueText(error,)}`,
    },);
  }
}
