/**
 Which of a Rust crate's code only another system than Linux compiles, read from the `cfg` attributes of its sources, so
 the Rust lint job knows which crates to run Clippy over once more, and for which system.

 The job lints each crate on Linux, for Linux. Code behind a predicate that is false there and may hold for another
 system is never read by that run. A predicate is read in three values: what the compiler target decides (`windows`,
 `unix` and the `target_*` names) is true or false, and everything else (a feature, `test`, a custom name) is unknown.
 So `all(windows, feature = "a")` needs the Windows run, and `any(windows, test)` does not, because the Linux run over all
 targets reads it.

 Nothing is expanded or resolved: `cfg!(...)` is compiled for every target and is not asked, and a `cfg_select!` is
 counted as holding code for every other system, so it is never passed over.

 Imports only sibling files that import nothing, because the Rust lint job runs it with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import {
  rustTokensOf,
  type RustToken,
} from './package-test-kinds-rust-tokens.ts';

//region The systems

/**
 A system the push checks lint Rust for beside Linux.
 */
export type OtherSystemId = 'windows' | 'macos';

/**
 What a compiler target sets of the `cfg` names it decides, by name.
 */
export type CfgFacts = Readonly<Record<string, string>>;

/**
 One system Rust is linted for beside Linux.
 */
export type OtherSystem = {
  /**
   The system.
   */
  readonly id: OtherSystemId;
  /**
   The compiler target Clippy is run for.
   */
  readonly triple: string;
  /**
   The part every compiler target of the system holds, by which a crate's own Clippy command for it is known.
   */
  readonly tripleMarker: string;
  /**
   The kind an entry of the excuse list names to leave one crate without this run.
   */
  readonly excuseKind: string;
  /**
   What `rustc --print cfg --target <triple>` says of the names a target decides.
   */
  readonly facts: CfgFacts;
};

/**
 The compiler target the Rust lint job runs on, which its Linux run reads code for.
 */
export const LINUX_TRIPLE = 'x86_64-unknown-linux-gnu';

/**
 What {@link LINUX_TRIPLE} sets of the names a target decides.
 */
export const LINUX_FACTS: CfgFacts = {
  target_abi: '',
  target_arch: 'x86_64',
  target_endian: 'little',
  target_env: 'gnu',
  target_family: 'unix',
  target_os: 'linux',
  target_pointer_width: '64',
  target_vendor: 'unknown',
};

/**
 The systems Rust is linted for beside Linux: the ones this repository ships to, on the compiler targets its releases
 build (`releaseTargets` of `package/crate-release/cli`). Apple targets are arm64 only.
 */
export const OTHER_SYSTEMS: readonly OtherSystem[] = [
  {
    id: 'windows',
    triple: 'x86_64-pc-windows-msvc',
    tripleMarker: '-windows-',
    excuseKind: 'rust-windows-clippy',
    facts: {
      target_abi: '',
      target_arch: 'x86_64',
      target_endian: 'little',
      target_env: 'msvc',
      target_family: 'windows',
      target_os: 'windows',
      target_pointer_width: '64',
      target_vendor: 'pc',
    },
  },
  {
    id: 'macos',
    triple: 'aarch64-apple-darwin',
    tripleMarker: '-apple-darwin',
    excuseKind: 'rust-macos-clippy',
    facts: {
      target_abi: '',
      target_arch: 'aarch64',
      target_endian: 'little',
      target_env: '',
      target_family: 'unix',
      target_os: 'macos',
      target_pointer_width: '64',
      target_vendor: 'apple',
    },
  },
];

//endregion The systems

//region Reading a predicate

/**
 Whether a predicate holds for one target: yes, no, or not decided by the target alone.
 */
type Truth = 'yes' | 'no' | 'unknown';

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

/**
 The names a compiler target decides beside `windows` and `unix`.
 */
const DECIDED_NAMES: ReadonlySet<string> = new Set(Object.keys(LINUX_FACTS,),);

/**
 The macros that choose code by predicates written outside an attribute.
 */
const CHOOSING_MACROS: ReadonlySet<string> = new Set([
  'cfg_match',
  'cfg_select',
],);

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
  if (!DECIDED_NAMES.has(name,)) return 'unknown';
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
function predicateAt({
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

//region The code of one source

/**
 One place that holds code only another system compiles.
 */
export type OtherSystemPlace = {
  /**
   The system that compiles it.
   */
  readonly system: OtherSystemId;
  /**
   The predicate or macro as the source writes it.
   */
  readonly predicate: string;
  /**
   Its line.
   */
  readonly line: number;
};

/**
 The text of a source between two tokens, on one line.

 @param sourceText - the source

 @param first - the first token

 @param last - the last token

 @returns the text

 @example
 ```ts
 writtenText({ sourceText: 'cfg(unix)', first, last }); // 'cfg(unix)'
 ```
 */
function writtenText({
  sourceText,
  first,
  last,
}: {
  readonly sourceText: string;
  readonly first: RustToken;
  readonly last: RustToken;
},): string {
  return sourceText.slice(
    first.at,
    last.at + 1,
  )
    .split('\n',)
    .map(function trimmed(line,): string {
      return line.trim();
    },)
    .join(' ',);
}

/**
 The first place in one source for each other system that compiles code there and Linux does not.

 @param sourceText - the source

 @returns at most one place a system, in the order the systems are listed

 @example
 ```ts
 otherSystemPlacesOf({ sourceText: '#[cfg(windows)]\nfn a() {}' });
 // [{ system: 'windows', predicate: 'cfg(windows)', line: 1 }]
 ```
 */
export function otherSystemPlacesOf({ sourceText, }: { readonly sourceText: string; },): readonly OtherSystemPlace[] {
  // A source that never writes the three letters holds no predicate and no choosing macro, and is not tokenized.
  if (!sourceText.includes('cfg',)) return [];
  /**
   The file's tokens.
   */
  const tokens = rustTokensOf({ sourceText, },);
  /**
   The place found for each system, the first one found.
   */
  const found = new Map<OtherSystemId, OtherSystemPlace>();
  /**
   The targets every predicate is read for, Linux first.
   */
  const targets = [
    LINUX_FACTS,
    ...OTHER_SYSTEMS.map(function factsOf(system,): CfgFacts {
      return system.facts;
    },),
  ];
  /**
   Keeps the first place of one system.

   @param system - the system

   @param first - the first token of what is written

   @param last - its last token

   @example
   ```ts
   keep({ system: 'windows', first, last });
   ```
   */
  function keep({
    system,
    first,
    last,
  }: {
    readonly system: OtherSystemId;
    readonly first: RustToken;
    readonly last: RustToken;
  },): void {
    if (found.has(system,)) return;
    /**
     What is written from the name to the end of the predicate.
     */
    const written = writtenText({
      sourceText,
      first,
      last,
    },);
    found.set(
      system,
      {
        system,
        // The predicate of a `cfg_attr` ends before its attributes, which are left out.
        predicate: (first.text === 'cfg_attr') ? `${written}, …)` : written,
        line: sourceText.slice(
          0,
          first.at,
        )
          .split('\n',)
          .length,
      },
    );
  }
  /**
   The bracket depth of the attribute the cursor stands in, 0 outside one, and the cursor.
   */
  const state = {
    depth: 0,
    at: 0,
  };
  while (state.at < tokens.length) {
    /**
     Token under the cursor.
     */
    const token = tokens[state.at];
    if (token === undefined) break;
    if (state.depth === 0) {
      /**
       Where the bracket of an attribute would open, past the `!` of an inner one.
       */
      const openAt = tokens[state.at + 1]
        ?.text
        === '!' ? state.at + 2 : state.at + 1;
      if ((token.text === '#') && (tokens[openAt]
        ?.text
        === '[')) {
        state.depth = 1;
        state.at = openAt + 1;
        continue;
      }
      /**
       The `!` that makes a choosing macro's name a call.
       */
      const bang = tokens[state.at + 1];
      if (CHOOSING_MACROS.has(token.text,) && (bang?.text === '!')) for (const system of OTHER_SYSTEMS) keep({
        system: system.id,
        first: token,
        last: bang,
      },);
    }
    else if (token.text === '[') state.depth += 1;
    else if (token.text === ']') state.depth -= 1;
    else if (((token.text === 'cfg') || (token.text === 'cfg_attr')) && (tokens[state.at + 1]
      ?.text
      === '(')) {
      /**
       What the predicate holds for Linux and for each other system.
       */
      const {
        truths: [linux, ...others],
        end,
      } = predicateAt({
        tokens,
        at: state.at + 1,
        targets,
      },);
      if (linux === 'no') {
        for (const [index, system,] of OTHER_SYSTEMS.entries()) {
          if (others[index] === 'no') continue;
          keep({
            system: system.id,
            first: token,
            last: tokens[end] ?? token,
          },);
        }
      }
    }
    state.at += 1;
  }
  return OTHER_SYSTEMS.flatMap(function placeOfSystem(system,): readonly OtherSystemPlace[] {
    /**
     The place found for it.
     */
    const place = found.get(system.id,);
    return place === undefined ? [] : [place,];
  },);
}

//endregion The code of one source

//region The sources of one crate

/**
 The Rust sources one crate compiles for its target, among the tracked paths: every `.rs` file of its folder that is not
 another crate's and not its build script, which is compiled for the machine that builds and never for the target.

 @param folder - the crate folder

 @param paths - tracked paths, those of the folder among them

 @returns the sources, in the order given

 @example
 ```ts
 crateSourcePathsOf({ folder: 'package/a/b', paths: ['package/a/b/src/lib.rs'] }); // ['package/a/b/src/lib.rs']
 ```
 */
export function crateSourcePathsOf({
  folder,
  paths,
}: {
  readonly folder: string;
  readonly paths: readonly string[];
},): readonly string[] {
  /**
   The folders inside this one that hold a crate of their own.
   */
  const nested = paths.filter(function isNestedManifest(path,): boolean {
    return path.startsWith(`${folder}/`,) && (posix.basename(path,) === 'Cargo.toml')
      && (posix.dirname(path,) !== folder);
  },)
    .map(function folderOfManifest(path,): string {
      return `${posix.dirname(path,)}/`;
    },);
  return paths.filter(function isOwnSource(path,): boolean {
    return path.startsWith(`${folder}/`,) && path.endsWith('.rs',)
      && (path !== `${folder}/build.rs`)
      && (!nested.some(function holds(prefix,): boolean {
        return path.startsWith(prefix,);
      },));
  },);
}

//endregion The sources of one crate
