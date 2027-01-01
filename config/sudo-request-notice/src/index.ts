/**
 Shows which command is asking for sudo while sudo waits for an answer.

 @module
 */

export { noticeText, } from './notice-text.ts';
export {
  readSudoRequest,
  type Shell,
  type SudoRequest,
} from './read-sudo-request.ts';
export { showSudoRequest, } from './show-sudo-request.ts';
export {
  type SudoProcess,
  sudoProcess,
  sudoWaits,
} from './sudo-process.ts';
