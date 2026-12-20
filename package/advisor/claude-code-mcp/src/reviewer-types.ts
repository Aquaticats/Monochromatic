/**
 Shared types for one Claude Code reviewer call with ordered model fallback.

 @module
 */

//region Outcomes

/**
 Every distinct end an individual reviewer model attempt can have.

 `answered` carries a usable review,
 `input-too-large` goes back to the caller at once without asking another
 model,
 `plan-limit-reached` records a refusal for the model's plan usage limit with
 a reason that names no reset time,
 and the other failures let the call ask the next model in the ordered list
 unless the whole call was cancelled or ran out of deadline.
 */
export type ReviewerAttemptOutcome =
  | 'answered'
    | 'input-too-large'
    | 'cut-at-output-limit'
    | 'plan-limit-reached'
    | 'empty-answer'
    | 'invalid-json'
    | 'failed-start'
    | 'error-result'
    | 'deadline'
    | 'cancelled';

/**
 Token counts and cost one attempt's JSON result reported.

 Absent fields are not zero: the run's JSON omitted them or reported no
 number there.
 */
export type ReviewerUsage = {
  /**
   Non-cached input tokens the result reported.
   */
  readonly inputTokens?: number;
  /**
   Cache-creation input tokens the result reported.
   */
  readonly cacheCreationInputTokens?: number;
  /**
   Cache-read input tokens the result reported.
   */
  readonly cacheReadInputTokens?: number;
  /**
   Output tokens, thinking included, the result reported.
   */
  readonly outputTokens?: number;
  /**
   Thinking tokens inside the output count, when the result split them out.
   */
  readonly thinkingTokens?: number;
  /**
   Cost in US dollars the result reported, when it did.
   */
  readonly totalCostUsd?: number;
};

/**
 What one model attempt did,
 with the tokens and time it used.

 `model` is the order entry asked for,
 while `reportedModel` is the name the run's `modelUsage` reported for the
 model that answered.
 */
export type ReviewerAttempt = {
  /**
   Model identifier passed to `--model` for this attempt.
   */
  readonly model: string;
  /**
   Classified end of this attempt.
   */
  readonly outcome: ReviewerAttemptOutcome;
  /**
   Plain reason this attempt did not answer,
   absent when the outcome is `answered`.
   */
  readonly reason?: string;
  /**
   Model name the run reported under `modelUsage`,
   present when the JSON named one.
   */
  readonly reportedModel?: string;
  /**
   Context window in tokens the run's `modelUsage` reported for that model,
   present when the JSON named one.
   */
  readonly contextWindow?: number;
  /**
   Wall-clock milliseconds from starting the process to its close.
   */
  readonly durationMs: number;
  /**
   `duration_ms` the JSON result reported, when present.
   */
  readonly reportedDurationMs?: number;
  /**
   `duration_api_ms` the JSON result reported, when present.
   */
  readonly reportedApiDurationMs?: number;
  /**
   `ttft_ms` the JSON result reported, when present.
   */
  readonly reportedTtftMs?: number;
  /**
   Numeric exit code the process closed with, when it closed normally.
   */
  readonly exitCode?: number;
  /**
   Termination signal name, when the process ended by one.
   */
  readonly signal?: string;
  /**
   Token counts and cost the result reported, when present.
   */
  readonly usage?: ReviewerUsage;
};

//endregion Outcomes

//region Call results

/**
 Why an earlier model in the ordered list did not answer.
 */
export type ReviewerFallback = {
  /**
   Model identifier asked for on the failed attempt.
   */
  readonly model: string;
  /**
   Classified failure of that attempt.
   */
  readonly outcome: Exclude<ReviewerAttemptOutcome, 'answered'>;
  /**
   Plain reason that attempt did not answer.
   */
  readonly reason: string;
};

/**
 A model answered the whole call.
 */
export type ReviewerAnswered = {
  /**
   Discriminant for a completed review.
   */
  readonly status: 'answered';
  /**
   Answer text the run printed in its JSON result.
   */
  readonly answer: string;
  /**
   Model name the run reported under `modelUsage`,
   such as `claude-fable-5-2`.
   */
  readonly model: string;
  /**
   Context window in tokens the run's JSON reported for the answering model,
   present when it reported one.
   */
  readonly contextWindow?: number;
  /**
   Order entry whose attempt produced this answer.
   */
  readonly requestedModel: string;
  /**
   Why each earlier model in the ordered list did not answer.
   */
  readonly fallbacks: readonly ReviewerFallback[];
  /**
   Every attempt made in order, the answering one last.
   */
  readonly attempts: readonly ReviewerAttempt[];
};

/**
 The reviewer refused the input as too large.

 The caller cuts the text and sends again;
 asking the next model is not this layer's decision.
 */
export type ReviewerInputTooLarge = {
  /**
   Discriminant for a size refusal returned to the caller.
   */
  readonly status: 'input-too-large';
  /**
   Order entry whose attempt was refused for size.
   */
  readonly model: string;
  /**
   Reason the run's JSON gave for the refusal.
   */
  readonly reason: string;
  /**
   Every attempt made so far, with the size-refusing attempt last.
   */
  readonly attempts: readonly ReviewerAttempt[];
};

/**
 Outcome returned to the caller without throwing.

 A cancelled call,
 an exhausted deadline and a list with no answering model throw an
 {@link AdvisorReviewerError} instead.
 */
export type ReviewerRunResult = ReviewerAnswered | ReviewerInputTooLarge;

//endregion Call results

//region Options and error

/**
 Inputs one reviewer call takes.
 */
export type ReviewerRunOptions = {
  /**
   Text written to the reviewer's standard input.
   */
  readonly text: string;
  /**
   Ordered model identifiers,
   each passed to `--model` in turn until one answers.
   */
  readonly models: readonly string[];
  /**
   Folder the reviewer process starts in.
   */
  readonly cwd: string;
  /**
   Caller cancellation that ends the running reviewer process.
   */
  readonly signal: AbortSignal;
  /**
   Absolute Unix-millisecond deadline shared by every attempt of this call.
   */
  readonly deadlineAtMs: number;
  /**
   Optional effort level passed as `--effort`,
   omitted when absent.
   */
  readonly effort?: string;
  /**
   Executable to start,
   defaulting to `claude`;
   tests inject a stand-in here.
   */
  readonly executable?: string;
  /**
   Base environment to filter and inherit,
   defaulting to `process.env`;
   tests inject a controlled base here.
   */
  readonly environment?: NodeJS.ProcessEnv;
};

/**
 Kind of whole-call failure an {@link AdvisorReviewerError} reports.
 */
export type AdvisorReviewerErrorKind = 'exhausted' | 'deadline' | 'cancelled';

//endregion Options and error
