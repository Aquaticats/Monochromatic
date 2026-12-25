/**
 Reading and replay of a session file's own request log: `api-request` records
 name how many earlier messages a request keeps and the hashes of the messages
 it adds, and `api-request-blob` records hold one message under its hash.
 
 @module
 */

import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';
import { isRecord, } from '@monochromatic-dev/type-guard-core/ts';

import { compactBoundaryPreservedUuidsOf, } from './conversation-record-reading.ts';
import { silentLogger, } from './diagnostic-logger.ts';
import { parseTranscriptLine, } from './parse-transcript-line.ts';
import { readCompleteTranscriptLines, } from './read-complete-lines.ts';
import type {
  KnownSessionRecord,
  SessionMessage,
} from './record-types.ts';

/**
 Which logged request a caller wants compared.
 */
type RequestSelector =
  | 'early'
    | 'first-after-latest-compaction'
    | 'latest';

/**
 Request selectors accepted on the command line and in the library.
 */
const REQUEST_SELECTORS: readonly RequestSelector[] = [
  'early',
  'first-after-latest-compaction',
  'latest',
];

/**
 Sentinel returned when a file holds no compaction boundary before a line.
 */
const NO_COMPACTION_BOUNDARY: unique symbol = Symbol('Session file holds no compaction boundary before the line',);

/**
 Sentinel returned when no logged request matches a selector.
 */
const NO_COMPARABLE_REQUEST: unique symbol = Symbol('Session file holds no comparable request for the selector',);

/**
 Sentinel returned when no conversation record precedes a request.
 */
const NO_END_RECORD: unique symbol = Symbol('Session file holds no conversation record before the request',);

/**
 One known record with the physical line number it came from.
 */
type LineRecord = Readonly<{
  /**
   One-based physical line number in the session file.
   */
  readonly line: number;
  /**
   Parsed known record on that line.
   */
  readonly record: KnownSessionRecord;
}>;

/**
 One logged request, known by where it was logged. Its messages are read with
 `messagesOfRequest`, since each request holds nearly all of the one before it
 and listing them all takes the square of the session.
 */
type ReplayedRequest = Readonly<{
  /**
   Physical line number of the `api-request` record.
   */
  readonly line: number;
  /**
   Whether every message hash of this request has a usable blob record.
   */
  readonly complete: boolean;
}>;

/**
 Latest compaction boundary in a session file.
 */
type CompactionBoundary = Readonly<{
  /**
   Physical line number of the boundary record.
   */
  readonly line: number;
  /**
   Record identifiers the boundary's preserved-messages list names.
   */
  readonly preservedUuids: readonly string[];
}>;

/**
 Reads the known records of one session file with their physical line numbers.

 Blank and unreadable lines advance the line number without producing records.
 
 @param transcriptPath - session file to read
 
 @param logger - receiver for parse warnings; silent by default
 
 @returns known records in file order with one-based line numbers

 @example
 ```ts
 const records = await readLineRecords({ transcriptPath: '/session.jsonl' });
 ```
 */
async function readLineRecords({
  transcriptPath,
  logger = silentLogger,
}: {
  readonly transcriptPath: string;
  readonly logger?: Logger;
},): Promise<readonly LineRecord[]> {
  /**
   Records collected in file order.
   */
  const records: LineRecord[] = [];
  /**
   Physical line state, one-based.
   */
  const position = { line: 0, };
  for await (const line of readCompleteTranscriptLines({ transcriptPath, },)) {
    position.line += 1;
    if (line.length === 0) continue;
    /**
     Classified entry for this complete line.
     */
    const entry = parseTranscriptLine({
      line,
      logger,
      warnOnUnknownRecordKind: false,
    },);
    if (entry.kind === 'known') {
      records.push({
        line: position.line,
        record: entry.record,
      },);
    }
  }
  return records;
}

/**
 Maps each blob hash to the message its `api-request-blob` record holds.

 @param records - known records in file order

 @returns blob messages by hash; the last record with a hash wins
 */
function blobMessagesByHash({ records, }: {
  readonly records: readonly LineRecord[];
},): ReadonlyMap<string, SessionMessage> {
  /**
   Messages found for blob hashes.
   */
  const messages = new Map<string, SessionMessage>();
  for (const lineRecord of records) {
    /**
     Frame-free record at this line.
     */
    const { record, } = lineRecord;
    if (record.type !== 'api-request-blob') continue;
    if (((typeof record.hash) !== 'string') || (!isRecord(record.message,))) continue;
    messages.set(
      record.hash,
      record.message as SessionMessage,
    );
  }
  return messages;
}

/**
 One request while the log is replayed. `hashes` is the replay's own list,
 which the next request changes, so it is read before the walk goes on.
 */
type RequestInReplay = Readonly<{
  /**
   Physical line number of the `api-request` record.
   */
  readonly line: number;
  /**
   Message hashes the request holds, in request order.
   */
  readonly hashes: readonly string[];
  /**
   How many of them have no blob.
   */
  readonly missingCount: number;
}>;

/**
 Walks the `api-request` records in file order, holding one list of hashes: a
 request cuts it to the first `keep` entries and appends its `tail`, so the
 whole walk is in proportion to what the log records.

 @param records - known records in file order

 @param blobs - blob messages by hash

 @returns each request as the walk reaches it

 @example
 ```ts
 for (const request of replayedHashLists({ records, blobs, },)) log.debug(String(request.hashes.length,),);
 ```
 */
function* replayedHashLists({
  records,
  blobs,
}: {
  readonly records: readonly LineRecord[];
  readonly blobs: ReadonlyMap<string, SessionMessage>;
},): Generator<RequestInReplay> {
  /**
   Hashes of the request the walk stands on.
   */
  const hashes: string[] = [];
  /**
   How many of the first hashes have no blob, for each length of the list.
   */
  const missingThrough: number[] = [];
  for (const lineRecord of records) {
    if (lineRecord.record
      .type
      !== 'api-request') continue;
    /**
     Number of earlier messages kept when the record states a non-negative integer.
     */
    const keep = (((typeof lineRecord.record
      .keep) === 'number')
      && Number.isInteger(lineRecord.record
        .keep,)
      && (lineRecord.record
        .keep
        >= 0))
      ? lineRecord.record
        .keep
      : 0;
    /**
     Entries that stay, which is all of them when more are asked for than there are.
     */
    const kept = Math.min(
      keep,
      hashes.length,
    );
    hashes.length = kept;
    missingThrough.length = kept;
    if (Array.isArray(lineRecord.record
      .tail,)) {
      for (const hash of lineRecord.record
        .tail) {
        // Only string entries name a blob.
        if ((typeof hash) !== 'string') continue;
        missingThrough.push((missingThrough.at(-1,) ?? 0) + (blobs.has(hash,) ? 0 : 1),);
        hashes.push(hash,);
      }
    }
    yield {
      line: lineRecord.line,
      hashes,
      missingCount: missingThrough.at(-1,) ?? 0,
    };
  }
}

/**
 Replays every `api-request` record in file order against the file's blobs.

 A request keeps the first `keep` messages of the previous replayed list and
 appends its `tail` hashes. A request is complete only when every hash in its
 list resolves to a usable blob message.

 @param records - known records in file order

 @returns one replayed request per `api-request` record

 @example
 ```ts
 const requests = replayApiRequests({ records: await readLineRecords({ transcriptPath: '/session.jsonl' }) });
 ```
 */
function replayApiRequests({ records, }: {
  readonly records: readonly LineRecord[];
},): readonly ReplayedRequest[] {
  /**
   Requests in file order.
   */
  const requests: ReplayedRequest[] = [];
  for (const request of replayedHashLists({
    records,
    blobs: blobMessagesByHash({ records, },),
  },)) {
    requests.push({
      line: request.line,
      complete: request.missingCount === 0,
    },);
  }
  return requests;
}

/**
 Messages of the request logged at `line`, for the one request that is compared.

 @param records - known records in file order

 @param line - line of the request's `api-request` record

 @returns messages whose blob exists, in request order; empty when no request stands at the line

 @example
 ```ts
 const messages = messagesOfRequest({ records, line: chosen.line, },);
 ```
 */
function messagesOfRequest({
  records,
  line,
}: {
  readonly records: readonly LineRecord[];
  readonly line: number;
},): readonly SessionMessage[] {
  /**
   Blob messages keyed by hash.
   */
  const blobs = blobMessagesByHash({ records, },);
  for (const request of replayedHashLists({
    records,
    blobs,
  },)) {
    if (request.line !== line) continue;
    return request.hashes
      .flatMap(function messageOfHash(hash,) {
        /**
         Message blob for this hash, or undefined when absent.
         */
        const message = blobs.get(hash,);
        return message === undefined ? [] : [message,];
      },);
  }
  return [];
}

/**
 Finds the latest compaction boundary written before one line.

 @param records - known records in file order

 @param beforeLine - exclusive physical line bound

 @returns latest boundary before the line, or {@link NO_COMPACTION_BOUNDARY}

 @example
 ```ts
 const boundary = latestCompactionBoundaryBefore({ records, beforeLine: 40 });
 ```
 */
function latestCompactionBoundaryBefore({
  records,
  beforeLine,
}: {
  readonly records: readonly LineRecord[];
  readonly beforeLine: number;
},): CompactionBoundary | typeof NO_COMPACTION_BOUNDARY {
  /**
   Latest boundary found before the line.
   */
  const found: { boundary: CompactionBoundary | typeof NO_COMPACTION_BOUNDARY; } = {
    boundary: NO_COMPACTION_BOUNDARY,
  };
  for (const lineRecord of records) {
    if (lineRecord.line >= beforeLine) break;
    if ((lineRecord.record
      .type
      === 'system') && (lineRecord.record
        .subtype
        === 'compact_boundary')) {
      found.boundary = {
        line: lineRecord.line,
        preservedUuids: compactBoundaryPreservedUuidsOf(lineRecord.record,),
      };
    }
  }
  return found.boundary;
}

/**
 Chooses the logged request a selector names.

 `early` is the request just before the first request with a missing blob, or
 the first complete request when every request is complete. `latest` is the
 last complete request. `first-after-latest-compaction` is the first complete
 request after the latest compaction boundary, or the first complete request
 when the file holds no boundary.
 
 @param requests - replayed requests in file order
 
 @param boundary - latest compaction boundary in the file, or {@link NO_COMPACTION_BOUNDARY}
 
 @param selector - which comparable request to choose
 
 @returns chosen comparable request, or {@link NO_COMPARABLE_REQUEST}

 @example
 ```ts
 const chosen = selectComparableRequest({ requests, boundary: NO_COMPACTION_BOUNDARY, selector: 'latest' });
 ```
 */
function selectComparableRequest({
  requests,
  boundary,
  selector,
}: {
  readonly requests: readonly ReplayedRequest[];
  readonly boundary: CompactionBoundary | typeof NO_COMPACTION_BOUNDARY;
  readonly selector: RequestSelector;
},): ReplayedRequest | typeof NO_COMPARABLE_REQUEST {
  if (selector === 'early') {
    /**
     Index of the first request with a missing blob, or -1 when all are complete.
     */
    const firstIncomplete = requests.findIndex(function isIncomplete(request,) {
      return !request.complete;
    },);
    if (firstIncomplete === (-1)) {
      /**
       First complete request in the file.
       */
      const firstComplete = requests.find(function isComplete(request,) {
        return request.complete;
      },);
      return firstComplete ?? NO_COMPARABLE_REQUEST;
    }
    for (let index = firstIncomplete - 1; index >= 0; index -= 1) {
      /**
       Candidate request before the first incomplete one.
       */
      const candidate = requests[index];
      if ((candidate !== undefined) && candidate.complete) return candidate;
    }
    return NO_COMPARABLE_REQUEST;
  }
  if (selector === 'latest') {
    for (let index = requests.length - 1; index >= 0; index -= 1) {
      /**
       Candidate request from the end of the file.
       */
      const candidate = requests[index];
      if ((candidate !== undefined) && candidate.complete) return candidate;
    }
    return NO_COMPARABLE_REQUEST;
  }
  for (const request of requests) {
    if (!request.complete) continue;
    if (boundary === NO_COMPACTION_BOUNDARY) return request;
    if (request.line > boundary.line) return request;
  }
  return NO_COMPARABLE_REQUEST;
}

/**
 Finds the newest conversation record with a uuid written before a request.

 @param records - known records in file order

 @param beforeLine - exclusive physical line bound

 @returns newest conversation record with a string uuid before the line, or {@link NO_END_RECORD}

 @example
 ```ts
 const end = conversationEndRecordBefore({ records, beforeLine: 40 });
 ```
 */
function conversationEndRecordBefore({
  records,
  beforeLine,
}: {
  readonly records: readonly LineRecord[];
  readonly beforeLine: number;
},): LineRecord | typeof NO_END_RECORD {
  for (let index = records.length - 1; index >= 0; index -= 1) {
    /**
     Candidate record scanned backward.
     */
    const candidate = records[index];
    if ((candidate === undefined) || (candidate.line >= beforeLine)) continue;
    if ((candidate.record
      .type
      !== 'user')
      && (candidate.record
        .type
        !== 'assistant')
      && (candidate.record
        .type
        !== 'attachment')) {
      continue;
    }
    if (((typeof candidate.record
      .uuid) === 'string') && (candidate.record
        .uuid
        .length
        > 0)) {
      return candidate;
    }
  }
  return NO_END_RECORD;
}

export type {
  CompactionBoundary,
  LineRecord,
  ReplayedRequest,
  RequestSelector,
};

export {
  NO_COMPACTION_BOUNDARY,
  NO_COMPARABLE_REQUEST,
  NO_END_RECORD,
  REQUEST_SELECTORS,
  conversationEndRecordBefore,
  latestCompactionBoundaryBefore,
  messagesOfRequest,
  readLineRecords,
  replayApiRequests,
  selectComparableRequest,
};
