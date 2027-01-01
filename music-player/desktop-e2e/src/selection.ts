/**
 Which checks and which sessions a run includes, given the optional `E2E_ONLY` filter.
 
 The suite runs in several app sessions (the wide window, the narrow window, the folder dialog, the Auto-play on select
 setting over a restart, the Text size setting over a restart, quitting, the states sessions on small libraries, and
 the visual and ring sessions per color scheme and accent for the screenshots). A filter names a check id, or a group
 prefix; this module decides which sessions a filter needs and whether one check passes the filter.
 
 @example
 ```ts
 import { sessionsFor, } from './selection.ts';
 
 sessionsFor({ only: 'folded', },); // ['narrow']
 ```
 
 @packageDocumentation
 */

/**
 The sessions of a run, in the order they run.
 */
export type SessionName = 'auto-play' | 'dialog' | 'ffprobe' | 'memory' | 'merged' | 'music-folder-cache' | 'narrow' | 'quit' | 'states' | 'text-size' | 'visual' | 'wide';

/**
 The group prefixes that bring a session into a filtered run.
 */
export type SessionRule = {
  readonly name: SessionName;
  readonly prefixes: readonly string[];
};

/**
 The rule of every session. An empty filter includes all of them.
 */
export const SESSION_RULES: readonly SessionRule[] = [
  {
    name: 'wide',
    prefixes: [
      'start',
      'focus',
      'playback',
      'browse',
      'folder-list',
      'track-list',
      'row',
      'search',
      'double-shift',
      'settings',
      'badges',
      'play',
      'mode',
      'seek',
      'audio',
      'track',
      'tooltip',
      'menu',
      'click-through',
      'lists',
      'layout',
    ],
  },
  {
    name: 'narrow',
    prefixes: [
      'folded',
      'editor-page',
      'click-through',
    ],
  },
  {
    name: 'dialog',
    prefixes: ['dialog',],
  },
  {
    name: 'auto-play',
    prefixes: ['auto-play',],
  },
  {
    name: 'text-size',
    prefixes: ['text-size',],
  },
  {
    name: 'memory',
    prefixes: ['memory',],
  },
  {
    name: 'quit',
    prefixes: ['quit',],
  },
  {
    name: 'states',
    prefixes: ['states',],
  },
  {
    name: 'visual',
    prefixes: ['visual',],
  },
  {
    name: 'music-folder-cache',
    prefixes: ['music-folder-cache',],
  },
  {
    name: 'merged',
    prefixes: ['merged',],
  },
  {
    name: 'ffprobe',
    prefixes: ['ffprobe',],
  },
];

/**
 Lists the sessions a filter needs.
 
 @param only - the filter; empty for none
 
 @returns the names of the sessions to run, in run order
 
 @example
 ```ts
 sessionsFor({ only: '', },); // every session
 ```
 */
export function sessionsFor(
  {
    only,
  }: {
    readonly only: string;
  },
): readonly SessionName[] {
  return SESSION_RULES
    .filter(function isNeeded(rule,): boolean {
      return (only === '')
        || rule.prefixes
          .some(function startsWithPrefix(prefix,): boolean {
            return only.startsWith(prefix,);
          },);
    },)
    .map(function nameOf(rule,): SessionName {
      return rule.name;
    },);
}

/**
 Decides whether one check passes the filter: its id or its group contains the filter text.
 
 @param only - the filter; empty for none
 
 @param id - the check id
 
 @param group - the group the check belongs to
 
 @returns whether the check runs
 
 @example
 ```ts
 isSelected({ only: 'seek', id: 'seek/alt-left', group: 'playback', },); // true
 ```
 */
export function isSelected(
  {
    only,
    id,
    group,
  }: {
    readonly group: string;
    readonly id: string;
    readonly only: string;
  },
): boolean {
  return (only === '') || id.includes(only,)
    || group.includes(only,);
}
