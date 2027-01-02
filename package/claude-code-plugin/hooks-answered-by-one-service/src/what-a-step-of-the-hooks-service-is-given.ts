/**
 What each step of installing, removing and checking the hooks service's units is given, and the read of a unit file that may not be
 there.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import type {
  RunCommand,
} from '@monochromatic-dev/installing-a-user-unit-core-ts/ts';
import type {
  ServiceAnswer,
} from './asking-the-service.ts';

//region What each step is given

/**
 Where one step's report lines go, which a test collects.
 */
export type UnitReport = (line: string) => void;

/**
 What an install is given.
 */
export type InstallStep = {
  /**
   The folder the account's units are written into.
   */
  readonly unitDirectory: string;

  /**
   The checkout the units name.
   */
  readonly repository: string;

  /**
   The text of each unit to write, by its file name.
   */
  readonly units: ReadonlyMap<string, string>;

  /**
   How a command is run.
   */
  readonly run: RunCommand;

  /**
   Where the step's lines go.
   */
  readonly report: UnitReport;
};

/**
 What a removal is given.
 */
export type RemovalStep = {
  /**
   The folder the account's units are removed from.
   */
  readonly unitDirectory: string;

  /**
   The names of the units to remove.
   */
  readonly unitNames: readonly string[];

  /**
   How a command is run.
   */
  readonly run: RunCommand;

  /**
   Where the step's lines go.
   */
  readonly report: UnitReport;
};

/**
 How one check asks the service one question, which a test replaces with an answer of its own.
 */
export type AskTheService = (request: {
  readonly port: number;
  readonly timeoutMilliseconds?: number;
}) => Promise<ServiceAnswer>;

/**
 What a check is given.
 */
export type CheckStep = InstallStep & {
  /**
   How the service is asked one question.
   */
  readonly ask?: AskTheService;
};

//endregion

//region Reading one unit file

/**
 What one file holds, or nothing when no file is there.
 */
export type TextOfAFile = {
  readonly text?: string;
};

/**
 Reads one file that may not be there, so a check can say missing without failing on the read.

 @param path - the file to read

 @returns its text, or nothing when the file is not there

 @throws whichever filesystem error reading gives for anything other than a missing file

 @example
 ```ts
 const file = await textIfThere({ path: '/home/a/.config/systemd/user/x.service', },);
 ```
 */
export async function textIfThere({ path, }: { readonly path: string },): Promise<TextOfAFile> {
  try {
    return { text: await readFile(
      path,
      'utf8',
    ), };
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null)
      && ('code' in error)
      && (error.code === 'ENOENT')) {
      return {};
    }
    throw error;
  }
}

//endregion
