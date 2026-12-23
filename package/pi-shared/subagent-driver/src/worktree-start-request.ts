/**
 The typed inputs of one worktree start: the run's settings, the placement chosen beforehand when a caller already counted the
 pools, the session file the caller found, and the wake count a resumed launch carries.

 Each input has one meaning, so a caller that chose where the run goes never has its choice counted or decided a second time, and a
 wake starts the same sequence with a typed request instead of rebuilding the launcher's words.

 @module
 */

import type { WorktreeLauncherOptions, } from './parse-worktree-launcher-options.ts';

/**
 Where a caller already placed the run, with the lines that placement prints.

 A placement chosen by the pool gate carries the wall clock a slower pool stretched and the task-time-limit exception that lets that
 clock reach the driver, so a run the gate placed is not counted or chosen again.
 */
export type WorktreeStartPlacement = {
  /**
   The provider the run's unit and driver are given.
   */
  readonly provider: string;

  /**
   The model the run's unit and driver are given.
   */
  readonly model: string;

  /**
   How long the run may last, in seconds: the caller's own wall clock, or that clock stretched for a pool that answers more slowly.
   */
  readonly wallSeconds: number;

  /**
   Whether the task time limit's exception was given for this run.
   */
  readonly noEnforceTaskTimeLimit: boolean;

  /**
   The lines this placement prints, which are none when the pool gate already named the pool it chose.
   */
  readonly lines: readonly string[];
};

/**
 The launcher a wake starts again: its own entry, and the words it was given.

 A run started through the pool gate wakes the launcher rather than the gate, and carries the launcher's words with the pool the gate
 wrote into them.
 */
export type WorktreeLauncherProgram = {
  /**
   The launcher's own entry, which a wake starts again.
   */
  readonly entry: string;

  /**
   The launcher's own words, which a wake rewrites to resume this run.
   */
  readonly commandLine: readonly string[];
};

/**
 The settings the start sequence reads when it places the run itself.
 */
export type WorktreeStartOptions = Omit<WorktreeLauncherOptions, 'session'>;

/**
 The settings the start sequence reads when the caller already chose where the run goes: everything but what that placement
 decides.
 */
export type WorktreePlacedStartOptions = Omit<WorktreeStartOptions, 'provider' | 'model' | 'wallSeconds' | 'noEnforceTaskTimeLimit' | 'namedByTheCommandLine'>;

/**
 The settings a wake repeats: this run's settings without its prompt and run folder number, which the wake replaces.
 */
export type WorktreeWakeOptions = Omit<WorktreePlacedStartOptions, 'promptFile' | 'runNumber'>;

/**
 The typed start a wake repeats: the run's settings, the placement it was given, and the shared start sequence that starts it again.
 */
export type WorktreeWakeStart = {
  /**
   The run's settings without its prompt and run number, which the wake supplies its own.
   */
  readonly options: WorktreeWakeOptions;

  /**
   The placement this run took, so the resumed run keeps its provider, model, wall clock and task-time-limit exception.
   */
  readonly placement: WorktreeStartPlacement;

  /**
   The shared start sequence the wake calls with the typed request.
   */
  readonly start: (request: WorktreeStartRequest,) => Promise<WorktreeStartResult>;
};

/**
 What one start in a worktree was asked for: the run's typed settings, the session file it resumes, the placement when one was
 chosen beforehand, and the count of wakes a resumed launch carries.
 */
export type WorktreeStartRequest =
  | {
    /**
     The run's settings, with the provider, model and wall clock this start places itself.
     */
    readonly options: WorktreeStartOptions;

    /**
     The session file the run resumes, found by the caller for the launcher's `--session` or the gate's `--session-of`.
     */
    readonly session?: string;

    /**
     No placement chosen beforehand: this start counts the pools and chooses where the run goes.
     */
    readonly placement?: undefined;

    /**
     How many times this run's name was woken before this launch, when a wake started it.
     */
    readonly wakesSoFar?: number;

    /**
     The launcher a wake starts again, when a caller still carries the program its command line named.
     */
    readonly launcher?: WorktreeLauncherProgram;
  }
    | {
    /**
     The run's settings, without the provider, model, wall clock and exception the chosen placement decides.
     */
      readonly options: WorktreePlacedStartOptions;

    /**
     The session file the run resumes, found by the caller for the launcher's `--session` or the gate's `--session-of`.
     */
      readonly session?: string;

    /**
     The run's placement, already counted and chosen before this start: this start does not place it again.
     */
      readonly placement: WorktreeStartPlacement;

    /**
     How many times this run's name was woken before this launch, when a wake started it.
     */
      readonly wakesSoFar?: number;

    /**
     The launcher a wake starts again, when a caller still carries the program its command line named.
     */
      readonly launcher?: WorktreeLauncherProgram;
    };

/**
 What starting one run in a worktree answered.
 */
export type WorktreeStartResult = {
  /**
   The status the launcher exits with.
   */
  readonly status: number;
};
