/**
 Assertions over real Pi host events and persisted disposable session data. @module
 */
import assert from 'node:assert/strict';
import * as v from 'valibot';
import { verifyAdvisorHostProgress, } from './verify-host-progress.ts';

//region Shared schema and bound constants

/**
 Suffix every provider dispatch trace record carries.
 */
const DISPATCH_EVENT_SUFFIX = '-dispatch';
/**
 Wording pi-ai's OpenAI-compatible overflow reading matches, which the fixture's refusal quotes.
 */
const SIZE_REFUSAL_WORDING = 'maximum context length';
/**
 JSON object boundary used before inspecting host output.
 */
const RecordSchema = v.record(
  v.string(),
  v.unknown(),
);
/**
 JSON array of records used for ledger and result collections.
 */
const RecordsSchema = v.array(RecordSchema,);
//endregion Shared schema and bound constants

//region JSONL parsing

/**
 Parse strict JSONL without dropping non-JSON diagnostics or truncating the evidence.
 
 @param text - complete bounded host output or session file
 
 @returns parsed records
 
 @example
 ```ts
 const entries = parseAdvisorHostJsonl(text);
 ```
 */
export function parseAdvisorHostJsonl(text: string,): readonly Record<string, unknown>[] {
  return text.split('\n',)
    .filter(function nonempty(line: string,): boolean {
      return line.trim() !== '';
    },)
    .map(function parse(line: string,): Record<string, unknown> {
      return v.parse(
        RecordSchema,
        JSON.parse(line,),
      );
    },);
}

//endregion JSONL parsing

//region Usage accounting verification

/**
 Validate available accounting against the actual per-request records.
 
 @param value - persisted operation
 
 @returns validated operation record
 */
function verifyUsage(value: unknown,): Record<string, unknown> {
  /**
   Operation object persisted by the extension.
   */
  const operation = v.parse(
    RecordSchema,
    value,
  );
  /**
   Every provider request the operation recorded, one entry per dispatch.
   */
  const requests = v.parse(
    v.array(v.object({
      attemptId: v.number(),
      request: v.number(),
      state: v.string(),
      endedAtMs: v.exactOptional(v.number(),),
      stopReason: v.exactOptional(v.string(),),
      diagnostic: v.exactOptional(v.string(),),
      usage: v.exactOptional(RecordSchema,),
    },),),
    operation.requests,
  );
  /**
   Aggregate counters delivered by the extension.
   */
  const usage = v.parse(
    RecordSchema,
    operation.usage,
  );
  /**
   Sum only requests with available provider counters.
   */
  const total = requests.reduce(
    function sum(
      acc: number,
      attempt: Readonly<Record<string, unknown>>,
    ): number {
      if (attempt.usage === undefined)
        return acc;
      return acc + v.parse(
        v.number(),
        v.parse(
          RecordSchema,
          attempt.usage,
        )
          .totalTokens,
      );
    },
    0,
  );
  assert.equal(
    usage.totalTokens,
    total,
  );
  /**
   Requests that reported provider counters, which a cancelled-before-settlement
   operation may hold none of.
   */
  const reporting = requests.filter(function reported(request: Readonly<Record<string, unknown>>,): boolean {
    return request.usage !== undefined;
  },);
  if (reporting.length > 0)
    assert.ok(
      v.parse(
        v.number(),
        usage.input,
      ) > 0,
      'usage positive control must observe input tokens',
    );
  else
    assert.equal(
      v.parse(
        v.number(),
        usage.input,
      ),
      0,
      'no request reported usage, so the aggregate must invent none',
    );
  for (const request of requests)
    assert.notEqual(
      request.endedAtMs,
      undefined,
    );
  return operation;
}

//endregion Usage accounting verification

//region Host evidence verification

/**
 Verify registered-tool execution, progress privacy, cancellation, and slash-command persistence.
 
 @param mode - finite fixture scenario
 
 @param events - complete JSON-mode event stream
 
 @param entries - persisted session entries
 
 @param trace - provider-owned dispatch and cancellation trace
 
 @example
 ```ts
 verifyAdvisorHostEvidence({ mode, events, entries, trace });
 ```
 */
export function verifyAdvisorHostEvidence({
  mode,
  events,
  entries,
  trace,
}: {
  readonly mode: string;
  readonly events: readonly Readonly<Record<string, unknown>>[];
  readonly entries: readonly Readonly<Record<string, unknown>>[];
  readonly trace: readonly Readonly<Record<string, unknown>>[];
},): void {
  if ((mode === 'slash') || (mode === 'slash-error')) {
    /**
     Slash reviews persist either a custom review or a failed-operation entry.
     */
    const entry = entries.find(function commandEntry(value): boolean {
      return value.customType === (mode === 'slash' ? 'pi-advisor.review' : 'pi-advisor.operation');
    },);
    assert.ok(
      entry,
      'missing persisted slash-command operation',
    );
    /**
     Success stores operation alongside review details; failure stores the operation directly.
     */
    const operation = verifyUsage(mode === 'slash' ? v.parse(
      RecordSchema,
      entry.details,
    )
      .operation : entry.data,);
    assert.equal(
      v.parse(
        RecordsSchema,
        operation.reviews,
      )
        .length,
      mode === 'slash' ? 1 : 0,
    );
    return;
  }
  /**
   Locate actual persisted tool result rather than trusting provider fixture return values.
   */
  const toolEntries = entries.filter(function toolEntry(entry): boolean {
    return (entry.type === 'message') && (v.parse(
      RecordSchema,
      entry.message,
    )
      .role
      === 'toolResult');
  },);
  assert.equal(
    toolEntries.length,
    1,
  );
  /**
   Verified single tool result.
   */
  const [entry,] = toolEntries;
  assert.ok(entry,);
  /**
   Pi's final tool-result record.
   */
  const result = v.parse(
    RecordSchema,
    entry.message,
  );
  assert.equal(
    result.toolName,
    'advisor',
  );
  assert.equal(
    result.isError,
    (mode === 'explicit-credit') || (mode === 'slow-provider'),
  );
  /**
   Operation ledger crosses the real host's success or thrown-error boundary.
   */
  const operation = verifyUsage(v.parse(
    RecordSchema,
    result.details,
  )
    .operation,);
  assert.deepEqual(
    result.usage,
    operation.usage,
  );
  /**
   Actual provider calls, independent of the extension's ledger claims.
   */
  const dispatches = trace.filter(function dispatched(record: Readonly<Record<string, unknown>>,): boolean {
    /**
     Event name this trace record carries, when it carries one.
     */
    const { event, } = record;
    if ((typeof event) !== 'string')
      return false;
    return event.endsWith(DISPATCH_EVENT_SUFFIX,);
  },);
  assert.equal(
    dispatches.length,
    (mode === 'explicit-credit') || (mode === 'slow-provider') ? 1 : 2,
  );
  /**
   One ledger entry per provider request, however many requests one attempt sent.
   */
  assert.equal(
    v.parse(
      v.array(RecordSchema,),
      operation.requests,
    )
      .length,
    dispatches.length,
  );
  assert.equal(
    v.parse(
      RecordsSchema,
      operation.reviews,
    )
      .length,
    (mode === 'explicit-credit') || (mode === 'slow-provider') ? 0 : mode === 'collect' ? 2 : 1,
  );
  if (mode === 'size-retry') {
    /**
     The refused request and the request that replaced it, both on one attempt.
     */
    const [refused, accepted,] = v.parse(
      v.array(v.object({
        attemptId: v.number(),
        stopReason: v.exactOptional(v.string(),),
        diagnostic: v.exactOptional(v.string(),),
      },),),
      operation.requests,
    );
    assert.ok(
      (refused !== undefined) && (accepted !== undefined),
      'size refusal must leave two request entries',
    );
    assert.equal(
      refused.attemptId,
      accepted.attemptId,
    );
    assert.equal(
      refused.stopReason,
      'error',
    );
    assert.ok(
      (refused.diagnostic ?? '').includes(SIZE_REFUSAL_WORDING,),
      'the refused request keeps the provider refusal that shortened the evidence',
    );
    assert.equal(
      accepted.stopReason,
      'stop',
    );
    assert.equal(
      v.parse(
        RecordsSchema,
        operation.attempts,
      )
        .length,
      1,
    );
  }
  if (mode === 'no-text-recovery') {
    /**
     The ledger's own account of both requests, and the level each asked at.
     */
    const requests: readonly Readonly<{
      readonly recovery: string;
      readonly reasoning?: string;
    }>[] = v.parse(
      v.array(v.object({
        recovery: v.string(),
        reasoning: v.exactOptional(v.string(),),
      },),),
      operation.requests,
    );
    /**
     First request the ledger recorded, and the one that replaced it.
     */
    const [empty, recovered,] = requests;
    assert.ok(
      (empty !== undefined) && (recovered !== undefined),
      'an empty answer must leave two request entries',
    );
    assert.equal(
      empty.recovery,
      'initial',
    );
    assert.equal(
      recovered.recovery,
      'no-text-lower-reasoning',
    );
    // The level the pi adapter actually handed each provider request, which is
    // the ladder below `max` and the step below it.
    assert.deepEqual(
      requests.map(function levelOf(request): string { return request.reasoning ?? 'none'; },),
      [
        'high',
        'medium',
      ],
    );
    /**
     Reasoning level the second dispatch reported, independent of the ledger.
     */
    const retry = trace.find(function retried(record): boolean {
      return record.event === 'initial-retry-dispatch';
    },);
    assert.ok(
      retry,
      'the recovery request must reach the provider',
    );
    assert.equal(
      retry.reasoning,
      'medium',
    );
  }
  if ((mode === 'serial-credit') || (mode === 'explicit-credit'))
    assert.deepEqual(
      operation.blockedProviders,
      ['fixture-credit',],
    );
  if (mode === 'straggler') {
    assert.equal(
      operation.end,
      'collection',
    );
    assert.equal(
      operation.usageIncomplete,
      true,
    );
    assert.ok(trace.some(function cancelled(record): boolean {
      return record.event === 'initial-cancelled';
    },),);
  }
  if (mode === 'slow-provider')
    assert.equal(
      operation.end,
      'deadline',
      'a provider that never answers must end at the operation deadline',
    );
  verifyAdvisorHostProgress({
    mode,
    events,
    operation,
    dispatchCount: dispatches.length,
  },);
}

//endregion Host evidence verification
