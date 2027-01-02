/**
 The virsh wrapper, exposed for built-artifact verification.

 @module
 */

export {
  virsh,
  VIRSH_DEADLINE_MS,
  VIRSH_TIMEOUT_ENV,
  virshDeadlineMs,
} from './virsh.ts';
