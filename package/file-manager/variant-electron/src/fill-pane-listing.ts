/**
 Fills one directory pane's list body from its fetched listing, building only
 a bounded number of rows before the first render pass and appending the rest
 in later turns.
 
 Measured 2026-12-26 on Google Cloud c3-highcpu-4 (4 vCPUs, 8 GiB) in
 asia-south2-a: a folder with 20000 entries took 1357.5 ms of processor time
 until first use against 441.5 ms for a small folder, while the main process
 listing took 46.4 ms. Building 200 rows before the first render pass and 500
 rows per later turn keeps the first picture off the remaining rows; the same
 probe after this change measured 436.6 ms for the small folder against
 374.9 ms for the empty window (1.16 times) and 651.4 ms for 20000 entries
 against 372.8 ms (1.75 times).
 
 @example
 ```ts
 fillPaneListing({ handlers, pane, paneElement, stores });
 ```
 
 @module
 */

import type { BridgeFileEntry, } from './bridge-types.js';
import type {
  Pane,
  PaneId,
} from './strip-types.js';

//region Constants

/**
 How many rows of one directory listing are built before the first render pass,
 so a folder with many entries does not hold the first picture while every row
 is created.
 */
const FIRST_PAINT_ENTRY_ROWS = 200;

/**
 How many further rows one later turn builds, so the remaining rows arrive
 without starving input between turns.
 */
const LATER_ENTRY_ROWS_PER_TURN = 500;

//endregion Constants

//region Shapes

/**
 Handlers the list rows call when opened.
 
 @example
 ```ts
 const handlers = { onEntryOpen: () => {} };
 ```
 */
type PaneRowHandlers = {
  /**
   Opens one listing entry from a row click.
   */
  readonly onEntryOpen: (options: {
    readonly entry: BridgeFileEntry;
    readonly forceDuplicate: boolean;
    readonly paneId: PaneId;
  },) => void;
};

/**
 Stores the list rows read and write.
 
 @example
 ```ts
 const stores = createRendererStores();
 ```
 */
type PaneRowStores = {
  /**
   Fetched directory listings by pane id.
   */
  readonly listings: ReadonlyMap<PaneId, readonly BridgeFileEntry[]>;

  /**
   Selected entry index per directory pane.
   */
  readonly selections: ReadonlyMap<PaneId, number>;
};

//endregion Shapes

//region Filling one pane's list

/**
 Fills a directory pane's list body from its fetched listing, once, building
 the first rows before the first render pass and appending the rest in later
 turns.
 
 @param handlers - Renderer callbacks for entry events.
 
 @param pane - Model pane owning the list.
 
 @param paneElement - Pane section element to fill.
 
 @param stores - Renderer stores holding the listing.
 
 @example
 ```ts
 fillPaneListing({ handlers, pane, paneElement, stores });
 ```
 */
export function fillPaneListing(
  {
    handlers,
    pane,
    paneElement,
    stores,
  }: {
    readonly handlers: PaneRowHandlers;
    readonly pane: Pane;
    readonly paneElement: HTMLElement;
    readonly stores: PaneRowStores;
  },
): void {
  /**
   List body element of the pane, absent for preview panes.
   */
  const list = paneElement.querySelector<HTMLUListElement>('.pane-list',);

  if ((!(list instanceof HTMLUListElement))
    || (list.dataset
      .filled
      === '1')
    || (list.dataset
      .filling
      === '1'))
    return;

  /**
   Fetched listing entries for this pane, absent while loading.
   */
  const entries = stores.listings
    .get(pane.id,);

  if (entries === undefined)
    return;

  /**
   List body already narrowed to a non-null list element.
   */
  const listElement: HTMLUListElement = list;
  /**
   Listing already narrowed to a defined array.
   */
  const listing: readonly BridgeFileEntry[] = entries;
  /**
   Filling progress whose rows are built by the appends below.
   */
  const fill = { nextIndex: 0, };
  listElement.dataset
    .filling = '1';

  /**
   Builds rows up to one index, marking the selected one.
   
   @param end - first index not built by this call.
   
   @example
   ```ts
   appendRowsUpTo(200);
   ```
   */
  function appendRowsUpTo(end: number,): void {
    /**
     First index not built by this call.
     */
    const stop = Math.min(
      end,
      listing.length,
    );
    /**
     Index of the first row of this batch, for its data attribute.
     */
    const startIndex = fill.nextIndex;
    /**
     Selected row of this pane, defaulting to the first entry. Read for each batch, because the selection can move while
     later rows are still to come.
     */
    const selected = stores.selections
      .get(pane.id,)
      ?? 0;
    listing
      .slice(
      startIndex,
      stop,
      )
      .forEach(function appendEntry(
        entry,
        offset,
      ): void {
        /**
         Listing index of this row.
         */
        const index = startIndex + offset;
        /**
         One listing row.
         */
        const item = document.createElement('li',);
        item.className = 'entry';
        item.dataset
          .index = String(index,);
        item.dataset
          .kind = entry.kind;
        item.textContent = entry.name;
        item.toggleAttribute(
          'data-selected',
          index === selected,
        );
        item.addEventListener(
          'click',
          function openFromPointer(event,): void {
            handlers.onEntryOpen({
              entry,
              forceDuplicate: event.ctrlKey,
              paneId: pane.id,
            },);
          },
        );
        listElement.append(item,);
      },);
    fill.nextIndex = stop;
  }

  appendRowsUpTo(FIRST_PAINT_ENTRY_ROWS,);
  if (fill.nextIndex >= listing.length) {
    listElement.dataset
      .filled = '1';
    listElement.dataset
      .filling = '0';
    return;
  }

  /**
   Builds one more turn's rows and schedules the next turn while entries remain.
   
   @example
   ```ts
   appendLaterRows();
   ```
   */
  function appendLaterRows(): void {
    appendRowsUpTo(fill.nextIndex + LATER_ENTRY_ROWS_PER_TURN,);
    if (fill.nextIndex < listing.length) {
      globalThis.setTimeout(
        appendLaterRows,
        0,
      );
      return;
    }
    listElement.dataset
      .filled = '1';
    listElement.dataset
      .filling = '0';
  }

  globalThis.setTimeout(
    appendLaterRows,
    0,
  );
}

//endregion Filling one pane's list
