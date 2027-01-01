/**
 Generation limits shared by visible agent launches. A fresh Pi chain and a
 fresh Claude chain each have their own counter. A child inherits both and
 advances only the counter of the program being launched.
 */

//region Guard settings

/**
 Per-product marker names are part of the environment inherited by the launcher.
 */
export const SPAWN_COUNTERS: Readonly<Record<'pi' | 'claude', string>> = {
  pi: 'PI_SPAWN_DEPTH',
  claude: 'CLAUDE_SPAWN_DEPTH',
};

/**
 Common override for the maximum generation number in either chain.
 */
export const MAX_SPAWN_DEPTH_ENV = 'MONOCHROMATIC_SPAWN_MAX_DEPTH' as const;

/**
 The project chose the Claude limit for both products on 2026-12-21.
 See doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md.
 */
export const DEFAULT_MAX_SPAWN_DEPTH = 3;

/**
 A malformed counter cannot reset the chain to the first generation.
 */
const UNREADABLE_SPAWN_DEPTH: unique symbol = Symbol('agent-spawn/generation-marker-could-not-be-read',);

/**
 Read the depth marker, counting an empty or unset value as the root.

 @param rawSetting - value inherited from the parent process

 @returns generation or unreadable marker for a malformed count

 @example
 ```ts
 spawnDepth('2');
 ```
 */
export function spawnDepth(rawSetting: string,): number | typeof UNREADABLE_SPAWN_DEPTH {
  /**
   Ignore surrounding whitespace in an exported setting.
   */
  const trimmed = rawSetting.trim();
  if (trimmed === '') return 0;
  /**
   Unsafe integer increments could leave a chain stuck at the same depth.
   */
  const parsed = Number(trimmed,);
  if ((!Number.isSafeInteger(parsed,)) || (parsed < 0))
    return UNREADABLE_SPAWN_DEPTH;
  return parsed;
}

/**
 Invalid overrides preserve the configured project default.

 @param rawSetting - text from the common maximum depth variable

 @returns maximum generation that can start a new terminal

 @example
 ```ts
 maxSpawnDepth('');
 ```
 */
export function maxSpawnDepth(rawSetting: string,): number {
  /**
   A valid positive integer cannot silently remove the guard.
   */
  const parsed = Number(rawSetting.trim(),);
  if ((!Number.isSafeInteger(parsed,)) || (parsed < 1))
    return DEFAULT_MAX_SPAWN_DEPTH;
  return parsed;
}

//endregion Guard settings

//region Decision before any state write

/**
 Generation to pass to a permitted child.
 */
export type SpawnAllowed = { readonly childDepth: number; };

/**
 User-facing explanation of an invalid or exhausted generation counter.
 */
export type SpawnRefused = { readonly diagnostic: string; };

/**
 Deciding whether to create another session precedes the attempt to start it.
 */
export type SpawnChainDecision = SpawnAllowed | SpawnRefused;

/**
 Check the calling session before writing a record or opening a terminal.

 @param product - child program selecting the inherited counter

 @param env - caller environment for this request

 @returns next generation or the explanation of a refusal

 @example
 ```ts
 spawnChainDecision({ product: 'pi', env: process.env });
 ```
 */
export function spawnChainDecision({
  product,
  env,
}: {
  readonly product: keyof typeof SPAWN_COUNTERS;
  readonly env: Readonly<NodeJS.ProcessEnv>;
},): SpawnChainDecision {
  /**
   Marker associated with this product alone.
   */
  const counter = SPAWN_COUNTERS[product];
  /**
   Use the actual command in diagnostics.
   */
  const command = `spawn-${product}`;
  /**
   Retain the original spelling for a malformed depth.
   */
  const rawDepth = env[counter] ?? '';
  /**
   Generation of the session that issued the request.
   */
  const depth = spawnDepth(rawDepth,);
  /**
   The override follows the same rules in both CLIs.
   */
  const limit = maxSpawnDepth(env[MAX_SPAWN_DEPTH_ENV] ?? '',);
  if (depth === UNREADABLE_SPAWN_DEPTH) {
    return {
      diagnostic: [
        `${command}: refusing to spawn: ${counter} holds ${JSON.stringify(rawDepth,)},`,
        'which is not a count of spawn generations, so the recursion guard cannot',
        'tell how deep this chain is. No terminal was opened.',
        `Unset ${counter} in the shell that runs ${command}. The CLI sets it`,
        'itself on the sessions it launches.',
      ].join(' ',),
    };
  }
  if (depth >= limit) {
    return {
      diagnostic: [
        `${command}: refusing to spawn: this session is ${String(depth,)} spawn generations deep`,
        `and the limit is ${String(limit,)}. No terminal was opened.`,
        'The limit applies to each chain. A parent may still launch multiple children.',
        `Raise the limit with ${MAX_SPAWN_DEPTH_ENV}=<generations> in the environment`,
        'of the session that spawns, or do the work in this session.',
      ].join(' ',),
    };
  }
  return { childDepth: depth + 1, };
}

//endregion Decision before any state write
