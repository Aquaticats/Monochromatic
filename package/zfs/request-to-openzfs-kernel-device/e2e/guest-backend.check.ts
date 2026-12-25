// Holds the one place the recipe takes its backend from, without a guest.
//
// What:  resolves the backend from a run's own word and its environment, and refuses a run that
//        names neither; reads what each backend answers for the four facts a guest step needs;
//        refuses the steps whose subject is a reboot or a power cut on a backend that cannot
//        power-cycle; and holds that no task of this package names a backend for a run.
// Why the mvm source too: the variable, the kinds it drives, and the refusal it now makes for a run
//        that names nothing are told apart by reading `package/mvm/cli/src/backend/registry.ts`
//        rather than trusting a copy. A recipe that drifted from mvm's variable or its kinds would
//        still pass its own tests and would quietly make a machine of another kind than the run asked for.
// Why the recipe's own text: the fault this change was written against is a literal at a
//        call site, not a wrong answer in one function. A step that names `'libvirt'` or
//        `/mnt/shared` itself works on one backend whatever this module answers.
//
// Usage: node e2e/guest-backend.check.ts

import {
  mkdtempSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  GUEST_BACKENDS,
  GUEST_BACKEND_ENV_VAR,
  isGuestBackendKind,
  mountsTheHostsFolder,
  POWER_CYCLE_STEPS,
  refuseAStepThatNeedsAPowerCycle,
  resolveGuestBackend,
} from './guest-backend.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';

//region The home this check writes under

/**
 The home this check writes under, made before anything else runs: a folder of this check's own, so no subject this
 folder's checks start can reach the account's home, whatever this check goes on to read (issue 6716; `AGENTS.md`, rule
 `THR`).
 */
await useTheHomeACheckWritesUnder({ name: 'guest-backend', },);

//endregion The home this check writes under

//region Holding claims

/** The claims this check has held so far, printed once at the end. */
let held: number = 0;

/**
 Hold one claim, which throws and ends the check when it no longer holds.

 @param claim - what the check asserts

 @param holds - whether it held

 @throws Error naming the claim that no longer holds

 @example
 ```ts
 hold('a run with MVM_BACKEND=ovh gets ovh', resolveGuestBackend({ env: { MVM_BACKEND: 'ovh' } }).kind === 'ovh');
 ```
 */
function hold(
  claim: string,
  holds: boolean,
): void {
  if (!holds) {
    throw new Error(`the guest backend no longer holds: ${claim}`,);
  }
  held += 1;
  console.log(`held: ${claim}`,);
}

//endregion Holding claims

//region mvm's own words

/** The registry that resolves a backend for every `mvm`, read as text. */
const registry = readFileSync(
  join(
    import.meta.dirname,
    '..',
    '..',
    '..',
    'mvm',
    'cli',
    'src',
    'backend',
    'registry.ts',
  ),
  'utf8',
);

hold(
  `the variable read here is mvm's own, ${GUEST_BACKEND_ENV_VAR}`,
  registry.includes(`export const BACKEND_ENV_VAR = '${GUEST_BACKEND_ENV_VAR}';`,),
);
hold(
  'mvm declares no default backend of its own, so no command of it makes a guest by omission',
  !registry.includes('DEFAULT_BACKEND_KIND',),
);
hold(
  'mvm refuses a command that names no backend, by the same words this recipe uses',
  registry.includes('no backend named:',) && registry.includes('must name one of those',),
);
hold(
  'mvm\'s refusal names the variable and the flag word, as this recipe\'s does',
  registry.includes('${BACKEND_ENV_VAR} or ${BACKEND_FLAG}',),
);
/** The recipe's text, read once, so a literal at a call site is what the claims below are about. */
const RECIPE_TEXT = readFileSync(
  join(
    import.meta.dirname,
    'run-fixture.ts',
  ),
  'utf8',
);

/**
 The create step's own text, read once: the folder a cloud guest's pushes land in is made there, so the claims about
 it are claims about that file rather than about the recipe that calls it.
 */
const CREATE_STEP_TEXT = readFileSync(
  join(
    import.meta.dirname,
    'create-the-machine-step.ts',
  ),
  'utf8',
);

/** The task definitions of this package, read once, so the words a person's run is given are what the claims below are about. */
const PACKAGE_BUILD = readFileSync(
  join(
    import.meta.dirname,
    '..',
    'BUILD',
  ),
  'utf8',
);

/**
 The argument or command lines of this package's `BUILD` targets, one command each.
 The formatter puts each item of a long list on its own line, so the list is put back on one first.
 */
const TASK_LINES: readonly string[] = PACKAGE_BUILD
  .replaceAll(',\n    ]', ']',)
  .replaceAll('\n    ]', ']',)
  .replaceAll('\n        "', ' "',)
  .replaceAll("\n        '", " '",)
  .split('\n',)
  .map((line: string,): string => line.trim(),)
  .filter((line: string,): boolean => line.startsWith('args=[',) || line.startsWith('command=',));

/**
 The argument or command lines whose program is this recipe, found whatever else the line says.

 The words before and after the recipe stay in what this reading finds, so a target that named a backend beside the recipe
 is still found and fails the claim below instead of dropping out of the reading. A target that starts a guest without
 naming this recipe is read by nothing here.
 */
const RECIPE_TASK_LINES: readonly string[] = TASK_LINES
  .filter((line: string,): boolean => line.includes('e2e/run-fixture.ts',));

/**
 Whether one `BUILD` line starts the recipe alone, with the recipe as its only program word.

 A `run_shell_command` target carries its program in `command=`, while an `adhoc_tool` carries it in `args=`.

 @param line - one trimmed `args=` or `command=` line of this package's `BUILD`

 @returns whether the line runs the recipe alone

 @example
 ```ts
 isRecipeAloneLine('args=["e2e/run-fixture.ts"],'); // true
 ```
 */
function isRecipeAloneLine(line: string,): boolean {
  if (line.startsWith('args=[',))
    return line === 'args=["e2e/run-fixture.ts"],';
  const raw = line.slice('command='.length,);
  const commandText = raw.endsWith(',') ? raw.slice(0, (-1)) : raw;
  return JSON.parse(commandText,) === 'exec node e2e/run-fixture.ts "$@"';
}

/** The flag every backend names itself on, read from one backend's own argument words rather than written a second time. */
const BACKEND_FLAG: string = String(GUEST_BACKENDS.libvirt.mvmArgumentWords.at(0,),);

hold(
  'the task that starts this recipe was found, so the claims below are about a line that exists',
  RECIPE_TASK_LINES.length > 0,
);
hold(
  'the task that starts this recipe is the recipe alone, so the run names the backend and no task decides for it',
  RECIPE_TASK_LINES.every((line: string,): boolean => isRecipeAloneLine(line,)),
);
hold(
  'no task of this package names a backend or sets the backend variable in its command',
  TASK_LINES.length > 0
    && TASK_LINES.every((line: string,): boolean => !line.includes(GUEST_BACKEND_ENV_VAR,)
      && !line.includes(BACKEND_FLAG,)),
);

hold(
  'mvm still resolves a flag word before the variable, and refuses when neither names a backend',
  registry.includes('const candidate = ((raw === undefined) || (raw === \'\'))',),
);

//endregion mvm's own words

//region Resolution

/**
 What resolving one run said, or empty text when it answered a backend instead of refusing.

 @param run - the word a run gave `--backend` and the environment it runs with

 @returns the refusal's own words, or empty text when the resolver answered

 @example
 ```ts
 refusalOf({ env: {} }); // "no backend named: the guest recipe drives ..."
 ```
 */
function refusalOf(run: {
  readonly raw?: string | undefined;
  readonly env: Readonly<Record<string, string | undefined>>;
},): string {
  try {
    resolveGuestBackend(run,);
  }
  catch (caught) {
    return String(caught,);
  }
  return '';
}

hold(
  'a run that says nothing is refused, as every mvm command that names no backend is',
  refusalOf({ env: {}, },).includes('no backend named',),
);
hold(
  'the refusal names both ways of naming a backend',
  refusalOf({ env: {}, },).includes(GUEST_BACKEND_ENV_VAR,) && refusalOf({ env: {}, },).includes('--backend',),
);
hold(
  'the refusal names every backend this recipe drives',
  Object.keys(GUEST_BACKENDS,)
    .every((kind: string,): boolean => refusalOf({ env: {}, },).includes(kind,)),
);
hold(
  `a run with ${GUEST_BACKEND_ENV_VAR}=ovh gets ovh`,
  resolveGuestBackend({ env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', }, },).kind === 'ovh',
);
hold(
  'a run\'s own --backend word wins over the variable',
  resolveGuestBackend({
    raw: 'libvirt',
    env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', },
  },).kind === 'libvirt',
);
hold(
  'an empty --backend word falls through to the variable',
  resolveGuestBackend({
    raw: '',
    env: { [GUEST_BACKEND_ENV_VAR]: 'ovh', },
  },).kind === 'ovh',
);
hold(
  'an empty variable names no backend either, and is refused',
  refusalOf({ env: { [GUEST_BACKEND_ENV_VAR]: '', }, },).includes('no backend named',),
);

/**
 The words a run can give that name nothing this recipe drives: one `mvm` knows and this recipe does not, and one no
 backend has.
 */
const UNKNOWN_WORDS: readonly string[] = ['hetzner', 'kvm',];

for (const word of UNKNOWN_WORDS) {
  /** What the refusal said, so the claim rests on the words a person reads. */
  let said = '';
  try {
    resolveGuestBackend({ raw: word, env: {}, },);
  }
  catch (caught) {
    said = String(caught,);
  }
  hold(
    `'${word}' is refused rather than silently filled in`,
    said.includes(`unknown backend '${word}'`,),
  );
  hold(
    `the refusal of '${word}' names every backend this recipe drives`,
    Object.keys(GUEST_BACKENDS,)
      .every((kind: string,): boolean => said.includes(kind,)),
  );
}

hold(
  'every kind the registry answers for is a kind this recipe drives',
  Object.keys(GUEST_BACKENDS,)
    .every((kind: string,): boolean => isGuestBackendKind(kind,)),
);
hold(
  'a word that is not a kind is no kind',
  !isGuestBackendKind('libvirt-2',),
);

//endregion Resolution

//region What each backend answers

/** The four facts every guest step reads, as each backend answers them. */
const EXPECTED_FACTS: Readonly<Record<
  string,
  {
    readonly hostname: string;
    readonly rootWords: readonly string[];
    readonly pushDestination: string;
    readonly pushedFolder: string;
    readonly powerCycles: boolean;
    readonly makesTheFolder: boolean;
  }
>> = {
  beam: {
    hostname: 'mvm-guest-a',
    rootWords: [],
    pushDestination: '/mnt/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: false,
    makesTheFolder: true,
  },
  gcloud: {
    hostname: 'mvm-guest-a',
    rootWords: [
      'sudo',
      '--non-interactive',
      '--',
    ],
    pushDestination: '/mnt/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: false,
    makesTheFolder: true,
  },
  'local-beam-gcloud': {
    hostname: 'mvm-guest-a',
    rootWords: [
      'sudo',
      '--non-interactive',
      '--',
    ],
    pushDestination: '/mnt/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: false,
    makesTheFolder: true,
  },
  libvirt: {
    hostname: 'guest-a',
    rootWords: [],
    pushDestination: '/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: true,
    makesTheFolder: false,
  },
  ovh: {
    hostname: 'mvm-guest-a',
    rootWords: [
      'sudo',
      '--non-interactive',
      '--',
    ],
    pushDestination: '/mnt/shared/a.tar.gz',
    pushedFolder: '/mnt/shared',
    powerCycles: false,
    makesTheFolder: true,
  },
};

for (const [kind, expected,] of Object.entries(EXPECTED_FACTS,)) {
  /** The backend under test. */
  const backend = GUEST_BACKENDS[kind as keyof typeof GUEST_BACKENDS];
  hold(
    `${kind} names itself on mvm's command line`,
    JSON.stringify(backend.mvmArgumentWords,) === JSON.stringify(['--backend', kind,],),
  );
  hold(
    `${kind} answers the guest hostname`,
    backend.hostnameOf('guest-a',) === expected.hostname,
  );
  hold(
    `${kind} starts a root command with ${expected.rootWords.join(' ',) || 'nothing'}`,
    JSON.stringify(backend.rootWords,) === JSON.stringify(expected.rootWords,),
  );
  hold(
    `${kind} pushes a file to ${expected.pushDestination}`,
    backend.pushDestinationOf('a.tar.gz',) === expected.pushDestination,
  );
  hold(
    `${kind} reads a pushed file back at ${expected.pushedFolder}`,
    backend.pushedFolder === expected.pushedFolder,
  );
  hold(
    `${kind} ${expected.powerCycles ? 'can' : 'cannot'} power-cycle its guest`,
    backend.powerCycles === expected.powerCycles,
  );
  hold(
    `${kind} ${expected.makesTheFolder ? 'makes' : 'does not make'} the folder its pushes land in`,
    (backend.makesThePushedFolder !== undefined) === expected.makesTheFolder,
  );
}

//endregion What each backend answers

//region Whose folder the pushed folder is

{
  /** Disposable folder of provider records, so no record of a real machine is read. */
  const records = mkdtempSync(join(homedir(), 'provider-records-',),);
  /** The records folder this process named before the check. */
  const before = process.env.MVM_PROVIDER_RECORDS_DIR;
  process.env.MVM_PROVIDER_RECORDS_DIR = records;
  try {
    for (const provider of ['libvirt', 'beam', 'gcloud',] as const) {
      writeFileSync(join(records, `on-${provider}.json`,), JSON.stringify({ provider, },),);
      hold(
        `a machine the virtual provider put on ${provider} ${provider === 'libvirt' ? 'mounts' : 'does not mount'} the host's folder`,
        mountsTheHostsFolder({
          backend: GUEST_BACKENDS['local-beam-gcloud'],
          name: `on-${provider}`,
        },) === (provider === 'libvirt'),
      );
    }
    hold(
      'a machine with no record is not taken for a local one',
      !mountsTheHostsFolder({
        backend: GUEST_BACKENDS['local-beam-gcloud'],
        name: 'no-record',
      },),
    );
  }
  finally {
    if (before === undefined)
      delete process.env.MVM_PROVIDER_RECORDS_DIR;
    else
      process.env.MVM_PROVIDER_RECORDS_DIR = before;
    rmSync(records, { recursive: true, force: true, },);
  }
}

//endregion Whose folder the pushed folder is

//region Steps refused by name

hold(
  'every power-cycle step is a step the recipe knows',
  POWER_CYCLE_STEPS.every((step: string,): boolean => RECIPE_TEXT.includes(`'${step}':`,)),
);

for (const kind of ['ovh', 'gcloud', 'local-beam-gcloud',] as const) {
  for (const step of POWER_CYCLE_STEPS) {
    /** What the refusal said, so the claim rests on the words a person reads. */
    let said = '';
    try {
      refuseAStepThatNeedsAPowerCycle({
        backend: GUEST_BACKENDS[kind],
        step,
      },);
    }
    catch (caught) {
      said = String(caught,);
    }
    hold(
      `${kind} refuses '${step}' by name before anything is created`,
      said.includes(`step '${step}'`,) && said.includes(`backend '${kind}'`,),
    );
    hold(
      `libvirt still runs '${step}'`,
      ((): boolean => {
        refuseAStepThatNeedsAPowerCycle({
          backend: GUEST_BACKENDS.libvirt,
          step,
        },);
        return true;
      })(),
    );
  }
}

hold(
  'a step whose subject is not a power cycle runs on every backend',
  ((): boolean => {
    refuseAStepThatNeedsAPowerCycle({
      backend: GUEST_BACKENDS.ovh,
      step: 'zfs-attach-arm',
    },);
    return true;
  })(),
);

//endregion Steps refused by name

//region The recipe's own text

hold(
  'the recipe names no backend of its own',
  !RECIPE_TEXT.includes('\'libvirt\'',),
);
hold(
  'the recipe names no backend\'s shared folder of its own',
  !RECIPE_TEXT.includes('/mnt/shared',),
);
hold(
  'the recipe starts every mvm command with the resolved backend\'s own words',
  RECIPE_TEXT.includes('options.backend.mvmArgumentWords',),
);
hold(
  'the recipe refuses a power-cycle step through the module rather than itself',
  RECIPE_TEXT.includes('refuseAStepThatNeedsAPowerCycle(',),
);
hold(
  'the recipe makes the folder its pushes land in, through the module, before any step pushes',
  RECIPE_TEXT.includes('createTheMachine(',)
    && CREATE_STEP_TEXT.includes('makesThePushedFolder',)
    && CREATE_STEP_TEXT.includes('mvm-shared-folder.log',),
);
hold(
  'every guest variable the arms read carries the guest hostname, which is what they compare `gethostname()` with',
  !/[*_]GUEST=\${options\.name}/.test(RECIPE_TEXT,),
);
hold(
  'the recipe hands the arms that hostname through the backend',
  RECIPE_TEXT.includes('_GUEST=${options.backend.hostnameOf(options.name)}',),
);

//endregion The recipe's own text

console.log(`the guest backend holds ${String(held,)} claims, and no guest was needed for any of them`,);
