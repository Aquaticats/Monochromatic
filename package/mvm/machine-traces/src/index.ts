/**
 What mvm removes from a machine before sealing its image: machine identity,
 host keys, shell histories and pacman's keyring.

 @module
 */

export {
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
  machineTracesRemovalLinesOf,
  machineTracesRemovalScript,
} from './machine-traces-removal.ts';
export {
  pacmanKeyringRemovalLinesOf,
  type PacmanKeyringMaker,
} from './pacman-keyring.ts';
export {
  SHELL_HISTORY_LOCATIONS,
  type ShellHistoryLocation,
  type ShellHistoryShell,
} from './shell-history-locations.ts';
