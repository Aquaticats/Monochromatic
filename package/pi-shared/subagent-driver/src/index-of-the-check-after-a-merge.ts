/**
 The library surface of the check after a merge to this package's source: the verdict one run folder answers about whether a round
 started, the sentences it refuses with, each naming the file it read and what that file held, and the stand-in Pi the check starts the
 driver against.

 `index.ts` re-exports this file. The command is `check-a-start-after-a-merge-to-the-drivers-source.ts`, and its control test is
 `checking-whether-a-round-started.unit.test.ts`.
 */
/**
 The verdict one run folder answers about whether a round started, which the check after a merge to this package's source reads and its
 control test hands folders of its own.
 */
export {
  type RoundStartVerdict,
  verdictOfARunFolder,
} from './deciding-whether-a-round-started.ts';

/**
 The sentences that verdict refuses with, each naming the file it read and what that file held.
 */
export {
  END_REASONS_OF_A_FAILED_START,
  TURN_START_KIND,
  whatAFeedWithoutATurnHolds,
  whatAFolderWithoutARunHolds,
  whatASummaryOfAFailedStartHolds,
} from './what-a-run-folder-without-a-turn-holds.ts';

/**
 The stand-in Pi one check of a start runs, and the words it takes its behaviour from, which a reader of the check's evidence needs to
 know what the stand-in answers.
 */
export {
  A_TURN_BEHAVIOUR,
  commandListOf,
  GH_LOGIN_BEHAVIOUR,
  GH_LOGIN_FILE_NAME,
  maskingArmedDescriptionOf,
  NOTHING_BEHAVIOUR,
  STAND_IN_PI_BEHAVIOURS,
  STAND_IN_PI_BEHAVIOUR_VARIABLE,
  STAND_IN_REPLY,
  standInSessionFileIn,
  THE_ISSUE_THE_CHECK_ASKS_FOR,
  THE_REPOSITORY_THE_ISSUE_IS_IN,
} from './what-the-stand-in-pi-of-a-check-answers.ts';

/**
 The verdict one run folder answers about the `gh` login its stand-in Pi used, and the sentence it refuses with.
 */
export {
  type GhLoginVerdict,
  ghLoginOfARunFolder,
} from './gh-login-of-a-run.ts';

/**
 The folders and programs one check of a start makes: the throwaway repository, the `PATH` a session's processes get, and the
 stand-in programs the launcher, the gate and the driver find. A test that starts a run of its own through the gate takes them here,
 so no test reaches this machine's service manager or makes a worktree of this repository.

 @internal
 */
export {
  makeAThrowawayRepository,
  sessionPathOfAStart,
  writeProgram,
} from './the-stand-ins-of-a-check-of-a-start.ts';

/**
 The two stand-in programs of that check whose own words a test of a start of its own needs: `launcher`, which answers the `PATH` a
 session's processes get, and `systemd-run`, which runs the unit's command in this process's tree rather than asking this machine's
 manager for a unit.

 @internal
 */
export {
  writeLauncher,
  writeSystemdRun,
} from './the-programs-a-check-of-a-start-writes.ts';
