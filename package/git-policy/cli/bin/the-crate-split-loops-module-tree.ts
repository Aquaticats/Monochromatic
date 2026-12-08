/**
 The module tree of the wrapper's crate: the files its manifest starts from, the `mod` declarations each of them writes,
 the chain of module names every file is reached by, and whether only tests compile it.

 The compiler decides a file's module from the declarations that reach it, never from the file's own name, and a
 `#[path = "..."]` declaration names a file whose module name is the declared one. So this walk follows declarations
 (`source_guard/source_scan_declaration_tests.rs` and `source_guard/source_scan_tree_tests.rs` are the crate's own
 reading of the same rules) rather than guessing a file from a module name.

 A file a release path reaches and a test-only path reaches is release, because the build compiles it either way. A file
 only test-gated declarations reach is test-only. A `.rs` file no declaration reaches is named in
 {@link ModuleTree.unreached}, because a use that lands on it would otherwise look like a module of the crate.
 */
/**
 One file the compiler starts a target from, relative to the crate's source folder, with the gate the target carries.
 */
export type CrateRoot = {
  readonly path: string;
  readonly testOnly: boolean;
};

/**
 One `mod` declaration of a file: its name, the `#[path]` attribute that redirects it, and its test gate.
 */
export type Declaration = {
  readonly name: string;
  readonly pathAttribute?: string;
  readonly testOnly: boolean;
};

/**
 Where the module tree puts one file: the chain of module names the first declaration reaches it by, and its gate.
 */
export type TreePosition = {
  readonly chain: readonly string[];
  readonly testOnly: boolean;
};

/**
 The crate's module tree, as the uses of its sources are resolved against it.
 */
export type ModuleTree = {
  /**
   The file each module chain names, keyed by the chain's segments joined with `::`, and the crate root at `''`.
   */
  readonly fileOfChain: ReadonlyMap<string, string>;
  /**
   Where each reached file stands, keyed by its path under the crate's source folder.
   */
  readonly positionOfFile: ReadonlyMap<string, TreePosition>;
  /**
   Every `.rs` file of the source folder no `mod` declaration reaches.
   */
  readonly unreached: readonly string[];
};

/**
 The characters a Rust name is made of, which is what a declaration's name is read with.
 */
const NAME_CHARACTERS: ReadonlySet<string> = new Set(
  'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_',
);

/**
 Whether a character may stand in a Rust name.

 @param character - the character to ask about

 @returns true when a name may hold it

 @example
 ```ts
 const part = isNameCharacter('_');
 ```
 */
function isNameCharacter(character: string,): boolean {
  return NAME_CHARACTERS.has(character,);
}

/**
 The `.rs` ending every source file of the crate carries.
 */
const RUST_ENDING = '.rs';

/**
 The prefix a manifest writes before a path under the crate's `src` folder.
 */
const SOURCE_PREFIX = 'src/';

/**
 The section of a manifest that starts the library target.
 */
const LIBRARY_SECTION = '[lib]';

/**
 The section of a manifest that starts one executable or test target.
 */
const BINARY_SECTION = '[[bin]]';

/**
 The section of a manifest that starts one test target, which is built only when testing.
 */
const TEST_SECTION = '[[test]]';

/**
 The name of the file owning a folder's children, which `locate` reads as the folder's own module.
 */
const FOLDER_INDEX_NAME = 'mod';

/**
 Read the crate roots a manifest names: the library and executable targets are release roots, and test, bench and
 example targets are test-only roots.

 Only a `path` under the crate's `src` folder is a root of this crate; a target shipped from elsewhere is no root here.

 @param manifestText - the crate's `Cargo.toml` as text

 @returns every root, in the order the manifest writes them

 @example
 ```ts
 const roots = crateRootsOf({ manifestText: '[lib]\npath = "src/native/lib.rs"\n' });
 ```
 */
export function crateRootsOf({ manifestText, }: {
  readonly manifestText: string;
},): readonly CrateRoot[] {
  /**
   Every root found so far.
   */
  const roots: CrateRoot[] = [];
  /**
   The section the reader stands in, which decides what a `path` line is.
   */
  let section = '';
  for (const line of manifestText.split('\n',)) {
    /**
     This line without the indentation a manifest writes.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('[',)) {
      section = trimmed;
      continue;
    }
    if (!trimmed.startsWith('path',))
      continue;
    /**
     The path this line writes, when it writes one.
     */
    const written = valueOf({
      line: trimmed,
      name: 'path',
    },);
    if (written === undefined)
      continue;
    /**
     Whether the target this line belongs to is built only when testing.
     */
    const testOnly = (section === TEST_SECTION) || (section === '[[bench]]') || (section === '[[example]]');
    if (!testOnly && (section !== LIBRARY_SECTION) && (section !== BINARY_SECTION))
      continue;
    if (!written.startsWith(SOURCE_PREFIX,))
      continue;
    roots.push({
      path: written.slice(SOURCE_PREFIX.length,),
      testOnly,
    },);
  }
  return roots;
}

/**
 The text one `name = "value"` line of a manifest writes.

 @param line - the trimmed line to read

 @param name - the member's name

 @returns the text between the quotes, and nothing when the line writes no such member

 @example
 ```ts
 const written = valueOf({ line: 'path = "src/native/lib.rs"', name: 'path' });
 ```
 */
function valueOf({
  line,
  name,
}: {
  readonly line: string;
  readonly name: string;
},): string | undefined {
  /**
   The line with the member's name and its `=` taken off, when it writes that member.
   */
  const after = line.startsWith(`${name} = `,) ? line.slice(name.length + ' = '.length,) : undefined;
  if (after === undefined)
    return undefined;
  if (!(after.startsWith('"',) && after.endsWith('"',)))
    return undefined;
  return after.slice(
    1,
    -1,
  );
}

/**
 Whether a `cfg` predicate compiles only when testing: exactly `test`, or an `all(...)` listing `test`.

 A condition such as `any(test, unix)` or `not(test)` is compiled in release, and reading it as release is the safe
 direction: the scan then reads the module rather than stepping over it.

 @param predicate - the text inside one `cfg(...)` attribute

 @returns true when the module it gates is absent from the release build

 @example
 ```ts
 const gated = isTestGate('all(test, unix)');
 ```
 */
export function isTestGate({ predicate, }: {
  readonly predicate: string;
},): boolean {
  /**
   The predicate without the spaces around it.
   */
  const trimmed = predicate.trim();
  if (trimmed === 'test')
    return true;
  if (!(trimmed.startsWith('all(',) && trimmed.endsWith(')',)))
    return false;
  return splitTopLevel({ text: trimmed.slice(
    'all('.length,
    -1,
  ), },)
    .some(function gated(condition) {
      return isTestGate({ predicate: condition, },);
    },);
}

/**
 The pieces of a `cfg` predicate's list, cut at the commas that stand outside parentheses.

 @param text - the text inside the outermost parentheses

 @returns one piece per condition, each trimmed

 @example
 ```ts
 const pieces = splitTopLevel({ text: 'test, any(unix, windows)' });
 ```
 */
function splitTopLevel({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The pieces cut so far, and where the piece being read began.
   */
  const pieces: string[] = [];
  const open = { start: 0, depth: 0, };
  for (let index = 0; index < text.length; index += 1) {
    /**
     The character at this place.
     */
    const character = text.charAt(index,);
    if (character === '(')
      open.depth += 1;
    else if (character === ')')
      open.depth = Math.max(
        0,
        open.depth - 1,
      );
    else if ((character === ',') && (open.depth === 0)) {
      pieces.push(text.slice(
        open.start,
        index,
      )
        .trim(),);
      open.start = index + 1;
    }
  }
  pieces.push(text.slice(open.start,)
    .trim(),);
  return pieces;
}

/**
 The attributes a line starts with and the declaration written after them on that line.

 An attribute's `]` is found with the square brackets counted and the string literals skipped, so
 `#[cfg(all(not(test), unix))]` and an attribute holding a bracket end where the attribute ends.

 @param line - one trimmed line of a source file

 @returns each attribute as written, and what stands after the last of them

 @example
 ```ts
 const written = leadingAttributes({ line: '#[cfg(test)] mod support;' });
 ```
 */
function leadingAttributes({ line, }: {
  readonly line: string;
},): { readonly attributes: readonly string[]; readonly rest: string } {
  /**
   The attributes found so far.
   */
  const attributes: string[] = [];
  /**
   Where the declaration after them begins.
   */
  let at = 0;
  while (line.startsWith('#[', at,)) {
    /**
     How deep inside the attribute's brackets the reader stands.
     */
    let depth = 1;
    let index = at + '#['.length;
    let insideString = false;
    while ((index < line.length) && (depth > 0)) {
      /**
       The character at this place.
       */
      const character = line.charAt(index,);
      if (insideString) {
        if ((character === '\\') && ((index + 1) < line.length))
          index += 1;
        else if (character === '"')
          insideString = false;
      }
      else if (character === '"')
        insideString = true;
      else if (character === '[')
        depth += 1;
      else if (character === ']')
        depth -= 1;
      index += 1;
    }
    if (depth > 0) {
      attributes.push(line.trimEnd(),);
      return {
        attributes,
        rest: '',
      };
    }
    attributes.push(line.slice(
      at,
      index,
    ),);
    at = index;
    while (line.startsWith(' ', at,)) at += 1;
  }
  return {
    attributes,
    rest: line.slice(at,),
  };
}

/**
 The name a module declaration line declares.

 The visibilities this reading places are `mod`, `pub mod` and `pub(in path) mod`: the tree only needs the name. An
 inline `mod name {` declares no file of its own and answers nothing, and neither does a line this reading cannot place.

 @param declaration - one declaration line, trimmed

 @returns the module's name, and nothing when the line is no file-module declaration

 @example
 ```ts
 const name = moduleNameOf({ declaration: 'pub(crate) mod lock;' });
 ```
 */
export function moduleNameOf({ declaration, }: {
  readonly declaration: string;
},): string | undefined {
  /**
   The declaration with its visibility taken off.
   */
  let rest = declaration;
  if (rest.startsWith('pub(',)) {
    /**
     Where the visibility's own parentheses close.
     */
    const close = rest.indexOf(')',);
    if (close === (-1))
      return undefined;
    rest = rest.slice(close + 1,)
      .trimStart();
  }
  else if (rest.startsWith('pub ',))
    rest = rest.slice('pub '.length,);
  if (!rest.startsWith('mod ',))
    return undefined;
  /**
   What stands after the keyword, which is a name and the statement's `;` for a file module.
   */
  const after = rest.slice('mod '.length,)
    .trim();
  if (!after.endsWith(';',))
    return undefined;
  /**
   The name between the keyword and the `;`.
   */
  const name = after.slice(
    0,
    -1,
  )
    .trim();
  if ((name === '') || (![...name,].every(function named(character) {
    return isNameCharacter(character,);
  },)))
    return undefined;
  return name;
}

/**
 Read the file-module declarations of one source text, each with the attributes written above it and on its line.

 An indented declaration is inside an inline module or a fixture's own text and is skipped, and a line this reading cannot
 place is skipped too: the files such a declaration names stand in {@link ModuleTree.unreached} rather than being guessed.

 @param text - one source file's text

 @returns the declarations in source order

 @example
 ```ts
 const declared = declarationsOf({ text: '#[path = "x.rs"]\nmod x;\n' });
 ```
 */
export function declarationsOf({ text, }: {
  readonly text: string;
},): readonly Declaration[] {
  /**
   The declarations found so far.
   */
  const found: Declaration[] = [];
  /**
   The attributes written above the next declaration, which an item between them and it detaches.
   */
  let attributes: string[] = [];
  for (const line of text.split('\n',)) {
    /**
     This line without the spaces around it.
     */
    const trimmed = line.trim();
    if ((trimmed === '') || trimmed.startsWith('//',))
      continue;
    /**
     The attributes this line starts with, and the declaration written after them on it.
     */
    const leading = trimmed.startsWith('#[',)
      ? leadingAttributes({ line: trimmed, },)
      : { attributes: [], rest: trimmed, };
    attributes = [
      ...attributes,
      ...leading.attributes,
    ];
    /**
     The declaration itself, when this line writes one.
     */
    const declaration = leading.rest.trim();
    if (declaration === '')
      continue;
    /**
     The module this line declares, when it declares one and stands at the file's first column.
     */
    const name = moduleNameOf({ declaration, },);
    if ((name === undefined) || (line !== trimmed)) {
      attributes = [];
      continue;
    }
    /**
     The `#[path]` attribute and the test gate this declaration carries.
     */
    const written = { pathAttribute: undefined as string | undefined, testOnly: false, };
    for (const attribute of attributes) {
      if (attribute.startsWith('#[path',)) {
        /**
         The text between the attribute's quotes.
         */
        const value = attribute.slice('#[path = "'.length, -'"]'.length,);
        if (attribute.startsWith('#[path = "',) && attribute.endsWith('"]',))
          written.pathAttribute = value;
      }
      else if (attribute.startsWith('#[cfg(',) && attribute.endsWith(')]',))
        written.testOnly = written.testOnly || isTestGate({
          predicate: attribute.slice(
            '#[cfg('.length,
            -')]'.length,
          ),
        },);
    }
    found.push(written.pathAttribute === undefined ? { name, testOnly: written.testOnly, } : {
      name,
      testOnly: written.testOnly,
      pathAttribute: written.pathAttribute,
    },);
    attributes = [];
  }
  return found;
}

/**
 The folder part of a `/`-separated path under the crate's source folder.

 @param file - the path to take the folder of

 @returns the folder, and an empty text for a file at the source folder's top

 @example
 ```ts
 const folder = parentOf({ file: 'native/index/mod.rs' });
 ```
 */
function parentOf({ file, }: {
  readonly file: string;
},): string {
  /**
   Where the file's own name begins.
   */
  const cut = file.lastIndexOf('/',);
  return cut === (-1) ? '' : file.slice(
    0,
    cut,
  );
}

/**
 The file name of a `/`-separated path without its folder and its `.rs` ending.

 @param file - the path to take the stem of

 @returns the name without the folder or the ending

 @example
 ```ts
 const stem = stemOf({ file: 'native/index/index_reset_support.rs' });
 ```
 */
function stemOf({ file, }: {
  readonly file: string;
},): string {
  /**
   The file's own name.
   */
  const name = file.slice(file.lastIndexOf('/',) + 1,);
  return name.endsWith(RUST_ENDING,) ? name.slice(
    0,
    -RUST_ENDING.length,
  ) : name;
}

/**
 Join a folder and a path written inside it, folding `.` and `..` away.

 @param folder - the folder the path is written in, relative to the source folder

 @param part - the path as written

 @returns the joined path, with `/` between its names

 @example
 ```ts
 const joined = joinNames({ folder: 'native/index', part: '../testing/x.rs' });
 ```
 */
export function joinNames({
  folder,
  part,
}: {
  readonly folder: string;
  readonly part: string;
},): string {
  /**
   The names of the joined path, with `..` taking the name above away.
   */
  const names: string[] = [];
  for (const piece of [...folder.split('/',), ...part.split('/',),]) {
    if ((piece === '') || (piece === '.'))
      continue;
    if (piece === '..') {
      names.pop();
      continue;
    }
    names.push(piece,);
  }
  return names.join('/',);
}

/**
 The file a `mod` declaration names, by the compiler's own lookup: an attribute's own path, or the folder the declaring
 file keeps its children in.

 @param declaration - the declaration to place

 @param file - the declaring file, relative to the source folder

 @param ownsFolder - whether the declaring file keeps its children beside it rather than in a folder named after it

 @param known - every `.rs` file the walk found, relative to the source folder

 @returns the file's path, and whether that file keeps its own children beside it

 @example
 ```ts
 const placed = locate({ declaration: { name: 'lock', testOnly: false }, file: 'native/index/mod.rs', ownsFolder: true, known });
 ```
 */
export function locate({
  declaration,
  file,
  ownsFolder,
  known,
}: {
  readonly declaration: Declaration;
  readonly file: string;
  readonly ownsFolder: boolean;
  readonly known: ReadonlySet<string>;
},): { readonly path: string; readonly ownsFolder: boolean } | undefined {
  /**
   The folder the declaring file sits in.
   */
  const folder = parentOf({ file, },);
  if (declaration.pathAttribute !== undefined) {
    /**
     The file the attribute names.
     */
    const target = joinNames({
      folder,
      part: declaration.pathAttribute,
    },);
    return known.has(target,) ? {
      path: target,
      ownsFolder: true,
    } : undefined;
  }
  /**
   The folder this declaration's name is looked for in.
   */
  const moduleFolder = ownsFolder ? folder : joinNames({
    folder,
    part: stemOf({ file, },),
  },);
  /**
   The two files a declaration may name, of which the compiler reads exactly one.
   */
  const plain = joinNames({
    folder: moduleFolder,
    part: `${declaration.name}${RUST_ENDING}`,
  },);
  const nested = joinNames({
    folder: moduleFolder,
    part: `${declaration.name}/${FOLDER_INDEX_NAME}${RUST_ENDING}`,
  },);
  if (known.has(plain,) && known.has(nested,))
    return undefined;
  if (known.has(plain,))
    return {
      path: plain,
      ownsFolder: false,
    };
  if (known.has(nested,))
    return {
      path: nested,
      ownsFolder: true,
    };
  return undefined;
}

/**
 The path of a file under the crate's source folder, with `/` between its names.

 @param sourceFolder - absolute path of the crate's source folder

 @param file - absolute path of a file under it

 @returns the file's path as a declaration names it

 @example
 ```ts
 const under = underSource({ sourceFolder: '/repo/package/git-policy/cli/src', file: '/repo/package/git-policy/cli/src/native/lib.rs' });
 ```
 */
export function underSource({
  sourceFolder,
  file,
}: {
  readonly sourceFolder: string;
  readonly file: string;
},): string {
  /**
   How the source folder is written before the file's own path.
   */
  const prefix = `${sourceFolder}/`;
  return file.startsWith(prefix,) ? file.slice(prefix.length,) : file;
}

/**
 Follow every `mod` declaration from the crate roots and hold the chain each file is reached by.

 The work list is read in the order the declarations are written, so which chain a file reached twice is known by is the
 same on every run.

 @param roots - the files the crate's manifest starts from

 @param files - every `.rs` file under the source folder, relative to it

 @param textOf - one file's text, by its path relative to the source folder

 @returns the module tree

 @example
 ```ts
 const tree = moduleTreeOf({ roots, files, textOf });
 ```
 */
export function moduleTreeOf({
  roots,
  files,
  textOf,
}: {
  readonly roots: readonly CrateRoot[];
  readonly files: readonly string[];
  readonly textOf: (file: string,) => string;
},): ModuleTree {
  /**
   Every `.rs` file the walk found, which a declaration is placed against.
   */
  const known = new Set(files,);
  /**
   The file each chain names, and where each file stands.
   */
  const fileOfChain = new Map<string, string>();
  const positionOfFile = new Map<string, TreePosition>();
  /**
   The files still to read, in the order their declarations are written.
   */
  const pending: { readonly file: string; readonly chain: readonly string[]; readonly testOnly: boolean; readonly ownsFolder: boolean }[] = roots.map(function rooted(root) {
    return {
      file: root.path,
      chain: [],
      testOnly: root.testOnly,
      ownsFolder: true,
    };
  },);
  for (let at = 0; at < pending.length; at += 1) {
    /**
     The file being read.
     */
    const one = pending[at];
    if (one === undefined)
      continue;
    if (!known.has(one.file,))
      continue;
    /**
     The chain this file is already known by, when a declaration reached it before.
     */
    const earlier = positionOfFile.get(one.file,);
    if (earlier !== undefined) {
      if (!earlier.testOnly || one.testOnly)
        continue;
      positionOfFile.set(
        one.file,
        {
          chain: earlier.chain,
          testOnly: false,
        },
      );
    }
    else {
      positionOfFile.set(
        one.file,
        {
          chain: one.chain,
          testOnly: one.testOnly,
        },
      );
      fileOfChain.set(
        one.chain.join('::',),
        one.file,
      );
    }
    for (const declaration of declarationsOf({ text: textOf(one.file,), },)) {
      /**
       The file this declaration names, when it names one of the walk's files.
       */
      const child = locate({
        declaration,
        file: one.file,
        ownsFolder: one.ownsFolder,
        known,
      },);
      if (child === undefined)
        continue;
      pending.push({
        file: child.path,
        chain: [
          ...one.chain,
          declaration.name,
        ],
        testOnly: one.testOnly || declaration.testOnly,
        ownsFolder: child.ownsFolder,
      },);
    }
  }
  return {
    fileOfChain,
    positionOfFile,
    unreached: files.filter(function reached(file) {
      return !positionOfFile.has(file,);
    },),
  };
}

/**
 The name the crate's library target is written with, which a use in an executable target reaches the library by.

 @param manifestText - the crate's `Cargo.toml` as text

 @returns the library's own name, and nothing when the manifest names none

 @example
 ```ts
 const name = libraryNameOf({ manifestText: '[lib]\nname = "git_policy_cli"\n' });
 ```
 */
export function libraryNameOf({ manifestText, }: {
  readonly manifestText: string;
},): string | undefined {
  /**
   The section the reader stands in.
   */
  let section = '';
  for (const line of manifestText.split('\n',)) {
    /**
     This line without the indentation a manifest writes.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('[',)) {
      section = trimmed;
      continue;
    }
    if (section !== LIBRARY_SECTION)
      continue;
    /**
     The name this line writes, when it writes one.
     */
    const written = valueOf({
      line: trimmed,
      name: 'name',
    },);
    if (written !== undefined)
      return written;
  }
  return undefined;
}
