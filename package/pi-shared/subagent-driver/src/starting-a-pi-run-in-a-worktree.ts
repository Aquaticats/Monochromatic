/**
 The sequence that starts one Pi run in a worktree: it places the run on a pool, makes the scratch folder, makes the worktree and
 the run folder, builds the unit command, starts and follows the unit, and finishes the run.

 The command `start-pi-run-in-a-worktree` reads its options and calls {@link startAPiRunInAWorktree}; nothing of the sequence
 lives in the command, so another command that starts a run can call the same function with one run's typed settings.

 @module
 */

import { join, } from 'node:path';
import {
  env,
} from 'node:process';

import { bringTheBuiltFilesOfThePiPluginsUpToDate, } from './bringing-the-built-files-of-the-pi-plugins-up-to-date.ts';
import { refreshLinesOfAStart, } from './saying-what-the-refresh-owed-a-start.ts';
import {
  StartRefusedError,
  startRefusalsIn,
} from './checks-before-a-start.ts';
import { sayWhatTheEndLeavesAfterTheWait, } from './containers-of-a-run-that-ended.ts';
import { workUntilTheUnitIsAsked, } from './work-until-the-unit-is-asked.ts';
import { pathOfARunThatCanStartContainers, } from './podman-for-a-run.ts';
import { worktreeGoneIn, } from './file-system-of-a-run.ts';
import { finishTheRun, } from './finish-a-run.ts';
import { gitRunnerOf, } from './git-command.ts';
import { quietWindowsOf, } from './quiet-windows-of-the-git-wrapper.ts';
import {
  type WorktreeRunPlacementRead,
  worktreeRunPlacementOfAStart,
} from './worktree-run-placement-of-a-start.ts';
import { refuseUnlessTheWrapperAnswersGit, } from './git-wrapper-preflight.ts';
import {
  makeTheRunFolderOfAStart,
  theRunFolderOfTheNumberAStartReads,
} from './make-the-run-folder-of-a-start.ts';
import {
  NO_WORKTREE_BRANCH,
  worktreeFolderOf,
} from './parse-worktree-launcher-options.ts';
import { sessionPathOfAStart, } from './the-session-path-of-a-start.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import { unitRequestOfAStart, } from './unit-request-of-a-start.ts';
import { turnCapOfAStart, } from './turn-cap-of-finished-runs.ts';
import { runUnitOf, } from './unit-command-of-a-run.ts';
import type {
  WorktreeStartRequest,
  WorktreeStartResult,
  WorktreeWakeStart,
} from './worktree-start-request.ts';
import { sayWhatEveryRunGoingNowHoldsOpen, } from './overdue-calls-of-running-runs.ts';
import { makeWorktree, } from './worktree-of-a-run.ts';
import { relinkQueueLineOf, } from './the-line-a-launcher-prints-about-a-relinks-queue-state.ts';
import { makeScratchFolderOfAStart, } from './making-the-scratch-folder-of-a-run.ts';
import {
  followTheUnitToItsEnd,
  waitBetweenLooks,
} from './follow-the-unit-to-its-end.ts';
import { uptimeSecondsIn, } from './own-work-of-a-run.ts';
import { AGENT_SCRATCH_FOLDER_PARTS, } from './scratch-folder-of-a-run.ts';

/**
 How git is asked a question in this start.

 The lines of the one question whose bound is progress, the worktree add, go to this command's standard error as they arrive: an add
 that works past every window the wrapper has printed a line for each step it entered, and a launcher that waited half an hour
 silently would say nothing of what the machine is doing (issue 6563).
 */
const git = gitRunnerOf({
  run: runCommandWithChildProcess,
  onLine: function shown(line: string,) {
    console.error(line,);
  },
},);

/**
 Starts one Pi run in a worktree from its typed settings, and answers the status the command exits with.

 Nothing is made before these pass, in this order: the pool the run takes, the `git` the session would run is this repository's
 policy wrapper, a scratch folder may be named for the run, the prompt file can be read, the base names a commit, and no unit already
 holds the run's name. One line is printed per step, and the driver's own files land in the run folder.

 @param request - the run's typed settings, the session file it resumes, any placement chosen beforehand, and the launcher a wake starts again

 @returns the status the command exits with

 @throws StartRefusedError when a check or a step refuses the start

 @example
 ```ts
 const { status } = await startAPiRunInAWorktree({ options, launcher: { entry: '/pkg/src/start-pi-run-in-a-worktree.ts', commandLine: [], }, },);
 ```
 */
export async function startAPiRunInAWorktree(request: WorktreeStartRequest,): Promise<WorktreeStartResult> {
  /**
   The run's typed settings and the session file it resumes.
   */
  const {
    options,
    session,
  } = request;
  /**
   The folder every run's scratch lives in, which is `${HOME}/temp/agent`: this launcher makes each run's folder there, names it to the
   run in the run's first prompt, and clears it once the run has ended (rule `ATH`; `AGENTS.md` rule `1SF`; issue 6618).

   It is built from the home directory the unit is given rather than from this account's own, so a run started with a home of its own
   reads the same place its unit does, and a home that is not absolute refuses the start before anything is made: the name of a folder
   that is no place would put the run's work wherever Pi happened to start.
   */
  const agentScratchFolder = join(
    env.HOME ?? '',
    ...AGENT_SCRATCH_FOLDER_PARTS,
  );

  // The calls every run going now holds open past the limit the finished runs give are named as early as this start can name them,
  // before its first refusal, so a session that starts one more run is told about a run that has not come back (issue 6795). Naming
  // another run is no part of the start that was asked for: a read that fails is a line of its own and the start goes on.
  await sayWhatEveryRunGoingNowHoldsOpen({
    runsFolder: options.runsFolder,
    runName: options.name,
  },);

  /**
   The folder the process table is read from, which is where a Linux machine keeps it. A test points this at a folder of its own, so
   no test counts the processes of the machine it runs on.
   */
  const processFolder = env.PI_RUNS_PROCESS_FOLDER ?? '/proc';

  /**
   Whether the run works in the checkout itself, which is what a run that only reads does.
   */
  const readOnlyInMain = options.branch === NO_WORKTREE_BRANCH;

  /**
   Where the run goes, or the refusal this start ends with.

   A caller that already counted the pools and chose one hands the placement with the request, so this start does not count or
   choose again; otherwise a run naming a pool that takes no new run is refused before the worktree and the unit, and before the
   questions this command asks the session: a closed pool is no work a start should spend anything on. A command line that names no
   provider takes the first open pool in the owner's order instead, counted the way the pool gate counts so the run holds the slot it
   took; a run no pool has room for is refused naming each pool and why.
   */
  const placedRead: WorktreeRunPlacementRead = (request.placement === undefined)
    ? await worktreeRunPlacementOfAStart({
      options: request.options,
      ...(session === undefined ? {} : { session, }),
      environment: env,
      processFolder,
      run: runCommandWithChildProcess,
    },)
    : { placement: request.placement, };
  if ('refused' in placedRead) {
    /**
     What the refusal says and the status it ends with.
     */
    const {
      message,
      status,
    } = placedRead.refused;
    console.error(`${options.name}: refusing to start: ${message}`,);
    return { status, };
  }
  /**
   The provider, model and wall clock the run takes.
   */
  const placed = placedRead.placement;
  for (const line of placed.lines) {
    console.log(line,);
  }

  /**
   The worktree the run works in.
   */
  const worktree = readOnlyInMain
    ? options.checkoutFolder
    : worktreeFolderOf({
      checkoutFolder: options.checkoutFolder,
      runName: options.name,
    },);

  /**
   The folder this start's number would put its run in, which the checks before the worktree are asked about: the number is no claim,
   and the folder itself is claimed once every check has passed.
   */
  const runFolderOfTheNumberRead = await theRunFolderOfTheNumberAStartReads({
    runsFolder: options.runsFolder,
    runName: options.name,
    ...((options.runNumber === undefined) ? {} : { runNumber: options.runNumber }),
  },);

  /**
   The `PATH` the session's own processes get, which a systemd unit does not inherit from the shell that started this command.
   */
  const sessionPath = await sessionPathOfAStart({
    run: runCommandWithChildProcess,
    checkoutFolder: options.checkoutFolder,
  },);

  // Issue 1768: which git a session's own `PATH` resolves to is the first question of this start, because it decides whether any
  // later question asked through git can be trusted. A session whose git is the system binary never runs the wrapper, so this run
  // is refused before anything is started rather than started without the policies, the guards against discarding work and the
  // automatic push. Asking it first is also what tells a reader the real reason: the base a run starts at is read with git, so
  // when git is the wrong program, "the base main names no commit" would name a symptom and hide the cause. The question is
  // asked in the checkout rather than in the run's worktree, which does not exist yet and must not be made for a start that is
  // refused. The check refuses with an error of this package's own, whose message says everything a reader needs; any other
  // failure is not a refusal and is left as the uncaught error it is.
  try {
    console.log(`git: ${await refuseUnlessTheWrapperAnswersGit({
      run: runCommandWithChildProcess,
      sessionPath,
      workingFolder: options.checkoutFolder,
      waitForAnAnswer: options.waitForTheGitWrapper,
      // The wait says what it is waiting for, on this launcher's own standard error, because a silent wait cannot be told from a
      // hang and this is the one line that says where the seconds went while the start has made nothing yet.
      announce: function sayItToTheOperator(line,) {
        console.error(`${options.name}: ${line}`,);
      },
    },)} answers as the policy wrapper`,);
  }
  catch (error) {
    if (!Error.isError(error,)) {
      throw error;
    }
    console.error(`${options.name}: refusing to start: ${error.message}`,);
    return { status: 1, };
  }

  /**
   What bringing the built files of this repository's plugins up to date answered, which is read before Pi is asked whether it loads
   what the session's settings name.

   Pi loads each plugin from a file a build writes, and a merge changes sources and rebuilds nothing, so a run started after a merge
   loaded code older than `main` until somebody rebuilt it by hand (2026-11-30; `../../doc/troubleshooting/a-merged-change-to-a-pi-plugin-is-not-loaded-because-pi-loads-a-built-file-nothing-rebuilds.md`).
   This is asked before the question about Pi so that the question is asked of the files this start would load.

   Nothing here refuses a start: a build that fails leaves the file that was there, says so in one line, and the run goes ahead on it.
   */
  const plugins = await bringTheBuiltFilesOfThePiPluginsUpToDate({
    mainCheckout: options.checkoutFolder,
    run: runCommandWithChildProcess,
  },);
  /**
   The lines both refreshes of this start owe a reader, printed as each says them and written beside the run once its folder is there.
   */
  const refreshLines = refreshLinesOfAStart({
    report: function sayOnStandardError(line: string,) {
      console.error(`${options.name}: ${line}`,);
    },
  },);
  refreshLines.keep(plugins.lines);

  /**
   Every other reason this start is refused, which is read before anything is made: a start that was refused leaves no worktree, no
   run folder and no unit, and spends no provider slot on a run that could not have worked.
   */
  const {
    refusals,
    warnings,
  } = await startRefusalsIn({
    promptFile: options.promptFile,
    git,
    checkoutFolder: options.checkoutFolder,
    base: options.base,
    run: runCommandWithChildProcess,
    runName: options.name,
    runFolder: runFolderOfTheNumberRead,
    agentScratchFolder,
    sessionPath,
    home: env.HOME ?? '',
    runsFolder: options.runsFolder,
  },);
  if (refusals.length > 0) {
    throw new StartRefusedError(`${options.name} was not started:\n${refusals.join('\n')}`,);
  }
  // A question this start could not get an answer to is no reason to refuse a run, and saying nothing about it would hide that the
  // session's extensions were never checked.
  for (const warning of warnings) {
    console.error(`${options.name}: ${warning}`,);
  }

  // The run's own scratch folder, made here rather than by the run's brief: this command is the process that knows which folder it will
  // clear, and until the making half landed the folder a run wrote in was one a document named rather than one its launcher had made. It
  // is made before the worktree so that a start the folder cannot be made for makes nothing else, and a folder that is already there is
  // the run's own and is left as it is.
  /**
   What this start did with the run's scratch folder, and the line that says so.
   */
  const scratch = await makeScratchFolderOfAStart({
    agentScratchFolder,
    runName: options.name,
  },);
  console.log(`${options.name}: ${scratch.line}`,);

  if (!readOnlyInMain) {
    /**
     The wrapper's two quiet windows, which are the add's bound: the wrapper's own figures, or the one figure its variable names.
     */
    const silenceWindows = quietWindowsOf({ environment: env, },);
    /**
     What this start asks about the worktree it makes, which the queue's line is read from too: both name the same `git` and the same
     worktree, and the answer about a worktree's package state is asked of the worktree the add was given.
     */
    const worktreeRequest = {
      git,
      checkoutFolder: options.checkoutFolder,
      worktree,
      branch: options.branch,
      base: options.base,
      windows: silenceWindows,
    };
    console.log(await makeWorktree(worktreeRequest,),);
    // Nothing is installed here. The wrapper's `git worktree add` copies the checkout's ignored files, `node_modules` among
    // them, and relinks that copy: the commit service does it after the add returns, and the add itself does it where no service
    // answers (`package/git-policy/cli/README.md`, "Package-manager state in a new worktree"). A second install started in that
    // window is what left two worktrees on 2026-11-21 whose copy could never finish, with a warning about each on every `git`
    // command of every session until they were removed (issue 6339), so this launcher leaves the relink to its owner and says
    // where the worktree's `node_modules` comes from instead of reporting a status of its own. The add is run by the `git` on this
    // command's own `PATH`, so all of that rests on that program being the wrapper; `README.md` names what is open about it, and
    // about a checkout that held no `node_modules` and a worktree that was already there.
    console.log('dependencies: the worktree add copies node_modules and relinks it; this launcher installs nothing (issue 6339)',);
    // Which of the queue's four states that relink is in, read once beside the line above: the wrapper hands the relinking over as a
    // record in the repository's work directory, whose own `repository` field names this worktree, and the state folder holding it
    // answers whether the relinking has finished (`package/git-policy/cli/README.md`, "What the hand-over costs you"). This reads
    // and prints; it never waits for the relink and installs nothing, which is the session's determination of 2026-12-07.
    console.log(await relinkQueueLineOf(worktreeRequest,),);
  }

  // The worktree Git made a moment ago can already be gone: a launcher of another start of this name that has just ended removes a
  // finished worktree. The unit's own path properties name the worktree as a folder it writes, and systemd refuses a unit whose
  // folder is not there, so the check comes before the unit is asked for and names the worktree in words instead.
  if (!readOnlyInMain) {
    /**
     The words for a worktree that has gone since this start read it, or nothing while it is there.
     */
    const { gone, } = await worktreeGoneIn({
      worktree,
      runName: options.name,
      runFolder: runFolderOfTheNumberRead,
    },);
    if (gone !== undefined) {
      console.error(`${options.name}: refusing to start: ${gone}`,);
      return { status: 1, };
    }
  }

  /**
   The folder this start claimed, which is where the run writes: a number another start of this name took in the same instant is no
   number this run can use, and the claim below takes the next one instead.
   */
  const { runFolder, } = await makeTheRunFolderOfAStart({
    runsFolder: options.runsFolder,
    runName: options.name,
    ...((options.runNumber === undefined) ? {} : { runNumber: options.runNumber }),
  },);

  // The refresh's lines are kept beside the run as well as printed, so a start whose output is only tailed still leaves them where a
  // reader of the run finds them, even when the run it started never writes a summary.
  await refreshLines.writeTo(runFolder,);

  /**
   The `PATH` every unit of this run gets, with the run's own `podman` first: a unit with any path property runs in a user namespace
   of its own, in which a rootless container cannot start, so the run's `podman` hands each command to a service of the account's
   manager instead.
   */
  const pathOfTheRun = await pathOfARunThatCanStartContainers({
    runFolder,
    packageFolder: import.meta.dirname,
    path: sessionPath,
  },);

  /**
   What the run's unit may and may not write, read once the worktree Git made is there. A refusal here leaves the worktree and this
   run folder, so it is recorded in the run's own folder before it is thrown.
   */
  const fileSystem = await workUntilTheUnitIsAsked({
    runName: options.name,
    checkoutFolder: options.checkoutFolder,
    worktree,
    runFolder,
    branch: options.branch,
    readOnlyInMain,
    git,
  },);

  /**
   How many model turns the run may start: the caller's, or one sized from the finished runs of this kind, which the answer says in one
   line of this start's own.
   */
  const turnCap = await turnCapOfAStart({
    runName: options.name,
    runsFolder: options.runsFolder,
    ...((options.turnCap === undefined) ? {} : { turnCap: options.turnCap }),
    report: console.log,
  },);

  /**
   The unit that runs the driver, with the `PATH`, the node and the driver's own entry point the environment launcher gives this
   package, and the checkout held read-only around the folders this run must write.
   */
  const unit = await runUnitOf(await unitRequestOfAStart({
    runName: options.name,
    cpuPercent: options.cpuPercent,
    memory: options.memory,
    taskCount: options.taskCount,
    wallSeconds: placed.wallSeconds,
    pathOfSession: pathOfTheRun,
    checkoutFolder: options.checkoutFolder,
    runFolder,
    workingFolder: worktree,
    promptFile: options.promptFile,
    scratchFolder: scratch.folder,
    provider: placed.provider,
    model: placed.model,
    idleSeconds: options.idleSeconds,
    turnCap,
    fileSystem,
    noEnforceTaskTimeLimit: placed.noEnforceTaskTimeLimit,
    ...(session === undefined ? {} : { session, }),
  },),);

  // A merge can land between the check above and this line: the check runs before the worktree is made, and making one has taken half an
  // hour on this machine (issue 6563), while the files it brought up to date are the ones Pi loads when the unit starts. So the check is
  // asked again as late as this command can ask it, which costs one commit read, one record read and one hash of each built file when
  // nothing moved, and prints and keeps the same lines when something did.
  /**
   The same question asked again as late as this command can ask it, whose lines join the ones the first check owed.
   */
  const pluginsBeforeTheUnit = await bringTheBuiltFilesOfThePiPluginsUpToDate({
    mainCheckout: options.checkoutFolder,
    run: runCommandWithChildProcess,
  },);
  refreshLines.keep(pluginsBeforeTheUnit.lines);
  await refreshLines.writeTo(runFolder,);

  /**
   The machine's boot clock as it reads now, which is the clock every process's start is on.
   */
  const bootClockBeforeTheUnit = await uptimeSecondsIn({ processFolder, },);

  /**
   What the step after the unit ended answered: how the wait for the unit ended, the status this command ends with, and the line it
   printed about it.
   */
  const followed = await followTheUnitToItsEnd({
    unit,
    runName: options.name,
    wallSeconds: placed.wallSeconds,
    runFolder,
    worktree,
  },);

  // The manager collects a unit once its waiter ends, so nothing of the unit's own record is left to ask; what a run leaves in its
  // folder is its feed from the first moment and its summary last. What became of the worktree and what the run left of its
  // containers are read from that, never from the unit's status and a missing folder alone.
  await sayWhatTheEndLeavesAfterTheWait({
    runName: options.name,
    runFolder,
    worktree,
    branch: options.branch,
    readOnlyInMain,
    unitStatus: followed.status,
    run: runCommandWithChildProcess,
    report: console.log,
    reportProblem: console.error,
  },);

  /**
   The typed start a wake repeats: this run's settings without its prompt or run number, the placement it took, and the shared
   start sequence the wake calls again.
   */
  const wake: WorktreeWakeStart = {
    options: {
      name: options.name,
      branch: options.branch,
      base: options.base,
      cpuPercent: options.cpuPercent,
      memory: options.memory,
      taskCount: options.taskCount,
      ...((options.turnCap === undefined) ? {} : { turnCap: options.turnCap }),
      idleSeconds: options.idleSeconds,
      runsFolder: options.runsFolder,
      checkoutFolder: options.checkoutFolder,
      waitForTheGitWrapper: options.waitForTheGitWrapper,
    },
    placement: {
      provider: placed.provider,
      model: placed.model,
      wallSeconds: placed.wallSeconds,
      noEnforceTaskTimeLimit: placed.noEnforceTaskTimeLimit,
      lines: [],
    },
    start: startAPiRunInAWorktree,
  };

  /**
   What finishing the run answered, which is the status this command exits with.
   */
  const finished = await finishTheRun({
    runName: options.name,
    runFolder,
    runsFolder: options.runsFolder,
    wallSeconds: placed.wallSeconds,
    readOnlyInMain,
    worktree,
    checkoutFolder: options.checkoutFolder,
    base: options.base,
    processFolder,
    wake,
    wakesSoFar: request.wakesSoFar ?? Number(env.PI_RUN_WAKES ?? '0',),
    // The clock this run started on, so the step after its unit ended can tell the work this run started from the work that merely
    // stands where it worked: a process older than this run is no work of its (`own-work-of-a-run.ts`).
    runStartedSecondsAfterBoot: bootClockBeforeTheUnit,
    // The prompt file this launch was given, which for a launch resumed by a wake is the note of the run before it: its own folder is
    // where that wake recorded the processes it was about, so no process is woken about twice.
    promptFile: options.promptFile,
    environment: env,
    unitStatus: followed.status,
    // A run whose unit is still going is no run whose scratch folder may be cleared: this launcher's own wait gave up, and the
    // folder of a run that is still working is the folder a removal would take from under it.
    unitEnded: followed.unitEnded,
    agentScratchFolder,
    git,
    run: runCommandWithChildProcess,
    report: console.log,
    wait: waitBetweenLooks,
    now: Date.now,
  },);
  return { status: finished.status, };
}
