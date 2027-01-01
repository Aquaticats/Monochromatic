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
   One of `user-manager`, `user-namespaces`, `system-node`, `own-control-group`, `hwmon`, `mount-proc`, `podman`,
   `scanner`, `jar`, `android-sdk`, `tool:<name>`, `rust`, `rust:<component>`, `apt:<package>`, `task:<Pants address>`,
   `image:<container image>`, `lfs:<include patterns>` or `env:<name>=<value>`.
   */
  readonly needs: readonly string[];
  /**
   What the package's tests do with it.
   */
  readonly reason: string;
};

/**
 A package the check does not build by its own `build` target before its tests.
 */
export type PackageOwnBuild = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   What is built instead: its JavaScript build alone, or nothing.
   */
  readonly build: 'build.js' | 'none';
  /**
   Why the full build is not run.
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
   Whether one starts programs that look for Node under a `PATH` of the system folders alone.
   */
  readonly systemNode: boolean;
  /**
   Whether one needs the process in a control group of its own rather than the root group.
   */
  readonly ownControlGroup: boolean;
  /**
   Whether one reads the hardware monitoring sysfs folder `/sys/class/hwmon`.
   */
  readonly hwmon: boolean;
  /**
   Whether one mounts `/proc` in a PID namespace of its own.
   */
  readonly mountProc: boolean;
  /**
   Whether one runs Podman inside a privileged container.
   */
  readonly podman: boolean;
  /**
   Whether one runs a JDK's `jar`, which GitHub's image carries and the Namespace image lacks.
   */
  readonly jdk: boolean;
  /**
   Whether one runs the Android SDK's tools, which GitHub's image carries and the Namespace image lacks.
   */
  readonly androidSdk: boolean;
  /**
   Whether one drives the released forbidden-strings scanner on `PATH`.
   */
  readonly scanner: boolean;
  /**
   The repository tools to install with the workflow's own action.
   */
  readonly tools: readonly string[];
  /**
   Whether a package of the leg needs the locked Rust toolchain, with components or without.
   */
  readonly rustToolchain: boolean;
  /**
   The components of the locked Rust toolchain to install beside it, none when no package reads one.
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
const FLAG_NEEDS: ReadonlyMap<string, 'userManager' | 'userNamespaces' | 'systemNode' | 'ownControlGroup' | 'hwmon' | 'mountProc' | 'podman' | 'jdk' | 'androidSdk' | 'scanner' | 'rustToolchain'> = new Map([
  [
    'user-manager',
    'userManager',
  ],
  [
    'user-namespaces',
    'userNamespaces',
  ],
  [
    'system-node',
    'systemNode',
  ],
  [
    'own-control-group',
    'ownControlGroup',
  ],
  [
    'hwmon',
    'hwmon',
  ],
  [
    'mount-proc',
    'mountProc',
  ],
  [
    'podman',
    'podman',
  ],
  [
    'jar',
    'jdk',
  ],
  [
    'android-sdk',
    'androidSdk',
  ],
  [
    'scanner',
    'scanner',
  ],
  [
    'rust',
    'rustToolchain',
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
    'rust:',
    'rustComponents',
  ],
  [
    'apt:',
    'aptPackages',
  ],
] as const;

/**
 The mark of each need the test loop meets itself, right before the package's tests, so that a failure is that package's
 alone: a Pants task it runs, a container image it pulls, or Git LFS files it fetches.
 */
const STEP_NEEDS = [
  [
    'task:',
    'task',
  ],
  [
    'image:',
    'image',
  ],
  [
    'lfs:',
    'lfs',
  ],
] as const;

/**
 The mark of a need that is a variable in the environment of the package's own tests, and of nothing else the job runs.
 */
const ENVIRONMENT_NEED_MARK = 'env:';

/**
 The way of running one need asks for, as the runner needs tell needs apart: a flag's own name, the mark before a named
 tool, component or Ubuntu package, the mark before a step, or the environment variable mark.

 @param word - the need

 @returns the way

 @throws When the word is of no known kind

 @example
 ```ts
 runnerNeedWayOf('image:docker.io/library/node:26-slim'); // 'image:'
 ```
 */
export function runnerNeedWayOf(word: string,): string {
  if (FLAG_NEEDS.has(word,)) return word;
  /**
   The named need kind the word names, when it names one.
   */
  const named = NAMED_NEEDS.find(function isKindOf([mark,],): boolean {
    return word.startsWith(mark,);
  },);
  if (named !== undefined) return named[0];
  /**
   The step need kind the word names, when it names one.
   */
  const step = STEP_NEEDS.find(function isKindOf([mark,],): boolean {
    return word.startsWith(mark,);
  },);
  if (step !== undefined) return step[0];
  if (word.startsWith(ENVIRONMENT_NEED_MARK,)) return ENVIRONMENT_NEED_MARK;
  throw new Error(`a runner need is of no known kind: ${word}`,);
}

/**
 Every way the runner needs tell needs apart, taken from the lists that tell them apart, so a kind added there is a way a
 sample needs a package for at once.

 @returns each way once

 @example
 ```ts
 allRunnerNeedWays().includes('image:'); // true
 ```
 */
export function allRunnerNeedWays(): readonly string[] {
  return [
    ...FLAG_NEEDS.keys(),
    ...NAMED_NEEDS.map(function markOf([mark,],): string {
      return mark;
    },),
    ...STEP_NEEDS.map(function markOf([mark,],): string {
      return mark;
    },),
    ENVIRONMENT_NEED_MARK,
  ];
}

/**
 One thing the test loop does before a package's tests.
 */
export type NeededStep = {
  /**
   Whether it is a Pants task to run, a container image to pull or Git LFS files to fetch.
   */
  readonly kind: (typeof STEP_NEEDS)[number][1];
  /**
   The task's address, the image's reference, or the files' include patterns as `git lfs pull --include` takes them.
   */
  readonly target: string;
};

/**
 The step one need asks of the test loop, or nothing for a need the runner's setup meets.

 @param word - the need

 @returns the step, alone in a list, or no step

 @example
 ```ts
 stepOfNeed('task://package/a/cli:build'); // [{ kind: 'task', target: '//package/a/cli:build' }]
 ```
 */
function stepOfNeed(word: string,): readonly NeededStep[] {
  return STEP_NEEDS.filter(function isKindOf([mark,],): boolean {
    return word.startsWith(mark,);
  },)
    .map(function stepOfKind([mark, kind,],): NeededStep {
      return {
        kind,
        target: word.slice(mark.length,),
      };
    },);
}

/**
 The repository tools one package's tests and lint tasks need on `PATH`.

 @param folder - the package

 @param needs - the needs data

 @returns each tool name, without its `tool:` mark

 @example
 ```ts
toolsNeededBy({ folder: 'package/config/tofu', needs: PACKAGE_TEST_RUNNER_NEEDS }); // new Set(['tofu'])
 ```
 */
export function toolsNeededBy({
  folder,
  needs,
}: {
  readonly folder: string;
  readonly needs: readonly PackageRunnerNeed[];
},): ReadonlySet<string> {
  return new Set(needs
    .filter(function isOfPackage(need: PackageRunnerNeed,): boolean {
      return need.folder === folder;
    },)
    .flatMap(function toolsOfPackage(need: PackageRunnerNeed,): readonly string[] {
      return need.needs;
    },)
    .filter(function isToolNeed(word: string,): boolean {
      return word.startsWith('tool:',);
    },)
    .map(function toolNameOf(word: string,): string {
      return word.slice('tool:'.length,);
    },),);
}

/**
 What the test loop does before one package's tests.

 @param folder - the package

 @param needs - the needs data

 @returns the steps, in the data's order

 @example
 ```ts
 stepsNeededBy({ folder: 'package/monorepo-task/core-exec', needs: PACKAGE_TEST_RUNNER_NEEDS });
 ```
 */
export function stepsNeededBy({
  folder,
  needs,
}: {
  readonly folder: string;
  readonly needs: readonly PackageRunnerNeed[];
},): readonly NeededStep[] {
  return needs
    .filter(function isOfPackage(need: PackageRunnerNeed,): boolean {
      return need.folder === folder;
    },)
    .flatMap(function stepsOfPackage(need: PackageRunnerNeed,): readonly NeededStep[] {
      return need.needs
        .flatMap(stepOfNeed,);
    },);
}

/**
 The variables one package's own tests are given. They are set for that package's run alone: set for the whole job, a
 statement about one package's needs would quiet every other package that should fail without them.

 @param folder - the package

 @param needs - the needs data

 @returns each variable by its name, none for a package that states none

 @throws When a variable is stated without a name or a value

 @example
 ```ts
 environmentNeededBy({ folder: 'package/a/core', needs: [{ folder: 'package/a/core', needs: ['env:A=1'], reason: 'it reads A' }] });
 // { A: '1' }
 ```
 */
export function environmentNeededBy({
  folder,
  needs,
}: {
  readonly folder: string;
  readonly needs: readonly PackageRunnerNeed[];
},): Readonly<Record<string, string>> {
  return Object.fromEntries(needs
    .filter(function isOfPackage(need: PackageRunnerNeed,): boolean {
      return need.folder === folder;
    },)
    .flatMap(function needsOfPackage(need: PackageRunnerNeed,): readonly string[] {
      return need.needs;
    },)
    .filter(function isVariable(word: string,): boolean {
      return word.startsWith(ENVIRONMENT_NEED_MARK,);
    },)
    .map(function variableOfNeed(word: string,): readonly [
      string,
      string,
    ] {
      /**
       The name and the value, as the need spells them.
       */
      const assignment = word.slice(ENVIRONMENT_NEED_MARK.length,);
      /**
       Where the name ends. A value may hold the sign too.
       */
      const equals = assignment.indexOf('=',);
      if ((equals < 1) || (equals === (assignment.length - 1))) {
        throw new Error(`a runner need states no name and value of a variable: ${word}`,);
      }
      return [
        assignment.slice(
          0,
          equals,
        ),
        assignment.slice(equals + 1,),
      ];
    },),);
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
    systemNode: false,
    ownControlGroup: false,
    hwmon: false,
    mountProc: false,
    podman: false,
    jdk: false,
    androidSdk: false,
    scanner: false,
    rustToolchain: false,
  };
  /**
   The named needs found so far.
   */
  const named: Record<(typeof NAMED_NEEDS)[number][1], string[]> = {
    tools: [],
    rustComponents: [],
    aptPackages: [],
  };
  for (const word of wanted) {
    if (stepOfNeed(word,)
      .length
      > 0) continue;
    // The test loop gives a variable to its own package's tests.
    if (word.startsWith(ENVIRONMENT_NEED_MARK,)) continue;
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
    rustToolchain: flags.rustToolchain || (named.rustComponents
      .length
      > 0),
  };
}

//endregion What a leg needs
