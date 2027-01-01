/**
 The words `package/monorepo-task/core-exec/src/ci-push-checks-*` share: what a check is, what the program reads, and
 what it decides for one check.

 The check chooser program runs inside the push-checks workflow right after checkout, on the runner's own Node and with
 no dependency installed, so every module it loads imports `node:` builtins only. The lint check runs after
 `pants-setup` has installed the workspace dependencies, so the workflow permission parser beside it may import `yaml`.

 @module
 */

//region Modelling an answer that may be nothing

/**
 What a read answers when it may find nothing.

 This repository models absence without a nullish union, so a read that may find nothing says which of the two it is:
 `present` with the value it found, or `present: false` with nothing else. A caller that ignores the field cannot fall
 through to a value that is not there.
 */
export type Absence<T> =
  | {
    readonly present: true;
    /**
     The value the read found.
     */
    readonly value: T;
  }
    | {
      readonly present: false;
    };

/**
 One value a read found, as {@link Absence} spells it.

 @param value - the value the read found

 @returns the found form, carrying the value

 @example
 ```ts
 present('package/logger/core');
 ```
 */
export function present<T>(value: T,): Absence<T> {
  return {
    present: true,
    value,
  };
}

/**
 What a read answers when it found nothing.

 The type is `Absence<never>`, which every `Absence<T>` accepts, so one constant serves every read that found nothing.
 */
export const NOTHING_FOUND: Absence<never> = { present: false, };

//endregion Modelling an answer that may be nothing

//region The words one check is described in

/**
 What the program writes into a check's range when the range is the whole tree rather than a commit.

 A check whose range is the whole tree is told nothing about what changed, so it examines everything it reads. GitHub
 cannot express this as a commit, and an empty value would read as "no base", so the contract names it.
 */
export const WHOLE_TREE_START = 'whole-tree';

/**
 The environment variable that keeps the lint check to the files its range changed, also when the range changes what the
 linter reports on other files.

 The quick checks before `main` set it, because they run on a person's computer. The run GitHub starts for the push to
 `main` does not have it, so the whole tree is still linted once.
 */
export const LINT_CHANGED_FILES_ONLY = 'LINT_CHANGED_FILES_ONLY';

/**
 The operating systems a check runs its job on.

 A push starts `linux` checks; `macos` and `windows` are the jobs the daily run starts when something they read changed
 since the daily run before it (owner, 2026-12-06: "Include other OSes only where relevant."). A check that decides
 package by package makes its own rule, and the Windows crate tests start on a push.
 */
export type CheckPlatform = 'linux' | 'macos' | 'windows';

/**
 Which job of the workflow runs a check.

 A quick check runs in the one job that holds the single checkout; a heavy check runs in a job the workflow starts only
 when the check chooser selects it.
 */
export type CheckTier = 'quick' | 'heavy';

/**
 What a step's record of one check may say, and therefore what the workflow must do with it.

 `on-success` asks the step to write the record only when the check passed; `always` asks it to write the record because
 the check was not needed at this head; `never` asks it to write nothing, because another run owns the answer.
 */
export type RecordInstruction = 'on-success' | 'always' | 'never';

/**
 The event names the workflow starts on, and the only ones the program decides for.

 An unknown name is refused: a decision that has no rule is not made on a guess.
 */
export type WorkflowEventName =
  | 'push'
    | 'pull_request'
    | 'merge_group'
    | 'schedule'
    | 'workflow_dispatch';

/**
 One check: what it is called, which job runs it, what it reads, and the marker its record carries.

 `reads` holds repository-relative path patterns, one path each, matched against the whole path. A star pair crosses
 folders and a single star stops at one, so a pattern naming a package folder and then the star pair reads everything
 under that folder. A pattern ending in a folder separator reads everything under that folder. A package or crate folder
 named in `reads` brings in the folders its manifests declare, so a change to a dependency selects the check too.

 `wholeTree` says the check reads every tracked path, which no pattern can miss. `alwaysRun` says the check chooser
 starts it whatever changed, for the one unit task the check chooser's own decision names.

 `marker` is the handshake a record must carry: it is bumped in the same commit as any change to `reads`, `wholeTree`, or
 what the check's own steps run, and a record written under an older marker never satisfies a newer one.
 */
export type PushCheck = {
  /**
   The name the check chooser writes its outputs under.
   */
  readonly id: string;
  /**
   Plain words for a reason line, because a reader of a run's log is a person.
   */
  readonly title: string;
  /**
   Which job runs the check.
   */
  readonly tier: CheckTier;
  /**
   The operating system the check's job runs on.
   */
  readonly platform: CheckPlatform;
  /**
   The name of the workflow job the check chooser selects, as `jobs.<id>` writes it.
   */
  readonly job: string;
  /**
   The handshake every record of this check must carry.
   */
  readonly marker: string;
  /**
   Repository-relative path patterns of the paths the check reads.
   */
  readonly reads: readonly string[];
  /**
   Whether the check reads every tracked path, which no pattern can miss.
   */
  readonly wholeTree: boolean;
  /**
   Whether the check chooser starts the check on every push, whatever changed.
   */
  readonly alwaysRun: boolean;
  /**
   Whether the check runs only at night, and in a manual run that names it, never for a push or a request. Its record is
   written and read by the daily runs, which run it for what changed since its last pass instead of everything.
   */
  readonly nightly?: boolean;
  /**
   The Pants task the heavy job runs for this check, or no task for a check whose job runs its own steps.
   */
  readonly task?: string;
  /**
   The patterns that replace the shared inputs for this check, for one whose job costs too much to start on every change
   to a workflow, a composite action, the task package or a root file. Absent means the shared inputs.
   */
  readonly sharedInputs?: readonly string[];
};

//endregion The words one check is described in

//region The words the decision is written in

/**
 What a program that the check chooser runs answered.

 The program is named once by the caller, so a refusal can never be retried as though the caller had asked twice. A
 program that cannot be started at all refuses with an error instead of an answer, because that is a different fact from
 a program that ran and said no.
 */
export type ProgramRun = {
  /**
   The exit status the program ended with.
   */
  readonly code: number;
  /**
   Everything the program wrote to its standard output.
   */
  readonly stdout: string;
  /**
   Everything the program wrote to its standard error.
   */
  readonly stderr: string;
};

/**
 One program run: the program, its arguments, and what is written to its standard input.

 `input` is how one `git cat-file --batch` answers a whole tree's worth of files in one process, instead of one process
 for each file.
 */
export type ProgramRequest = {
  /**
   The program's own name, which stands once in front of its arguments.
   */
  readonly program: string;
  /**
   The arguments, which no shell reads.
   */
  readonly args: readonly string[];
  /**
   What is written to the program's standard input, or an empty string for a program that reads none.
   */
  readonly input?: string;
};

/**
 Runs one program and collects its answer.

 Injection is how the tests reach the decision without a network: a stand-in answers instead of `gh`.
 */
export type ProgramRunner = (request: ProgramRequest,) => Promise<ProgramRun>;

/**
 What the record store knows about one check.

 `found` names the commit of the newest run whose head is an ancestor of this head and whose job holds a successful
 record step under the check's current marker. `absent` is the answer of a read that succeeded and found none.
 `unreadable` is the answer of a read that failed and was retried, and it is never the same as `absent`: one means
 "nothing on record", the other means "nobody can tell".
 */
export type RecordState =
  | {
    readonly kind: 'found';
    /**
     The head commit of the run that wrote the record.
     */
    readonly commit: string;
    /**
     The state token a record step carries after its marker, for a check whose record holds per-package state.

     A record step without the token leaves this absent, which is the record of a check that keeps no extra state.
     */
    readonly state?: string;
    /**
     The moment of the run that observed this pass, which lets a later plan deepen the checkout's history far enough
     to carry the commit forward after the run that observed it leaves the run-list window.
     */
    readonly observedAt?: Date;
  }
    | {
      readonly kind: 'absent';
    }
    | {
      readonly kind: 'unreadable';
    /**
     What the read said, for the reason line and the report.
     */
      readonly message: string;
    };

/**
 What one commit is to this head, as a Git read can tell them apart.

 `ancestor` is a commit this head descends from. `elsewhere` is a commit this checkout holds and that this head does not
descend from, which is a push that was replaced or reverted away. `missing` is a commit the fetched history cannot reach,
which a shallow checkout answers for everything older than its boundary: Git's own ancestor check answers such a commit
with the same quiet "no" it answers a commit on another line, so the two are told apart before any read counts.
 */
export type Ancestry = 'ancestor' | 'elsewhere' | 'missing';

/**
 Reads one file's text at one commit, or an empty string when the commit holds no such file.
 */
export type CommitTextReader = (request: {
  readonly commit: string;
  readonly path: string;
},) => Promise<string>;

/**
 Reads many files' texts at one commit in one answer, leaving out the files that commit does not hold.
 */
export type CommitTextsReader = (request: {
  readonly commit: string;
  readonly paths: readonly string[];
},) => Promise<ReadonlyMap<string, string>>;

/**
 What a range between two commits holds.
 */
export type ChangedPaths = {
  /**
   The commit the range starts at, or {@link WHOLE_TREE_START}.
   */
  readonly start: string;
  /**
   The paths that changed in the range.
   */
  readonly paths: ReadonlySet<string>;
};

/**
 The plan's answer for one check: what a workflow step writes into `GITHUB_OUTPUT`.

 `fail` carries the one case where a check must be reported rather than run: a heavy check whose record could not be
 read. The check chooser does not fail the job itself, because a red plan step would skip every job behind it; it names
 the check whose record is unreadable and the last job turns that into the run's status.
 */
export type CheckDecision = {
  /**
   The check this answers for.
   */
  readonly id: string;
  /**
   Whether the workflow must run the check at this head.
   */
  readonly run: boolean;
  /**
   The commit the check's range starts at, or {@link WHOLE_TREE_START}.
   */
  readonly start: string;
  /**
   One line saying why, in words a person reads.
   */
  readonly reason: string;
  /**
   What the check's record step must do at this head.
   */
  readonly record: RecordInstruction;
  /**
   Whether the check must be reported as failed without running, because its record could not be read.
   */
  readonly fail: boolean;
  /**
   The state token the check chooser job's carry record step writes for this check on a push to main, or an empty
   string when it writes none.

   A pass observed at this head carries `passed=<head>`; a check that runs, or one another system defers, carries its
   last observed pass with `passed=<commit>` and `passedAt=<seconds>` so the pass survives any number of later pushes.
   */
  readonly carry?: string;
  /**
   The package list a per-package check lints, as space-separated folders or `*` for every package.

   Only a check that selects packages at the package level carries it.
   */
  readonly packages?: string;
  /**
   The matrix the workflow expands for a check that runs its packages in parallel shards, as JSON text.

   Only a check that shards its work carries it.
   */
  readonly matrix?: string;
  /**
   The selected unit test files of each package for a check that runs only the files that reach a change, as JSON text.

   Only the package tests check carries it, and only when its selection narrowed some package's test files.
   */
  readonly testFiles?: string;
};

//endregion The words the decision is written in
