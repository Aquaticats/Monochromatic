/**
 The failure shapes reading the installed Pi's Qwen catalog throws: a row the
 table names that Pi dropped, and a row that does not state a fact this package
 can copy. @module
 */

//region Errors

/**
 The installed Pi carries no row for an id the table names.

 A dropped row changes which models the route serves, and what that means for
 membership was never measured
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The Qwen facts table of thirteen rows"), so the build stops rather than
 deciding it.
 */
export class QwenCatalogRowDroppedError extends Error {
  /**
   Build one dropped-row failure.

   @param id - the catalog id Pi no longer carries
   */
  constructor(id: string,) {
    super(
      `the installed Pi's Qwen catalog carries no row for ${id}; the table takes its rows from that catalog, and a dropped row needs the owner's decision before the table can lose it`,
    );
    this.name = 'QwenCatalogRowDroppedError';
  }
}

/**
 A catalog row does not state a fact this read can copy: a missing or
 non-numeric window, an input kind the vocabulary does not have, or image input
 without the image limits every image row of the catalog carries.
 */
export class QwenCatalogRowShapeError extends Error {
  /**
   Build one row-shape failure.

   @param id - the catalog id whose row does not fit

   @param detail - what the row states instead, said after the id
   */
  constructor(
    id: string,
    detail: string,
  ) {
    super(
      `the installed Pi's row for ${id} ${detail}; the build copies Pi's own facts and states none of them itself`,
    );
    this.name = 'QwenCatalogRowShapeError';
  }
}

//endregion Errors
