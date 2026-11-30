/**
 Copies the images an earlier `mvm` left in the data folder's `images/` into the
 account's cache folder, and leaves each old template's name pointing at its copy.

 `mvm` kept every image under `~/.local/share/mvm/images` until the project moved
 the two kinds of file it can make again into the account's cache folder
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "mvm's images"):

 - the cloud images, installer ISOs and installers it downloads, and
 - the `template-*.qcow2` files it bakes from them,

while a template a person built by hand stays in the data folder's `images/`
(`DATA_IMAGES_DIR` in `config.ts`), because it is the one kind of file there that
`mvm` cannot make again.

## Why a template's old name stays, as a link

`create.ts` makes a guest's disk with `qemu-img create -b <template>`, and a qcow2
header records the backing file as the path it was opened by, absolute here. A
guest made before this move therefore opens
`~/.local/share/mvm/images/template-ubuntu.qcow2` every time it starts, and a
missing file there is a guest that does not start.

So the old name is not removed. Once the copy is in the cache folder, a symbolic
link replaces the old file with one `rename`, which is atomic: the name is always
either the whole old file or a link to the whole new one. A guest whose disk
records either the old path or the new one reads the same bytes, and QEMU is not
told a link from a file: on this host, on 2026-12-01, a disk whose header named the
old path read the template's bytes through a link placed there, and the same probe
read different bytes once the old name held another image.

The link also makes a moved template behave exactly as a template in the cache
folder already does: re-baking it, by `mvm update` or by deleting it, reaches every
guest made from it, which the README's "Fedora guests and SELinux" section already
tells people to keep in mind. A second kind of behaviour for the guests made before
this change would be one more thing to get wrong.

A file mvm downloaded is the backing file of nothing, so its old copy is removed
outright.

## How a file crosses over

Copied to a temporary name inside the cache folder, flushed, and then published
with one `rename`: at every moment each file is whole where `mvm` used to read it
or whole where it reads it now, and a process killed at any instruction leaves a
whole file behind in one of the two folders.

The flush is a best effort. Node refuses `fsync` outright when its permission model
is on (`ERR_ACCESS_DENIED`, `fsync API is disabled when Permission Model is
enabled`, which is how this package's own test harness runs), and a copy of several
gigabytes cannot fail because of that: the write goes on unflushed there, and a
machine that loses power in that instant keeps what mvm's own downloads keep. Every
other host gets the flush. The folders are separate file systems on the
machine this was decided on (`~/.local/share` and `~/.cache` are two ZFS datasets),
so a `rename` of the old path itself fails with `EXDEV` there.

Nothing is locked. Two processes that both find one file copy it and each publishes
a whole copy of the same bytes; the second `rename` replaces the first with an
identical file, and both then replace the old name, one of them finding it already
replaced.

@module
 */

import {
  copyFile,
  mkdir,
  open,
  readdir,
  readlink,
  rename,
  rm,
  symlink,
} from 'node:fs/promises';
import { randomUUID, } from 'node:crypto';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  isAbsentPathError,
  pathExists,
} from './path-exists.ts';
import {
  IMAGE_FILE_NAMES_MVM_MADE,
  TEMPLATE_FILE_NAMES_MVM_BAKES,
} from './registry.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Reading one folder

/**
 Everything that stands in a folder, or nothing when the folder is not there.

 @param folder - absolute path of the folder to list

 @returns the entry names, which say nothing about whether an entry is a file

 @throws The operating system's failure when the folder is there but cannot be read

 @example
 ```ts
 const names = await namesUnder({ folder: '/home/somebody/.cache/mvm/images' });
 ```
 */
async function namesUnder({ folder, }: { readonly folder: string; },): Promise<readonly string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (isAbsentPathError(error,))
      return [];
    throw error;
  }
}

/**
 Whether a name is already a link to one path, as a pass that ran before leaves it.

 @param link - path the link stands at

 @param target - path the link has to point at

 @returns whether the name is a link to that path; false when nothing stands
 there, when the name is a file, and when it cannot be read

 @example
 ```ts
 await pointsAt({ link: '/home/somebody/.local/share/mvm/images/template-ubuntu.qcow2', target: '/home/somebody/.cache/mvm/images/template-ubuntu.qcow2' });
 ```
 */
async function pointsAt({
  link,
  target,
}: {
  readonly link: string;
  readonly target: string;
},): Promise<boolean> {
  /**
   Logger scoped to the read so a link that cannot be read is attributable.
   */
  const rl = tagged({
    tag: pointsAt.name,
    l,
  },);
  try {
    return (await readlink(link,))
      === target;
  }
  catch (error) {
    rl.debug(`${link} is not a link to ${target}: ${caughtValueText(error,)}`,);
    return false;
  }
}

//endregion Reading one folder

//region What the pass answers

/**
 One file copied from the data folder's images folder into the cache folder.
 */
export type MovedImage = {
  /**
   Path the file had in the data folder.
   */
  readonly from: string;
  /**
   Path of the copy mvm reads now.
   */
  readonly to: string;
};

/**
 A baked template whose old name could not become a link to its copy, so the whole
 old file stays beside the copy.
 */
export type KeptOldCopy = {
  /**
   Path of the copy mvm reads for a create made now.
   */
  readonly cacheCopy: string;
  /**
   Path of the whole file that stays, so a guest recording it still starts.
   */
  readonly oldCopy: string;
  /**
   Why the old name could not become a link, in the words of whatever failed.
   */
  readonly reason: string;
};

/**
 What one pass did, so a caller that prints nothing else can still be read by a
 test.
 */
export type ImagesMovedIntoTheCacheFolder = {
  /**
   Files whose copy is in the cache folder and whose old path is gone.
   */
  readonly removedOldCopies: readonly MovedImage[];
  /**
   Templates whose copy is in the cache folder and whose old name is now a link to
   it, so a guest recording that path still starts.
   */
  readonly linkedOldNames: readonly MovedImage[];
  /**
   Templates whose copy is in the cache folder while the whole old file stays,
   because the old name could not become a link.
   */
  readonly keptOldCopies: readonly KeptOldCopy[];
  /**
   Entries left where they are because mvm neither downloaded nor baked them.
   */
  readonly leftBecauseAPersonMadeThem: readonly string[];
};

/**
 The answer of a pass that found nothing of mvm's to move.

 @returns an outcome with every list empty

 @example
 ```ts
 const answer = emptyOutcome();
 answer.linkedOldNames.length; // 0
 ```
 */
function emptyOutcome(): ImagesMovedIntoTheCacheFolder {
  return {
    keptOldCopies: [],
    leftBecauseAPersonMadeThem: [],
    linkedOldNames: [],
    removedOldCopies: [],
  };
}

//endregion What the pass answers

//region One file crossing over

/**
 Copies one file into the cache folder and publishes it under its own name.

 The copy is written under a temporary name in the same folder and then renamed
 into place, so the name `mvm` reads holds either nothing or a whole file. The
 temporary name is removed when anything fails, which leaves the old copy as the
 only copy.

 @param from - path of the file in the data folder

 @param to - path the copy takes in the cache folder

 @throws Error naming both paths and what to do when the copy fails, such as a
 full disk; the file at `from` is untouched

 @example
 ```ts
 await copyIntoPlace({ from: '/home/somebody/.local/share/mvm/images/template-ubuntu.qcow2', to: '/home/somebody/.cache/mvm/images/template-ubuntu.qcow2' });
 ```
 */
async function copyIntoPlace({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): Promise<void> {
  /**
   Logger scoped to the copy so a failure names this step.
   */
  const rl = tagged({
    tag: copyIntoPlace.name,
    l,
  },);
  /**
   Folder the copy is written in, and the folder whose entry the rename changes.
   */
  const folder = dirname(to,);
  /**
   Name the copy is written under until it is whole: a name beginning with a dot so
   nothing lists it as an image, and a fresh suffix so two processes copying at
   once cannot write one file.
   */
  const temporary = join(
    folder,
    `.${basename(to,)}.copying-${randomUUID()}`,
  );
  try {
    await mkdir(
      folder,
      { recursive: true, },
    );
    await copyFile(
      from,
      temporary,
    );
    await flush({
      path: temporary,
      rl,
    },);
    await rename(
      temporary,
      to,
    );
  }
  catch (error) {
    rl.debug(`could not copy ${from} to ${to}: ${caughtValueText(error,)}`,);
    await rm(
      temporary,
      { force: true, },
    );
    throw new Error(
      `mvm could not move ${from} into the cache folder at ${to}: ${caughtValueText(error,)}. `
        + `The old file is still there and whole. Free the space it needs under ${folder} `
        + `and run the command again, or delete ${from} and let mvm download it again.`,
      { cause: error, },
    );
  }
  await flush({
    path: folder,
    rl,
  },);
}

/**
 Flushes one path to the disk, or says why it could not and goes on.

 Node refuses `fsync` when its permission model is on, and this package's test
 harness runs with it on, so a copy that could not be flushed is still a copy: what
 the flush adds is surviving a power loss in the same instant.

 @param path - file or folder whose entries are to be flushed

 @param rl - logger of the copy, which records a refusal it went on without

 @example
 ```ts
 await flush({ path: '/home/somebody/.cache/mvm/images/template-ubuntu.qcow2', rl });
 ```
 */
async function flush({
  path,
  rl,
}: {
  readonly path: string;
  readonly rl: { readonly debug: (message: string,) => void; };
},): Promise<void> {
  /**
   Descriptor of the file or folder, read only because a directory refuses a
   writable one, and closed however the flush ends.
   */
  await using handle = await open(
    path,
    'r',
  );
  try {
    await handle.sync();
  }
  catch (error) {
    rl.debug(`could not flush ${path}: ${caughtValueText(error,)}`,);
  }
}

/**
 Replaces the old file with a link to the copy, in one rename.

 @param from - path of the file in the data folder, which becomes the link

 @param rl - logger of the pass, which records a flush it went on without

 @param to - path of the copy the link points at

 @throws The operating system's failure when a link cannot be made or renamed over
 the old file; nothing changes in that case, so the whole old file stays

 @example
 ```ts
 await replaceWithLinkTo({ from: '/home/somebody/.local/share/mvm/images/template-ubuntu.qcow2', rl, to: '/home/somebody/.cache/mvm/images/template-ubuntu.qcow2' });
 ```
 */
async function replaceWithLinkTo({
  from,
  rl,
  to,
}: {
  readonly from: string;
  readonly rl: { readonly debug: (message: string,) => void; };
  readonly to: string;
},): Promise<void> {
  /**
   Folder the link is made in, whose entries the rename changes.
   */
  const folder = dirname(from,);
  /**
   Name the link is made under until it is renamed over the old file, so the old
   name never holds nothing.
   */
  const temporary = join(
    folder,
    `.${basename(from,)}.linking-${randomUUID()}`,
  );
  try {
    await symlink(
      to,
      temporary,
    );
    await rename(
      temporary,
      from,
    );
  }
  catch (error) {
    await rm(
      temporary,
      { force: true, },
    );
    throw error;
  }
  await flush({
    path: folder,
    rl,
  },);
}

//endregion One file crossing over

//region The pass

/**
 Copies the images an earlier mvm left in the data folder's images folder into
 the cache folder, and leaves each old template's name pointing at its copy.

 Runs where mvm is about to find or bake a template, which is the only place a
 cached image is needed: a command on a backend that keeps no local image, and a
 command that only lists a guest, executes in one or moves a file through it,
 never reaches this pass, so it moves nothing, waits for nothing and fails for
 nothing here.

 @param cacheImagesFolder - folder mvm reads its own images from now

 @param dataImagesFolder - `images` under the data folder, where an earlier mvm left them

 @returns what the pass did

 @throws Error naming both paths when a copy cannot be made; every file keeps its
 whole old copy in that case

 @example
 ```ts
 await moveImagesIntoTheCacheFolder({
   cacheImagesFolder: '/home/somebody/.cache/mvm/images',
   dataImagesFolder: '/home/somebody/.local/share/mvm/images',
 });
 ```
 */
export async function moveImagesIntoTheCacheFolder({
  cacheImagesFolder,
  dataImagesFolder,
}: {
  readonly cacheImagesFolder: string;
  readonly dataImagesFolder: string;
},): Promise<ImagesMovedIntoTheCacheFolder> {
  /**
   Logger scoped to this pass so every line it prints names it.
   */
  const rl = tagged({
    tag: moveImagesIntoTheCacheFolder.name,
    l,
  },);

  /**
   Everything that stands in the data folder's images folder, files and folders
   alike; nothing when the folder is not there, which is its state once every file
   of mvm's has moved.
   */
  const entries = await namesUnder({ folder: dataImagesFolder, },);

  /**
   Names of mvm's own files that stand there, sorted so two passes report the same
   order.
   */
  const mine: readonly string[] = entries
    .filter(function mvmWrote(name,) {
      return IMAGE_FILE_NAMES_MVM_MADE.has(name,);
    },)
    .toSorted();

  if (mine.length
    === 0)
    return emptyOutcome();

  /**
   Files whose copy is in the cache folder and whose old path is gone.
   */
  const removedOldCopies: MovedImage[] = [];
  /**
   Templates whose old name became a link to the copy.
   */
  const linkedOldNames: MovedImage[] = [];
  /**
   Templates whose old name could not become a link, so the whole old file stays.
   */
  const keptOldCopies: KeptOldCopy[] = [];

  for (const name of mine) {
    /**
     The file an earlier mvm left in the data folder.
     */
    const from = join(
      dataImagesFolder,
      name,
    );
    /**
     Where mvm reads that file now.
     */
    const to = join(
      cacheImagesFolder,
      name,
    );
    /**
     Whether this pass made the copy, rather than finding one a pass that stopped
     before it dealt with the old path had already made.
     */
    // oxlint-disable-next-line no-await-in-loop -- one file at a time keeps a full disk from leaving several copies half made
    const copied = !(await pathExists(to,));

    if (copied) {
      // oxlint-disable-next-line no-await-in-loop -- one file at a time, as above
      await copyIntoPlace({
        from,
        to,
      },);
    }

    if (!TEMPLATE_FILE_NAMES_MVM_BAKES.has(name,)) {
      // oxlint-disable-next-line no-await-in-loop -- one file at a time, as above
      await rm(
        from,
        { force: true, },
      );
      removedOldCopies.push({
        from,
        to,
      },);
      continue;
    }

    /**
     Whether the old name already leads to this copy, as a pass that ran before
     leaves it, which makes this file nothing to do.
     */
    // oxlint-disable-next-line no-await-in-loop -- one file at a time, as above
    const alreadyLinked = await pointsAt({
      link: from,
      target: to,
    },);
    if (alreadyLinked)
      continue;

    try {
      // oxlint-disable-next-line no-await-in-loop -- one file at a time, as above
      await replaceWithLinkTo({
        from,
        rl,
        to,
      },);
      linkedOldNames.push({
        from,
        to,
      },);
    }
    catch (error) {
      rl.debug(`could not replace ${from} with a link to ${to}: ${caughtValueText(error,)}`,);
      keptOldCopies.push({
        cacheCopy: to,
        oldCopy: from,
        reason: caughtValueText(error,),
      },);
    }
  }

  /**
   Entries that stand there and that mvm never wrote: a person's template, which
   stays, and any folder a person made beside it.
   */
  const leftBecauseAPersonMadeThem: readonly string[] = entries
    .filter(function aPersonMade(name,) {
      return !IMAGE_FILE_NAMES_MVM_MADE.has(name,);
    },)
    .toSorted()
    .map(function pathOf(name,) {
      return join(
        dataImagesFolder,
        name,
      );
    },);

  /**
   What the pass did.
   */
  const answer: ImagesMovedIntoTheCacheFolder = {
    keptOldCopies,
    leftBecauseAPersonMadeThem,
    linkedOldNames,
    removedOldCopies,
  };
  reportMovedImages({
    answer,
    cacheImagesFolder,
    dataImagesFolder,
    rl,
  },);
  return answer;
}

/**
 Prints what a pass did, and nothing when it had nothing to do.

 A pass that moves nothing prints nothing, so a host whose images are already
 where mvm reads them says nothing on every create. The files a person made are
 named in the pass that has news, not on every command after it.

 @param answer - what the pass did

 @param cacheImagesFolder - folder mvm reads its images from now, named in the first line

 @param dataImagesFolder - folder the old copies are in, named in the first line

 @param rl - logger of the pass, so every line carries its tag

 @example
 ```ts
 reportMovedImages({ answer, cacheImagesFolder, dataImagesFolder, rl });
 ```
 */
function reportMovedImages({
  answer,
  cacheImagesFolder,
  dataImagesFolder,
  rl,
}: {
  readonly answer: ImagesMovedIntoTheCacheFolder;
  readonly cacheImagesFolder: string;
  readonly dataImagesFolder: string;
  readonly rl: { readonly info: (message: string,) => void; };
},): void {
  /**
   One line per file the pass moved or dealt with, which is what decides whether it
   speaks at all.
   */
  const changes: string[] = [];
  for (const image of answer.removedOldCopies) {
    changes.push(`moved ${image.from} to ${image.to}`,);
  }
  for (const image of answer.linkedOldNames) {
    changes.push(
      `moved ${image.from} to ${image.to}, and left ${image.from} as a link to it: a guest made before this move has `
        + 'a disk that records the template it was made from by absolute path, so that name has to keep leading to the template',
    );
  }
  for (const kept of answer.keptOldCopies) {
    changes.push(
      `moved ${kept.oldCopy} to ${kept.cacheCopy}, and left the whole old file in place: mvm could not replace the old name `
        + `with a link to the copy (${kept.reason}). Nothing reads the old name except a guest whose disk records it, and `
        + 'such a guest still starts while the file is there; delete it once no guest made before this move is left.',
    );
  }
  if (changes.length === 0)
    return;

  rl.info(
    `moving the images an earlier mvm left in ${dataImagesFolder} into ${cacheImagesFolder}, where mvm reads them now`,
  );
  for (const change of changes)
    rl.info(change,);

  /**
   The entries mvm left because a person made them.
   */
  const theirs = answer.leftBecauseAPersonMadeThem;
  if (theirs.length === 0)
    return;
  /**
   Whether the pass left one entry or several, which the clause below says.
   */
  const one = (theirs.length === 1);
  rl.info(
    `left ${theirs.join(', ',)} in place: mvm neither downloaded nor baked ${one ? 'that entry' : 'those entries'}, `
      + `so ${one ? 'it is a person\'s' : 'they are a person\'s'}, and mvm reads a custom image name from that folder`,
  );
}

//endregion The pass
