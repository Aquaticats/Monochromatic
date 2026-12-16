/**
 Public exports for the System Tray two-row plasmoid installer package.

 @module
 */

export { InstallError, } from './errors.ts';
export {
  buildAddWidgetScript,
  buildRemoveWidgetScript,
  installPlasmoid,
  PLASMOID_ID,
  reconcilePlasmoidLink,
  removePlasmoidLink,
  SYSTEM_TRAY_PLUGIN_ID,
  uninstallPlasmoid,
} from './install.ts';
