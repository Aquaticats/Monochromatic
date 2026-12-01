/**
 What each of the three steps of the two units is given, which the steps themselves and the command that runs them name.

 `the-steps-of-the-pi-plugins-rebuild-unit.ts` holds the install and the removal, `checking-the-pi-plugins-rebuild-unit.ts` the check,
 and `install-the-pi-plugins-rebuild-unit.ts` is the command a person runs.

 @module
 */

import type { RunCommand, } from './run-command.ts';

//region What one step is given

/**
 Where a step's report goes, one line at a time, which is the terminal of a person running the command.
 */
export type UnitReport = (line: string) => void;

/**
 What an install is given.
 */
export type UnitStep = {
  /**
   The folder the account's units are written into.
   */
  readonly unitDirectory: string;

  /**
   The text of each unit, by its name.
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
 What a removal is given: the names of the two units, which is all a removal reads of them.
 */
export type RemovalStep = {
  /**
   The folder the account's units are removed from.
   */
  readonly unitDirectory: string;

  /**
   The names of the two units to remove.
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

//endregion
