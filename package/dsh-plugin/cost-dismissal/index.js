/**
 * Host plugin shadow-recording cost dismissals found in session thinking
 * blocks. The fold is a `ctx.sessionProjections` unit over `reasoning`
 * blocks; the records are written at `tools/pre-execute`, `tools/result`,
 * and `agent/turn-stopping`, the three points that name an intended action,
 * a completed action, and a turn that ended with no action. Records carry a
 * block hash, sentence index, and pattern id, never reasoning text, so the
 * log stays safe to keep on a machine that pushes its workspace.
 *
 * @module @monochromatic-dev/dsh-plugin-cost-dismissal
 */
import { appendFile, mkdir, open, rmdir, stat } from 'node:fs/promises';
import { homedir } from 'node:os';
import { dirname, join } from 'node:path';
import { createHash } from 'node:crypto';
import { setTimeout as delay } from 'node:timers/promises';
import { z } from 'zod';

/** Cordis plugin name. */
export const name = 'cost-dismissal';
/** The projection registry folds the thinking; without it the fiber stays pending. */
export const inject = ['sessionProjections'];

//region Patterns

/**
 * Cost vocabulary: words that put algorithmic cost in scope. Calibrated
 * against the two known dismissal blocks of Claude Code session `73f0639e`
 * and an 11-transcript negative sample; see
 * `doc/handover/superlinear-cost-dismissal-gate.md`, heading
 * `Local calibration, 2026-10-29`.
 */
const COST_TERMS = [
  'o(n', 'o(1', 'quadratic', 'superlinear', 'exponential', 'complexity',
  'nested loop', 'nested scan', 'per entry', 'per row', 'per item', 'per call',
  'n^2', 'n²', 'linear pass', 'one pass', 'accumulator', 'expensive',
  'costly', 'slowdown', 'blow up', 'blows up',
];

/**
 * Dismissal vocabulary: words that wave cost away through an input-size
 * claim or through a verdict of acceptability.
 */
const DISMISSAL_TERMS = [
  'short', 'small', 'tiny', 'few', 'little', 'negligible', 'acceptable',
  'fine', 'okay', 'realistic', 'in practice', 'typical', 'bounded',
  'limited', 'unlikely', 'won\'t matter', 'does not matter',
  'doesn\'t matter', 'not a problem', 'no problem', 'good enough', 'harmless',
];

/** Sentence-ending punctuation that closes a sentence for matching. */
const SENTENCE_END = new Set(['.', '!', '?']);

/** Whitespace characters that separate sentences after the ending punctuation. */
const WHITESPACE = new Set([' ', '\t', '\n', '\r', '\f', '\v']);

/** Pattern id recorded for a sentence that carries cost and dismissal together. */
const SIZE_DISMISSAL = 'size-dismissal';


//endregion

//region Detection

/**
 * Whether the character at one offset is whitespace; false past the end.
 *
 * @param {string} text - text to inspect
 * @param {number} offset - character offset to test
 * @returns {boolean} true when a whitespace character sits at the offset
 */
function whitespaceAt(text, offset) {
  const past = offset >= text.length;
  if (past) return false;
  return WHITESPACE.has(text.charAt(offset));
}

/**
 * Splits prose into sentences in one left-to-right pass, O(n) with O(1)
 * stack over unbounded thinking text.
 *
 * @param {string} prose - text to split
 * @returns {readonly string[]} sentences in order, without separators
 */
function sentencesOf(prose) {
  const sentences = [];
  let start = 0;
  for (let index = 0; index < prose.length; index += 1) {
    if (!SENTENCE_END.has(prose.charAt(index))) continue;
    const after = index + 1;
    const atEnd = after >= prose.length;
    const atWhitespace = whitespaceAt(prose, after);
    const closed = atEnd || atWhitespace;
    if (!closed) continue;
    sentences.push(prose.slice(start, after));
    let next = after;
    while (whitespaceAt(prose, next)) next += 1;
    index = next - 1;
    start = next;
  }
  const trailing = start < prose.length;
  if (trailing) sentences.push(prose.slice(start));
  return sentences;
}

/**
 * Whether a sentence carries any term of one vocabulary.
 *
 * @param {string} sentence - lowercased sentence under test
 * @param {readonly string[]} vocabulary - lowercase terms to look for
 * @returns {boolean} true when any term occurs in the sentence
 */
function hasTerm(sentence, vocabulary) {
  for (const term of vocabulary) {
    if (sentence.includes(term)) return true;
  }
  return false;
}

/**
 * Finds size-dismissal sentences in one thinking block. Returns hashes and
 * sentence indexes, never thinking text.
 *
 * @param {string} block - thinking text of one block
 * @returns {readonly {pattern: string, blockHash: string, sentenceIndex: number}[]} hits in sentence order
 */
export function findSizeDismissal(block) {
  const digest = createHash('sha256').update(block).digest('hex');
  const blockHash = digest.slice(0, 16);
  const hits = [];
  const sentences = sentencesOf(block);
  for (const [sentenceIndex, sentence] of sentences.entries()) {
    const lowered = sentence.toLowerCase();
    const cost = hasTerm(lowered, COST_TERMS);
    const dismissal = hasTerm(lowered, DISMISSAL_TERMS);
    if (cost && dismissal) {
      hits.push({ pattern: SIZE_DISMISSAL, blockHash, sentenceIndex });
    }
  }
  return hits;
}

//endregion

//region Shadow record

/** Environment variable overriding the shadow log path, for tests and disposable runs. */
const SHADOW_LOG_ENV = 'MONOCHROMATIC_COST_DISMISSAL_LOG';

/**
 * Bytes of the shared shadow log's tail the seen set is seeded from.
 *
 * Holds the 512 records the Claude Code handler and the Pi extension keep,
 * at the largest record measured in the incident's log (917 bytes), rounded up
 * to 512 KiB as the Pi extension's window is.
 */
const SEEN_LOG_BYTES = 524_288;

/** How long a held lock must live before it counts as abandoned by a killed process. */
const LOCK_STALE_MS = 5_000;
/** Longest total wait for the shared log lock before the section is refused. */
const LOCK_RETRY_BUDGET_MS = 10_000;
/** Pause between lock take attempts. */
const LOCK_RETRY_INTERVAL_MS = 25;

/**
 * Reads the shared log's last {@link SEEN_LOG_BYTES} bytes, dropping a partial
 * leading record, so seeding costs a fixed read whatever the log's size.
 *
 * @param {string} logPath - shadow log to read
 * @returns {Promise<readonly string[]>} the window's records, oldest first
 */
async function readShadowLogTail(logPath) {
  const handle = await open(logPath, 'r');
  let buffer;
  let size;
  let start;
  try {
    ({ size } = await handle.stat());
    start = Math.max(0, size - SEEN_LOG_BYTES);
    buffer = Buffer.alloc(size - start);
    await handle.read(buffer, 0, buffer.length, start);
  } finally {
    await handle.close();
  }
  const lines = buffer.toString('utf8').split('\n');
  return (start === 0 ? lines : lines.slice(1)).filter(function isNonEmpty(line) {
    return line !== '';
  });
}

/**
 * Runs one shadow-log section under the shared log's cross-process lock.
 *
 * The lock is `<log>.lock`, the same directory the Claude Code handler and the
 * Pi extension take. A section that cannot take it inside the retry budget is
 * refused and does not run, so no append or trim runs unlocked.
 *
 * @param {string} logPath - shadow log whose section to serialize
 * @param {() => Promise<void>} work - critical section to serialize
 * @returns {Promise<void>} resolved when the critical section finished
 */
async function withShadowLogLock(logPath, work) {
  const lockPath = `${logPath}.lock`;
  const startedAt = Date.now();
  const takeAttempt = async function takeAttempt() {
    try {
      await mkdir(lockPath);
      return true;
    } catch {
      try {
        const lockStat = await stat(lockPath);
        if ((Date.now() - lockStat.mtimeMs) > LOCK_STALE_MS) {
          await rmdir(lockPath);
        }
      } catch {
        // The lock vanished while inspected; the next attempt takes it.
      }
      return false;
    }
  };
  while ((Date.now() - startedAt) < LOCK_RETRY_BUDGET_MS) {
    if (await takeAttempt()) {
      try {
        await work();
      } finally {
        try {
          await rmdir(lockPath);
        } catch {
          // A peer already reclaimed and released the lock.
        }
      }
      return;
    }
    await delay(LOCK_RETRY_INTERVAL_MS);
  }
  throw new Error(`the shadow log lock ${lockPath} was still unavailable after ${String(LOCK_RETRY_BUDGET_MS)}ms`);
}

/**
 * Resolves the shared shadow log path; the same file the Claude Code `cccd`
 * hook writes, so one log covers both agent runtimes.
 *
 * @param {NodeJS.ProcessEnv} env - environment to read the override from
 * @returns {string} path of the append-only shadow log
 */
function shadowLogPath(env) {
  const override = env[SHADOW_LOG_ENV] ?? '';
  if (override !== '') return override;
  return join(
    homedir(), '.local', 'state', 'monochromatic', 'cost-dismissal',
    'shadow.jsonl',
  );
}

/**
 * Appends one shadow record, dropping hits an earlier record already
 * carries under the same event name. The seen set is process-local and
 * seeded once from the log tail, so per-event cost stays bounded while the
 * log grows.
 */
class ShadowWriter {
  /** @param {string} logPath - shadow log to append to */
  constructor(logPath) {
    this.logPath = logPath;
    /** @type {Set<string>} hit keys already recorded */
    this.seen = new Set();
    this.seeded = false;
  }

  /**
   * Seeds the seen set from the log tail, once per process.
   *
   * @returns {Promise<void>} resolved when the seed finished or failed softly
   */
  async seed() {
    if (this.seeded) return;
    this.seeded = true;
    try {
      for (const line of await readShadowLogTail(this.logPath)) {
        let record;
        try {
          record = JSON.parse(line);
        } catch {
          continue;
        }
        for (const hit of record.hits ?? []) {
          this.seen.add(`${hit.blockHash}:${hit.sentenceIndex}:${hit.pattern}:${record.hookEvent}`);
        }
      }
    } catch {
      // No log yet; the seen set stays empty.
    }
  }

  /**
   * Appends one record carrying only the hits new under this event.
   *
   * @param {object} record - record metadata and the session's hits
   * @returns {Promise<void>} resolved when the record was appended
   */
  async append(record) {
    await this.seed();
    await mkdir(dirname(this.logPath), { recursive: true });
    await withShadowLogLock(this.logPath, async () => {
      const fresh = [];
      for (const hit of record.hits) {
        const key = `${hit.blockHash}:${hit.sentenceIndex}:${hit.pattern}:${record.hookEvent}`;
        if (this.seen.has(key)) continue;
        this.seen.add(key);
        fresh.push(hit);
      }
      await appendFile(
        this.logPath,
        `${JSON.stringify({ ...record, hits: fresh })}\n`,
        'utf8',
      );
    });
  }
}

//endregion

//region Projection

/** Zod schema of the folded state: plain JSON, persisted between runs. */
const stateSchema = z.object({
  /** Assistant text units folded so far: reasoning and visible text alike. */
  textBlocks: z.number().int().nonnegative(),
  /** Hits folded so far, in block order. */
  hits: z.array(
    z.object({
      pattern: z.literal(SIZE_DISMISSAL),
      blockHash: z.string(),
      sentenceIndex: z.number().int().nonnegative(),
    }),
  ),
});

/**
 * @typedef {object} DismissalHit
 * @property {string} pattern - pattern the sentence matches
 * @property {string} blockHash - short hash of the text unit
 * @property {number} sentenceIndex - zero-based sentence index in the unit
 */

/**
 * @typedef {object} DismissalState
 * @property {number} textBlocks - assistant text units folded so far
 * @property {DismissalHit[]} hits - hits folded so far, in block order
 */

/**
 * Pure fold over one committed session event: every assistant prose block
 * (reasoning and visible text alike) contributes hits and a count,
 * everything else returns the same reference so unchanged state costs
 * nothing downstream. The detector measures overall dismissals,
 * so a runtime without thinking summaries is covered by its text.
 *
 * @param {DismissalState} state - state covering all prior events
 * @param {{type: string, seq?: number, data: {message?: {content?: unknown}, [key: string]: unknown}}} event - next committed session event
 * @returns {DismissalState} the next state, or the same reference when the event is not this unit's
 */
function foldDismissal(state, event) {
  if (event.type !== 'assistant/message') return state;
  const content = event.data.message?.content;
  if (!Array.isArray(content)) return state;
  let textBlocks = state.textBlocks;
  let hits = state.hits;
  for (const block of content) {
    const typed = /** @type {{type?: string, text?: string}} */ (block);
    const isProse = typed.type === 'reasoning' || typed.type === 'text';
    if (!isProse) continue;
    textBlocks += 1;
    const found = findSizeDismissal(typed.text ?? '');
    if (found.length > 0) hits = [...hits, ...found];
  }
  if (textBlocks === state.textBlocks) return state;
  return { textBlocks, hits };
}

/** The `costDismissal` unit registered on `ctx.sessionProjections`. */
export const costDismissalProjection = {
  key: 'costDismissal',
  stateVersion: 2,
  stateSchema,
  init: () => ({ textBlocks: 0, hits: [] }),
  apply: foldDismissal,
};

//endregion

//region Plugin

/**
 * Registers the projection unit and the three recording points. Each
 * listener records and changes nothing: shadow semantics, so no tool call
 * is denied and no turn is held.
 *
 * @param {import('@deepseek-ai/cordis').Context} ctx - registrant context
 * @returns {void} nothing
 */
export function apply(ctx) {
  ctx.sessionProjections.register(costDismissalProjection);
  const writer = new ShadowWriter(shadowLogPath(process.env));

  /**
   * Records one event's view of the session's hits.
   *
   * @param {string} hookEvent - event name that produced the observation
   * @param {import('@deepseek-ai/dsh-agent').Agent} agent - agent whose session is folded
   * @param {string} [toolName] - tool the dismissal preceded
   * @param {string} [toolUseId] - identifier of the tool call
   * @returns {Promise<void>} resolved when the record was appended
   */
  const record = async (hookEvent, agent, toolName, toolUseId) => {
    try {
      const state = ctx.sessionProjections.stateOf(agent.session, 'costDismissal');
      if (state === undefined) return;
      await writer.append({
        sessionId: agent.id,
        time: new Date().toISOString(),
        hookEvent,
        ...(toolName === undefined ? {} : { toolName }),
        ...(toolUseId === undefined ? {} : { toolUseId }),
        textBlocks: state.textBlocks,
        hits: state.hits,
      });
    } catch {
      // A shadow record that cannot be written must not fail the step.
    }
  };

  ctx.on('tools/pre-execute', (exec, next) => {
    const agent = exec.agent;
    if (agent !== undefined) {
      void record('tools/pre-execute', agent, exec.name, exec.callId);
    }
    return next();
  });
  ctx.on('tools/result', (exec) => {
    const agent = exec.agent;
    if (agent !== undefined) {
      void record('tools/result', agent, exec.name, exec.callId);
    }
    return undefined;
  });
  ctx.on('agent/turn-stopping', async (payload) => {
    await record('agent/turn-stopping', payload.agent);
    return undefined;
  });
}

//endregion

// Kept exports for this package's unit suite, which checks the bounded seed
// read and its window without waiting on a host event timing (XPT).
export { readShadowLogTail, SEEN_LOG_BYTES };
