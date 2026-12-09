/**
 Fixed values of the driver, each with where it comes from.

 @module
 */

import type {
  PiRetryGaveUp,
  RunFailure,
} from './driver-types.ts';

/**
 Set in Pi's environment. A driver that finds it was started by a Pi the driver runs, and refuses, so an agent cannot start
 agents without end.
 */
export const NESTED_RUN_VARIABLE = 'MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING';

/**
 Milliseconds in a second.
 */
export const MILLISECONDS_PER_SECOND = 1_000;

/**
 The idle window both commands use unless told otherwise. Zero adds no wait for a new steering message after Pi settles,
 as decided on 2026-11-18.
 */
export const IDLE_SECONDS_OF_A_RUN = 0;

/**
 Milliseconds between looks at the inbox, the stop file, and whether the run is ready to end.
 */
export const POLL_MILLISECONDS = 300;

/**
 Longest silence Pi may keep while a command waits for its answer. A compaction Pi reports under way is not silence, since Pi is
 working on its own session then, so this bound stops counting until the compaction ends; the deadline a run gives the wait is
 the outer bound.

 This is the bound of an answer Pi owes while it is already at work, such as a message queued into the turn it is in or an
 attempt after a model error. The three answers of a run's start-up wait under {@link START_UP_ANSWER_MILLISECONDS} instead,
 because Pi is loading its session and its extensions then.

 Pi answered the first prompt 5.2 to 5.4 seconds after starting in four real runs on 2026-11-08
 (`doc/agent/drive-pi-as-a-coding-subagent.md`); this leaves room for a loaded host.
 */
export const COMMAND_ANSWER_MILLISECONDS = 30_000;

/**
 Longest silence Pi may keep while the driver starts it up: the state and the commands it is asked for, and the answer to the
 first prompt. Pi is loading its session and its extensions then, and a loaded host stretches that, so the bound for an answer
 Pi owes while it is already at work does not cover these.

 Measured on this machine on 2026-11-12 over the runs in `${HOME}/temp/agent/pi-runs`: of the 1,214 runs that recorded a first
 prompt, the longest answer Pi gave took 76,322 ms (`kimi-review-since-alpha8-all-waits-3`, which ended `idle`), and the
 99th percentile was 1,086 ms. Four runs were still waiting 90 to 91 seconds after Pi started and were cut off as
 `prompt-rejected`, three of them with summary files stamped 2026-11-11T00:50-05:00
 (`kimi-never-stuck-audit-findings-1`, `commands-never-wait-on-or-fail-with-a-silent-service-1`,
 `killed-add-leftover-copy-is-not-another-commands-wait-1`, and `kimi-review-merge-route-round-9-2` a day earlier): each waited
 the old thirty seconds for Pi's state, thirty more for its commands, and were due the prompt's answer at 90 seconds.

 Two minutes sits above both figures. It stays a silence bound, never the run's length: the run's own wall clock is still the
 outer bound of every wait.
 */
export const START_UP_ANSWER_MILLISECONDS = 120_000;

/**
 The variable that gives the three start-up answers a bound of the caller's own, in milliseconds.

 It is the seam a test of a Pi that never answers needs, beside `PI_RUNS_PROCESS_FOLDER` for the process table: the shipped bound is
 two minutes, and no unit test can spend that on each of the three answers. A launcher starts no run with it, so no run of this
 machine is bounded by anything but {@link START_UP_ANSWER_MILLISECONDS}.
 */
export const START_UP_ANSWER_MILLISECONDS_VARIABLE = 'PI_RUNS_START_UP_ANSWER_MILLISECONDS';

/**
 The variable that names the folder every run's scratch lives in, which is `${HOME}/temp/agent` unless it is set.

 Rule `ATH` names that folder, and the short path a program is handed for a run's temporary files is made inside it, so the
 folder's own length is what a program's socket has to live with. A test names a folder of its own, because a link made for a
 test's run would otherwise stand among the links of the runs this machine keeps
 (`short-path-to-the-temporary-folder-of-a-run.ts`). No launcher sets it, so no run of this machine is given anything but the
 folder the rule names.
 */
export const SCRATCH_ROOT_VARIABLE = 'PI_RUNS_SCRATCH_ROOT';

/**
 The bound one of the three answers a run waits for while Pi starts is given: the shipped one, or the one the environment names for a
 test.

 @param environment - the driver's own environment

 @returns the bound, in milliseconds

 @example
 ```ts
 const bound = startUpAnswerMillisecondsOf({ environment: process.env, },);
 ```
 */
export function startUpAnswerMillisecondsOf({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): number {
  /**
   What the environment names, when it names anything.
   */
  const named = environment[START_UP_ANSWER_MILLISECONDS_VARIABLE];
  if (named === undefined) {
    return START_UP_ANSWER_MILLISECONDS;
  }
  /**
   The bound as a number, which a word that is no number does not make.
   */
  const asked = Number(named,);
  // A bound that is not a positive, finite number of milliseconds is no bound, so the shipped one stands rather than a start that
  // could wait forever or not at all.
  return ((Number.isFinite(asked,)) && (asked > 0)) ? asked : START_UP_ANSWER_MILLISECONDS;
}

/**
 How many times the driver starts Pi in one run before it ends the run on a prompt Pi never took.

 Of the 1,936 finished runs in `${HOME}/temp/agent/pi-runs` read on 2026-11-14, 18 ended with Pi exiting before the prompt took the
 run: 13 on an extension that could not load a module, each start ending in 2,096 to 20,491 ms, one on a logger with no space left
 on the device (6,097 ms), and four on Pi's own retry of a model-store lock another process held, each start spending 127,176 to
 247,556 ms. Most of those attempts were a condition that was passing while it was watched, so two more starts ride it out; a
 fourth would add the cost of a whole Pi without covering anything the three did not.
 */
export const START_ATTEMPTS: number = 3;

/**
 Milliseconds the driver waits before it starts Pi again, after a start ended before it took the prompt.

 The pause leaves a condition that passes on its own the time to pass: a Pi the driver has just ended releasing a lock, another
 agent replacing a file Pi reads as it starts. It stays far below what a failing start itself costs (the runs above took seconds,
 and one of them minutes), so two pauses add 20 seconds to such a run rather than spending its wall clock. It is a bound rather
 than a measurement: Pi spends the time a failed start takes, not the driver.
 */
export const START_PAUSE_MILLISECONDS: number = 10_000;

/**
 Longest the driver's whole sequence of starts may take, counted from the first start.

 One start-up answer is allowed {@link START_UP_ANSWER_MILLISECONDS}, so a condition that passes by itself clears inside the time
 one start gets. A start that already spent that bound ended on a condition standing: Pi's own model-store retry spent 127,176 to
 247,556 ms in the runs above and would spend as much again on every start, so such a start is not made again and the summary says
 what stood instead of a reader waiting three of them out.
 */
export const START_SEQUENCE_MILLISECONDS: number = START_UP_ANSWER_MILLISECONDS;

/**
 Longest wait for Pi to leave after its input closes and again after each signal, and for its output to end once it has gone.
 Pi left 19 milliseconds after its input closed in a real run on 2026-11-08 (`doc/agent/drive-pi-as-a-coding-subagent.md`).
 */
export const SHUTDOWN_GRACE_MILLISECONDS = 5_000;

/**
 The stages of ending Pi that each wait for Pi: its input closing, then one signal, then the last signal, then its standard
 error copy. The driver divides the time it has left for ending by this count, so one slow stage cannot spend another's time.
 */
export const SHUTDOWN_STAGES = 4;

/**
 Longest wait for Pi's last two answers while a run is put away: its session statistics, then its abort. Both are a courtesy,
 so they get far less than an ordinary command: a Pi at the end of its wall clock may never answer, and the summary must still
 appear. Pi answered the first prompt 5.2 to 5.4 seconds after starting in four real runs on 2026-11-08
 (`doc/agent/drive-pi-as-a-coding-subagent.md`).
 */
export const TEARDOWN_ANSWER_MILLISECONDS = 5_000;

/**
 Longest the driver spends putting a run away: those two answers, then Pi's stages of leaving, then the feed's last write. The
 wall limit bounds the run itself; this bounds everything after it, so a run whose Pi never answers still ends.
 */
export const TEARDOWN_MILLISECONDS: number = (2 * TEARDOWN_ANSWER_MILLISECONDS)
  + ((SHUTDOWN_STAGES + 1) * SHUTDOWN_GRACE_MILLISECONDS);

/**
 Name of the file that ends a run early.
 */
export const STOP_FILE_NAME = 'stop';

/**
 The failure of a run that has none, so no caller has to carry a nullish member for absence.
 */
export const NO_RUN_FAILURE: RunFailure = Object.freeze({ failed: false, });

/**
 What the driver knows of Pi's own automatic retry before Pi says anything of it, so a caller reads one shape rather than a
 nullish member.
 */
export const NO_PI_RETRY_GAVE_UP: PiRetryGaveUp = Object.freeze({ gaveUp: false, });

/**
 What the summary says when the model reported an error and said nothing about it.
 */
export const MODEL_ERROR_WITHOUT_TEXT = 'the model reported an error and said nothing about it';

/**
 How many attempts the driver makes after a model error another attempt may fix, chosen to match the `retry.maxRetries` default
 Pi's own automatic retry uses (`docs/settings.md` in Pi 1.5.0) rather than guessed here. It bounds only the errors the driver
 owns: a 429, in any form, is Pi's own retry's to answer.
 */
export const MODEL_ERROR_RETRY_CAP = 3;

/**
 How many times one run asks its session to go on after a refusal for size that Pi compacted the transcript after.

 One: the transcript is the whole of what such an ask changes. Pi compacted the session once, and a request built from it reads the
 entries Pi kept; a session that meets the same refusal again has shown that what Pi kept is still more than the member takes, so a
 second request built from the same entries earns the same answer. The runs that ended this way on 2026-11-29 ended on a refusal
 nothing asked them to go on after, so whether a second ask ever earns anything is unmeasured, and it is left out until a run shows
 it.
 */
export const ASKS_TO_GO_ON_AFTER_A_REFUSAL_FOR_SIZE: number = 1;

/**
 How many times one run is sent the line that says its last answer ended in a tool call written as text, so no call was made, and
 asks for the call again as a call.

 One, and a count of its own, for three reasons. The line changes one thing about the next request: the model is told the characters
 it wrote did nothing, which is the whole of what it was missing, so a model that writes its call as text a second time after that
 has shown the line did not change what it writes, and a second line would earn the answer the first one did. The four runs of
 2026-12-08 whose last answers the record page names ended `idle` after 101, 68, 38 and 8 turns, each with its work unfinished and
 one resume by hand to pay for it (`doc/the-answer-that-is-only-a-call-written-as-text-of-2026-12-08.md`); whether a second line
 ever earns anything is unmeasured, and it is left out until a run shows it. And it is not counted against `MODEL_ERROR_RETRY_CAP`: that
 cap is the `--retry-cap` option's default and a run may set it to 0, which would take this line away from a run that asked for no
 model-error attempts, and the retries a run made after earlier errors would spend a line that has nothing to do with them.

 The count is the run's own, not the count of one stretch of it: a run that was sent the line, went on, and later ends the same way
 again ends `empty-answer` at that second end, which no run of 2026-12-08 met.
 */
export const CONTINUATIONS_AFTER_A_CALL_WRITTEN_AS_TEXT: number = 1;

/**
 Seconds before the first attempt after a model error, doubling with each attempt, chosen to match the `retry.baseDelayMs`
 default Pi's own automatic retry uses (`docs/settings.md` in Pi 1.5.0), so the two layers back off alike. It shapes only the
 errors the driver owns, which a 429 is not.
 */
export const MODEL_ERROR_RETRY_BASE_SECONDS = 2;

/**
 Longest wait before one attempt after a model error, chosen to match the `retry.maxAgentDelayMs` default Pi's own automatic
 retry uses (`docs/settings.md` in Pi 1.5.0). It bounds a provider that names an hour of backoff, and it bounds the growth of a
 delay that doubles, so no run waits longer than this for one attempt. It shapes only the errors the driver owns, and a 429 is
 one it leaves to Pi.
 */
export const MODEL_ERROR_RETRY_MAX_DELAY_MILLISECONDS = 60_000;

/**
 Longest text of one kind kept on a feed line, carried over from the driver the recorded runs used. They bound the size of a feed
 line and change nothing about the run.
 */
export const FEED_PREVIEW_CHARACTERS = {
  toolArguments: 700,
  toolResult: 500,
  toolError: 300,
  dialogTitle: 160,
  dialogMessage: 200,
  assistantText: 900,
  eventDetail: 300,
  inboxMessage: 300,
  unreadableLine: 160,
  modelError: 700,
} as const;

/**
 How long a pass waits before it removes a worktree at a run's name that no run folder claims, counted from the pass that first
 saw it.

 The owner answered the direction on 2026-11-15 to 2026-11-18 with "Remove after a bound", and chose the bound on 2026-12-02:
 twenty-four hours, held here as the milliseconds of the wall clock that span them
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "Issue 6425: a worktree no run claims is removed 24 hours after it is first seen";
 the direction is in `doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md`).
 It bounds only a worktree no run folder claims: a run's own worktree is removed by the conditions `README.md` lists for a finished
 run, and a worktree a run folder claims is never this bound's to remove.
 */
export const UNCLAIMED_WORKTREE_BOUND_MILLISECONDS: number = 86_400_000;
