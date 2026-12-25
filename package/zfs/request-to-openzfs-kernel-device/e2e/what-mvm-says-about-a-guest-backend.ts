// What `mvm` itself says about a guest backend, and what this package's `BUILD` targets say about starting the recipe.
//
// What:  reads `mvm`'s own backend registry and this package's task definitions, and holds that the variable, the
//        refusal, the kinds and the tasks agree with what the guest backend module answers.
// Why the mvm source too: the variable, the kinds it drives, and the refusal it now makes for a run that names nothing
//        are told apart by reading `package/mvm/cli/src/backend/registry.ts` rather than trusting a copy. A recipe
//        that drifted from mvm's variable or its kinds would still pass its own tests and would quietly make a machine
//        of another kind than the run asked for.

import {
  GUEST_BACKENDS,
  GUEST_BACKEND_ENV_VAR,
} from './guest-backend.ts';
import { hold, } from './the-claims-the-guest-backend-check-holds.ts';

//region mvm's own words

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
  /**
   The `command=` value as the file writes it, before its trailing comma is taken off.
   */
  const raw = line.slice('command='.length,);
  /**
   The command text with the file's trailing comma removed, ready to be read as JSON.
   */
  const commandText = raw.endsWith(',') ? raw.slice(
    0,
    (-1),
  ) : raw;
  return JSON.parse(commandText,) === 'exec node e2e/run-fixture.ts "$@"';
}

/**
 Hold what `mvm` itself says about a backend and what this package's task definitions say about starting the recipe.

 @param registry - `mvm`'s backend registry, read as text

 @param packageBuild - this package's `BUILD` file, read as text

 @example
 ```ts
 const texts = await readTheTextsTheGuestBackendCheckReads();
 holdWhatMvmSaysAboutTheGuestBackend({ registry: texts.registry, packageBuild: texts.packageBuild });
 ```
 */
export function holdWhatMvmSaysAboutTheGuestBackend({
  registry,
  packageBuild,
}: {
  readonly registry: string;
  readonly packageBuild: string;
},): void {
  hold({
    claim: `the variable read here is mvm's own, ${GUEST_BACKEND_ENV_VAR}`,
    holds: registry.includes(`export const BACKEND_ENV_VAR = '${GUEST_BACKEND_ENV_VAR}';`,),
  },);
  hold({
    claim: 'mvm declares no default backend of its own, so no command of it makes a guest by omission',
    holds: !registry.includes('DEFAULT_BACKEND_KIND',),
  },);
  hold({
    claim: 'mvm refuses a command that names no backend, by the same words this recipe uses',
    holds: registry.includes('no backend named:',) && registry.includes('must name one of those',),
  },);
  hold({
    claim: 'mvm\'s refusal names the variable and the flag word, as this recipe\'s does',
    holds: registry.includes(`\${BACKEND_ENV_VAR} or \${BACKEND_FLAG}`,),
  },);
  /**
   The argument or command lines of this package's `BUILD` targets, one command each.
   The formatter puts each item of a long list on its own line, so the list is put back on one first.
   */
  const TASK_LINES: readonly string[] = packageBuild
    .replaceAll(
    ',\n    ]',
    ']',
    )
    .replaceAll(
    '\n    ]',
    ']',
    )
    .replaceAll(
    '\n        "',
    ' "',
    )
    .replaceAll(
    "\n        '",
    " '",
    )
    .split('\n',)
    .map(function trimmedLine(line: string,): string {
      return line.trim();
    },)
    .filter(function isArgumentOrCommandLine(line: string,): boolean {
      return line.startsWith('args=[',) || line.startsWith('command=',);
    },);
  /**
   The argument or command lines whose program is this recipe, found whatever else the line says.

   The words before and after the recipe stay in what this reading finds, so a target that named a backend beside the
   recipe is still found and fails the claim below instead of dropping out of the reading. A target that starts a
   guest without naming this recipe is read by nothing here.
   */
  const RECIPE_TASK_LINES: readonly string[] = TASK_LINES
    .filter(function startsTheRecipe(line: string,): boolean {
      return line.includes('e2e/run-fixture.ts',);
    },);
  /**
   The flag every backend names itself on, read from one backend's own argument words rather than written a second
   time.
   */
  const BACKEND_FLAG: string = String(
    GUEST_BACKENDS
      .libvirt
      .mvmArgumentWords
      .at(0,),
  );
  hold({
    claim: 'the task that starts this recipe was found, so the claims below are about a line that exists',
    holds: RECIPE_TASK_LINES.length > 0,
  },);
  hold({
    claim: 'the task that starts this recipe is the recipe alone, so the run names the backend and no task decides for it',
    holds: RECIPE_TASK_LINES.every(function startsTheRecipeAlone(line: string,): boolean {
      return isRecipeAloneLine(line,);
    },),
  },);
  hold({
    claim: 'no task of this package names a backend or sets the backend variable in its command',
    holds: (TASK_LINES.length > 0)
      && TASK_LINES.every(function namesNoBackend(line: string,): boolean {
        return (!line.includes(GUEST_BACKEND_ENV_VAR,))
          && (!line.includes(BACKEND_FLAG,));
      },),
  },);
  hold({
    claim: 'mvm still resolves a flag word before the variable, and refuses when neither names a backend',
    holds: registry.includes('const candidate = ((raw === undefined) || (raw === \'\'))',),
  },);
}

//endregion mvm's own words
