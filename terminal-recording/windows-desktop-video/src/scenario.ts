/**
 Types and loading for a Windows desktop video scenario.
 */

import { ScenarioError, } from '@monochromatic-dev/terminal-recording-recorder/ts/errors.ts';

/**
 Step the recorder performs on the guest.
 */
export type ScenarioStep
  = | {
    readonly kind: 'type';
    readonly text: string
  }
    | {
      readonly kind: 'key';
      readonly key: string
    }
    | {
      readonly kind: 'wait';
      readonly ms: number
    }
    | {
      readonly kind: 'click';
      readonly x: number;
      readonly y: number
    };

/**
 A file copied into the guest before the first picture.
 */
export type ScenarioPushFile = {
  readonly hostPath: string;
  readonly guestPath: string;
};

/**
 Default export of a committed video scenario module.
 */
export type Scenario = {
  readonly name: string;
  readonly sentences: readonly string[];
  readonly sourceFolder: string;
  readonly posterAtMs: number;
  readonly pushFiles?: readonly ScenarioPushFile[];
  readonly commands?: readonly string[];
  readonly steps: readonly ScenarioStep[];
};

/**
 Loads a scenario module and checks its sentence list.

 @param scenarioPath - absolute scenario file path

 @returns loaded scenario

 @throws ScenarioError when the module has no scenario or no sentences

 @internal
 */
export async function loadScenarioFile(scenarioPath: string,): Promise<Scenario> {
  /**
   Loaded scenario module namespace.
   */
  const loaded: unknown = await import(`file://${scenarioPath}`,);
  if (((typeof loaded) !== 'object') || (loaded === null)
    || (!('default' in loaded))) {
    throw new ScenarioError(`${scenarioPath}: scenario module has no default object`,);
  }
  if (!isScenarioShape(loaded.default,)) {
    throw new ScenarioError(`${scenarioPath}: scenario needs a name, at least one sentence, a sourceFolder, steps and a posterAtMs`,);
  }
  return loaded.default;
}

/**
 Whether a value has scenario fields.

 @param value - default export value

 @returns whether the value is a scenario
 */
function isScenarioShape(value: unknown,): value is Scenario {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('name' in value)
    && ((typeof value.name) === 'string')
    && ('sentences' in value)
    && Array.isArray(value.sentences,)
    && (value.sentences
      .length
      > 0)
    && value.sentences
      .every(function sentenceText(sentence,): boolean {
        return ((typeof sentence) === 'string') && (sentence.length > 0);
      },)
    && ('sourceFolder' in value)
    && ((typeof value.sourceFolder) === 'string')
    && ('posterAtMs' in value)
    && ((typeof value.posterAtMs) === 'number')
    && ('steps' in value)
    && Array.isArray(value.steps,);
}
