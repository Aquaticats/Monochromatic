/**
 Which machine the TypeScript package tests and Oxlint package lint checks take: a Namespace machine when a hand-started
 run asks for one and the check chooser itself runs on a Namespace machine, and GitHub's machines otherwise.

 A leg whose packages need something the Namespace machine cannot meet stays on GitHub: an Ubuntu package GitHub's image
 carries, a JDK's `jar`, the Android tools, a browser, a lingering systemd user manager, a control group of the process's
 own, the hardware monitoring sysfs folder, a `/proc` mount in a PID namespace of its own, Podman in a privileged
 container, a container image pull, Git LFS files, and the released string scanner, whose install step holds the
 repository token.

 Imports only sibling modules that import `node:` builtins, because the check chooser runs with the runner's own Node.

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import type { PackageRunnerNeed, } from './ci-push-checks-package-tests-runner-needs.ts';
import { NAMESPACE_RUNNER_PREFIX, } from './namespace-machine-setup-inputs.ts';

//region The machines field of a hand-started run

/**
 The machine word `github`, which takes GitHub's machines.
 */
export const MACHINES_INPUT_GITHUB = 'github';

/**
 The machine word `namespace`, which asks for Namespace machines.
 */
export const MACHINES_INPUT_NAMESPACE = 'namespace';

/**
 The machine choice a `machines` field value names.
 */
export type MachinesInput = typeof MACHINES_INPUT_GITHUB | typeof MACHINES_INPUT_NAMESPACE;

/**
 The machine choice one `machines` field value names.

 An empty value, which every event other than a hand-started run has, and `github` take GitHub's machines; `namespace`
 asks for Namespace machines when this run may use them. Any other word stops the plan.

 @param text - the field's value

 @returns the machine choice

 @throws {@link SelectionError} When the value is neither empty, `github` nor `namespace`

 @example
 ```ts
 machinesInputOf({ text: 'namespace' }); // 'namespace'
 ```
 */
export function machinesInputOf({ text, }: { readonly text: string; },): MachinesInput {
  /**
   The value without surrounding whitespace.
   */
  const trimmed = text.trim();
  if ((trimmed === '') || (trimmed === MACHINES_INPUT_GITHUB)) return MACHINES_INPUT_GITHUB;
  if (trimmed === MACHINES_INPUT_NAMESPACE) return MACHINES_INPUT_NAMESPACE;
  throw new SelectionError(`the machines input takes ${MACHINES_INPUT_GITHUB} or ${MACHINES_INPUT_NAMESPACE}, not ${JSON.stringify(trimmed,)}`,);
}

/**
 Whether the TypeScript jobs take Namespace machines for this run.

 A plan that runs on a GitHub machine keeps them on GitHub too: that is the daily run, a request from a fork, and every
 run while `PUSH_CHECKS_ON_GITHUB_MACHINES` is set. Without the field, or with `github`, they take GitHub's machines as
 they always did.

 @param runnerName - the name of the runner the check chooser runs on

 @param machines - the machine choice the hand-started run asked for

 @returns whether the jobs ask for Namespace machines

 @example
 ```ts
 takesNamespaceMachineForTheTypeScriptJobs({ runnerName: 'nsc-runner-1', machines: 'namespace' }); // true
 ```
 */
export function takesNamespaceMachineForTheTypeScriptJobs({
  runnerName,
  machines,
}: {
  readonly runnerName: string;
  readonly machines: string;
},): boolean {
  if (machines !== MACHINES_INPUT_NAMESPACE) return false;
  return runnerName.startsWith(NAMESPACE_RUNNER_PREFIX,);
}

//endregion The machines field of a hand-started run

//region The Namespace legs the workflow publishes outcomes for

/**
 The most Namespace legs the Oxlint package check's workflow can publish an outcome for: the whole tree's measured
 1,680.5 s of package work makes four shards at its 600 s target (run 50496832081), so four output names cover every
 selection the check can make.
 */
export const MOST_NAMESPACE_LEGS_OXLINT: number = 4;

/**
 The most Namespace legs the package tests workflow can publish an outcome for: the whole tree made seven Namespace legs
 of thirteen on 2026-12-27, and sixteen output names leave room for more than twice the measured work.
 */
export const MOST_NAMESPACE_LEGS_PACKAGE_TESTS: number = 16;

//endregion The Namespace legs the workflow publishes outcomes for

//region What a Namespace machine cannot meet

/**
 One need a Namespace machine cannot meet, with the reason a reader of a refused leg acts on.
 */
export type UnmetNamespaceNeed = {
  /**
   The package that names the need.
   */
  readonly folder: string;
  /**
   The need word, as the needs data spells it.
   */
  readonly need: string;
  /**
   Why the Namespace machine cannot meet it.
   */
  readonly reason: string;
};

/**
 The needs a Namespace machine cannot meet, each by a test on the need word and its reason.

 A need not named here is met: the prepare-runner step lifts the user-namespace restriction and links Node, the tools
 action installs repository tools, and the Rust toolchain action installs the locked toolchain. The rest need what
 GitHub's image carries and the Namespace image lacks, a service its image has no systemd for, or the repository token.
 */
const NEEDS_NAMESPACE_CANNOT_MEET: readonly {
  readonly test: (word: string,) => boolean;
  readonly reason: string
}[] = [
  {
    test: function isAptPackage(word: string,): boolean {
      return word.startsWith('apt:',);
    },
    reason: 'an Ubuntu package GitHub\'s image carries, which the Namespace image lacks',
  },
  {
    test: function isOwnControlGroup(word: string,): boolean {
      return word === 'own-control-group';
    },
    reason: 'a control group of the process\'s own, while every process on a Namespace machine stands in the root group `/`',
  },
  {
    test: function isHwmon(word: string,): boolean {
      return word === 'hwmon';
    },
    reason: 'the hardware monitoring sysfs folder `/sys/class/hwmon`, which the Namespace machine does not expose',
  },
  {
    test: function isMountProc(word: string,): boolean {
      return word === 'mount-proc';
    },
    reason: 'a fresh `/proc` mount in a PID namespace of its own, which the Namespace container refuses with Operation not permitted',
  },
  {
    test: function isPodman(word: string,): boolean {
      return word === 'podman';
    },
    reason: 'Podman and the privileged container feature, which the Namespace image lacks',
  },
  {
    test: function isJar(word: string,): boolean {
      return word === 'jar';
    },
    reason: 'a JDK\'s jar, which GitHub\'s image carries and the Namespace image lacks',
  },
  {
    test: function isAndroidTools(word: string,): boolean {
      return word === 'android-sdk';
    },
    reason: 'Android tools, which GitHub\'s image carries and the Namespace image lacks',
  },
  {
    test: function isScanner(word: string,): boolean {
      return word === 'scanner';
    },
    reason: 'the released string scanner, whose install step holds the repository token',
  },
  {
    test: function isUserManager(word: string,): boolean {
      return word === 'user-manager';
    },
    reason: 'a lingering systemd user manager, which the Namespace image lacks',
  },
  {
    test: function isBrowser(word: string,): boolean {
      return word === 'tool:agent-browser';
    },
    reason: 'a browser (Chrome for Testing), which the Namespace image lacks',
  },
  {
    test: function isContainerImage(word: string,): boolean {
      return word.startsWith('image:',);
    },
    reason: 'a container image pull, which needs Podman and the privileged container feature',
  },
  {
    test: function isGitLfs(word: string,): boolean {
      return word.startsWith('lfs:',);
    },
    reason: 'Git LFS files, which the Namespace image has no git-lfs for',
  },
];

/**
 Every need the packages of one leg name that a Namespace machine cannot meet.

 @param folders - the leg's package folders

 @param needs - the runner needs data

 @returns one entry per unmet need of one package, in the data's order

 @example
 ```ts
 namespaceUnmetNeedsOf({ folders: ['package/music-player/android-app'], needs: PACKAGE_TEST_RUNNER_NEEDS });
 ```
 */
export function namespaceUnmetNeedsOf({
  folders,
  needs,
}: {
  readonly folders: readonly string[];
  readonly needs: readonly PackageRunnerNeed[];
},): readonly UnmetNamespaceNeed[] {
  /**
   The needs of the leg's packages that the Namespace machine cannot meet.
   */
  const unmet: UnmetNamespaceNeed[] = [];
  for (const entry of needs) {
    if (!folders.includes(entry.folder,)) continue;
    for (const word of entry.needs) {
      /**
       The rule that names this need as one the Namespace machine cannot meet, when one does.
       */
      const rule = NEEDS_NAMESPACE_CANNOT_MEET.find(function matches(candidate,): boolean {
        return candidate.test(word,);
      },);
      if (rule === undefined) continue;
      unmet.push({
        folder: entry.folder,
        need: word,
        reason: rule.reason,
      },);
    }
  }
  return unmet;
}

/**
 Whether a Namespace machine can meet every need of the packages of one leg.

 @param folders - the leg's package folders

 @param needs - the runner needs data

 @returns whether the leg may run on a Namespace machine

 @example
 ```ts
 namespaceCanMeetNeedsOf({ folders: ['package/or-throw/core'], needs: PACKAGE_TEST_RUNNER_NEEDS }); // true
 ```
 */
export function namespaceCanMeetNeedsOf({
  folders,
  needs,
}: {
  readonly folders: readonly string[];
  readonly needs: readonly PackageRunnerNeed[];
},): boolean {
  /**
   Every need of the leg the Namespace machine cannot meet.
   */
  const unmet = namespaceUnmetNeedsOf({
    folders,
    needs,
  },);
  return unmet.length === 0;
}

//endregion What a Namespace machine cannot meet
