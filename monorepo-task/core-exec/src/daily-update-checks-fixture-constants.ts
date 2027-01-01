/**
 The fixed paths and clock the daily update's check fixture uses.

 @module
 */

/**
 Absolute path of the pretend repository.
 */
export const FIXTURE_REPOSITORY = '/repo';

/**
 Absolute path of the pretend machine-global lock.
 */
export const FIXTURE_GLOBAL_LOCK = '/config/chromapm.lock.json';

/**
 Absolute path of the pretend machine-global plan, beside its lock as `chromapm` keeps the pair (`scope.rs`).
 */
export const FIXTURE_GLOBAL_PLAN = '/config/chromapm.plan.jsonc';

/**
 The fixed wall-clock time the fixture reads when a test does not name one.
 */
export const FIXTURE_WALL_NOW = '2026-12-21T00:14:00.000Z';
