/**
 The dev-tools recipe builder moved to the recipe package, and the machine
 traces removal script mvm owns.

 @module
 */

export {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
export { machineTracesRemovalScript, } from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';
