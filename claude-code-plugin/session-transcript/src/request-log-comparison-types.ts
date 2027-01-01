/**
 Result shapes of the comparison between the conversation layer and a session
 file's own request log: counts, kinds and verdict, with no session text.
 
 @module
 */

import type { RequestSelector, } from './api-request-log-reading.ts';

/**
 Why a comparison found a disagreement, named by kind.
 */
type DisagreementKind =
  | 'tool-call-missing'
    | 'tool-call-extra'
    | 'tool-call-made-by-a-script'
    | 'tool-call-order'
    | 'tool-result-different'
    | 'tool-result-call-missing'
    | 'thinking-mismatch'
    | 'model-text-mismatch'
    | 'context-text-missing'
    | 'extra-text'
    | 'owner-label-mismatch';

/**
 Counts of request tool calls against returned tool calls.
 */
type ToolCallsComparison = Readonly<{
  /**
   Tool call blocks the request sent.
   */
  readonly inRequest: number;
  /**
   Tool calls the layer returned with an identifier.
   */
  readonly inParser: number;
  /**
   Request calls whose identifier the layer did not return.
   */
  readonly inRequestMissingFromParser: number;
  /**
   Returned calls whose identifier the request does not hold.
   */
  readonly inParserNotInRequest: number;
  /**
   Returned calls marked as made by a script, or carrying a `repl_` identifier.
   */
  readonly parserCallsMadeByAScript: number;
  /**
   Whether both identifier lists are equal in identifier and order.
   */
  readonly sameOrder: boolean;
}>;

/**
 Counts of results joined to calls, classified by how the request text relates
 to the returned result and the text returned beside it.
 */
type ToolResultsComparison = Readonly<{
  /**
   Result blocks the request sent.
   */
  readonly inRequest: number;
  /**
   Results whose text equals the request result text.
   */
  readonly equal: number;
  /**
   Results whose request text is not equal but is held in returned text beside
   the result, or inside the returned result payload.
   */
  readonly heldBesideTheResult: number;
  /**
   Breakdown of held results by where the request text was found.
   */
  readonly heldBesideKinds: Readonly<{
    /**
     Request text lines found in attached events or queued notices.
     */
    readonly eventsAndNotices: number;
    /**
     Request text found inside the returned result payload.
     */
    readonly insideResult: number;
  }>;
  /**
   Results whose request text differs and is not held beside the result.
   */
  readonly different: number;
  /**
   Results whose tool call the layer did not return.
   */
  readonly callMissing: number;
  /**
   Call-missing results whose call is not a harness-added `poll_` call.
   */
  readonly unexpectedCallMissing: number;
}>;

/**
 Counts of request thinking against returned thinking.
 */
type ThinkingComparison = Readonly<{
  /**
   Thinking blocks the request sent.
   */
  readonly inRequest: number;
  /**
   Thinking messages the layer returned.
   */
  readonly inParser: number;
  /**
   Request thinking texts matched exactly, with multiplicity.
   */
  readonly exactInParser: number;
}>;

/**
 Counts of assistant model text against returned model text.
 */
type ModelTextComparison = Readonly<{
  /**
   Assistant text blocks the request sent.
   */
  readonly inRequest: number;
  /**
   Model text messages the layer returned.
   */
  readonly inParser: number;
  /**
   Request model texts matched exactly, with multiplicity.
   */
  readonly exactInParser: number;
}>;

/**
 Counts of user- and system-role request texts found in returned texts.
 */
type ContextTextsComparison = Readonly<{
  /**
   Text blocks the request sent in the user and system roles.
   */
  readonly inRequest: number;
  /**
   Request texts found exactly or inside a longer returned text.
   */
  readonly found: number;
  /**
   Request texts found exactly after wrapper stripping.
   */
  readonly equalToAParserText: number;
  /**
   Request texts found inside one longer returned text.
   */
  readonly insideAParserText: number;
  /**
   Request texts formed by joining several returned texts.
   */
  readonly assembled: number;
  /**
   Request texts not found in any returned text.
   */
  readonly missing: number;
  /**
   Missing request texts counted by request role.
   */
  readonly missingByRole: Readonly<{
    /**
     Missing texts sent in the user role.
     */
    readonly user: number;
    /**
     Missing texts sent in the system role.
     */
    readonly system: number;
  }>;
}>;

/**
 Counts of returned texts the request does not hold, by message kind.
 */
type ExtraTextsComparison = Readonly<{
  /**
   Returned non-thinking texts the request does not hold.
   */
  readonly total: number;
  /**
   Counts of those texts by returned message kind.
   */
  readonly byKind: Readonly<Record<string, number>>;
}>;

/**
 Counts of messages named the owner's against records that say a human wrote.
 */
type OwnerComparison = Readonly<{
  /**
   Records in the request's context whose payload says a human wrote them.
   */
  readonly inContext: number;
  /**
   Returned messages whose provenance says the owner or human wrote them.
   */
  readonly named: number;
}>;

/**
 A complete comparison report, either agreement or disagreement.
 */
type ComparisonCountsReport = Readonly<{
  /**
   Verdict of the comparison.
   */
  readonly status: 'agreement' | 'disagreement';
  /**
   Request selector the caller asked for.
   */
  readonly selector: RequestSelector;
  /**
   Physical line number of the compared `api-request` record.
   */
  readonly requestLine: number;
  /**
   Message count of the replayed request.
   */
  readonly requestMessageCount: number;
  /**
   Message count the conversation layer returned.
   */
  readonly parserMessageCount: number;
  /**
   Physical line number of the latest compaction boundary before the request,
   absent when the file holds none before it.
   */
  readonly compactionBoundaryLine?: number;
  /**
   Physical line number of the end record the layer was asked to read up to,
   absent when no conversation record precedes the request.
   */
  readonly endRecordLine?: number;
  /**
   Tool call comparison.
   */
  readonly toolCalls: ToolCallsComparison;
  /**
   Harness-added Poll calls absent from the file's records.
   */
  readonly harnessAdded: Readonly<{
    /**
     Missing request calls whose identifier starts with `poll_`.
     */
    readonly calls: number;
    /**
     Harness-added results whose request text is held in returned event or notice text.
     */
    readonly textHeldByTheParser: number;
  }>;
  /**
   Tool result comparison.
   */
  readonly toolResults: ToolResultsComparison;
  /**
   Thinking comparison.
   */
  readonly thinking: ThinkingComparison;
  /**
   Model text comparison.
   */
  readonly modelText: ModelTextComparison;
  /**
   User- and system-role text comparison.
   */
  readonly texts: ContextTextsComparison;
  /**
   Returned texts the request does not hold.
   */
  readonly extraTexts: ExtraTextsComparison;
  /**
   Owner provenance comparison.
   */
  readonly who: OwnerComparison;
  /**
   Conversation-layer skips counted by reason.
   */
  readonly layerSkips: Readonly<Record<string, number>>;
  /**
   Disagreement kinds found; empty when the verdict is agreement.
   */
  readonly disagreementKinds: readonly DisagreementKind[];
}>;

/**
 A report saying no request of the file could be compared.
 */
type NoComparableRequestReport = Readonly<{
  /**
   Why no comparison ran.
   */
  readonly status: 'no-request-log' | 'no-comparable-request';
  /**
   Request selector the caller asked for.
   */
  readonly selector: RequestSelector;
  /**
   Plain statement of why no request could be compared.
   */
  readonly message: string;
  /**
   Count of `api-request` records in the file.
   */
  readonly apiRequestCount: number;
  /**
   Count of requests whose every message has a blob.
   */
  readonly comparableRequestCount: number;
}>;

/**
 Report of comparing the conversation layer with one logged request.
 */
type RequestLogComparisonReport =
  | ComparisonCountsReport
    | NoComparableRequestReport;

export type {
  ComparisonCountsReport,
  ContextTextsComparison,
  DisagreementKind,
  ExtraTextsComparison,
  ModelTextComparison,
  NoComparableRequestReport,
  OwnerComparison,
  RequestLogComparisonReport,
  ThinkingComparison,
  ToolCallsComparison,
  ToolResultsComparison,
};
