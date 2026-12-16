/**
 The steps the reload proof runs: the machine an installed release provisioned, the earlier release's unit text the fixture
 writes into it, the fixture's own planted reload, and one commit after another through the release under test, with the
 state of the desktop stand-in read after each of them.

 A release change and a second worktree are what the old template made a change of the text the manager read, and four
 callers at once is what the incident's manager had when one of its reloads ended the session.
 */
import {
  earlierRecordFile,
  earlierRelease,
  earlierServiceText,
  notesFolder,
} from './service-manager-earlier-unit-text.data.ts';
import {
  containerRuntimeDirectory,
  inside,
  type Machine,
  releasePaths,
  run,
  worktreePaths,
} from './service-manager-machine.ts';
import {
  reloads,
  startDesktop,
} from './service-manager-desktop.ts';
import {
  type PlantedReload,
  plantedReload,
} from './service-manager-scenario-planted-reload.ts';
import {
  type ArmSteps,
  callersStep,
  commit,
  commitSteps,
  recordStep,
} from './service-manager-scenario-steps.ts';
import {
  makeWorktrees,
} from './service-manager-worktrees.ts';

/**
 What one arm did, which is what the judgement reads.
 */
export type ArmReport = {
  /**
   The arm's name, which its report leads with.
   */
  readonly name: string;
  /**
   The manager's own record of every reload it ran after the fixture's planted one, during the arm's steps.
   */
  readonly reloads: readonly string[];
  /**
   One line per step, in the order they ran.
   */
  readonly steps: readonly string[];
  /**
   The commits that did not land.
   */
  readonly failures: readonly string[];
  /**
   The steps after which the unrelated desktop service and its target were gone.
   */
  readonly deaths: readonly string[];
  /**
   What the fixture's own planted reload did, which says whether this machine's manager can end a desktop at all.
   */
  readonly planted: PlantedReload;
};

/**
 What an arm keeps while it runs: its machine, its name, and the report it is filling.
 */
type ArmState = ArmSteps & {
  /**
   The arm's name, which its report leads with.
   */
  readonly name: string;
  /**
   How many reloads the machine's manager had run when the release's steps began, which is after the planted one.
   */
  countedFrom: number;
  /**
   The reloads the manager ran after the planted one, read at the end of the steps.
   */
  reloads: readonly string[];
};

/**
 One arm of the proof: what it does before its steps, and the steps themselves.
 */
export type Arm = {
  /**
   Puts the release under test at both of its paths, provisions the machine through the installed release, and writes the
   earlier release's unit text into it.
   */
  readonly prepare: (input: {
    readonly wrapper: string;
    readonly installed: string;
  }) => Promise<void>;
  /**
   Runs the fixture's planted reload and the scenario's steps, and answers what the arm did.
   */
  readonly run: (input: { readonly probeDeadline: string; }) => Promise<ArmReport>;
};

/**
 Holds one arm's machine and the report it is filling.

 @param machine - the machine this arm owns

 @param name - the arm's name

 @returns the arm, whose two calls prepare the machine and run its steps

 @example
 ```ts
 const arm = newArm({ machine, name: 'this worktree' });
 ```
 */
export function newArm({
  machine,
  name,
}: {
  readonly machine: Machine;
  readonly name: string
}): Arm {
  /**
   What this arm keeps while it runs.
   */
  const state: ArmState = {
    machine,
    name,
    steps: [],
    failures: [],
    deaths: [],
    countedFrom: 0,
    reloads: [],
  };
  return Object.freeze({
    prepare(input: {
      readonly wrapper: string;
      readonly installed: string;
    }): Promise<void> {
      return prepareArm({
        state,
        wrapper: input.wrapper,
        installed: input.installed,
      });
    },
    run(input: { readonly probeDeadline: string; }): Promise<ArmReport> {
      return runArm({
        state,
        probeDeadline: input.probeDeadline,
      });
    },
  });
}

/**
 What:
  Puts the release under test at both of its paths, provisions the machine through the installed release, and writes the
  earlier release's unit text into it.

 Why:
  A machine that the installed release provisioned is the migration this change has to survive, and one that also carries
  `0.6.1-alpha.14`'s text is the machine no release under test has met: both stand before the stand-in for a desktop starts,
  and the fixture's own reload then makes the manager read the text the fixture wrote, as a machine that installed that
  release did.

 @param state - the arm's machine and report

 @param wrapper - the executable of the release under test

 @param installed - the executable of the release the account has installed from `main`, which provisions the machine

 @example
 ```ts
 await prepareArm({ state, wrapper: '/tmp/git', installed: '/tmp/installed-git' });
 ```
 */
async function prepareArm({
  state,
  wrapper,
  installed,
}: {
  readonly state: ArmState;
  readonly wrapper: string;
  readonly installed: string;
}): Promise<void> {
  await run({
    args: [
      'podman',
      'cp',
      wrapper,
      `${state.machine
        .container}:${releasePaths.first}/git`,
    ],
  });
  await inside({
    machine: state.machine,
    script: `cp ${releasePaths.first}/git ${releasePaths.second}/git && chmod +x ${releasePaths.first}/git ${releasePaths.second}/git`,
  });
  await makeWorktrees({ machine: state.machine, });
  await run({
    args: [
      'podman',
      'cp',
      installed,
      `${state.machine
        .container}:${releasePaths.seed}/git`,
    ],
  });
  await inside({
    machine: state.machine,
    script: `chmod +x ${releasePaths.seed}/git`,
  });
  /**
   What the seeding commit printed, made through the release the account installed.
   */
  const seeded = await commit({
    machine: state.machine,
    release: releasePaths.seed,
    worktree: worktreePaths.first,
    change: 'seed',
  });
  state.steps
    .push(`the machine was provisioned by the release at ${installed}, which made one commit: ${seeded.output}`);
  /**
   The `ExecStart` line the installation left, which is the installed release's own.
   */
  const installedLeft = await inside({
    machine: state.machine,
    script: `grep --max-count=1 "^ExecStart=" ${containerRuntimeDirectory}/systemd/user/monochromatic-git-policy-cli@.service 2>/dev/null || echo none`,
  });
  state.steps
    .push(`the template the installation left: ${installedLeft}`);
  /**
   The fixture writes the earlier release's service unit text, and the record of what the manager was told that release
   kept beside the notes of the worktrees.
   */
  await inside({
    machine: state.machine,
    script: [
      `cat > ${containerRuntimeDirectory}/systemd/user/monochromatic-git-policy-cli@.service <<'EOF'`,
      earlierServiceText,
      'EOF',
      `mkdir --parents ${containerRuntimeDirectory}/systemd/user/${notesFolder}`,
      `printf '%s\\n' 'the record of the texts ${earlierRelease} left' > ${containerRuntimeDirectory}/systemd/user/${notesFolder}/${earlierRecordFile}`,
    ].join('\n',),
  });
  /**
   The earlier release's `ExecStart` line, read back from the file the fixture wrote.
   */
  const earlierLeft = await inside({
    machine: state.machine,
    script: `grep --max-count=1 "^ExecStart=" ${containerRuntimeDirectory}/systemd/user/monochromatic-git-policy-cli@.service`,
  });
  state.steps
    .push(`the fixture wrote ${earlierRelease}'s service unit text, which the manager reads at the planted reload below, as a machine that installed that release carries it: ${earlierLeft}`);
}

/**
 What:
  Runs the fixture's planted reload and the scenario's steps on one arm's machine and answers what it did.

 Why:
  Every step reads the desktop stand-in, so an arm that ended it says at which step, and one that kept it says so for every
  step. The reloads are counted from after the planted one, so the count says what the release under test asked for and
  never what the fixture did.

 @param state - the arm's machine and report

 @param probeDeadline - how long the desktop stand-in's own start may take

 @returns this arm's report

 @example
 ```ts
 const report = await runArm({ state, probeDeadline: '200ms' });
 ```
 */
async function runArm({
  state,
  probeDeadline,
}: {
  readonly state: ArmState;
  readonly probeDeadline: string
}): Promise<ArmReport> {
  await startDesktop({
    machine: state.machine,
    probeDeadline,
  });
  await recordStep({
    state,
    label: 'the machine the installed release provisioned, with the stand-in up',
  });
  /**
   How many reloads the manager had run before the fixture planted one, which is the machine's own loading of its units.
   */
  const beforeThePlant = (await reloads({ machine: state.machine, })).length;
  /**
   What the fixture's own reload did, which is the control every later count rests on.
   */
  const planted = await plantedReload({
    machine: state.machine,
    steps: state.steps,
    countedFrom: beforeThePlant,
  });
  await startDesktop({
    machine: state.machine,
    probeDeadline,
  });
  await recordStep({
    state,
    label: 'the stand-in the fixture started again',
  });
  state.countedFrom = (await reloads({ machine: state.machine, })).length;
  await commitSteps({
    state,
    steps: [
      {
        label: 'the first commit of release A',
        release: releasePaths.first,
        worktree: worktreePaths.first,
        change: 'a1',
      },
      {
        label: 'an upgrade to release B',
        release: releasePaths.second,
        worktree: worktreePaths.first,
        change: 'b1',
      },
      {
        label: 'a downgrade to release A',
        release: releasePaths.first,
        worktree: worktreePaths.first,
        change: 'a2',
      },
      {
        label: 'release B again',
        release: releasePaths.second,
        worktree: worktreePaths.first,
        change: 'b2',
      },
      {
        label: 'release A in a second worktree',
        release: releasePaths.first,
        worktree: worktreePaths.second,
        change: 'a3',
      },
      {
        label: 'release B in the second worktree',
        release: releasePaths.second,
        worktree: worktreePaths.second,
        change: 'b3',
      },
    ],
    index: 0,
  });
  await callersStep({ state, });
  /**
   Every reload this machine's manager ran, of which this arm's steps are the ones after the plant.
   */
  const asked = await reloads({ machine: state.machine, });
  state.steps
    .push(`the manager was asked to re-read its units ${String(asked.length - state.countedFrom)} time(s) after the fixture's planted reload, ${String(asked.length)} in this machine's whole life`);
  state.reloads = asked.slice(state.countedFrom,);
  return {
    name: state.name,
    reloads: state.reloads,
    steps: state.steps,
    failures: state.failures,
    deaths: state.deaths,
    planted,
  };
}
