/**
 The words a held family is said in: what was kept, what each package around it asks for, and what would end the hold.

 The sentence is written for someone who has never heard of a peer dependency: it names the packages, says what each of
 them needs in pnpm's own ranges, says which version the update kept and that everything else landed, and says what would
 make the hold unnecessary. It leads with those four things because a desktop notification keeps a thousand characters and
 the journal keeps all of it.

 @module
 */

import type { HeldPackage, } from './daily-update-catalog-hold.ts';
import {
  type PeerConflict,
  wishes,
} from './daily-update-peer-conflict.ts';

//region Reading the block as two sides

/**
 One side of a conflict: packages that need the same things, and what they need.
 */
export type Side = {
  /**
   Packages on this side, as `name@version`, in the block's order.
   */
  readonly wanters: readonly string[];
  /**
   What they need, in the block's order, as `peer range` pairs without repetition.
   */
  readonly needs: readonly {
    readonly peer: string;
    readonly range: string
  }[];
};

/**
 Groups a block's packages by what they need, so a sentence can say each side once instead of one clause per package.

 @param conflict - the block pnpm printed

 @returns one entry per distinct set of needs, in the order the block first names them

 @example
 ```ts
 sidesOf(conflict).length; // 2, the packages wanting luma.gl 10 and the packages wanting luma.gl 9.4
 ```
 */
export function sidesOf(conflict: PeerConflict,): readonly Side[] {
  /**
   What each package needs, keyed by the package as the block wrote it.
   */
  const needsByWanter = new Map<string, {
    peer: string;
    range: string
  }[]>();
  for (const wish of wishes(conflict,)) {
    for (const wanter of wish.wanters) {
      /**
       What this package needs so far.
       */
      const needs = needsByWanter.get(wanter,);
      /**
       The pair this wish adds.
       */
      const need = {
        peer: wish.peer,
        range: wish.range,
      };
      if (needs === undefined) {
        needsByWanter.set(
          wanter,
          [need,],
        );
        continue;
      }
      if (!needs.some(function alreadySaid(candidate: Readonly<{
        peer: string;
        range: string
      }>,) {
        return (candidate.peer === need.peer) && (candidate.range === need.range);
      },))
        needs.push(need,);
    }
  }
  /**
   Sides, keyed by the needs they share, so two packages needing the same things are said once.
   */
  const sides = new Map<string, {
    wanters: string[];
    needs: {
      peer: string;
      range: string
    }[]
  }>();
  for (const [wanter, needs,] of needsByWanter) {
    /**
     Key of the need set, which is what makes two packages one side.
     */
    const key = needs.map(function asKey(need: Readonly<{
      peer: string;
      range: string
    }>,) {
      return `${need.peer}\u0000${need.range}`;
    },)
      .join('\u0001',);
    /**
     The side this package joins.
     */
    const side = sides.get(key,);
    if (side === undefined) {
      sides.set(
        key,
        {
          wanters: [wanter,],
          needs: [...needs,],
        },
      );
      continue;
    }
    side.wanters
      .push(wanter,);
  }
  return [...sides.values(),];
}

/**
 Says one package as pnpm's `name@version` names it, in the words a person reads: the name in backticks and the version
 after it.

 @param wanter - a package as the block wrote it, `name@version`

 @returns the package as a person reads it

 @example
 ```ts
 wanterWords('@deck.gl/layers@9.4.2'); // '`@deck.gl/layers` 9.4.2'
 ```
 */
export function wanterWords(wanter: string,): string {
  /**
   Position of the `@` that separates the name from its version, which is the last one because a scope's own `@` comes
   first.
   */
  const separator = wanter.lastIndexOf('@',);
  if (separator <= 0)
    return `\`${wanter}\``;
  return `\`${wanter.slice(
    0,
    separator,
  )}\` ${wanter.slice(separator + 1,)}`;
}

/**
 Says a list the way a person writes one: comma-separated, with `and` before the last.

 @param items - the items, already written as a person reads them

 @returns the list

 @example
 ```ts
 listOf(['a', 'b', 'c']); // 'a, b and c'
 ```
 */
export function listOf(items: readonly string[],): string {
  if (items.length <= 1)
    return items.join('',);
  return `${items.slice(
    0,
    -1,
  )
    .join(', ',)} and ${items.at(-1,)}`;
}

/**
 Says one side's needs as `@a/core ~1.0.0 and @a/engine ~1.0.0`.

 @param side - the side

 @returns the needs, joined

 @example
 ```ts
 needsOf(side); // '`@luma.gl/core` ~9.4.0 and `@luma.gl/engine` ~9.4.0'
 ```
 */
export function needsOf(side: Side,): string {
  return listOf(side.needs
    .map(function saysNeed(need: Readonly<{
      peer: string;
      range: string
    }>,) {
      return `\`${need.peer}\` ${need.range}`;
    },),);
}

//endregion Reading the block as two sides

//region The sentence

/**
 The packages a hold waits for: the ones on the side that needs the held package where it was, and that are not the held
 package itself.

 @param sides - the block's sides

 @param held - what the hold put back

 @returns the packages whose next release ends the hold, as `name@version`, once each

 @example
 ```ts
 waitsFor(sides, held); // ['@deck.gl/layers@9.4.2', '@deck.gl/mesh-layers@9.4.2', '@luma.gl/gltf@9.4.2']
 ```
 */
export function waitsFor({
  sides,
  held,
}: {
  readonly sides: readonly Side[];
  readonly held: readonly HeldPackage[];
},): readonly string[] {
  /**
   The held packages as the block writes them.
   */
  const heldNames = new Set(held.map(function asBlockWritesThem(entry,) {
    return `${entry.name}@${entry.installed}`;
  },));
  /**
   The packages waiting for the held version, in the block's order.
   */
  const waiting: string[] = [];
  for (const side of sides) {
    // The side the held package stands on is the one that could not be satisfied, never the one a hold waits for.
    if (side.wanters
      .some(function isHeld(wanter,) {
        return heldNames.has(wanter,);
      },))
      continue;
    for (const wanter of side.wanters) {
      if (!waiting.includes(wanter,))
        waiting.push(wanter,);
    }
  }
  return waiting;
}

/**
 Words for one held package: what was kept, and what the resolution would have installed.

 @param entry - the held package

 @returns the clause

 @example
 ```ts
 keptClause({ name: '@luma.gl/engine', installed: '10.0.0', kept: '9.4.2', declared: '>=9.4.2', });
 // '`@luma.gl/engine` at 9.4.2 (the version the lock already held) instead of 10.0.0'
 ```
 */
export function keptClause(entry: HeldPackage,): string {
  return `\`${entry.name}\` back to ${entry.kept} (the version the lock already held) instead of ${entry.installed}`;
}

/**
 The sentence a held family is said in.

 @param groupName - the group whose command met the conflict

 @param commandLabel - the command that met it

 @param held - what the hold put back

 @param conflict - the block pnpm printed

 @param firstHeldAt - the night an earlier record gave this hold, when one did

 @returns the sentence, one paragraph per thing it says

 @example
 ```ts
 holdSentence({
   groupName: 'dependency locks',
   commandLabel: 'pants --no-pantsd export-codegen //:deps.update',
   held,
   conflict,
   firstHeldAt: '2026-11-29T22:55:39-05:00',
 });
 ```
 */
export function holdSentence({
  groupName,
  commandLabel,
  held,
  conflict,
  firstHeldAt,
}: {
  readonly groupName: string;
  readonly commandLabel: string;
  readonly held: readonly HeldPackage[];
  readonly conflict: PeerConflict;
  readonly firstHeldAt?: string;
},): string {
  /**
   The block's two sides, which say what each package needs.
   */
  const sides = sidesOf(conflict,);
  /**
   The packages a hold waits to move.
   */
  const waiting = waitsFor({
    sides,
    held,
  },);
  /**
   The held packages as the block writes them, whose side is the one that could not be satisfied.
   */
  const heldNames = new Set(held.map(function asBlockWritesThem(entry,) {
    return `${entry.name}@${entry.installed}`;
  },));
  /**
   The side the resolution could not satisfy, and the sides that refuse it.
   */
  const wanted = sides.filter(function needsTheNewVersion(side,) {
    return side.wanters
      .some(function isHeld(wanter,) {
        return heldNames.has(wanter,);
      },);
  },);
  /**
   The sides that refuse the held version, which are the packages a hold waits to move.
   */
  const refusing = sides.filter(function waits(side,) {
    return !wanted.includes(side,);
  },);
  /**
   The conflict in one clause, side by side.
   */
  const conflictClause = ((wanted.length === 0) || (refusing.length === 0))
    ? ''
    : `${wanted.map(function needsIt(side,) {
      return `${listOf(side.wanters
        .map(wanterWords,),)} need ${needsOf(side,)}`;
    },)
      .join('; ')}, while ${refusing.map(function refusesIt(side,) {
      return `${listOf(side.wanters
        .map(wanterWords,),)} need ${needsOf(side,)}`;
    },)
        .join('; ')}`;
  /**
   The lines the owner reads, in the order that survives a shortened notification.
   */
  const lines = [
    `${groupName}: \`${commandLabel}\` met a version conflict, so the update put ${
      listOf(held.map(keptClause,),)
    }, and landed everything else in the group.`,
    ...(conflictClause === '' ? [] : [`The conflict: ${conflictClause}.`,]),
    ...(waiting.length === 0
      ? []
      : [
        `It ends when ${listOf(waiting.map(wanterWords,),)} (or a later release of them) accept ${
          listOf(held.map(function acceptWhat(entry,) {
            return `\`${entry.name}\` ${entry.installed}`;
          },),)
        }; raising those packages first moves both together on the next run.`,
      ]),
    ...((typeof firstHeldAt) === 'string' ? [`Held since ${firstHeldAt}.`,] : []),
    `pnpm's own words about it: ${
      conflict.issues
        .map(function verdict(issue,) {
        return `${issue.kind} peer \`${issue.peer}\``;
      },)
        .join(', ')
    } (the journal holds its full text).`,
  ];
  return lines.join('\n',);
}

//endregion The sentence
