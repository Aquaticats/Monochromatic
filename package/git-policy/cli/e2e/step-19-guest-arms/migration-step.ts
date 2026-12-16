/**
 One step of the page, as the guest runs it.

 The header names the page's own section, so a reader of the logs follows the page rather than this file, and the reading
 between the page's steps prints lines this type carries so the driver requires each of them.
 */
export type MigrationStep = {
  /**
   The step's name in the log's file name.
   */
  readonly name: string;
  /**
   The page's section the step belongs to.
   */
  readonly section: string;
  /**
   The commands, run with `set -eu -x`.
   */
  readonly commands: readonly string[];
  /**
   The lines this step's log must carry, one per claim it makes, absent for a page step that claims nothing of its own.
   */
  readonly markers?: readonly string[];
  /**
   The log this step writes, absent for a step whose log is named after the step.
   */
  readonly log?: string;
  /**
   The bound this step's guest command gets, absent for the bound every page command takes.
   */
  readonly timeoutMilliseconds?: number;
};
