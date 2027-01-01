// Storing one OpenZFS module built on a rented archive machine and handing it to the add suite's guests.
//
// What:  names the tar and info files a stored module folder holds, reads that info, chooses a stored module by kernel
//        and OpenZFS release, stages the module built once into the caller's cache folder, writes the info lines, and
//        emits the shell lines that stage a built module folder and pack it into its tar.
// Why:   a guest may use a module only for the kernel release and OpenZFS release it was built for, and a folder the
//        caller names in ZFS_MODULE_CACHE_DIR can keep that module between runs.

import {
  access,
  copyFile,
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  OPENZFS_RELEASE,
} from './the-guest-and-openzfs-paths.ts';

//region Names and values

/**
 The tar file a stored module folder holds, holding the top folder {@link ZFS_MODULE_TOP_FOLDER} and the built
 OpenZFS userspace and modules.
 */
export const ZFS_MODULE_ARCHIVE_FILE_NAME: string = 'zfs-add-module.tar';

/**
 The file naming the kernel release, OpenZFS release and BTF mode a stored module tar was built for.
 */
export const ZFS_MODULE_INFO_FILE_NAME: string = 'zfs-add-module.info';

/**
 The top folder inside {@link ZFS_MODULE_ARCHIVE_FILE_NAME}, whose paths match the guest's installed paths under it.
 */
export const ZFS_MODULE_TOP_FOLDER: string = 'zfs-add-module';

/**
 The BTF mode a stored module needs to be usable: a module built against the kernel's own BTF exposes
 `/sys/kernel/btf/zfs` when loaded, while a synthetic-BTF kernel encodes it from a module built in the guest.
 */
const REAL_BTF_MODE = 'real';

//endregion Names and values

//region The info a stored module carries

/**
 What a stored module folder's info file says.
 */
export type StoredModuleInfo = {
  readonly ok: boolean;
  readonly kernelRelease: string;
  readonly openZfsRelease: string;
  readonly btfMode: string;
  readonly reason: string;
};

/**
 One usable stored module archive and the releases it was built for.
 */
export type StoredModuleArchive = {
  readonly folder: string;
  readonly tarPath: string;
  readonly kernelRelease: string;
  readonly openZfsRelease: string;
};

/**
 The answer of choosing a stored module: one archive, or why none matched.
 */
export type StoredModuleChoice = {
  readonly archive?: StoredModuleArchive;
  readonly reason: string;
};

/**
 The text one info file holds, one `key=value` line per fact.

 @param ok - whether the stored module can load

 @param kernelRelease - kernel release the module was built for

 @param openZfsRelease - OpenZFS release the module was built for

 @param btfMode - whether the module uses real BTF

 @param reason - why a build failed, empty when the module can load

 @returns the info text ending in a newline

 @example
 ```ts
 moduleInfoText({ ok: true, kernelRelease: '7.0.0-1022-gcp', openZfsRelease: '2.4.4-1', btfMode: 'real', reason: '' });
 ```
 */
export function moduleInfoText({
  ok,
  kernelRelease,
  openZfsRelease,
  btfMode,
  reason,
}: StoredModuleInfo,): string {
  /**
   The info file's lines before the final newline.
   */
  const lines = [
    `ok=${ok ? 'yes' : 'no'}`,
    `kernel_release=${kernelRelease}`,
    `openzfs_release=${openZfsRelease}`,
    `btf_mode=${btfMode}`,
    `reason=${reason.replaceAll(
      '\n',
      ' ',
    )}`,
  ];
  return `${lines.join('\n',)}\n`;
}

/**
 Absence of a stored module info file from a folder.
 */
const NO_STORED_MODULE_INFO: unique symbol = Symbol('a folder holds no stored module info file');

/**
 Read the facts out of one info file's text, absent lines reading as empty text and `ok` only as true for `yes`.

 @param text - the info file text

 @returns the parsed info

 @example
 ```ts
 moduleInfoFromText('ok=yes\nkernel_release=7.0.0-1022-gcp\nopenzfs_release=2.4.4-1\nbtf_mode=real\nreason=\n');
 ```
 */
export function moduleInfoFromText(text: string,): StoredModuleInfo {
  /**
   The key-value fields the text carried.
   */
  const fields = new Map<string, string>();
  for (const line of text.split('\n',)) {
    /**
     Where the equals sign separating key and value stands, or -1 when the line has none.
     */
    const equals = line.indexOf('=',);
    if (equals > 0) {
      fields.set(
        line.slice(
          0,
          equals,
        ),
        line.slice(equals + 1,),
      );
    }
  }
  return {
    ok: fields.get('ok',) === 'yes',
    kernelRelease: fields.get('kernel_release',) ?? '',
    openZfsRelease: fields.get('openzfs_release',) ?? '',
    btfMode: fields.get('btf_mode',) ?? '',
    reason: fields.get('reason',) ?? '',
  };
}

/**
 Read one folder's stored module info, or nothing when the folder holds no info file.

 @param folder - the folder that may hold {@link ZFS_MODULE_INFO_FILE_NAME}

 @returns the parsed info, or an absence marker when the info file is absent

 @throws Error when the info file exists but could not be read for another reason

 @example
 ```ts
 const info = await moduleInfoInFolder('/work/add-tests-build');
 ```
 */
export async function moduleInfoInFolder(folder: string,): Promise<StoredModuleInfo | typeof NO_STORED_MODULE_INFO> {
  try {
    return moduleInfoFromText(await readFile(
      join(
        folder,
        ZFS_MODULE_INFO_FILE_NAME,
      ),
      'utf8',
    ),);
  }
  catch (error: unknown) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return NO_STORED_MODULE_INFO;
    throw error;
  }
}

//endregion The info a stored module carries

//region Choosing and staging a stored module

/**
 Whether a path can be read, answering false only when the path is absent.

 @param path - the file or folder to check

 @returns whether the path exists and can be accessed

 @throws Error when access failed for another reason

 @example
 ```ts
 await pathIsPresent('/work/zfs-add-module.tar');
 ```
 */
async function pathIsPresent(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error: unknown) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Choose the stored module one folder holds when it matches both releases the guest needs.

 @param folder - the folder holding {@link ZFS_MODULE_INFO_FILE_NAME} and {@link ZFS_MODULE_ARCHIVE_FILE_NAME}

 @param kernelRelease - the kernel release the guest boots

 @param openZfsRelease - the OpenZFS release the recipe pins

 @returns the archive when usable, otherwise the reason this folder cannot serve the guest

 @example
 ```ts
 await storedModuleInFolder({ folder: '/work/add-tests-build', kernelRelease: '7.0.0-1022-gcp' });
 ```
 */
export async function storedModuleInFolder({
  folder,
  kernelRelease,
  openZfsRelease = OPENZFS_RELEASE,
}: {
  readonly folder: string;
  readonly kernelRelease: string;
  readonly openZfsRelease?: string;
},): Promise<StoredModuleChoice> {
  /**
   What this folder's info file says, absent when it has none.
   */
  const info = await moduleInfoInFolder(folder,);
  if (info === NO_STORED_MODULE_INFO)
    return { reason: `the folder ${folder} holds no ${ZFS_MODULE_INFO_FILE_NAME}`, };
  if (!info.ok)
    return { reason: `the stored module build in ${folder} failed${(info.reason === '') ? '' : `: ${info.reason}`}`, };
  if (info.kernelRelease !== kernelRelease) {
    return {
      reason: `the stored module in ${folder} was built for kernel ${info.kernelRelease}, not ${kernelRelease}`,
    };
  }
  if (info.openZfsRelease !== openZfsRelease) {
    return {
      reason: `the stored module in ${folder} was built for OpenZFS ${info.openZfsRelease}, not ${openZfsRelease}`,
    };
  }
  if (info.btfMode !== REAL_BTF_MODE) {
    return {
      reason: `the stored module in ${folder} was built in BTF mode '${info.btfMode}' rather than '${REAL_BTF_MODE}', so this guest's module BTF needs a build in the guest`,
    };
  }
  /**
   The tar file this folder's info describes.
   */
  const tarPath = join(
    folder,
    ZFS_MODULE_ARCHIVE_FILE_NAME,
  );
  if (!(await pathIsPresent(tarPath,)))
    return { reason: `the stored module in ${folder} holds no ${ZFS_MODULE_ARCHIVE_FILE_NAME}`, };
  return {
    archive: {
      folder,
      tarPath,
      kernelRelease: info.kernelRelease,
      openZfsRelease: info.openZfsRelease,
    },
    reason: '',
  };
}

/**
 Choose the first stored module among the folders that matches the guest's kernel and the pinned OpenZFS release.

 @param folders - folders to try in order, such as the caller's cache before the archive build folder

 @param kernelRelease - the kernel release the guest boots

 @param openZfsRelease - the OpenZFS release the recipe pins

 @returns the first usable archive, or why none of the folders matched

 @example
 ```ts
 await chooseStoredModule({ folders: ['/cache', '/work/add-tests-build'], kernelRelease: '7.0.0-1022-gcp' });
 ```
 */
export async function chooseStoredModule({
  folders,
  kernelRelease,
  openZfsRelease = OPENZFS_RELEASE,
}: {
  readonly folders: readonly string[];
  readonly kernelRelease: string;
  readonly openZfsRelease?: string;
},): Promise<StoredModuleChoice> {
  /**
   Why each folder that was tried could not serve the guest.
   */
  const reasons: string[] = [];
  for (const folder of folders) {
    try {
      /**
       The answer this folder's stored module gives.
       */
      // oxlint-disable-next-line no-await-in-loop -- one folder is read before the next, and the first matching one wins
      const choice = await storedModuleInFolder({
        folder,
        kernelRelease,
        openZfsRelease,
      },);
      if (choice.archive !== undefined)
        return choice;
      reasons.push(choice.reason,);
    }
    catch (error: unknown) {
      reasons.push(`reading the stored module in ${folder} failed: ${String(error,)}`,);
    }
  }
  if (folders.length === 0)
    return { reason: 'no folder holds a stored OpenZFS module', };
  return { reason: `no stored OpenZFS module matched kernel ${kernelRelease}: ${reasons.join('; ',)}`, };
}

/**
 Copy the module built once on the archive machine into the caller's named cache folder, when that folder does not
 already hold the same module for the same kernel.

 @param sourceFolder - folder holding the archive build's module tar and info

 @param cacheDirectory - folder named in `ZFS_MODULE_CACHE_DIR`

 @returns one log line when something was copied, or empty text otherwise

 @example
 ```ts
 await stageModuleArchiveInCache({ sourceFolder: '/logs/add-tests-build', cacheDirectory: '/cache' });
 ```
 */
export async function stageModuleArchiveInCache({
  sourceFolder,
  cacheDirectory,
}: {
  readonly sourceFolder: string;
  readonly cacheDirectory: string;
},): Promise<string> {
  /**
   What the archive machine's info file says, absent when it wrote none.
   */
  const info = await moduleInfoInFolder(sourceFolder,);
  if (info === NO_STORED_MODULE_INFO)
    return '';
  if (!info.ok)
    return '';
  if (info.openZfsRelease !== OPENZFS_RELEASE)
    return '';
  if (info.btfMode !== REAL_BTF_MODE)
    return '';
  if (resolve(sourceFolder,) === resolve(cacheDirectory,))
    return '';
  /**
   What the cache folder already holds, absent when it holds no info file.
   */
  const existing = await moduleInfoInFolder(cacheDirectory,);
  if ((existing !== NO_STORED_MODULE_INFO)
    && existing.ok
    && (existing.kernelRelease === info.kernelRelease)
    && (existing.openZfsRelease === info.openZfsRelease)
    && (existing.btfMode === REAL_BTF_MODE))
    return '';
  await mkdir(
    cacheDirectory,
    { recursive: true, },
  );
  await copyFile(
    join(
      sourceFolder,
      ZFS_MODULE_ARCHIVE_FILE_NAME,
    ),
    join(
      cacheDirectory,
      ZFS_MODULE_ARCHIVE_FILE_NAME,
    ),
  );
  await copyFile(
    join(
      sourceFolder,
      ZFS_MODULE_INFO_FILE_NAME,
    ),
    join(
      cacheDirectory,
      ZFS_MODULE_INFO_FILE_NAME,
    ),
  );
  return `zfs add suite: staged the OpenZFS ${info.openZfsRelease} module for kernel ${info.kernelRelease} into ${cacheDirectory}`;
}

//endregion Choosing and staging a stored module

//region Staging shell lines

/**
 The shell lines that write one stored module info file from shell variables or literals.

 @param infoPath - file to write

 @param okValueShell - shell word holding `yes` or `no`

 @param kernelReleaseShell - shell word holding the kernel release

 @param openZfsRelease - OpenZFS release literal

 @param btfModeShell - shell word holding the BTF mode

 @param reasonShell - shell word holding the reason, empty on success

 @returns shell lines ending in the info file

 @example
 ```ts
 writeModuleInfoLines({ infoPath: '/root/zfs-add-module.info', okValueShell: '"$ok"', kernelReleaseShell: '"$(uname --kernel-release)"', openZfsRelease: '2.4.4-1', btfModeShell: '"$btf"', reasonShell: '"$reason"' });
 ```
 */
export function writeModuleInfoLines({
  infoPath,
  okValueShell,
  kernelReleaseShell,
  openZfsRelease,
  btfModeShell,
  reasonShell,
}: {
  readonly infoPath: string;
  readonly okValueShell: string;
  readonly kernelReleaseShell: string;
  readonly openZfsRelease: string;
  readonly btfModeShell: string;
  readonly reasonShell: string;
},): readonly string[] {
  return [
    '{',
    `  printf 'ok=%s\\n' ${okValueShell}`,
    `  printf 'kernel_release=%s\\n' ${kernelReleaseShell}`,
    `  printf 'openzfs_release=%s\\n' '${openZfsRelease}'`,
    `  printf 'btf_mode=%s\\n' ${btfModeShell}`,
    `  printf 'reason=%s\\n' ${reasonShell}`,
    `} > ${infoPath}`,
  ];
}

/**
 The shell lines that copy the installed OpenZFS userspace, `/sbin/mount.zfs` and both modules for the running kernel
 into a staging folder, mark its OpenZFS release, and pack the folder into the stored module tar.

 @param stagingParent - folder holding the top folder {@link ZFS_MODULE_TOP_FOLDER} while it is packed

 @param tarPath - file to write the tar into

 @param openZfsRelease - OpenZFS release the installed module must state

 @returns shell lines that end with the tar written

 @example
 ```ts
 stagingOpenZfsModuleLines({ stagingParent: '/root/zfs-add-module-staging', tarPath: '/root/zfs-add-module.tar', openZfsRelease: '2.4.4-1' });
 ```
 */
export function stagingOpenZfsModuleLines({
  stagingParent,
  tarPath,
  openZfsRelease,
}: {
  readonly stagingParent: string;
  readonly tarPath: string;
  readonly openZfsRelease: string;
},): readonly string[] {
  /**
   The folder the packed tar carries as its top folder.
   */
  const stagingRoot = `${stagingParent}/${ZFS_MODULE_TOP_FOLDER}`;
  return [
    'KERNEL_RELEASE=$(uname --kernel-release)',
    `rm --recursive --force ${stagingParent}`,
    `mkdir --parents ${stagingRoot}/opt ${stagingRoot}/sbin ${stagingRoot}/modules/$KERNEL_RELEASE/extra`,
    `cp --archive /opt/openzfs-2.4.4 ${stagingRoot}/opt/openzfs-2.4.4`,
    'test -f /sbin/mount.zfs',
    `cp --archive /sbin/mount.zfs ${stagingRoot}/sbin/mount.zfs`,
    `cp --archive /lib/modules/$KERNEL_RELEASE/extra/spl.ko /lib/modules/$KERNEL_RELEASE/extra/zfs.ko ${stagingRoot}/modules/$KERNEL_RELEASE/extra/`,
    `if [ -f /usr/lib/systemd/system/zfs-zed.service ]; then mkdir --parents ${stagingRoot}/usr/lib/systemd/system && cp --archive /usr/lib/systemd/system/zfs-zed.service ${stagingRoot}/usr/lib/systemd/system/zfs-zed.service; fi`,
    `if [ -f /lib/systemd/system/zfs-zed.service ]; then mkdir --parents ${stagingRoot}/lib/systemd/system && cp --archive /lib/systemd/system/zfs-zed.service ${stagingRoot}/lib/systemd/system/zfs-zed.service; fi`,
    `test "$(modinfo --field version /lib/modules/$KERNEL_RELEASE/extra/zfs.ko)" = '${openZfsRelease}'`,
    `printf '%s\\n' '${openZfsRelease}' > ${stagingRoot}/openzfs-release`,
    `rm --force ${tarPath}`,
    `tar --create --file ${tarPath} --directory ${stagingParent} ${ZFS_MODULE_TOP_FOLDER}`,
    `rm --recursive --force ${stagingParent}`,
  ];
}

//endregion Staging shell lines
