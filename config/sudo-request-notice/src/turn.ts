/**
 Which notice of one sudo process is the newest.

 sudo runs its login steps again after a wrong password, so it starts a second notice while the first is up. Each
 notice writes its own number over that of the one before it, and one that finds another number there goes.

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Package logger root.
 */
const l = tagged({ tag: 'sudo-request-notice', },);

/**
 The place of one notice among those of its sudo process.

 @example
 ```ts
 const turn: Turn = { file: '/run/user/1000/sudo-request-notice/4321', starter: 4322, };
 ```
 */
export type Turn = {
  /**
   File shared by the notices of one sudo process.
   */
  readonly file: string;

  /**
   Number this notice writes: that of the child of sudo that started it, which no other notice of that sudo has.
   */
  readonly starter: number;
};

/**
 Makes this notice the newest of its sudo process.

 @param folder - folder of the person's session, whose files go when the session ends

 @param process - number of the sudo process

 @param starter - its child that started this notice

 @returns the place this notice has

 @example
 ```ts
 const turn = await takeTurn({ folder: '/run/user/1000', process: 4321, starter: 4322, },);
 ```
 */
export async function takeTurn({
  folder,
  process,
  starter,
}: {
  readonly folder: string;
  readonly process: number;
  readonly starter: number;
},): Promise<Turn> {
  /**
   File of the notices of this sudo process.
   */
  const file = join(
    folder,
    'sudo-request-notice',
    String(process,),
  );
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  await writeFile(
    file,
    String(starter,),
  );
  return {
    file,
    starter,
  };
}

/**
 Says whether no newer notice took over.

 @param file - file shared by the notices of one sudo process

 @param starter - number this notice wrote

 @returns whether this is the newest

 @example
 ```ts
 if (!(await hasTurn(turn,))) return;
 ```
 */
export async function hasTurn({
  file,
  starter,
}: Turn,): Promise<boolean> {
  try {
    return await readFile(
      file,
      'utf8',
    ) === String(starter,);
  }
  catch (error: unknown) {
    l.debug(`a newer notice came and went: ${caughtValueText(error,)}`,);
    return false;
  }
}

/**
 Removes the file of a sudo process that stopped waiting, unless a newer notice needs it.

 @param turn - the place this notice has

 @example
 ```ts
 await endTurn(turn,);
 ```
 */
export async function endTurn(turn: Turn,): Promise<void> {
  if (await hasTurn(turn,)) {
    await rm(
      turn.file,
      { force: true, },
    );
  }
}
