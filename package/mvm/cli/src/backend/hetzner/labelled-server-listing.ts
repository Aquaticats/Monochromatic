/**
 Reading Hetzner's mvm-labelled server records, verifying each record before a
 caller reads a field from it, and keeping the verified rows when a record or a
 later page cannot be read.

 A record missing a field mvm reads, or carrying an invalid identifier where a
 lifecycle decision uses it, is reported through its caller rather than
 dereferenced: one unreadable record never hides the readable machines beside
 it. A record whose labels clearly leave it unowned is skipped, so the project's
 ownership boundary is kept even when a provider answers a row the selector did
 not ask for.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import {
  hcloud,
  PER_PAGE,
} from './api.ts';
import {
  MVM_LABEL_KEY,
  MVM_LABEL_SELECTOR,
  MVM_LABEL_VALUE,
} from './config.ts';
import type { HetznerServer, } from './types.ts';

//region Constants

/**
 Safe description of the unreadable labelled records a listing skipped.

 It names no machine, identifier, provider text or credential, so a round that
 prints only the incomplete listing's summary discloses nothing about another
 round's machines.
 */
export const UNAVAILABLE_LABELLED_SERVER_RECORDS: string = 'every mvm-labelled Hetzner server record';

/**
 Safe description of a later page of the server listing that could not be read.
 */
export const UNAVAILABLE_REST_OF_SERVER_LISTING: string = 'the rest of the mvm-labelled Hetzner server listing';

/**
 Which reader is asking: display only needs a readable row, while any lifecycle
 decision needs the numeric identifier Hetzner addresses a server by.
 */
export type ServerRecordUse = 'display' | 'lifecycle';

//endregion Constants

//region Parsed records

/**
 One read of a labelled server listing: its verified rows and whether anything
 prevented the listing from being complete.
 */
export type LabelledServerListing = {
  /**
   Records verified well enough for this caller, in provider order.
   */
  readonly servers: readonly HetznerServer[];
  /**
   Whether a record or a later page could not be read.
   */
  readonly incomplete: boolean;
  /**
   Safe description of what could not be read, used only when incomplete.
   */
  readonly unavailable: string;
};

/**
 Whether `value` is a plain record.

 @param value - candidate value

 @returns whether `value` is an object and not an array

 @example
 ```ts
 isRecord({ name: 'x' }); // true
 isRecord([]); // false
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  return !Array.isArray(value,);
}

/**
 Sentinel returned by {@link identifierOf} when no identifier could be read.
 */
const NO_IDENTIFIER: unique symbol = Symbol('returned when a server identifier is invalid');

/**
 Sentinel for an absent optional number.
 */
const ABSENT_NUMBER: unique symbol = Symbol('returned when an optional numeric field is absent');

/**
 Sentinel for an optional field carrying a value mvm cannot use.
 */
const MALFORMED_FIELD: unique symbol = Symbol('returned when a server field cannot be read');

/**
 Sentinel for a page carrying no next page.
 */
const NO_NEXT_PAGE: unique symbol = Symbol('returned when an answer names no number for a following page');

/**
 Sentinel for a record carrying no IPv4 assignment.
 */
const NO_IPV4: unique symbol = Symbol('returned when a server record carries no IPv4 assignment');

/**
 Reads the identifier a record carries, checking it only as far as the caller
 uses it.

 Display rows are shown without an identifier, so a non-empty textual identifier
 from a stand-in is accepted for display alone and normalized to zero. Any
 lifecycle decision addresses the server by its numeric identifier, so it
 refuses anything that is not a positive safe integer.

 @param raw - value of the record's `id` field

 @param use - reader asking for the record

 @returns a numeric identifier, or {@link NO_IDENTIFIER} when the field cannot be used

 @example
 ```ts
 identifierOf({ raw: 7, use: 'lifecycle' }); // 7
 identifierOf({ raw: 'seven', use: 'lifecycle' }); // NO_IDENTIFIER
 ```
 */
function identifierOf({
  raw,
  use,
}: {
  readonly raw: unknown;
  readonly use: ServerRecordUse;
},): number | typeof NO_IDENTIFIER {
  if ((typeof raw) === 'number') {
    return (Number.isSafeInteger(raw,) && (raw > 0))
      ? raw
      : NO_IDENTIFIER;
  }
  if ((use === 'display')
    && ((typeof raw) === 'string')
    && (raw !== '')) {
    return 0;
  }
  return NO_IDENTIFIER;
}

/**
 Reads an optional numeric field, accepting absence or null as no value.

 @param raw - field value as parsed

 @returns the finite number, or the absence or malformed sentinel

 @example
 ```ts
 optionalNumber(8); // 8
 optionalNumber(undefined); // ABSENT_NUMBER
 ```
 */
function optionalNumber(raw: unknown,): number | typeof ABSENT_NUMBER | typeof MALFORMED_FIELD {
  if ((raw === undefined) || (raw === null))
    return ABSENT_NUMBER;
  if (((typeof raw) === 'number') && Number.isFinite(raw,))
    return raw;
  return MALFORMED_FIELD;
}

/**
 Reads a record's IPv4 assignment, accepting absence or null as no assignment.

 @param raw - value of the record's `public_net.ipv4` field

 @returns the assignment, or the absence or malformed sentinel

 @example
 ```ts
 ipv4Of({ ip: '203.0.113.7' }); // { ip: '203.0.113.7' }
 ipv4Of(null); // NO_IPV4
 ```
 */
function ipv4Of(raw: unknown,): { readonly ip: string; } | typeof NO_IPV4 | typeof MALFORMED_FIELD {
  if ((raw === undefined) || (raw === null))
    return NO_IPV4;
  if (isRecord(raw,) && ((typeof raw.ip) === 'string'))
    return { ip: raw.ip, };
  return MALFORMED_FIELD;
}

/**
 Reads one record into the server fields mvm uses, or says why it cannot be
 used.

 @param raw - one record from the provider's servers page

 @param use - reader asking for the record

 @returns a verified server, an unowned record to skip, or a malformed record

 @example
 ```ts
 parseLabelledServer({ raw: record, use: 'display' });
 ```
 */
function parseLabelledServer({
  raw,
  use,
}: {
  readonly raw: unknown;
  readonly use: ServerRecordUse;
},): {
  readonly kind: 'valid';
  readonly server: HetznerServer;
} | {
  readonly kind: 'unowned';
} | {
  readonly kind: 'malformed';
} {
  if (!isRecord(raw,))
    return { kind: 'malformed', };
  /**
   Labels the record carries, when it carries an object of them.
   */
  const labelsRaw = raw.labels;
  if (!isRecord(labelsRaw,))
    return { kind: 'malformed', };
  if (labelsRaw[MVM_LABEL_KEY] !== MVM_LABEL_VALUE)
    return { kind: 'unowned', };

  /**
   Identifier the row carries, checked for the reader that will use it.
   */
  const id = identifierOf({
    raw: raw.id,
    use,
  },);
  if (id === NO_IDENTIFIER)
    return { kind: 'malformed', };

  /**
   Provider name and state the listing displays.
   */
  const {
    name,
    status,
  } = raw;
  if (((typeof name) !== 'string') || (name === ''))
    return { kind: 'malformed', };
  if (((typeof status) !== 'string') || (status === ''))
    return { kind: 'malformed', };

  /**
   Public network block, whose IPv4 assignment may be absent or null.
   */
  const publicNetRaw = raw.public_net;
  if (!isRecord(publicNetRaw,))
    return { kind: 'malformed', };
  /**
   IPv4 assignment as the provider sent it, absent when the record carries none.
   */
  const ipv4 = ipv4Of(publicNetRaw.ipv4,);
  if (ipv4 === MALFORMED_FIELD)
    return { kind: 'malformed', };

  /**
   Server type block the listing reads sizes from and a clone reads an
   architecture from.
   */
  const serverTypeRaw = raw.server_type;
  if (!isRecord(serverTypeRaw,))
    return { kind: 'malformed', };
  /**
   Architecture a clone requires, empty when the record names none.
   */
  const architectureRaw = serverTypeRaw.architecture;
  if ((architectureRaw !== undefined) && (architectureRaw !== null)
    && (((typeof architectureRaw) !== 'string') || (architectureRaw === ''))) {
    return { kind: 'malformed', };
  }
  /**
   Virtual CPU count the record names, when present.
   */
  const cores = optionalNumber(serverTypeRaw.cores,);
  /**
   Memory in gibibytes the record names, when present.
   */
  const memory = optionalNumber(serverTypeRaw.memory,);
  if ((cores === MALFORMED_FIELD) || (memory === MALFORMED_FIELD))
    return { kind: 'malformed', };

  /**
   Ownership labels copied into a plain record, keeping only text values.
   */
  const labels: Record<string, string> = {};
  for (const [key, value] of Object.entries(labelsRaw,)) {
    if ((typeof value) === 'string')
      labels[key] = value;
  }
  return {
    kind: 'valid',
    server: {
      id,
      labels,
      name,
      public_net: (ipv4 === NO_IPV4) ? {} : { ipv4, },
      server_type: {
        architecture: ((typeof architectureRaw) === 'string') ? architectureRaw : '',
        ...((cores === ABSENT_NUMBER) ? {} : { cores, }),
        ...((memory === ABSENT_NUMBER) ? {} : { memory, }),
      },
      status,
    },
  };
}

//endregion Parsed records

//region Reading the listing

/**
 One page of servers as the recorder reads it.
 */
type PageRead = {
  readonly kind: 'rows';
  /**
   Rows the page carries, in provider order.
   */
  readonly rows: readonly unknown[];
  /**
   Page number the provider names next, or {@link NO_NEXT_PAGE}.
   */
  readonly nextPage: number | typeof NO_NEXT_PAGE;
} | {
  readonly kind: 'unreadable';
};

/**
 Reads the rows and pagination record out of one answer body.

 @param body - decoded JSON body of one servers page

 @returns the page's rows and next page, or that the page cannot be read

 @example
 ```ts
 pageOfBody({ servers: [], meta: { pagination: { next_page: null } } });
 ```
 */
function pageOfBody(body: unknown,): PageRead {
  if (!isRecord(body,))
    return { kind: 'unreadable', };
  /**
   Servers and pagination metadata the answer carries.
   */
  const {
    meta,
    servers,
  } = body;
  if (!Array.isArray(servers,))
    return { kind: 'unreadable', };
  if (!isRecord(meta,))
    return { kind: 'unreadable', };
  /**
   Pagination record the page answers with.
   */
  const { pagination, } = meta;
  if (!isRecord(pagination,))
    return { kind: 'unreadable', };
  /**
   Page number the provider names next, when it names a later one.
   */
  const { next_page: next, } = pagination;
  return {
    kind: 'rows',
    nextPage: (((typeof next) === 'number')
      && Number.isSafeInteger(next,)
      && (next > 0))
      ? next
      : NO_NEXT_PAGE,
    rows: servers,
  };
}

/**
 Requests one page of the server listing, turning a provider failure into an
 answer the reader can distinguish from a malformed page.

 @param path - label-filtered servers path, with any name filter

 @param page - page number to request

 @returns the decoded body or the thrown failure

 @example
 ```ts
 const answer = await fetchPage({ page: 1, path: '/servers?label_selector=mvm%3Dtrue' });
 ```
 */
async function fetchPage({
  page,
  path,
}: {
  readonly page: number;
  readonly path: string;
},): Promise<{
  readonly kind: 'body';
  readonly body: unknown;
} | {
  readonly kind: 'failed';
  readonly error: unknown;
}> {
  try {
    return {
      body: await hcloud<unknown>({
        method: 'GET',
        path: `${path}${path.includes('?',) ? '&' : '?'}page=${String(page,)}&per_page=${
          String(PER_PAGE,)
        }`,
      },),
      kind: 'body',
    };
  }
  catch (error: unknown) {
    return {
      error,
      kind: 'failed',
    };
  }
}

/**
 Reads every page of the mvm-labelled servers, verifying each record and
 keeping the verified rows when a later record or page cannot be read.

 A failure of the first page leaves no known inventory and is rethrown as the
 provider or request gave it, so a total listing failure keeps its existing
 failure rather than claiming a partial inventory. Once any page has answered,
 a later failure is reported as an incomplete listing with the rows already
 verified.

 @param name - VM name without the mvm- prefix to filter by exactly, or omitted
 for every labelled server

 @param use - reader asking for the records

 @returns verified servers, whether the listing is incomplete, and a safe
 description of what could not be read

 @throws Error from the provider or request when the first page cannot be read

 @example
 ```ts
 const listing = await readLabelledServers({ use: 'display' });
 ```
 */
export function readLabelledServers({
  name,
  use,
}: {
  readonly name?: string;
  readonly use: ServerRecordUse;
},): Promise<LabelledServerListing> {
  /**
   Label-filtered path, adding the exact full-name filter when one is named.
   */
  const labelPath = `/servers?label_selector=${encodeURIComponent(MVM_LABEL_SELECTOR,)}`;
  /**
   Path this reader asks, with the exact full-name filter when one is named.
   */
  const path = (name === undefined)
    ? labelPath
    : `${labelPath}&name=${encodeURIComponent(`${VM_PREFIX}${name}`,)}`;
  return (async function readPages(): Promise<LabelledServerListing> {
    /**
     Verified records read so far, in provider order.
     */
    const servers: HetznerServer[] = [];
    /**
     Pagination and completeness state as pages are read.
     */
    const state = {
      hasNextPage: true,
      incomplete: false,
      page: 1,
      pagesRead: 0,
    };
    while (state.hasNextPage) {
      /**
       This page's body, or the failure its request threw.
       */
      // oxlint-disable-next-line no-await-in-loop -- deliberate sequential pagination
      const answer = await fetchPage({
        page: state.page,
        path,
      },);
      if (answer.kind === 'failed') {
        if (state.pagesRead === 0)
          throw answer.error;
        return {
          incomplete: true,
          servers,
          unavailable: UNAVAILABLE_REST_OF_SERVER_LISTING,
        };
      }
      /**
       Rows and next page read out of this answer.
       */
      const read = pageOfBody(answer.body,);
      if (read.kind === 'unreadable') {
        if (state.pagesRead === 0)
          throw new Error('the Hetzner server listing answered a page mvm cannot read',);
        return {
          incomplete: true,
          servers,
          unavailable: UNAVAILABLE_REST_OF_SERVER_LISTING,
        };
      }
      state.pagesRead += 1;
      for (const raw of read.rows) {
        /**
         This record's reading for the caller asking.
         */
        const parsed = parseLabelledServer({
          raw,
          use,
        },);
        if (parsed.kind === 'valid')
          servers.push(parsed.server,);
        else if (parsed.kind === 'malformed')
          state.incomplete = true;
      }
      if ((read.nextPage !== NO_NEXT_PAGE) && (read.nextPage > state.page)) {
        state.page = read.nextPage;
      }
      else {
        state.hasNextPage = false;
      }
    }
    return {
      incomplete: state.incomplete,
      servers,
      unavailable: UNAVAILABLE_LABELLED_SERVER_RECORDS,
    };
  })();
}

//endregion Reading the listing
