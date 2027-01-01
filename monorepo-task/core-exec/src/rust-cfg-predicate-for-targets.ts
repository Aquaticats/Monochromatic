/**
 What one Rust `cfg` predicate holds for several compiler targets at once: yes, no, or not decided by the target alone.

 What the target decides (`windows`, `unix` and the `target_*` names) is true or false, and everything else (a feature,
 `test`, a custom name) is unknown. The nested lists are walked with an explicit stack, so a predicate of any depth
 costs one pass.

 Imports only sibling files that import nothing, because the Rust lint job runs it with the runner's own Node.

 @module
 */

import type { RustToken, } from './package-test-kinds-rust-tokens.ts';

//region What a target decides

/**
 What a compiler target sets of the `cfg` names it decides, by name.
 */
export type CfgFacts = Readonly<Record<string, string>>;

/**
 Whether a predicate holds for one target: yes, no, or not decided by the target alone.
 */
export type Truth = 'yes' | 'no' | 'unknown';

/**
 One open list of a predicate, with what its members read so far, one value a target asked.
 */
type Frame = {
  /**
   `cfg`, `all`, `any`, `not` or a name this reader does not know.
   */
  readonly op: string;
  /**
   What each member holds for each target.
   */
  readonly members: (readonly Truth[])[];
};

//endregion What a target decides

//region Reading a predicate

/**
 The tokens from a name to the value of a `name = "value"` predicate, and past it.
 */
const KEY_VALUE_LENGTH = 3;

/**
 The tokens from a list's name to its first member: the name and the opening parenthesis.
 */
const LIST_OPENING_LENGTH = 2;

/**
 What one atom holds for one target.

 @param name - the atom's name

 @param value - its value, or an empty list for a bare name

 @param facts - the target

 @returns the truth

 @example
 ```ts
 atomTruth({ name: 'windows', value: [], facts: LINUX_FACTS }); // 'no'
 ```
 */
function atomTruth({
  name,
  value,
  facts,
}: {
  readonly name: string;
  readonly value: readonly string[];
  readonly facts: CfgFacts;
},): Truth {
  /**
   The value of a `name = "value"` atom.
   */
  const [given,] = value;
  if (given === undefined) {
    if ((name === 'windows') || (name === 'unix')) return facts.target_family === name ? 'yes' : 'no';
    return 'unknown';
  }
  // The names the table of a target holds are the ones it decides.
  if (!Object.hasOwn(
    facts,
    name,
  )) return 'unknown';
  return facts[name] === given ? 'yes' : 'no';
}

/**
 What one list holds for one target, from what its members hold.

 @param op - the list's name

 @param members - what each member holds

 @returns the truth

 @example
 ```ts
 listTruth({ op: 'any', members: ['no', 'unknown'] }); // 'unknown'
 ```
 */
function listTruth({
  op,
  members,
}: {
  readonly op: string;
  readonly members: readonly Truth[];
},): Truth {
  if (op === 'cfg') return members[0] ?? 'unknown';
  if (op === 'not') {
    if (members[0] === 'yes') return 'no';
    return members[0] === 'no' ? 'yes' : 'unknown';
  }
  if (op === 'any') {
    if (members.includes('yes',)) return 'yes';
    return members.includes('unknown',) ? 'unknown' : 'no';
  }
  if (op === 'all') {
    if (members.includes('no',)) return 'no';
    return members.includes('unknown',) ? 'unknown' : 'yes';
  }
  return 'unknown';
}

/**
 Reads the first predicate of a `cfg(` or `cfg_attr(`, for several targets at once. An explicit stack walks the nested
 lists, so a predicate of any depth costs one pass.

 @param tokens - the file's tokens

 @param at - where the opening parenthesis is

 @param targets - the targets asked

 @returns what the predicate holds for each target, and the last token of it

 @example
 ```ts
 predicateAt({ tokens: rustTokensOf({ sourceText: 'cfg(unix)' }), at: 1, targets: [LINUX_FACTS] }); // ['yes']
 ```
 */
export function predicateAt({
  tokens,
  at,
  targets,
}: {
  readonly tokens: readonly RustToken[];
  readonly at: number;
  readonly targets: readonly CfgFacts[];
},): {
  readonly truths: readonly Truth[];
  readonly end: number;
} {
  /**
   The lists open, the outermost first, and the cursor.
   */
  const state = {
    frames: [{
      op: 'cfg',
      members: [],
    },] as Frame[],
    at: at + 1,
  };
  /**
   Closes the innermost list.

   @returns what it holds for each target

   @example
   ```ts
   closed();
   ```
   */
  function closed(): readonly Truth[] {
    /**
     The innermost list.
     */
    const frame = state.frames
      .pop();
    return targets.map(function truthFor(
      _facts,
      target,
    ): Truth {
      return listTruth({
        op: frame?.op ?? '',
        members: (frame?.members ?? []).map(function ofTarget(member,): Truth {
          return member[target] ?? 'unknown';
        },),
      },);
    },);
  }
  /**
   Adds one member to the innermost list.

   @param truths - what it holds for each target

   @example
   ```ts
   add(['yes']);
   ```
   */
  function add(truths: readonly Truth[],): void {
    state.frames
      .at(-1,)
      ?.members
      .push(truths,);
  }
  while (state.at < tokens.length) {
    /**
     Token under the cursor.
     */
    const token = tokens[state.at];
    /**
     The token after it.
     */
    const next = tokens[state.at + 1]
      ?.text;
    if (token?.text === ')') {
      /**
       What the list that ends here holds.
       */
      const truths = closed();
      if (state.frames
        .length
        === 0) return {
          truths,
          end: state.at,
        };
      add(truths,);
      state.at += 1;
    }
    else if ((token?.text === ',') && (state.frames
      .length
      === 1)) return {
        truths: closed(),
        end: state.at - 1,
      };
    else if ((token?.kind === 'identifier') && (next === '(')) {
      state.frames
        .push({
          op: token.text,
          members: [],
        },);
      state.at += LIST_OPENING_LENGTH;
    }
    else if (token?.kind === 'identifier') {
      /**
       The value of a `name = "value"` atom, none for a bare name.
       */
      const value = next === '='
        ? [tokens[state.at + 2]
          ?.text
          ?? '',]
        : [];
      add(targets.map(function truthFor(facts,): Truth {
        return atomTruth({
          name: token.text,
          value,
          facts,
        },);
      },),);
      state.at += value.length === 0 ? 1 : KEY_VALUE_LENGTH;
    }
    else state.at += 1;
  }
  return {
    truths: closed(),
    end: tokens.length - 1,
  };
}

//endregion Reading a predicate
