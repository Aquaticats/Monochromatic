/**
 Whether one re-export statement's path stays inside the file's own inline module bodies: the walk that answers it, from
 the body each line is written in and the shape of the file's code.

 The walk's default is that a statement counts, and the three arms it can be left out by stand in
 `staysInsideAnInlineBody`'s own doc.

 @module
 */
import type {
  ModuleDeclaration,
  ModuleShape,
} from './the-crate-split-rounds-left-inline-modules-in-a-text.ts';
import { useTreeAt, } from './the-crate-split-loops-use-declaration.ts';

/**
 Whether one entry of a re-exported path is certain to stay inside the inline module bodies of the file it is written in,
 from the body the path is written in.

 The answer starts at "not certain", and each certain step is one of three arms:

 - the name is declared exactly once in the body being walked, with a body of its own, and that body declares no `mod` of
   the name with no body;
 - the walk reaches the body the glob opens, and that body declares no module with no body of its own and holds no `use`
   that carries a visibility;
 - the last name of a path is declared exactly once in the body the walk stands in, by an item keyword written in it or
   by a `mod` of that name with a body of its own, and that body holds no `use` that carries a visibility and no macro.

 Everything else answers "not certain": two bodies of one name, a `mod` with no body anywhere in the body walked, a
 name the body writes more than once, the last name arriving by `use` or standing nowhere, and a body holding a
 `macro_rules!` body, whose text this reading cannot know. A statement that is not certain counts.

 No gate (`#[cfg]`) is read: a body declared under one gate and a statement that names it under another are read as if
 both stood on one build.

 @param segments - the entry's segments, the optional `self` already dropped

 @param glob - whether the entry is a glob of the module its segments name

 @param enclosing - the bracket the statement stands in, or -1 at the file's top level

 @param shape - the declarations and the `macro_rules!` bodies of that file's code

 @returns true only when every step above is certain

 @example
 ```ts
 const certain = staysInsideAnInlineBody({
   segments: ['other', 'A'],
   glob: false,
   enclosing: -1,
   shape: moduleShapeOf({ text: 'mod other { pub struct A; }\n' }),
 });
 ```
 */
function staysInsideAnInlineBody({
  segments,
  glob,
  enclosing,
  shape,
}: {
  readonly segments: readonly string[];
  readonly glob: boolean;
  readonly enclosing: number;
  readonly shape: ModuleShape;
},): boolean {
  /**
   The first name of the path, without which nothing is certain.
   */
  const [first,] = segments;
  if (first === undefined)
    return false;
  /**
   The names every step of the walk must reach a body by: all of a glob's, and every name of a path but its last, which
   names an item of the body the walk ends in.
   */
  const bodyNames = glob ? segments : segments.slice(
    0,
    -1,
  );
  /**
   The body the walk stands in, which starts at the statement's own body.
   */
  const walked = { body: enclosing, };
  for (const name of bodyNames) {
    /**
     The one body this name declares in the body the walk stands in, when it declares exactly one and no `mod` of that
     name with no body.
     */
    const next = theOneBodyOf({
      name,
      body: walked.body,
      shape,
    },);
    /**
     The bracket that body opens.
     */
    const nextBody = next.body;
    if (nextBody === undefined)
      return false;
    walked.body = nextBody;
  }
  if (glob) {
    /**
     The declarations the body the glob opens holds itself.
     */
    const held = shape.declarations
      .filter(function inThisBody(declaration) {
        return declaration.enclosing === walked.body;
      },);
    /**
     Whether that body declares no `mod` with no body, which a glob would publish as another file's module.
     */
    const declaresNoFile = !held.some(function namesAFile(declaration) {
      return declaration.namesAFile;
    },);
    /**
     Whether that body imports nothing under a visibility of its own, which a glob would publish as that file's name.
     */
    const publishesNoImport = !shape.publishedImportsHeldBy
      .includes(walked.body,);
    /**
     Whether a macro whose text this reading cannot know stands in that body.
     */
    const holdsNoMacro = !holdsAMacro({
      body: walked.body,
      shape,
    },);
    if (!declaresNoFile)
      return false;
    if (!publishesNoImport)
      return false;
    return holdsNoMacro;
  }
  /**
   The last name of the path, which must be an item the body the walk ends in writes.
   */
  const last = segments.at(-1,);
  if (last === undefined)
    return false;
  /**
   The items of that name the body writes by an item keyword, which is the only way a name is a name of this file rather
   than another file's.
   */
  const itemsOfTheName = shape.items
    .filter(function inThisBody(item) {
      return (item.enclosing === walked.body) && (item.name === last);
    },);
  /**
   The `mod` declarations of that name the body writes, each with a body of its own or naming a file.
   */
  const modulesOfTheName = shape.declarations
    .filter(function inThisBody(declaration) {
      return (declaration.enclosing === walked.body) && (declaration.name === last);
    },);
  /**
   Exactly one declaration of the name is the one arm this walk can answer for: two of them are two things a gate
   chooses between, and one of the two can be another file's module, so a name the body writes more than once counts.
   */
  if ((itemsOfTheName.length + modulesOfTheName.length) !== 1)
    return false;
  /**
   Whether that one declaration, when it is a `mod`, has a body of its own, which a path ending on it reaches inside the
   file too; a `mod` with no body names another file.
   */
  const namesNoFile = modulesOfTheName
    .every(function hasABody(declaration) {
      return !declaration.namesAFile;
    },);
  /**
   Whether that body imports nothing under a visibility of its own: such an import can write the same name under another
   gate, and there the name is another file's. The shape keeps which bodies hold one and not which names it brings, so
   any such import in the body makes the name count.
   */
  const publishesNoImport = !shape.publishedImportsHeldBy
    .includes(walked.body,);
  /**
   Whether a macro whose text this reading cannot know stands in that body.
   */
  const holdsNoMacro = !holdsAMacro({
    body: walked.body,
    shape,
  },);
  return namesNoFile
    && publishesNoImport
    && holdsNoMacro;
}

/**
 The one body a name declares in one body, when it declares exactly one and no `mod` of that name with no body.

 @param name - the name to look up

 @param body - the bracket of the body to look it up in

 @param shape - the declarations and macro bodies of the file's code

 @returns the bracket of that body, and nothing when the name is not certain to name exactly one body here

 @example
 ```ts
 const body = theOneBodyOf({ name: 'other', body: -1, shape: moduleShapeOf({ text: 'mod other { }\n' }) });
 ```
 */
function theOneBodyOf({
  name,
  body,
  shape,
}: {
  readonly name: string;
  readonly body: number;
  readonly shape: ModuleShape;
},): { readonly body?: number } {
  /**
   The declarations of that name in that body.
   */
  const here = shape.declarations
    .filter(function inThisBody(declaration) {
      return declaration.enclosing === body;
    },)
    .filter(function isCalled(declaration) {
      return declaration.name === name;
    },);
  /**
   A `mod` with no body of that name makes the name another file's module on some build, so nothing here is certain.
   */
  if (here.some(function namesAFile(declaration) {
    return declaration.namesAFile;
  },))
    return {};
  /**
   Exactly one body of that name is the one arm this walk can go on through; two of them name two modules.
   */
  if (here.length !== 1)
    return {};
  /**
   The body that one declaration opens, which nothing opens when the declaration was read as a file module.
   */
  const [first,] = here;
  /**
   The bracket that one declaration opens.
   */
  const opened = first?.body ?? (-1);
  return opened < 0 ? {} : { body: opened, };
}

/**
 Whether a `macro_rules!` body stands in one body, whose text this reading cannot know.

 @param body - the bracket of the body to ask about

 @param shape - the declarations and macro bodies of the file's code

 @returns true when a macro's body stands in that body

 @example
 ```ts
 const holds = holdsAMacro({ body: -1, shape: moduleShapeOf({ text: 'macro_rules! m { () => { } }' }) });
 ```
 */
function holdsAMacro({
  body,
  shape,
}: {
  readonly body: number;
  readonly shape: ModuleShape;
},): boolean {
  return shape.macroHeldBy
    .includes(body,);
}

/**
 Whether one re-export statement is left out of round 6's count, because its path stays inside the inline module bodies of
 the file it is written in.

 Such a statement names no other file: the names it publishes are declared by a body this file holds, which only a build
 for another platform or another system compiles, and no path of the crate's tree can reach a body. It cannot go without
 moving those names into a file the tree reaches, which changes what such a build publishes, so it is no finding of this
 round. The check that bans a re-export outside an index file reads the same rule.

 The default is that a statement counts. It is left out only when the walk is certain at every step, and certain means
 exactly this and nothing else:

 - a segment names exactly one inline body in the body being walked, and that body holds no `mod` of the name with no
   body of its own;
 - the next segment is an item written in that body, or again exactly one inline body in it, and then the first rule
   again one level down;
 - the last segment, or every entry of a brace list read entry by entry, is a name the body the walk stands in declares
   by an item keyword written in it (`fn`, `struct`, `enum`, `union`, `trait`, `type`, `const`, `static`, whatever
   visibility and attributes stand before the keyword), or a `mod` of that name with a body of its own; the walk finds
   that declaration and never concludes it from what the name is not, and a glob is certain only when the body it opens
   declares no module with no body of its own and holds no `use` that carries a visibility.

 Everything else counts, and no shape needs a case of its own for that: two or more bodies of one name, whatever their
 attributes, because this reading resolves no `cfg`; a `mod` with no body of the name anywhere in the body being walked;
 a glob over a body that declares a file module or imports a name under a visibility; a name a body writes more than once
 in any way; a name the body brings in with `use` under any visibility, a rename with `as` among them; a name the body
 does not hold at all; a body holding a `macro_rules!` body, whose text this reading cannot know; and any construct this
 walk has no arm for.
 The fall-through answer of `staysInsideAnInlineBody` is "counts", so an unknown shape cannot be excused.

 A path that begins `crate::` or `super::` is never left out either.

 @param code - one file's code, its comments and literals blanked

 @param at - the place just after the statement's `use`, where its use tree begins

 @param enclosing - the bracket the statement stands in, which `moduleShapeOf` gives for its line

 @param shape - the declarations, the items and the bodies that publish an import of that file's code

 @returns true only when every entry of the path is certain to stay inside the bodies the statement's own body holds

 @example
 ```ts
 const leftOut = reExportsANameOfAnInlineModule({
   code: 'mod other { pub struct Link; }\npub use other::{Link};',
   at: 36,
   enclosing: -1,
   shape: moduleShapeOf({ text: 'mod other { pub struct Link; }\npub use other::{Link};' }),
 });
 ```
 */
export function reExportsANameOfAnInlineModule({
  code,
  at,
  enclosing,
  shape,
}: {
  readonly code: string;
  readonly at: number;
  readonly enclosing: number;
  readonly shape: ModuleShape;
},): boolean {
  /**
   The entries of the statement's path, read from the whole code by the crate's own reader of a use tree, so a brace
   list written over several lines is one entry per name and no line of it is read alone.
   */
  const tree = useTreeAt({
    text: code,
    at,
    prefix: [],
    depth: 0,
  },);
  /**
   The entries the statement writes, one per name it re-exports.
   */
  const { entries, } = tree;
  if (entries.length === 0)
    return false;
  return entries.every(function staysInside(entry) {
    /**
     The entry's first segment, which a path that begins at the crate root or a module above is never left out by.
     */
    const [first,] = entry.segments;
    if ((first === 'crate') || (first === 'super'))
      return false;
    /**
     The entry's segments, the optional `self` dropped because a body is reached from inside itself that way.
     */
    const written = entry.segments;
    /**
     Those segments from the name after `self::`, because a body is reached from inside itself that way.
     */
    const segments = first === 'self' ? written.slice(1,) : written;
    return staysInsideAnInlineBody({
      segments,
      glob: entry.glob,
      enclosing,
      shape,
    },);
  },);
}
