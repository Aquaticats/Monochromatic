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

/**
 A listing whose every row was read and whose gap is places that did not answer:
 what it shows is as good as ever, and only a decision that turns on a place
 left unread has to stop.
 */
export class UnreadPlacesListingError extends IncompleteListingError {
  /**
   The places that did not answer, or nothing when they cannot be told.
   */
  readonly places?: readonly string[];

  /**
   @param machines - rows of the places that answered

   @param unavailable - what was not read, without machine identifiers

   @param places - the places that did not answer, when known
   */
  constructor({
    machines,
    unavailable,
    places,
  }: {
    readonly machines: readonly VmInfo[];
    readonly unavailable: string;
    readonly places?: readonly string[];
  },) {
    super({
      machines,
      unavailable,
    },);
    this.name = 'UnreadPlacesListingError';
    if (places !== undefined)
      this.places = places;
  }
}

//endregion Incomplete inventory
