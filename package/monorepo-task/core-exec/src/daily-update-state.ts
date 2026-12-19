/**
 What the daily update's own state is: whether the user timer is enabled and running, whether the service's last run
 failed, when a daily update last moved the toolchain lock, and the period the timer's own settings allow between two
 runs.

 The reads come from the programs that own each answer, and are never typed as numbers or guessed: the timer's state and
 its scheduling come from the account's service manager (`systemctl --user show`), the service's last run comes from the
 same manager, the unit's random delay is converted by systemd itself (`systemd-analyze timespan`), and the lock's last
 move comes from the repository's history, because the lock file holds no timestamp of its own (`chromapm.lock.json`
 names only `schemaVersion` and `generatedFrom`).

 The history read has one limit, stated where it is taken: a daily run that moves nothing commits nothing, so a lock older
 than the period can also mean a run that resolved nothing. On this machine the lock's floating Rust nightly row moves
 every day, and each of the nine days before the timer stopped holds one daily update commit.

 The sentence a session meets is `daily-update-state-notice.ts`; the programs behind it are
 `daily-update-state-reads.ts`, and the answer parsing is `daily-update-state-answers.ts`.

 @module
 */

//region Constants: the unit, the file and the subject the reads name

/**
 Name of the user timer the daily update runs from, shared by the unit source and the installed unit.
 */
export const TIMER_UNIT = 'toolchain-daily-update.timer';

/**
 Name of the service the timer starts, and the one command target that runs an update now.
 */
export const SERVICE_UNIT = 'toolchain-daily-update.service';

/**
 Name of the toolchain lock, relative to the checkout the timer updates.
 */
export const TOOLCHAIN_LOCK_FILE = 'chromapm.lock.json';

/**
 Subject the daily update commits the repository toolchain lock under (`daily-update-plan.ts`); the only record of when
 a daily update moved the lock.
 */
export const TOOLCHAIN_UPDATE_SUBJECT = 'chore(toolchain): daily update of the repository toolchain lock';

/**
 The repository task that writes the units and enables the timer, run from the main checkout.
 */
export const INSTALL_COMMAND = 'pants --no-pantsd export-codegen //:chromapm.timer.install';

/**
 Longest any one read may take. A session start waits for this, and nothing may wait forever.
 */
export const READ_TIMEOUT_MS = 10_000;

/**
 Microseconds in a minute, the unit systemd prints a time span in.
 */
export const MICROSECONDS_PER_MINUTE = 60_000_000;

/**
 Minutes in an hour.
 */
export const MINUTES_PER_HOUR = 60;

/**
 Hours in a day.
 */
export const HOURS_PER_DAY = 24;

/**
 Properties the check asks the timer's manager for, in the order it asks for them. The manager prints its own order, so
 the answers are read by name.
 */
export const TIMER_PROPERTIES = [
  'LoadState',
  'UnitFileState',
  'ActiveState',
  'TimersCalendar',
  'RandomizedDelayUSec',
] as const;

/**
 Properties the check asks the service's manager for, in the order it asks for them: the manager's own state and result
 word for the last run, the main process status and exit time it recorded for it, and the invocation that bounds that
 run's journal.
 */
export const SERVICE_PROPERTIES = [
  'LoadState',
  'ActiveState',
  'Result',
  'ExecMainStatus',
  'ExecMainExitTimestamp',
  'InvocationID',
] as const;

//endregion

//region One program's answer, and the runner that gives it

/**
 One program's answer to one question, the seam every control scripts.
 */
export type ProgramAnswer = {
  /**
   Whether the program exited successfully.
   */
  readonly succeeded: boolean;
  /**
   What it printed on standard output.
   */
  readonly stdout: string;
  /**
   What it printed on standard error.
   */
  readonly stderr: string;
};

/**
 Runs one program and answers with what it printed, never throwing.

 @param input - the program to run

 @returns the program's answer
 */
export type ProgramRunner = (input: {
  /**
   Program name, resolved on `PATH`.
   */
  readonly program: string;
  /**
   Its arguments, one per array entry.
   */
  readonly args: readonly string[];
},) => Promise<ProgramAnswer>;

//endregion

//region What the answers add up to

/**
 Which of the timer's observable states the service manager reported.
 */
export type TimerState = 'enabled' | 'inactive' | 'off' | 'not-installed';

/**
 The service manager's answer about the timer, or why there is none.
 */
export type TimerRead =
  | {
    readonly kind: 'state';
    /**
     The state the two properties below add up to.
     */
    readonly state: TimerState;
    /**
     `ActiveState` as the manager printed it, so a failed timer is not reported as an idle one.
     */
    readonly activeState: string;
    /**
     `UnitFileState` as the manager printed it (`enabled`, `disabled`, `static`, `masked`).
     */
    readonly unitFileState: string;
  }
    | {
      readonly kind: 'unread';
    /**
     What stopped the read, in the words of the program that refused it.
     */
      readonly reason: string;
    };

/**
 The timer's answer with the two properties the period is read from, as the manager printed them.
 */
export type TimerAnswer = {
  /**
   What the answer says about the timer's state.
   */
  readonly read: TimerRead;
  /**
   `TimersCalendar` as the manager printed it, or the empty string.
   */
  readonly calendar: string;
  /**
   `RandomizedDelayUSec` as the manager printed it, or the empty string.
   */
  readonly delayText: string;
};

/**
 The unit's randomized delay, converted to microseconds by systemd, or why it could not be.
 */
export type DelayRead =
  | {
    readonly kind: 'delay';
    /**
     The delay `systemd-analyze timespan` read from the unit's own property.
     */
    readonly microseconds: number;
  }
    | {
      readonly kind: 'unread';
    /**
     What stopped the read.
     */
      readonly reason: string;
    };

/**
 The period the timer's own settings allow between two runs.
 */
export type TimerSchedule =
  | {
    readonly kind: 'period';
    /**
     The calendar period plus the largest random delay the timer may add.
     */
    readonly microseconds: number;
  }
    | {
      readonly kind: 'unread';
    /**
     What stopped the read, naming the setting it came from.
     */
      readonly reason: string;
    };

/**
 Which of the service's observable last-run states the service manager reported.
 */
export type ServiceLastRun =
  | {
    readonly kind: 'failed';
    /**
     `Result` as the manager printed it: its own word for why the last run failed.
     */
    readonly result: string;
    /**
     `ExecMainStatus` as the manager printed it, or the empty string when it printed none.
     */
    readonly status: string;
    /**
     `ExecMainExitTimestamp` as the manager printed it, or the empty string when it recorded none.
     */
    readonly endedAt: string;
    /**
     `InvocationID` as the manager printed it: the one value that bounds that run's journal.
     */
    readonly invocation: string;
  }
    | {
      readonly kind: 'succeeded';
    }
    | {
      readonly kind: 'in-progress';
    }
    | {
      readonly kind: 'never-ran';
    }
    | {
      readonly kind: 'not-installed';
    }
    | {
      readonly kind: 'unread';
    /**
     What stopped the read, in the words of the program that refused it or of the property that was missing.
     */
      readonly reason: string;
    };

/**
 When a daily update last moved the toolchain lock, or why the history gave none.
 */
export type LastUpdate =
  | {
    readonly kind: 'record';
    /**
     Object name of the commit that moved it.
     */
    readonly commit: string;
    /**
     That commit's own time.
     */
    readonly at: Date;
  }
    | {
      readonly kind: 'unread';
    /**
     What stopped the read, in the words of the program that refused it.
     */
      readonly reason: string;
    };

/**
 Everything the sentence is built from, each piece read rather than assumed.
 */
export type DailyUpdateState = {
  /**
   The service manager's answer about the timer.
   */
  readonly timer: TimerRead;
  /**
   The period the timer's own settings allow.
   */
  readonly schedule: TimerSchedule;
  /**
   When a daily update last moved the toolchain lock.
   */
  readonly lastUpdate: LastUpdate;
  /**
   What the service manager says about the service's last run, or why it gave no answer.
   */
  readonly service: ServiceLastRun;
  /**
   The clock the age is measured against.
   */
  readonly now: Date;
};

//endregion
