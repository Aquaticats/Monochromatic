/**
 One scenario as each shell records it.

 A scenario without a `shell` is recorded in every shell. A scenario that
 names one is about that shell and is recorded only there.
 */

import {
  RECORDED_SHELL_NAMES,
  type RecordedShellName,
} from './recorded-shell.ts';
import type {
  Scenario,
  ScenarioStep,
} from './scenario.ts';

/**
 Shells a scenario is recorded in.

 @param scenario - validated scenario

 @returns the shell it names, or every shell

 @example
 ```ts
 shellsOfScenario(scenario); // ['bash', 'fish', 'zsh', 'pwsh']
 ```
 */
export function shellsOfScenario(scenario: Scenario,): readonly RecordedShellName[] {
  return scenario.shell === undefined ? RECORDED_SHELL_NAMES : [scenario.shell,];
}

/**
 Name of a scenario's cast without `.cast`. A scenario recorded in every shell
 has the shell in its name, as in `list-notes-in-zsh`.

 @param stem - scenario file name without `.scenario.ts`

 @param scenario - validated scenario

 @param shell - shell that is recorded

 @returns cast name without its ending

 @example
 ```ts
 castStemInShell({ stem: 'list-notes', scenario, shell: 'zsh' }); // 'list-notes-in-zsh'
 ```
 */
export function castStemInShell({
  stem,
  scenario,
  shell,
}: {
  readonly stem: string;
  readonly scenario: Scenario;
  readonly shell: RecordedShellName;
},): string {
  return scenario.shell === undefined ? `${stem}-in-${shell}` : stem;
}

/**
 Returns a scenario as one shell records it: it names the shell, and each
 typed command and awaited text is the one for that shell.

 @param scenario - validated scenario

 @param shell - shell that is recorded

 @returns scenario for this shell

 @example
 ```ts
 const inFish = scenarioInShell({ scenario, shell: 'fish' });
 ```
 */
export function scenarioInShell({
  scenario,
  shell,
}: {
  readonly scenario: Scenario;
  readonly shell: RecordedShellName;
},): Scenario {
  return {
    ...scenario,
    shell,
    steps: scenario.steps
      .map(function stepInShell(step,): ScenarioStep {
        if (((step.kind !== 'type') && (step.kind !== 'waitFor')) || (step.inShell === undefined))
          return step;
        /**
         The step without the texts for other shells.
         */
        const {
          inShell,
          ...commonStep
        } = step;
        return {
          ...commonStep,
          text: inShell[shell] ?? step.text,
        };
      },),
  };
}
