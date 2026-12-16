/**
 The two arms a member's real refusal for size decides, measured through a real Pi session: the
 refusal is handed to the member that can hold the request, and when none can, Pi compacts and asks
 the turn again.
 @module
 */

import assert from 'node:assert/strict';
import { fileURLToPath, } from 'node:url';
import {
  normalizeContext,
  type AssistantMessage,
  type TranscriptContext,
} from '@earendil-works/pi-ai';
import {
  createAgentSessionFromServices,
  createAgentSessionServices,
  type AgentSession,
  type ModelRuntime,
  SessionManager,
  SettingsManager,
} from '@earendil-works/pi-coding-agent';
import { estimateRequestTokens, } from '../dist/final/node/index.mjs';
import {
  paddingAboveWindow,
  paddingBelowWindow,
} from './member-limits-fixture.ts';
import { SIZE_REFUSAL, } from './size-refusal-fixture.ts';
import { WRITER_TARGETS, } from './member-order-fixture.ts';
import {
  labelOfMember,
  SIZE_ARM_LIMITS,
  SIZE_ARM_REFUSAL_TOKENS,
  registerWriterProvider,
  type MemberBehaviour,
} from './verify-stand-in-members.ts';
import { compactionCount, } from './verify-session-turns.ts';

/**
 Provider id the built pool registers under.
 */
const PROVIDER_ID = 'rate-limit-fallback';

/**
 The pool's head member, as `provider/id`, the only member the head-only arm refuses at.
 */
const HEAD_LABEL: string = labelOfMember(WRITER_TARGETS[0],);

/**
 Pool selection these arms drive, whose router every request passes through.
 */
const WRITER_SELECTION = 'writer';

//region The request sizes these arms send

/**
 Share of the refusal size the recovery arm's second prompt carries.

 The two prompts together outgrow what a member holds, while the second one alone stays well inside
 it, so Pi's compaction can summarize the first prompt away and the retried turn fits. The share is a
 size this arm sends, not a margin any decision uses.
 */
const SECOND_PROMPT_SHARE = 0.52;

/**
 Prompt that outgrows what a size-arm member holds, sized from the member's own contract.
 */
const OVERGROWN_PROMPT: string = paddingAboveWindow(SIZE_ARM_REFUSAL_TOKENS,);

/**
 Share the handoff arm's second prompt adds to the size the head refused.

 The stand-in members bill nothing, so their answers report no usage and the pool estimates a turn
 from the prompt it carries alone. A second prompt this much larger therefore estimates above the size
 the head refused while the whole request stays inside the window the head publishes, which is the band
 the learned bound covers in a real session.
 */
const GROWN_PROMPT_SHARE = 1.2;

/**
 Second prompt of the handoff arm: a request larger than the size the head refused.
 */
const GROWN_PROMPT: string = paddingAboveWindow(SIZE_ARM_REFUSAL_TOKENS * GROWN_PROMPT_SHARE,);

/**
 First prompt of the recovery arm: inside what a member holds, so it is answered.
 */
const INSIDE_PROMPT: string = paddingBelowWindow(SIZE_ARM_REFUSAL_TOKENS,);

/**
 Second prompt of the recovery arm: small enough to survive Pi's compaction whole.
 */
const SECOND_PROMPT: string = paddingBelowWindow(SIZE_ARM_REFUSAL_TOKENS * SECOND_PROMPT_SHARE,);

/**
 Estimated input tokens one prompt carries on its own, by the shipped estimator.

 The session's real transcript also carries Pi's system prompt, so this is a lower bound for the
 controls below rather than the exact request size.

 @param prompt - prompt text a turn sends

 @returns estimated tokens of a one-message transcript holding it

 @example
 ```ts
 promptTokens(INSIDE_PROMPT);
 ```
 */
function promptTokens(prompt: string,): number {
  /**
   Transcript holding only this prompt, the shape the estimator reads.
   */
  const context: TranscriptContext = normalizeContext({
    messages: [{
      role: 'user',
      content: prompt,
      timestamp: 0,
    },],
  },);
  return estimateRequestTokens(context,);
}

//endregion The request sizes these arms send

//region Members

/**
 Refuse the recorded size refusal at the head when the request outgrows what it holds.

 @param label - member the pool resolved, as `provider/id`

 @param requestTokens - what the stand-in host measured this request to carry

 @returns the recorded refusal, or the empty string for the member that answers

 @example
 ```ts
 REFUSE_AT_THE_HEAD_FOR_SIZE({ label: HEAD_LABEL, requestTokens: SIZE_ARM_REFUSAL_TOKENS + 1 }); // SIZE_REFUSAL
 ```
 */
function refuseAtTheHeadForSize({
  label,
  requestTokens,
}: {
  readonly label: string;
  readonly requestTokens: number;
},): string {
  return ((label === HEAD_LABEL) && (requestTokens > SIZE_ARM_REFUSAL_TOKENS))
    ? SIZE_REFUSAL
    : '';
}

/**
 Refuse the recorded size refusal at every member whose room the request outgrows.

 @param requestTokens - what the stand-in host measured this request to carry

 @returns the recorded refusal, or the empty string for a member that can hold the request

 @example
 ```ts
 refuseEverywhereForSize({ label: HEAD_LABEL, requestTokens: SIZE_ARM_REFUSAL_TOKENS + 1 }); // SIZE_REFUSAL
 ```
 */
function refuseEverywhereForSize({ requestTokens }: {
  readonly requestTokens: number;
},): string {
  return requestTokens > SIZE_ARM_REFUSAL_TOKENS
    ? SIZE_REFUSAL
    : '';
}

/**
 The two behaviours, which the fixtures pass by name.
 */
const REFUSE_AT_THE_HEAD_FOR_SIZE: MemberBehaviour = refuseAtTheHeadForSize;

/**
 The every-member behaviour, which the fixtures pass by name.
 */
const REFUSE_EVERYWHERE_FOR_SIZE: MemberBehaviour = refuseEverywhereForSize;

//endregion Members

//region Sessions these arms drive

/**
 One real Pi session holding the writer pool, with this package's built extension loaded.

 @param modelRuntime - registry the extension reads

 @returns the session and the record its branch is read from

 @example
 ```ts
 const { session, sessionManager } = await openWriterSession(modelRuntime);
 ```
 */
async function openWriterSession(modelRuntime: ModelRuntime,): Promise<{
  readonly session: AgentSession;
  readonly sessionManager: SessionManager;
}> {
  /**
   Isolated settings, with Pi's own retry off so only compaction can ask a turn again.
   */
  const settingsManager = SettingsManager.inMemory({
    defaultProvider: PROVIDER_ID,
    defaultModel: WRITER_SELECTION,
    retry: { enabled: false, },
  },);
  /**
   Pi's session services, built before any extension binds.
   */
  const services = await createAgentSessionServices({
    cwd: process.cwd(),
    agentDir: process.cwd(),
    modelRuntime,
    settingsManager,
    resourceLoaderOptions: {
      noExtensions: true,
      noSkills: true,
      noPromptTemplates: true,
      noThemes: true,
      noContextFiles: true,
      disabledBuiltinExtensions: ['mcp',],
      additionalExtensionPaths: [fileURLToPath(new URL(
        '../dist/final/node/index.mjs',
        import.meta.url,
      ),),],
    },
  },);
  /**
   This arm's own session record, so its compaction entries are read apart from other arms'.
   */
  const sessionManager = SessionManager.inMemory(process.cwd(),);
  /**
   Session holding the pool entry the extension registers once it binds.
   */
  const { session, } = await createAgentSessionFromServices({
    services,
    sessionManager,
    noTools: 'all',
  },);
  await session.bindExtensions({
    onError() { throw new Error('Pi reported an extension error',); },
  },);
  /**
   Pool entry this session's catalog carries after the bind.
   */
  const writer = modelRuntime.getModel(
    PROVIDER_ID,
    'writer',
  );
  assert.ok(
    writer,
    'Pi did not discover the built pool extension in the size-refusal arm',
  );
  await session.setModel(writer,);
  return {
    session,
    sessionManager,
  };
}

/**
 Assistant messages a session branch holds, in order.

 @param sessionManager - the session's own manager

 @returns every final assistant message on the branch

 @example
 ```ts
 assistantAnswers(sessionManager).at(-1)?.stopReason;
 ```
 */
function assistantAnswers(sessionManager: SessionManager,): AssistantMessage[] {
  /**
   Assistant records collected in branch order.
   */
  const answers: AssistantMessage[] = [];
  for (const entry of sessionManager.getBranch()) {
    if ((entry.type === 'message') && (entry.message
      .role
      === 'assistant'))
      answers.push(entry.message,);
  }
  return answers;
}

//endregion Sessions these arms drive

//region The arms

/**
 Verify both arms with a member's real refusal for size.

 Arm one: the head refuses a request its published window covers, and the member after it answers the
 same transcript with no compaction and no retry. The same size asked again is not sent to the head,
 because it refused that size, while a smaller request still is.

 Arm two: every member refuses, so nothing can hold the request. Pi must compact the transcript and ask
 the turn again, and the retried turn must be answered.

 @param modelRuntime - registry the extension reads

 @param fetchAttempts - destinations this process asked for, which must stay empty

 @throws AssertionError when a refusal ends a turn another member could answer, or a request no member
 can hold ends the run instead of being compacted and retried

 @example
 ```ts
 await verifySizeRefusalArms({ modelRuntime, fetchAttempts });
 ```
 */
export async function verifySizeRefusalArms({
  modelRuntime,
  fetchAttempts,
}: {
  readonly modelRuntime: ModelRuntime;
  readonly fetchAttempts: readonly string[];
},): Promise<void> {
  /**
   Member labels the handoff arm asked, in order.
   */
  const calls: string[] = [];
  /**
   Member labels that answered in the handoff arm, in order.
   */
  const answered: string[] = [];
  await registerWriterProvider({
    modelRuntime,
    calls,
    answered,
    limits: SIZE_ARM_LIMITS,
    behaviour: REFUSE_AT_THE_HEAD_FOR_SIZE,
  },);
  {
    /**
     The arm's own session and the record its turns are read from.
     */
    const {
      session,
      sessionManager,
    } = await openWriterSession(modelRuntime,);
    /**
     Dispose this arm's session on every exit from it.
     */
    using cleanup: Disposable = {
      [Symbol.dispose](): void { session.dispose(); },
    };
    // Controls on the size this arm sends: it outgrows what the dead-on member holds, its published
    // window still covers it, and it stays below the size at which Pi would compact on its own.
    assert.ok(
      promptTokens(OVERGROWN_PROMPT,) > SIZE_ARM_REFUSAL_TOKENS,
      'the handoff arm must send a request the head refuses for size',
    );
    assert.ok(
      promptTokens(OVERGROWN_PROMPT,) < SIZE_ARM_LIMITS.contextWindow,
      'the handoff arm must send a request inside the window the head publishes',
    );
    await session.prompt(OVERGROWN_PROMPT,);
    /**
     Every assistant answer the arm's one turn produced.
     */
    const answers = assistantAnswers(sessionManager,);
    assert.equal(
      answers.at(-1,)
        ?.stopReason,
      'stop',
      'a refusal for size must not end a turn the next member can answer',
    );
    assert.equal(
      answers.at(-1,)
        ?.model,
      WRITER_TARGETS[1]
        ?.id,
      'the member after the head must answer the request the head refused for size',
    );
    assert.equal(
      compactionCount(sessionManager,),
      0,
      'Pi compacted a turn the pool answered by handing it on',
    );
    assert.deepEqual(
      calls,
      [
        labelOfMember(WRITER_TARGETS[0],),
        labelOfMember(WRITER_TARGETS[1],),
      ],
      'the pool must ask the head and then the member that can hold the request',
    );
    // A larger request in the same session: the head refused a size, so it is not asked for that size
    // or anything above it again.
    assert.ok(
      promptTokens(GROWN_PROMPT,) > promptTokens(OVERGROWN_PROMPT,),
      'the handoff arm must grow its second request beyond the size the head refused',
    );
    assert.ok(
      promptTokens(GROWN_PROMPT,) < SIZE_ARM_LIMITS.contextWindow,
      'the grown request must still fit the window the head publishes, so only the learned size can pass it over',
    );
    await session.prompt(GROWN_PROMPT,);
    assert.deepEqual(
      calls,
      [
        labelOfMember(WRITER_TARGETS[0],),
        labelOfMember(WRITER_TARGETS[1],),
        labelOfMember(WRITER_TARGETS[1],),
      ],
      'the member that refused a size must not be asked for that size or larger again',
    );
    assert.deepEqual(
      answered,
      [
        labelOfMember(WRITER_TARGETS[1],),
        labelOfMember(WRITER_TARGETS[1],),
      ],
      'the member that answered must answer both turns',
    );
  }
  /**
   Member labels the recovery arm asked, in order.
   */
  const recoveryCalls: string[] = [];
  /**
   Member labels that answered in the recovery arm, in order.
   */
  const recoveryAnswered: string[] = [];
  await registerWriterProvider({
    modelRuntime,
    calls: recoveryCalls,
    answered: recoveryAnswered,
    limits: SIZE_ARM_LIMITS,
    behaviour: REFUSE_EVERYWHERE_FOR_SIZE,
  },);
  {
    /**
     The recovery arm's own session and the record its turns are read from.
     */
    const {
      session,
      sessionManager,
    } = await openWriterSession(modelRuntime,);
    /**
     Dispose this arm's session on every exit from it.
     */
    using cleanup: Disposable = {
      [Symbol.dispose](): void { session.dispose(); },
    };
    // Controls on the two prompts: the first is answered by every member, and the two together
    // outgrow what any of them holds while the second one alone does not.
    assert.ok(
      promptTokens(INSIDE_PROMPT,) < SIZE_ARM_REFUSAL_TOKENS,
      'the first prompt of the recovery arm must be one a member can hold',
    );
    assert.ok(
      (promptTokens(INSIDE_PROMPT,) + promptTokens(SECOND_PROMPT,)) > SIZE_ARM_REFUSAL_TOKENS,
      'the two prompts together must outgrow what a member holds',
    );
    assert.ok(
      promptTokens(SECOND_PROMPT,) < SIZE_ARM_REFUSAL_TOKENS,
      'the second prompt alone must fit, so a compacted retry can be answered',
    );
    await session.prompt(INSIDE_PROMPT,);
    assert.equal(
      assistantAnswers(sessionManager,)
        .at(-1,)
        ?.stopReason,
      'stop',
      'the recovery arm must answer its first turn before the request grows',
    );
    await session.prompt(SECOND_PROMPT,);
    assert.equal(
      compactionCount(sessionManager,),
      1,
      'Pi must compact the transcript of a request no member can hold',
    );
    /**
     Last assistant message of the recovered turn.
     */
    const last = assistantAnswers(sessionManager,)
      .at(-1,);
    assert.equal(
      last?.stopReason,
      'stop',
      'Pi must ask the turn again after compacting, and the retried turn must be answered',
    );
    assert.equal(
      last
        ?.model,
      WRITER_TARGETS[0]
        ?.id,
      'the retried turn must reach the pool head again',
    );
    assert.ok(
      recoveryAnswered.length >= 2,
      'the recovery arm must answer the first turn and the retried one',
    );
  }
  assert.deepEqual(
    fetchAttempts,
    [],
    'the size-refusal arms asked a provider endpoint instead of staying on the stand-in origin',
  );
  process.stdout
    .write('PASS size refusals: a member’s own refusal moves the turn on, its size is not asked of it again, and a request no member can hold is compacted and asked again\n',);
}

//endregion The arms
