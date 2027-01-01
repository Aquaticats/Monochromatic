/**
 Which steps of the four package-by-package jobs can change a package's result.

 A step that prepares the machine counts, a step that only reads out, records or uploads does not, and a step the table
 does not name counts until somebody judges it. `ci-push-checks-job-steps.unit.test.ts` fails for a step of one of these
 jobs that the table lacks, so a new step is judged before its branch lands.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

//region Shapes

/**
 One judged step of one workflow job.
 */
export type JobStepJudgement = {
  /**
   The job id in `.github/workflows/push-checks.yml`.
   */
  readonly job: string;
  /**
   The step's name as the workflow writes it.
   */
  readonly step: string;
  /**
   Whether the step runs a program that can change what a package's check says.
   */
  readonly counts: boolean;
};

//endregion Shapes

//region The judged steps

/**
 Every judged step of the closure rule, Oxlint package, package tests and browser tests jobs.
 */
export const JOB_STEP_JUDGEMENTS: readonly JobStepJudgement[] = [
  //region closure-rust
  {
    job: 'closure-rust',
    step: 'Take the stored copy of the repository',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Check out this commit',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Prepare a Namespace machine and the caches it keeps',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Resolve the Ubuntu libraries the selected Rust packages need',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Install the system libraries the selected Rust packages need',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Install the pinned Rust toolchain and the component the closure rule reads',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Install the repository tools the closure check runs',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Prepare the packages that need more than Ubuntu packages',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Name the versions the closure rule\'s tools are built from',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Restore the closure rule\'s tools',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Build the closure rule\'s tools when none are stored',
    counts: true,
  },
  {
    job: 'closure-rust',
    step: 'Save the closure rule\'s tools',
    counts: false,
  },
  {
    job: 'closure-rust',
    step: 'Check the selected Rust packages with the closure rule',
    counts: true,
  },
  {
    job: 'closure-rust',
    // oxlint-disable-next-line eslint/no-template-curly-in-string -- the workflow step's own literal expression text
    step: 'record closure-rust ci-push-checks-closure-rust-v2 ${{ steps.closure-rust.outputs.record-state }}',
    counts: false,
  },
  {
    job: 'closure-rust',
    step: 'End this job red when a check failed',
    counts: false,
  },
  //endregion closure-rust
  //region oxlint-packages
  {
    job: 'oxlint-packages',
    step: 'Take the stored copy of the repository',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Check out this commit',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Prepare a Namespace machine and the caches it keeps',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Set up node, pnpm and the task CLI',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Take the desktop notification library an earlier run compiled',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Install the repository tools the Oxlint check runs',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Prepare the pnpm dependencies and the gitignored local outputs',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Take what the slowest lint rule worked out in earlier runs',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Lint the packages this push selected with Oxlint',
    counts: true,
  },
  {
    job: 'oxlint-packages',
    step: 'Name what the slowest lint rule worked out',
    counts: false,
  },
  {
    job: 'oxlint-packages',
    step: 'Keep what the slowest lint rule worked out for the next runs',
    counts: false,
  },
  {
    job: 'oxlint-packages',
    // oxlint-disable-next-line eslint/no-template-curly-in-string -- the workflow step's own literal expression text
    step: 'record oxlint-packages ci-push-checks-oxlint-packages-v6 ${{ steps.oxlint-packages.outputs.record-state }}',
    counts: false,
  },
  {
    job: 'oxlint-packages',
    step: 'End this job red when a check failed',
    counts: false,
  },
  //endregion oxlint-packages
  //region package-tests
  {
    job: 'package-tests',
    step: 'Take the stored copy of the repository',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Check out this commit',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Prepare a Namespace machine and the caches it keeps',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Set up node, pnpm and the task CLI',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Give the runner what this leg\'s packages need before their tests start',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Install the pinned forbidden-strings scanner for the packages that need it',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Install the repository tools the preparation and the tests run',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Install the locked Rust toolchain for the packages that need it',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Take the desktop notification library an earlier run compiled',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Prepare the pnpm dependencies and the gitignored local outputs',
    counts: true,
  },
  {
    job: 'package-tests',
    step: 'Build, type check and test the packages this push selected',
    counts: true,
  },
  {
    job: 'package-tests',
    // oxlint-disable-next-line eslint/no-template-curly-in-string -- the workflow step's own literal expression text
    step: 'record package-tests ci-push-checks-package-tests-v2 ${{ steps.package-tests.outputs.record-state }}',
    counts: false,
  },
  {
    job: 'package-tests',
    step: 'Keep what a red window test left',
    counts: false,
  },
  {
    job: 'package-tests',
    step: 'End this job red when a check failed',
    counts: false,
  },
  //endregion package-tests
  //region browser-tests
  {
    job: 'browser-tests',
    step: 'Take the stored copy of the repository',
    counts: true,
  },
  {
    job: 'browser-tests',
    step: 'Check out this commit',
    counts: true,
  },
  {
    job: 'browser-tests',
    step: 'Set up node, pnpm and the task CLI',
    counts: true,
  },
  {
    job: 'browser-tests',
    step: 'Install the repository tool the preparation runs',
    counts: true,
  },
  {
    job: 'browser-tests',
    step: 'Prepare the pnpm dependencies and the gitignored local outputs',
    counts: true,
  },
  {
    job: 'browser-tests',
    step: 'Pull the Playwright image',
    counts: true,
  },
  {
    job: 'browser-tests',
    step: 'Build what the selected browser tests load and run them',
    counts: true,
  },
  {
    job: 'browser-tests',
    // oxlint-disable-next-line eslint/no-template-curly-in-string -- the workflow step's own literal expression text
    step: 'record browser-tests ci-push-checks-browser-tests-v1 ${{ steps.browser-tests.outputs.record-state }}',
    counts: false,
  },
  {
    job: 'browser-tests',
    step: 'End this job red when a check failed',
    counts: false,
  },
  //endregion browser-tests
];

//endregion The judged steps
