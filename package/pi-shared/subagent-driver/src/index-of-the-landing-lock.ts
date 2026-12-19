/**
 Library surface of the landing lock and its waiting line, kept in a file of its own so the package index stays within its
 line budget.
 */

export {
  acquireLandingLock,
  DEFAULT_LOCK_WAIT_SECONDS,
  defaultLandingLockOf,
  type HeldLandingLock,
  LANDING_LOCK_NAME,
  LandingLockTimeoutError,
  withLandingLock,
} from './lock-of-a-landing.ts';
export { landingLockTicketsFolderOf, } from './tickets-of-a-landing-lock.ts';
