/**
 What one leg of the package tests check needs of the runner: the lines of the needs data for the packages the leg tests.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

//region What a leg needs

/**
 What one package's tests need of the runner.
 */
export type PackageRunnerNeed = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   One of `user-manager`, `user-namespaces`, `history`, `tool:<name>`, `locked:<id>`, `rust:<component>`,
   `apt:<package>` or `task:<Pants address>`.
   */
  readonly needs: readonly string[];
  /**
   What the package's tests do with it.
   */
  readonly reason: string;
};

/**
 What one leg needs, sorted by kind.
 */
export type LegNeeds = {
  /**
   Whether a package of the leg needs a lingering user manager.
   */
  readonly userManager: boolean;
  /**
   Whether one needs unprivileged user namespaces, which Ubuntu's AppArmor restricts.
   */
  readonly userNamespaces: boolean;
  /**
   Whether one reads the repository's history.
   */
  readonly history: boolean;
  /**
   The repository tools to install with the workflow's own action.
   */
  readonly tools: readonly string[];
  /**
   The other tools of the tool lock to install with `chromapm`.
   */
  readonly lockedTools: readonly string[];
  /**
   The components of the locked Rust toolchain to install, empty when no package needs that toolchain.
   */
  readonly rustComponents: readonly string[];
  /**
   The Ubuntu packages to install.
   */
  readonly aptPackages: readonly string[];
};

/**
 The needs that are a single word, each with the field that says it is needed.
 */
const FLAG_NEEDS: ReadonlyMap<string, 'userManager' | 'userNamespaces' | 'history'> = new Map([
  [
    'user-manager',
    'userManager',
  ],
  [
    'user-namespaces',
    'userNamespaces',
  ],
  [
    'history',
    'history',
  ],
] as const,);

/**
 The mark before the name of each need that names something, with the field its names are listed in.
 */
const NAMED_NEEDS = [
  [
    'tool:',
    'tools',
  ],
  [
    'locked:',
    'lockedTools',
  ],
  [
    'rust:',
    'rustComponents',
  ],
  [
    'apt:',
    'aptPackages',
  ],
] as const;

/**
 The mark before a Pants task a package's tests need run first, which the test loop runs rather than the runner's setup.
 */
const TASK_NEED = 'task:';

/**
 The Pants tasks one package's tests need run before them.

 @param folder - the package

 @param needs - the needs data

 @returns the task addresses, in the data's order

 @example
 ```ts
 tasksNeededBy({ folder: 'package/monorepo-task/core-exec', needs: PACKAGE_TEST_RUNNER_NEEDS });
 ```
 */
export function tasksNeededBy({
  folder,
  needs,
}: {
  readonly folder: string;
  readonly needs: readonly PackageRunnerNeed[];
},): readonly string[] {
  return needs
    .filter(function isOfPackage(need: PackageRunnerNeed,): boolean {
      return need.folder === folder;
    },)
    .flatMap(function tasksOfNeed(need: PackageRunnerNeed,): readonly string[] {
      return need.needs
        .filter(function isTask(word: string,): boolean {
          return word.startsWith(TASK_NEED,);
        },)
        .map(function addressOf(word: string,): string {
          return word.slice(TASK_NEED.length,);
        },);
    },);
}

/**
 What the packages of one leg need of the runner before any test starts.

 @param folders - the leg's packages

 @param needs - the needs data

 @returns the leg's needs, each once and ordered

 @throws When a need is of no known kind

 @example
 ```ts
 legNeedsOf({ folders: ['package/pi-shared/subagent-driver'], needs: PACKAGE_TEST_RUNNER_NEEDS });
 ```
 */
export function legNeedsOf({
  folders,
  needs,
}: {
  readonly folders: readonly string[];
  readonly needs: readonly PackageRunnerNeed[];
},): LegNeeds {
  /**
   Every need of a package of this leg, ordered.
   */
  const wanted = [...new Set(needs
    .filter(function isOfLeg(need: PackageRunnerNeed,): boolean {
      return folders.includes(need.folder,);
    },)
    .flatMap(function needsOfPackage(need: PackageRunnerNeed,): readonly string[] {
      return need.needs;
    },),),].toSorted(function byName(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
  /**
   The flags set so far.
   */
  const flags = {
    userManager: false,
    userNamespaces: false,
    history: false,
  };
  /**
   The named needs found so far.
   */
  const named: Record<(typeof NAMED_NEEDS)[number][1], string[]> = {
    tools: [],
    lockedTools: [],
    rustComponents: [],
    aptPackages: [],
  };
  for (const word of wanted) {
    if (word.startsWith(TASK_NEED,)) continue;
    /**
     The flag this word sets, when it is a word on its own.
     */
    const flag = FLAG_NEEDS.get(word,);
    if (flag !== undefined) {
      flags[flag] = true;
      continue;
    }
    /**
     The kind this word names something of.
     */
    const kind = NAMED_NEEDS.find(function isKindOf([mark,],): boolean {
      return word.startsWith(mark,);
    },);
    if (kind === undefined) throw new Error(`a runner need is of no known kind: ${word}`,);
    named[kind[1]]
      .push(word.slice(kind[0]
        .length,),);
  }
  return {
    ...flags,
    ...named,
  };
}

//endregion What a leg needs
