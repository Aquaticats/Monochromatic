/**
 Carry verified rows to display callers without turning a partial inventory into
 evidence that a machine or another machine with the same name does not exist.

 @module
 */

import type { VmInfo, } from './list.ts';

//region Incomplete inventory

/**
 A failed listing with individually readable machines.
 Only display commands may show these rows. Lookup and cleanup must keep the
 failure because the missing rows can change a decision about a name.
 */
export class IncompleteListingError extends Error {
  /**
   Readable machines, still subject to the caller's prefix filter.
   */
  readonly machines: readonly VmInfo[];

  /**
   Explanation safe to print when a round hides the names of other rounds.
   */
  readonly summary: string;

  /**
   @param machines - individually verified rows for display only

   @param unavailable - missing provider, region or count without machine identifiers

   @param detail - diagnostic retained for callers with access to the full listing
   */
  constructor({
    machines,
    unavailable,
    detail,
  }: {
    readonly machines: readonly VmInfo[];
    readonly unavailable: string;
    readonly detail?: string;
  },) {
    /**
     An empty subset never proves absence.
     */
    const summary = `VM listing incomplete. Could not read ${unavailable}. Additional machines may exist. Retry the listing before relying on a name being free.`;
    super(detail === undefined ? summary : `${summary} ${detail}`,);
    this.name = 'IncompleteListingError';
    this.machines = machines;
    this.summary = summary;
  }

  /**
   The verbose CLI prints causes and object properties. Exclude provider text
   and unfiltered machine rows at that boundary too.

   @returns diagnostic safe for callers viewing only their own round
   */
  forPrefix(): Error {
    return new Error(this.summary,);
  }
}

//endregion Incomplete inventory
