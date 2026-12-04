import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  backupListingNames,
  backupListingsExist,
  GARAGE_PAIR_PATH,
  LOCAL_PAIR_PATH_IN_UNIT,
} from './bisync-backup-listings.ts';

/**
 Makes a disposable home with no bisync working folder.

 @returns the disposable home
 */
async function emptyHome() {
  return await mkdtempDisposable(join(scratchRoot(), 'garage-bisync-listings-',),);
}

/**
 Writes empty files into a home's bisync working folder.

 @param home - home folder whose `.cache/rclone/bisync` receives the names

 @param names - file names to create

 @returns nothing once every file exists
 */
async function writeListings({
  home,
  names,
}: Readonly<{
  home: string;
  names: readonly string[];
}>): Promise<void> {
  /**
   bisync's working folder in that home.
   */
  const folder = join(
    home,
    '.cache',
    'rclone',
    'bisync',
  );
  await mkdir(folder, { recursive: true, },);
  await Promise.all(names.map(async function writeEmpty(name,) {
    await writeFile(
      join(
        folder,
        name,
      ),
      '',
    );
  },),);
}

await describe({
  name: backupListingsExist.name,
  children: [
    it({
      name: 'finds both backups when both files of this home\'s own pair exist',
      fn: async function bothBackups() {
        await using home = await emptyHome();
        /**
         The two names this home's pair leaves behind.
         */
        const names = backupListingNames();
        await writeListings({
          home: home.path,
          names: [names.path1, names.path2,],
        },);
        expect(await backupListingsExist({ home: home.path, },),).toEqual({ exist: true, },);
      },
    },),
    it({
      name: 'one backup of the pair is not enough, whichever side it names',
      fn: async function oneSide() {
        await using firstSide = await emptyHome();
        /**
         The two names of the first home's pair.
         */
        const firstNames = backupListingNames();
        await writeListings({
          home: firstSide.path,
          names: [firstNames.path1,],
        },);
        expect((await backupListingsExist({ home: firstSide.path, },)).exist,).toBe(false,);
        await using secondSide = await emptyHome();
        /**
         The two names of the second home's pair.
         */
        const secondNames = backupListingNames();
        await writeListings({
          home: secondSide.path,
          names: [secondNames.path2,],
        },);
        expect((await backupListingsExist({ home: secondSide.path, },)).exist,).toBe(false,);
      },
    },),
    it({
      name: 'the listings the pair left while its local side was the folder itself are not the current pair\'s',
      fn: async function folderPairListings() {
        await using home = await emptyHome();
        /**
         Session name bisync gave the pair while the sync unit passed `%h/Plain` itself:
         both paths with `:` and `/` written as `_`, the leading `/` dropped.
         */
        const folderSession = [
          GARAGE_PAIR_PATH.replaceAll(':', '_',).replaceAll('/', '_',),
          join(home.path, 'Plain',).slice(1,).replaceAll('/', '_',),
        ].join('..',);
        await writeListings({
          home: home.path,
          names: [`${folderSession}.path1.lst-old`, `${folderSession}.path2.lst-old`,],
        },);
        expect((await backupListingsExist({ home: home.path, },)).exist,).toBe(false,);
      },
    },),
    it({
      name: 'the backups of another pair are not enough',
      fn: async function otherPair() {
        await using home = await emptyHome();
        await writeListings({
          home: home.path,
          names: ['other_pair..x.path1.lst-old', 'other_pair..x.path2.lst-old',],
        },);
        expect((await backupListingsExist({ home: home.path, },)).exist,).toBe(false,);
      },
    },),
    it({
      name: 'a missing working folder reports no backups and names the folder',
      fn: async function missingFolder() {
        await using home = await emptyHome();
        /**
         What the check found.
         */
        const found = await backupListingsExist({ home: home.path, },);
        expect(found.exist,).toBe(false,);
        expect(found.problem,).toContain(join('.cache', 'rclone', 'bisync',),);
      },
    },),
  ],
},);

await describe({
  name: backupListingNames.name,
  children: [
    it({
      name: 'names both files after the Garage path and the inline hasher remote, the same in every home',
      fn: async function exactNames() {
        expect(backupListingNames(),).toEqual({
          path1: 'garage_files_Plain.._hasher_.path1.lst-old',
          path2: 'garage_files_Plain.._hasher_.path2.lst-old',
        },);
      },
    },),
  ],
},);

await describe({
  name: 'rclone-bisync-garage.service',
  children: [
    it({
      name: 'every pass of the sync unit names the pair the backup check derives its names from',
      fn: async function unitNamesThePair() {
        /**
         The sync unit as the package ships it.
         */
        const unit = await readFile(new URL('../systemd/rclone-bisync-garage.service', import.meta.url,), 'utf8',);
        /**
         The unit's bisync passes.
         */
        const passes = unit.split('\n',).filter(function isPass(line,) {
          return line.startsWith('ExecStart=',);
        },);
        expect(passes.length > 0,).toBe(true,);
        for (const pass of passes) {
          expect(pass,).toContain(`rclone bisync ${GARAGE_PAIR_PATH} ${LOCAL_PAIR_PATH_IN_UNIT} `,);
        }
      },
    },),
  ],
},);
