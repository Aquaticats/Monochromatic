/**
 * Cross-process lock around the shared shadow log's read, deduplicate and append
 * section. The lock is a directory `<log>.lock` holding an owner record of the
 * process that took it. A lock is taken over only when that process is proven
 * gone, never because the lock looks old, and a removal moves the directory
 * aside and checks it is still the judged one before discarding it.
 *
 * The inode number alone does not tell two entries apart: a file system such as
 * ext4 hands a removed directory's number to the next one made, and a peer's lock
 * has no owner record between its `mkdir` and that write. Its modification time
 * does, and renaming an entry leaves that time as it was.
 *
 * @module @monochromatic-dev/dsh-plugin-cost-dismissal/shadow-log-lock
 */

const { randomUUID } = require('node:crypto');
const {
  link,
  lstat,
  mkdir,
  readFile,
  rename,
  rm,
  stat,
  unlink,
  writeFile,
} = require('node:fs/promises');
const { join } = require('node:path');
const { setTimeout: delay } = require('node:timers/promises');

const {
  createSelfOwnerRecord,
  holderState,
  isErrnoCode,
  OWNER_FILE_NAME,
  parseOwnerRecord,
  sameOwnerRecord,
} = require('./shadow-log-lock-owner.cjs');

/** Age past which an ownerless legacy lock directory counts as abandoned. */
const LOCK_STALE_MS = 5_000;
/** Longest total wait for the lock before the section is refused. */
const LOCK_RETRY_BUDGET_MS = 10_000;
/** Pause between lock take attempts. */
const LOCK_RETRY_INTERVAL_MS = 25;

/**
 * Reads one text file, answering undefined when unreadable.
 *
 * @param {string} path - file path
 * @returns {Promise<string | undefined>} file text, or undefined
 */
async function readOptionalText(path) {
  try {
    return await readFile(path, 'utf8');
  } catch {
    return undefined;
  }
}

/**
 * Path of the owner record inside one lock directory.
 *
 * @param {string} lockPath - lock directory path
 * @returns {string} owner record path
 */
function ownerPathFor(lockPath) {
  return join(lockPath, OWNER_FILE_NAME);
}

/**
 * Reads the owner record of a lock directory, or undefined when absent.
 *
 * @param {string} lockPath - lock directory
 * @returns {Promise<object | undefined>} owner record
 */
async function readOwnerRecord(lockPath) {
  const text = await readOptionalText(ownerPathFor(lockPath));
  return text === undefined ? undefined : parseOwnerRecord(text);
}

/**
 * Reads one takeover record file, or undefined when absent.
 *
 * @param {string} path - takeover record path
 * @returns {Promise<object | undefined>} owner record
 */
async function readTakeoverRecord(path) {
  const text = await readOptionalText(path);
  return text === undefined ? undefined : parseOwnerRecord(text);
}

/**
 * Creates a lock directory holding one owner record.
 *
 * @param {string} lockPath - lock directory to create
 * @param {object} owner - record to write
 * @returns {Promise<boolean>} whether this call created the directory
 */
async function takeDirectoryLock(lockPath, owner) {
  try {
    await mkdir(lockPath);
  } catch {
    return false;
  }
  try {
    await writeFile(ownerPathFor(lockPath), `${JSON.stringify(owner)}\n`, {
      encoding: 'utf8',
      flag: 'wx',
      mode: 0o600,
    });
    return true;
  } catch {
    return false;
  }
}

/**
 * Creates a takeover record atomically at one path.
 *
 * @param {string} path - path to create
 * @param {object} owner - record to write
 * @returns {Promise<boolean>} whether this call created the path
 */
async function createExclusiveRecord(path, owner) {
  const temporary = `${path}.${String(process.pid)}-${randomUUID()}.tmp`;
  await writeFile(temporary, `${JSON.stringify(owner)}\n`, {
    encoding: 'utf8',
    flag: 'wx',
    mode: 0o600,
  });
  try {
    await link(temporary, path);
    return true;
  } catch (error) {
    if (isErrnoCode(error, 'EEXIST')) return false;
    throw error;
  } finally {
    try {
      await unlink(temporary);
    } catch {
      // A leftover temporary record is harmless and never changes a take verdict.
    }
  }
}

/**
 * Inspects a lock directory and judges whether its holder is alive, gone or unknown.
 *
 * @param {string} lockPath - lock directory
 * @param {number} staleMs - age bound for ownerless legacy directories
 * @returns {Promise<object>} inspection result
 */
async function inspectLock(lockPath, staleMs) {
  let lockStat;
  try {
    lockStat = await lstat(lockPath);
  } catch (error) {
    if (isErrnoCode(error, 'ENOENT')) return { shape: 'absent' };
    return { shape: 'unknown' };
  }
  if (!lockStat.isDirectory()) return { shape: 'unknown' };
  const owner = await readOwnerRecord(lockPath);
  if (owner === undefined) {
    const age = Date.now() - lockStat.mtimeMs;
    return {
      shape: age > staleMs ? 'gone' : 'held',
      ino: lockStat.ino,
      dev: lockStat.dev,
      mtimeMs: lockStat.mtimeMs,
    };
  }
  const state = await holderState(owner);
  if (state === 'unknown') return { shape: 'unknown' };
  return {
    shape: state === 'gone' ? 'gone' : 'held',
    owner,
    ino: lockStat.ino,
    dev: lockStat.dev,
    mtimeMs: lockStat.mtimeMs,
  };
}

/**
 * Inspects a takeover record file and judges whether its owner is alive or gone.
 *
 * @param {string} takeoverPath - takeover record path
 * @returns {Promise<object>} inspection result
 */
async function inspectTakeover(takeoverPath) {
  let stats;
  try {
    stats = await lstat(takeoverPath);
  } catch (error) {
    if (isErrnoCode(error, 'ENOENT')) return { shape: 'absent' };
    return { shape: 'unknown' };
  }
  if (!stats.isFile()) return { shape: 'unknown' };
  const owner = await readTakeoverRecord(takeoverPath);
  if (owner === undefined) return { shape: 'unknown' };
  const state = await holderState(owner);
  if (state === 'unknown') return { shape: 'unknown' };
  return {
    shape: state === 'gone' ? 'gone' : 'held',
    owner,
    ino: stats.ino,
    dev: stats.dev,
    mtimeMs: stats.mtimeMs,
  };
}

/**
 * Removes one private aside entry after a conditional comparison.
 *
 * @param {string} aside - private sibling path
 * @param {'lock' | 'takeover'} kind - entry kind
 * @returns {Promise<void>} resolved when discarded
 */
async function discardAside(aside, kind) {
  try {
    if (kind === 'lock') await rm(aside, { recursive: true, force: true });
    else await unlink(aside);
  } catch {
    // The aside entry is already gone.
  }
}

/**
 * Inspects the entry moved aside, discarding it when it cannot be read.
 *
 * @param {string} aside - private sibling path
 * @param {'lock' | 'takeover'} kind - entry kind
 * @returns {Promise<object | undefined>} metadata, or undefined
 */
async function inspectMovedAside(aside, kind) {
  try {
    return await lstat(aside);
  } catch {
    await discardAside(aside, kind);
    return undefined;
  }
}

/**
 * Puts an entry moved aside back when it was not the judged one.
 *
 * @param {string} aside - private sibling path
 * @param {string} path - original lock path
 * @param {'lock' | 'takeover'} kind - entry kind
 * @returns {Promise<void>} resolved when restored or left aside
 */
async function restoreAside(aside, path, kind) {
  if (kind === 'takeover') {
    try {
      await link(aside, path);
      await unlink(aside);
    } catch {
      await discardAside(aside, kind);
    }
    return;
  }
  try {
    await rename(aside, path);
  } catch {
    // Another writer created a fresh lock at the path, so the judged stale one is gone.
  }
}

/**
 * Removes one judged entry only if it is still the judged one.
 *
 * @param {string} path - path holding the entry
 * @param {'lock' | 'takeover'} kind - entry kind
 * @param {object} expected - inode, device, modification time and owner record judged gone
 * @returns {Promise<boolean>} whether the judged entry was removed
 */
async function removeJudgedEntry(path, kind, expected) {
  const aside = `${path}.${String(process.pid)}-${randomUUID()}.removed`;
  try {
    await rename(path, aside);
  } catch (error) {
    if (isErrnoCode(error, 'ENOENT')) return false;
    throw error;
  }
  const moved = await inspectMovedAside(aside, kind);
  if (moved === undefined) return false;
  const movedOwner = kind === 'lock'
    ? await readOwnerRecord(aside)
    : await readTakeoverRecord(aside);
  const matched = moved.ino === expected.ino
    && moved.dev === expected.dev
    && moved.mtimeMs === expected.mtimeMs
    && sameOwnerRecord(movedOwner, expected.owner);
  if (matched) {
    await discardAside(aside, kind);
    return true;
  }
  await restoreAside(aside, path, kind);
  return false;
}

/**
 * Claims the right to take one dead lock over.
 *
 * @param {string} takeoverPath - takeover arbitration path
 * @param {string} lockPath - lock path being taken over
 * @param {object} owner - taker's record
 * @returns {Promise<boolean>} whether this caller may proceed
 */
async function claimTakeover(takeoverPath, lockPath, owner) {
  if (await createExclusiveRecord(takeoverPath, owner)) return true;
  const existing = await inspectTakeover(takeoverPath);
  if (existing.shape === 'absent' || existing.shape === 'held') return false;
  if (existing.shape !== 'gone' || existing.owner === undefined) return false;
  if (!(await removeJudgedEntry(takeoverPath, 'takeover', existing))) return false;
  return await createExclusiveRecord(takeoverPath, owner);
}

/**
 * Drops the takeover record this caller wrote once its lock is settled.
 *
 * @param {string} takeoverPath - takeover arbitration path
 * @param {object} owner - taker's record
 * @returns {Promise<void>} resolved when dropped
 */
async function dropTakeover(takeoverPath, owner) {
  const current = await readTakeoverRecord(takeoverPath);
  if (!sameOwnerRecord(current, owner)) return;
  try {
    await unlink(takeoverPath);
  } catch {
    // An abandoned takeover record is cleared by the next taker once proven gone.
  }
}

/**
 * Releases one takeover record when its scope exits.
 *
 * @param {string} takeoverPath - takeover arbitration path
 * @param {object} owner - taker's record
 * @returns {{[Symbol.asyncDispose]: () => Promise<void>}} disposable handle
 */
function createTakeoverHandle(takeoverPath, owner) {
  return {
    async [Symbol.asyncDispose]() {
      await dropTakeover(takeoverPath, owner);
    },
  };
}

/**
 * Releases one held lock when its scope exits.
 *
 * @param {string} lockPath - lock directory
 * @param {object} owner - record this holding wrote
 * @returns {{[Symbol.asyncDispose]: () => Promise<void>}} disposable handle
 */
function createReleaseHandle(lockPath, owner) {
  return {
    async [Symbol.asyncDispose]() {
      try {
        const lockStat = await lstat(lockPath);
        const current = await readOwnerRecord(lockPath);
        if (!sameOwnerRecord(current, owner)) return;
        await removeJudgedEntry(lockPath, 'lock', {
          ino: lockStat.ino,
          dev: lockStat.dev,
          mtimeMs: lockStat.mtimeMs,
          owner,
        });
      } catch {
        // The lock was already gone.
      }
    },
  };
}

/**
 * Replaces one lock whose holder is proven gone.
 *
 * @param {string} lockPath - lock path to take over
 * @param {object} inspection - inspection that proved the holder gone
 * @param {object} owner - taker's record
 * @param {number} staleMs - age bound for ownerless legacy directories
 * @returns {Promise<boolean>} whether the takeover landed
 */
async function takeOver(lockPath, inspection, owner, staleMs) {
  const takeoverPath = `${lockPath}.takeover`;
  if (!(await claimTakeover(takeoverPath, lockPath, owner))) return false;
  await using _takeover = createTakeoverHandle(takeoverPath, owner);
  const current = await inspectLock(lockPath, staleMs);
  if (current.shape !== 'gone') return false;
  if (current.ino !== inspection.ino || current.dev !== inspection.dev || current.mtimeMs !== inspection.mtimeMs) {
    return false;
  }
  if (!sameOwnerRecord(current.owner, inspection.owner)) return false;
  if (!(await removeJudgedEntry(lockPath, 'lock', current))) return false;
  return await takeDirectoryLock(lockPath, owner);
}

/**
 * Attempts once to take the lock or take over one whose holder is proven gone.
 *
 * @param {string} lockPath - lock directory
 * @param {object} owner - record this attempt writes
 * @param {number} staleMs - age bound for ownerless legacy directories
 * @returns {Promise<boolean>} whether this attempt holds the lock
 */
async function tryTakeLock(lockPath, owner, staleMs) {
  if (await takeDirectoryLock(lockPath, owner)) return true;
  const inspection = await inspectLock(lockPath, staleMs);
  if (inspection.shape !== 'gone') return false;
  return await takeOver(lockPath, inspection, owner, staleMs);
}

/**
 * Runs one shadow-log section under the shared log's cross-process lock.
 *
 * The lock is `<log>.lock`, the same directory lock the Claude Code handler and
 * Pi extension take. A section that cannot take it inside the retry budget is
 * refused and does not run, so no append or trim runs unlocked.
 *
 * @param {string} logPath - shadow log whose section to serialize
 * @param {() => Promise<void>} work - critical section to serialize
 * @param {{staleMs?: number, retryBudgetMs?: number, retryIntervalMs?: number}} [bounds] - timing bounds for tests
 * @returns {Promise<void>} resolved when the critical section finished
 */
async function withShadowLogLock(logPath, work, bounds = {}) {
  const staleMs = bounds.staleMs ?? LOCK_STALE_MS;
  const retryBudgetMs = bounds.retryBudgetMs ?? LOCK_RETRY_BUDGET_MS;
  const retryIntervalMs = bounds.retryIntervalMs ?? LOCK_RETRY_INTERVAL_MS;
  const lockPath = `${logPath}.lock`;
  const startedAt = Date.now();
  const owner = await createSelfOwnerRecord();
  while ((Date.now() - startedAt) < retryBudgetMs) {
    if (await tryTakeLock(lockPath, owner, staleMs)) {
      await using _release = createReleaseHandle(lockPath, owner);
      await work();
      return;
    }
    await delay(retryIntervalMs);
  }
  throw new Error(`the shadow log lock ${lockPath} was still unavailable after ${String(retryBudgetMs)}ms`);
}

module.exports.removeJudgedEntry = removeJudgedEntry;
module.exports.withShadowLogLock = withShadowLogLock;
