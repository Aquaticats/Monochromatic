/**
 The dev-tools recipe, its pins, its marker path and its image choices, exposed
 for built-artifact verification and for the backends that bake it.

 @module
 */

export {
  DEV_TOOLS_LOCK_ROOT_ENV,
  devToolsImageChoiceOf,
  devToolsLockRoot,
  isDevToolsImage,
  NO_LOCK_PLAIN_TEMPLATE_NOTE,
  PLAIN_UBUNTU_IMAGE_NAME,
  plainUbuntuSpec,
} from './dev-tools-image.ts';
export {
  DEV_TOOLS_GUEST_SCRIPT_PATH,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_PACKAGES,
  DEV_TOOLS_ROOT,
  devToolsPinsOf,
  type DevToolsRecipePins,
  type DevToolsRelease,
} from './dev-tools-recipe-pins.ts';
export {
  devToolsRecipeOf,
  machineTracesRemovalScript,
  type DevToolsRecipe,
} from './dev-tools-recipe.ts';
export {
  privateMaterialFindingsIn,
  type PrivateMaterialFinding,
} from './image-private-material-scan.ts';
