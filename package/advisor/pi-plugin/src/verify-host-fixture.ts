/**
 Explicitly guarded faux providers for disposable Pi host verification only. @module
 */
import { once, } from 'node:events';
import { appendFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  fauxAssistantMessage,
  fauxProvider,
  fauxToolCall,
  type AssistantMessage,
  type SimpleStreamOptions,
} from '@earendil-works/pi-ai';
import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';
import type { ForeignHostCapability, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import { AdvisorCompletionError, } from '../dist/final/node/index.mjs';

/**
 Register finite scripted providers only under the dedicated verification environment.
 
 @param pi - disposable host registration capability
 
 @mutates pi - registers only faux providers with no network transport
 
 @throws when invoked outside the explicitly guarded host fixture
 
 @example
 ```ts
 // Loaded only by the verify:host task in a disposable home.
 ```
 */
export default function advisorHostFixture(pi: ForeignHostCapability<ExtensionAPI>,): void {
  //region Environment guard

  /**
   Guard prevents accidental loading into an ordinary user session.
   */
  const enabled = process.env
    .PI_ADVISOR_VERIFY_HOST;
  /**
   Fixture runner creates this private directory before spawning Pi.
   */
  const root = process.env
    .PI_ADVISOR_FIXTURE_ROOT;
  /**
   Fixed scenario chosen by the runner, never by a model prompt.
   */
  const mode = process.env
    .PI_ADVISOR_FIXTURE_MODE;
  if ((enabled !== '1') || (root === undefined)
    || (![
      'serial-credit',
      'explicit-credit',
      'collect',
      'straggler',
      'size-retry',
      'no-text-recovery',
      'slow-provider',
      'slash',
      'slash-error',
    ].includes(mode ?? '',)))
    throw new AdvisorCompletionError('Advisor host fixtures require the dedicated verification environment',);

  //endregion Environment guard

  //region Dispatch trace

  /**
   Primitive validated trace destination retained by provider callbacks.
   */
  const tracePath = join(
    root,
    'dispatch.jsonl',
  );
  /**
   Releases the initial reviewer only after the alternate has actually dispatched.
   */
  const alternateStarted = Promise.withResolvers<void>();

  /**
   Record only synthetic dispatch metadata, never prompts or credentials.

   @param event - fixed fixture event label

   @param facts - reasoning level the request asked at, when it asked at one
   */
  async function trace(
    {
      event,
      facts = {},
    }: {
      readonly event: string;
      readonly facts?: Readonly<{ readonly reasoning?: string }>;
    },
  ): Promise<void> {
    await appendFile(
      tracePath,
      `${JSON.stringify({
        event,
        ...facts,
      },)}\n`,
    );
  }

  //endregion Dispatch trace

  //region Scripted providers

  /**
   Scripted primary agent can issue exactly one Advisor tool call, then finish.
   */
  const main = fauxProvider({
    provider: 'fixture-main',
    api: 'fixture-main-api',
    models: [{
      id: 'main',
      maxTokens: 1_000,
    },],
  },);
  main.setResponses([
    fauxAssistantMessage(fauxToolCall(
      'advisor',
      mode === 'explicit-credit' ? { model: 'fixture-credit/a', } : {},
      { id: 'fixture-advisor-call', },
    ),),
    fauxAssistantMessage('HOST_FIXTURE_COMPLETE',),
  ],);
  /**
   Refusal this fixture's initial reviewer answers a request for its size with.

   pi-ai's own OpenAI-compatible wording (`@earendil-works/pi-ai`
   `dist/utils/overflow.js`), which the pi adapter's size-refusal port reads.
   */
  const SIZE_REFUSAL = '400 "Requested token count exceeds the model\'s maximum context length of 2000 tokens"';
  /**
   Requests the initial reviewer has answered, so the retry is its second one.
   */
  const initialRequests = { count: 0, };
  /**
   Initial reviewer and a sibling whose dispatch must be blocked after exhausted credits.
   */
  const initial = fauxProvider({
    provider: 'fixture-credit',
    api: 'fixture-credit-api',
    models: [
      {
        id: 'a',
        maxTokens: 1_000,
        // Reasoning levels, so an empty answer can be asked again one level
        // down: the ladder below `max` is `high`, and the step below is `medium`.
        reasoning: true,
        cost: {
          input: 10,
          output: 10,
          cacheRead: 0,
          cacheWrite: 0,
        },
      },
      {
        id: 'b',
        maxTokens: 1_000,
        cost: {
          input: 9,
          output: 9,
          cacheRead: 0,
          cacheWrite: 0,
        },
      },
    ],
  },);
  /**
   Supply the initial review, explicit credit failure, or cancellable straggler.
   
   @param options - operation cancellation supplied by Advisor
   
   @returns scripted terminal provider response
   
   @mutates options - cancellation observation retains its signal until abort
   */
  async function answerInitialRequest(options?: ForeignHostCapability<SimpleStreamOptions>,): Promise<AssistantMessage> {
    initialRequests.count += 1;
    await trace({
      event: initialRequests.count === 1 ? 'initial-dispatch' : 'initial-retry-dispatch',
      facts: options?.reasoning === undefined ? {} : { reasoning: options.reasoning, },
    },);
    if (mode === 'no-text-recovery') {
      // A successful answer carrying no visible text, then the review the
      // recovery request asks for one reasoning level lower.
      if (initialRequests.count === 1)
        return fauxAssistantMessage('',);
      return fauxAssistantMessage('INITIAL_REVIEW',);
    }
    if (mode === 'size-retry') {
      if (initialRequests.count === 1) {
        return fauxAssistantMessage(
          '',
          {
            stopReason: 'error',
            errorMessage: SIZE_REFUSAL,
          },
        );
      }
      return fauxAssistantMessage('INITIAL_REVIEW',);
    }
    if ((mode === 'serial-credit') || (mode === 'explicit-credit')
      || (mode === 'slash-error')) {
      return fauxAssistantMessage(
        '',
        {
          stopReason: 'error',
          errorMessage: '402: {"message":"You are out of credits. PRIVATE_PROVIDER_PAYLOAD","type":"billing_error"}',
        },
      );
    }
    if ((mode === 'straggler') || (mode === 'slow-provider')) {
      if (options?.signal === undefined)
        throw new AdvisorCompletionError('fixture expected an operation cancellation signal',);
      if (!options.signal
        .aborted)
        await once(
          options.signal,
          'abort',
        );
      await trace({ event: 'initial-cancelled', },);
      return fauxAssistantMessage(
        '',
        {
          stopReason: 'aborted',
          errorMessage: 'fixture cancellation acknowledged',
        },
      );
    }
    if (mode === 'collect')
      await alternateStarted.promise;
    return fauxAssistantMessage('INITIAL_REVIEW',);
  }

  initial.setResponses([
    /**
     First request: the review, a credit failure, or a cancellable straggler.
     
     @param _context - unused synthetic request
     
     @param options - operation cancellation supplied by Advisor
     
     @returns scripted terminal provider response
     */
    async function initialResponse(
      _context: unknown,
      options?: ForeignHostCapability<SimpleStreamOptions>,
    ): Promise<AssistantMessage> {
      return await answerInitialRequest(options,);
    },
    /**
     Second request: the shorter one a size refusal asks for.
     
     @param _context - unused synthetic request
     
     @param options - operation cancellation supplied by Advisor
     
     @returns scripted terminal provider response
     */
    async function initialRetryResponse(
      _context: unknown,
      options?: ForeignHostCapability<SimpleStreamOptions>,
    ): Promise<AssistantMessage> {
      return await answerInitialRequest(options,);
    },
  ],);
  /**
   Alternate reviewer is independently registered and has a distinct provider identity.
   */
  const alternate = fauxProvider({
    provider: 'fixture-alternate',
    api: 'fixture-alternate-api',
    models: [
      {
        id: 'c',
        maxTokens: 1_000,
        cost: {
          input: 1,
          output: 1,
          cacheRead: 0,
          cacheWrite: 0,
        },
      },
    ],
  },);
  alternate.setResponses([
    /**
     Return a usable review after confirming this provider was dispatched.

     @returns synthetic alternate review
     */
    async function alternateResponse(): Promise<AssistantMessage> {
      await trace({ event: 'alternate-dispatch', },);
      alternateStarted.resolve();
      return fauxAssistantMessage('ALTERNATE_REVIEW',);
    },
  ],);

  //endregion Scripted providers

  //region Provider registration

  pi.registerProvider(main.provider,);
  pi.registerProvider(initial.provider,);
  pi.registerProvider(alternate.provider,);

  //endregion Provider registration
}
