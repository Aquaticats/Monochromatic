/**
 * Process identity stored in a cost-dismissal shadow log lock directory. A lock
 * is taken over only when the recorded process is proven gone, never on age.
 *
 * @module @monochromatic-dev/dsh-plugin-cost-dismissal/shadow-log-lock-owner
 */

const { randomUUID } = require('node:crypto');
const { readFile, stat } = require('node:fs/promises');

/** Format marker of an owner record this module wrote. */
const LOCK_OWNER_FORMAT = 'cost-dismissal-log-lock/1';
/** Name of the owner record file inside one lock directory. */
const OWNER_FILE_NAME = 'owner.json';
/** Kernel stat line of this process, whose fields give state and start tick. */
const PROC_SELF_STAT = '/proc/self/stat';
/** Boot identity, so a record from an earlier boot names no live process. */
const PROC_BOOT_ID = '/proc/sys/kernel/random/boot_id';
/** PID namespace inode, which every process in one namespace reports alike. */
const PROC_SELF_PID_NAMESPACE = '/proc/self/ns/pid';
/** Process states that mean the process occupies no instruction any more. */
const DEAD_PROCESS_STATES = new Set(['X', 'x', 'Z']);
/** Zero-based start tick field after the command field of a stat line. */
const START_TICKS_FIELD = 19;

/**
 * Whether a caught error carries one errno code.
 *
 * @param {unknown} error - caught value
 * @param {string} code - expected errno code
 * @returns {boolean} whether the error has that code
 */
function isErrnoCode(error, code) {
  return typeof error === 'object' && error !== null && error.code === code;
}

/**
 * Whether a parsed JSON value is a non-null object whose fields can be read.
 *
 * @param {unknown} value - value under test
 * @returns {boolean} whether the value is an object
 */
function isObject(value) {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/**
 * Parses one owner record from its file text.
 *
 * @param {string} text - owner record text
 * @returns {object | undefined} parsed owner record, or undefined
 */
function parseOwnerRecord(text) {
  let parsed;
  try {
    parsed = JSON.parse(text);
  } catch {
    return undefined;
  }
  if (!isObject(parsed)) return undefined;
  if (parsed.format !== LOCK_OWNER_FORMAT) return undefined;
  if (!Number.isInteger(parsed.pid) || parsed.pid <= 0) return undefined;
  if (typeof parsed.nonce !== 'string') return undefined;
  const record = { format: LOCK_OWNER_FORMAT, pid: parsed.pid, nonce: parsed.nonce };
  if (typeof parsed.startTicks === 'number') record.startTicks = parsed.startTicks;
  if (typeof parsed.boot === 'string') record.boot = parsed.boot;
  if (Number.isInteger(parsed.ns)) record.ns = parsed.ns;
  return record;
}

/**
 * Whether two owner records describe the same holding, treating two absent records as equal.
 *
 * @param {object | undefined} left - first record
 * @param {object | undefined} right - second record
 * @returns {boolean} whether they match
 */
function sameOwnerRecord(left, right) {
  if (left === undefined && right === undefined) return true;
  if (left === undefined || right === undefined) return false;
  return left.pid === right.pid
    && left.startTicks === right.startTicks
    && left.boot === right.boot
    && left.ns === right.ns
    && left.nonce === right.nonce;
}

/**
 * Parses state and start tick from one `/proc/<pid>/stat` line.
 *
 * @param {string} text - stat file text
 * @returns {{processState: string, startTicks?: number} | undefined} identity, or undefined
 */
function identityFromStat(text) {
  const close = text.lastIndexOf(')');
  if (close === -1) return undefined;
  const fields = text.slice(close + 2).split(' ');
  const processState = fields[0];
  if (processState === undefined || processState === '') return undefined;
  const startTicks = Number(fields[START_TICKS_FIELD]);
  return Number.isFinite(startTicks)
    ? { processState, startTicks }
    : { processState };
}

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
 * Reads this boot's id, or undefined when unavailable.
 *
 * @returns {Promise<string | undefined>} boot id
 */
async function bootIdentity() {
  const text = await readOptionalText(PROC_BOOT_ID);
  if (text === undefined) return undefined;
  const trimmed = text.trim();
  return trimmed === '' ? undefined : trimmed;
}

/**
 * Reads the inode of one PID namespace path, or undefined when unavailable.
 *
 * @param {string} path - namespace path
 * @returns {Promise<number | undefined>} namespace inode
 */
async function pidNamespaceAt(path) {
  try {
    return (await stat(path)).ino;
  } catch {
    return undefined;
  }
}

/**
 * Observes one process as this PID namespace sees it.
 *
 * @param {number} pid - process number
 * @returns {Promise<{kind: 'gone' | 'alive' | 'unknown', startTicks?: number}>} observation
 */
async function processIdentityOf(pid) {
  if (!Number.isInteger(pid) || pid <= 0) return { kind: 'gone' };
  try {
    const text = await readFile(`/proc/${String(pid)}/stat`, 'utf8');
    const identity = identityFromStat(text);
    if (identity === undefined) return { kind: 'unknown' };
    if (DEAD_PROCESS_STATES.has(identity.processState)) return { kind: 'gone' };
    return {
      kind: 'alive',
      ...(identity.startTicks === undefined ? {} : { startTicks: identity.startTicks }),
    };
  } catch (error) {
    if (isErrnoCode(error, 'ENOENT') || isErrnoCode(error, 'ESRCH')) return { kind: 'gone' };
    return { kind: 'unknown' };
  }
}

/**
 * Builds the record this process writes when it takes a lock.
 *
 * @returns {Promise<object>} fresh owner record
 */
async function createSelfOwnerRecord() {
  const record = {
    format: LOCK_OWNER_FORMAT,
    pid: process.pid,
    nonce: randomUUID(),
  };
  const ownText = await readOptionalText(PROC_SELF_STAT);
  const ownIdentity = ownText === undefined ? undefined : identityFromStat(ownText);
  if (ownIdentity?.startTicks !== undefined) record.startTicks = ownIdentity.startTicks;
  const boot = await bootIdentity();
  if (boot !== undefined) record.boot = boot;
  const ns = await pidNamespaceAt(PROC_SELF_PID_NAMESPACE);
  if (ns !== undefined) record.ns = ns;
  return record;
}

/**
 * What this process can tell about the holder a record names.
 *
 * @param {object} record - owner record
 * @returns {Promise<'gone' | 'alive' | 'unknown'>} proven gone, alive, or unknown
 */
async function holderState(record) {
  const currentBoot = await bootIdentity();
  if (record.boot !== undefined && currentBoot !== undefined && record.boot !== currentBoot) return 'gone';
  if (record.ns === undefined) return 'unknown';
  const ownNamespace = await pidNamespaceAt(PROC_SELF_PID_NAMESPACE);
  if (ownNamespace === undefined) return 'unknown';
  if (record.ns !== ownNamespace) return 'unknown';
  const observation = await processIdentityOf(record.pid);
  if (observation.kind === 'gone') return 'gone';
  if (observation.kind === 'unknown') return 'unknown';
  if (record.startTicks === undefined || observation.startTicks === undefined) return 'unknown';
  return observation.startTicks === record.startTicks ? 'alive' : 'gone';
}

module.exports = {
  createSelfOwnerRecord,
  holderState,
  isErrnoCode,
  OWNER_FILE_NAME,
  parseOwnerRecord,
  sameOwnerRecord,
};
