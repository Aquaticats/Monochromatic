/**
 The reader that finds a Rust module's file by the module's own name.

 What:
  Hold `rustSourceFileOfModule` to a made-up crate: a module whose box a move changes, a module whose file is not named
  after it, a name two files declare and a name no file declares.
 Why:
  Three test files of this package read a Rust file of the crate to hold a value the crate writes, and each of them
  named the box that file stood in, so the crate's source split turned them red on a tree that builds. The reader is
  what they call now, and its two refusals are what keeps a plant or a half-finished move from passing as a green read:
  a copy of the needed file in another box would otherwise be read as the crate's own, and a file that moved out of every
  declaration would otherwise be passed over in silence.

 Unapproved and non-final: the owner declares completion.
 */
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
  sep,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RustModuleFileError,
  rustSourceFileOfModule,
} from './rust-source-file-of-module.ts';

/**
 The module every made-up crate here declares, whose name no move changes.
 */
const THE_MODULE = 'the_module_a_move_keeps';

/**
 A name no crate here declares, which is what a renamed module leaves behind.
 */
const A_NAME_NO_FILE_DECLARES = 'a_module_no_file_declares';

/**
 Write one made-up crate: its manifest and the source files named.

 @param options - the folder to write the crate in, and each source file with its text, by path from the crate's folder

 @returns the crate's folder

 @example
 ```ts
 await makesACrate({ root: '/tmp/f', sources: { 'src/lib.rs': 'pub mod a;\n' } });
 ```
 */
async function makesACrate({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: Readonly<Record<string, string>>;
},): Promise<string> {
  /**
   The crate's own folder, which holds the manifest of a package whose name nothing here reads.
   */
  const crateDirectory = join(
    root,
    'crate',
  );
  await mkdir(
    crateDirectory,
    { recursive: true, },
  );
  await writeFile(
    join(
      crateDirectory,
      'Cargo.toml',
    ),
    '[package]\nname = "a-made-up-crate"\n',
    'utf8',
  );
  await Promise.all(Object.entries(sources,)
    .map(async function writes(entry,): Promise<void> {
      /**
       The file's path from the crate's folder and the text it holds.
       */
      const [path, text,] = entry;
      /**
       The file itself, whose own folder the write makes.
       */
      const file = join(
        crateDirectory,
        ...path.split('/',),
      );
      await mkdir(
        dirname(file,),
        { recursive: true, },
      );
      await writeFile(
        file,
        text,
        'utf8',
      );
    },),);
  return crateDirectory;
}

/**
 The failure one reading raised, which a case asserts on rather than on a promise.

 @param read - the reading that must fail

 @returns what it threw

 @throws Error when the reading answered instead of failing, so a case cannot pass by reading nothing
 */
async function failureOf(read: Promise<unknown>,): Promise<unknown> {
  try {
    await read;
  }
  catch (thrown) {
    return thrown;
  }
  throw new Error('the reading answered where this case needs it refused',);
}

await describe({
  name: rustSourceFileOfModule.name,
  children: [
    //region The module is found, wherever a move puts its file

    it({
      name: 'finds a module of a box the crate declares, with the module path that names it',
      fn: async () => {
        await using root = await mkdtempDisposable(join(
          homedir(),
          'temp',
          'agent',
          'rust-source-file-of-module-',
        ),);
        /**
         The crate, whose module stands one box below its root.
         */
        const crateDirectory = await makesACrate({
          root: root.path,
          sources: {
            'src/lib.rs': 'pub mod a_box;\n',
            'src/a_box/mod.rs': `pub mod ${THE_MODULE};\n`,
            [`src/a_box/${THE_MODULE}.rs`]: 'pub const A_VALUE: u8 = 1;\n',
          },
        },);
        /**
         What the reading answers.
         */
        const read = await rustSourceFileOfModule({
          crateDirectory,
          module: THE_MODULE,
        },);
        expect(read.path,)
          .toEqual(['a_box', THE_MODULE,],);
        expect(read.file,)
          .toBe([
            crateDirectory,
            'src',
            'a_box',
            `${THE_MODULE}.rs`,
          ]
            .join(sep,),);
      },
    },),
    it({
      name: 'finds the module when a move puts its file in another box, which is the state a split leaves',
      fn: async () => {
        await using root = await mkdtempDisposable(join(
          homedir(),
          'temp',
          'agent',
          'rust-source-file-of-module-',
        ),);
        /**
         The box the crate declares the module in, which is the box a split moves the file out of.
         */
        const box = 'a_group/a_box';
        /**
         The crate, whose module stands two boxes below its root and whose declaration says so.
         */
        const crateDirectory = await makesACrate({
          root: root.path,
          sources: {
            'src/lib.rs': 'pub mod a_group;\n',
            'src/a_group/mod.rs': 'pub mod a_box;\n',
            [`src/${box}/mod.rs`]: `pub mod ${THE_MODULE};\n`,
            [`src/${box}/${THE_MODULE}.rs`]: 'pub const A_VALUE: u8 = 1;\n',
          },
        },);
        /**
         What the reading answers.
         */
        const read = await rustSourceFileOfModule({
          crateDirectory,
          module: THE_MODULE,
        },);
        expect(read.path,)
          .toEqual(['a_group', 'a_box', THE_MODULE,],);
        expect(read.file,)
          .toBe([
            crateDirectory,
            'src',
            'a_group',
            'a_box',
            `${THE_MODULE}.rs`,
          ]
            .join(sep,),);
      },
    },),
    it({
      name: 'finds a module through a path attribute, whose file is not named after it',
      fn: async () => {
        await using root = await mkdtempDisposable(join(
          homedir(),
          'temp',
          'agent',
          'rust-source-file-of-module-',
        ),);
        /**
         The file the declaration names, which carries a sidecar's suffix rather than the module's own name.
         */
        const file = `${THE_MODULE}_tests.rs`;
        /**
         The crate, whose one module is mounted by a path attribute.
         */
        const crateDirectory = await makesACrate({
          root: root.path,
          sources: {
            'src/lib.rs': `#[path = "${file}"]\nmod ${THE_MODULE};\n`,
            [`src/${file}`]: 'pub const A_VALUE: u8 = 1;\n',
          },
        },);
        /**
         What the reading answers.
         */
        const read = await rustSourceFileOfModule({
          crateDirectory,
          module: THE_MODULE,
        },);
        expect(read.file,)
          .toBe([
            crateDirectory,
            'src',
            file,
          ]
            .join(sep,),);
      },
    },),
    //endregion The module is found, wherever a move puts its file

    //region The reader refuses what it cannot answer

    it({
      name: 'refuses two files that declare the same name, naming each place and the count',
      fn: async () => {
        await using root = await mkdtempDisposable(join(
          homedir(),
          'temp',
          'agent',
          'rust-source-file-of-module-',
        ),);
        /**
         The boxes the crate declares the module in, which is what a copy left in an old box makes.
         */
        const boxes = ['a_box', 'another_box',];
        /**
         The crate, whose two boxes each declare a module of the same name.
         */
        const crateDirectory = await makesACrate({
          root: root.path,
          sources: {
            'src/lib.rs': boxes
              .map(function declares(box,): string {
                return `pub mod ${box};\n`;
              },)
              .join('',),
            ...Object.fromEntries(boxes.map(function boxOf(box,): [string, string] {
              return [
                `src/${box}/mod.rs`,
                `pub mod ${THE_MODULE};\n`,
              ];
            },),),
            ...Object.fromEntries(boxes.map(function fileOf(box,): [string, string] {
              return [
                `src/${box}/${THE_MODULE}.rs`,
                'pub const A_VALUE: u8 = 1;\n',
              ];
            },),),
          },
        },);
        /**
         What the reading refused with.
         */
        const thrown = await failureOf(rustSourceFileOfModule({
          crateDirectory,
          module: THE_MODULE,
        },),);
        expect(thrown,)
          .toBeInstanceOf(RustModuleFileError,);
        /**
         The refusal's own words, which a person reads.
         */
        const { message, } = thrown as Error;
        expect(message,)
          .toContain(THE_MODULE,);
        expect(message,)
          .toContain(String(boxes.length,),);
        for (const box of boxes) {
          expect(message,)
            .toContain(`${box}::${THE_MODULE}`,);
          expect(message,)
            .toContain(join(
              'src',
              box,
              `${THE_MODULE}.rs`,
            ),);
        }
      },
    },),
    it({
      name: 'refuses a name no file declares, naming the name, the count and what it searched',
      fn: async () => {
        await using root = await mkdtempDisposable(join(
          homedir(),
          'temp',
          'agent',
          'rust-source-file-of-module-',
        ),);
        /**
         The crate, which declares one module and not the name asked for.
         */
        const crateDirectory = await makesACrate({
          root: root.path,
          sources: {
            'src/lib.rs': `pub mod ${THE_MODULE};\n`,
            [`src/${THE_MODULE}.rs`]: 'pub const A_VALUE: u8 = 1;\n',
          },
        },);
        /**
         What the reading refused with.
         */
        const thrown = await failureOf(rustSourceFileOfModule({
          crateDirectory,
          module: A_NAME_NO_FILE_DECLARES,
        },),);
        expect(thrown,)
          .toBeInstanceOf(RustModuleFileError,);
        /**
         The refusal's own words, which a person reads.
         */
        const { message, } = thrown as Error;
        expect(message,)
          .toContain(A_NAME_NO_FILE_DECLARES,);
        expect(message,)
          .toContain('found 0 declaring that name',);
        expect(message,)
          .toContain(join(
            'src',
            'lib.rs',
          ),);
      },
    },),
    it({
      name: 'refuses a file that stands in the tree and that no declaration names',
      fn: async () => {
        await using root = await mkdtempDisposable(join(
          homedir(),
          'temp',
          'agent',
          'rust-source-file-of-module-',
        ),);
        /**
         The crate, whose box holds a file the library never declares.
         */
        const crateDirectory = await makesACrate({
          root: root.path,
          sources: {
            'src/lib.rs': `pub mod ${THE_MODULE};\n`,
            [`src/${THE_MODULE}.rs`]: 'pub const A_VALUE: u8 = 1;\n',
            [`src/a_box/${A_NAME_NO_FILE_DECLARES}.rs`]: 'pub const A_VALUE: u8 = 1;\n',
          },
        },);
        /**
         What the reading refused with.
         */
        const thrown = await failureOf(rustSourceFileOfModule({
          crateDirectory,
          module: A_NAME_NO_FILE_DECLARES,
        },),);
        expect(thrown,)
          .toBeInstanceOf(RustModuleFileError,);
        expect((thrown as Error).message,)
          .toContain('found 0 declaring',);
      },
    },),
    //endregion The reader refuses what it cannot answer
  ],
},);
