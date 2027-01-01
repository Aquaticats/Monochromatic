// The control that runs the installed hook and program inside a capped CachyOS container against stand-in
// headers packages and a stand-in local recipe: one upgrade, a second run, a failed build, a missing `bc`,
// and two kernels installed in one transaction. It also checks that pacman still owns the installed objects
// after the program replaces them in place.

import {
  appendFile,
  chmod,
  copyFile,
  mkdir,
  readFile,
  readdir,
  rm,
  stat,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import {
  spawn,
} from 'node:child_process';

/**
 The mounted package folder inside the container.
 */
const PACKAGE_ROOT = '/package';
/**
 Where the hook runs the built program.
 */
const PROGRAM_PATH = '/usr/lib/opensnitch-ebpf-module-rebuild/rebuild.mjs';
/**
 Where pacman finds the hook.
 */
const HOOK_PATH = '/etc/pacman.d/hooks/opensnitch-ebpf-module-rebuild.hook';
/**
 The configuration the program reads.
 */
const CONFIG_PATH = '/etc/opensnitch-ebpf-module-rebuild.conf';
/**
 The log a person can read later.
 */
const LOG_PATH = '/var/log/opensnitch-ebpf-module-rebuild.log';
/**
 Where OpenSnitch's kernel objects live.
 */
const OBJECT_DIR = '/usr/lib/opensnitchd/ebpf';
/**
 The three object file names the recipe installs.
 */
const OBJECT_NAMES = ['opensnitch.o', 'opensnitch-procs.o', 'opensnitch-dns.o'];
/**
 The local recipe folder the program builds.
 */
const RECIPE_DIR = '/var/tmp/builder-home/aur/opensnitch-ebpf-module-git';
/**
 The ordinary account that owns the recipe.
 */
const BUILDER = 'builder';
/**
 The build account's numeric uid and gid.
 */
const BUILDER_ID = '12345';
/**
 The build account's home folder.
 */
const BUILDER_HOME = '/var/tmp/builder-home';
/**
 A file whose line count proves how many successful builds ran.
 */
const BUILD_COUNT = '/var/tmp/builder-home/rebuild-count';
/**
 A scratch folder inside the disposable container.
 */
const WORK = '/var/tmp/opensnitch-rebuild-control';
/**
 The old kernel release the first installed package's objects name.
 */
const OLD_RELEASE = '7.3.8-1-cachyos';
/**
 The command paths in this image.
 */
const PACMAN = '/usr/bin/pacman';
const MAKEPKG = '/usr/bin/makepkg';
const RUNUSER = '/usr/bin/runuser';
const BSDTAR = '/usr/bin/bsdtar';
const CHOWN = '/usr/bin/chown';
const SH = '/bin/sh';
const ENV = '/usr/bin/env';

/**
 What one command printed and whether it exited zero.
 */
type Command = Readonly<{
  ok: boolean;
  text: string;
}>;

/**
 Prints one control result and marks the run failed when it did not hold.

 @param name - the control's plain sentence

 @param held - whether it held

 @param detail - the evidence in one line
 */
function report({
  name,
  held,
  detail,
}: Readonly<{
  name: string;
  held: boolean;
  detail: string;
}>): void {
  process.stdout.write(`${held ? 'PASS' : 'FAIL'} ${name}\n  ${detail}\n`,);
  if (!held) process.exitCode = 1;
}

/**
 Runs one command to its end, answering its combined output and exit status.

 @param words - the program and its words

 @param cwd - the working folder

 @returns the output and whether it exited zero
 */
async function run(words: readonly string[], cwd = '/',): Promise<Command> {
  const [program, ...args] = words;
  if (program === undefined) throw new Error('no program was named',);
  /**
   The combined output collected so far.
   */
  const collected = {
    text: '',
  };
  /**
   Adds one chunk to the combined output.

   @param chunk - the bytes printed
   */
  function collect(chunk: Buffer,): void {
    collected.text += chunk.toString('utf8',);
  }
  /**
   The started process.
   */
  const child = spawn(program, args, {
    cwd,
    stdio: [
      'ignore',
      'pipe',
      'pipe',
    ],
  },);
  child.stdout
    .on('data', collect,);
  child.stderr
    .on('data', collect,);
  return await new Promise<Command>(function settle(resolve,) {
    child.once('error', function unrun(error: Error,) {
      resolve({
        ok: false,
        text: `${collected.text}${String(error,)}`,
      },);
    },);
    child.once('close', function closed(status,) {
      resolve({
        ok: status === 0,
        text: collected.text,
      },);
    },);
  },);
}

/**
 Runs a command that must succeed, throwing its output when it does not.

 @param words - the program and its words

 @param cwd - the working folder

 @returns its combined output
 */
async function must(words: readonly string[], cwd = '/',): Promise<string> {
  /**
   What the command answered.
   */
  const result = await run(words, cwd,);
  if (!result.ok) {
    throw new Error(`command failed: ${words.join(' ',)}\n${result.text}`,);
  }
  return result.text;
}

/**
 Creates a folder and every parent.

 @param path - the folder to create
 */
async function makeFolder(path: string,): Promise<void> {
  await mkdir(path, {
    recursive: true,
  },);
}

/**
 Writes one file and sets its mode.

 @param path - the file to write

 @param text - its contents

 @param mode - its mode
 */
async function writeText({
  path,
  text,
  mode = 0o644,
}: Readonly<{
  path: string;
  text: string;
  mode?: number;
}>): Promise<void> {
  await makeFolder(dirname(path,),);
  await writeFile(path, text, 'utf8',);
  await chmod(path, mode,);
}

/**
 Writes the local recipe's PKGBUILD and makes the build account its owner.

 @param options - whether the build fails and what makedepends to name
 */
async function writeRecipe({
  failing = false,
  deps = '',
}: Readonly<{
  failing?: boolean;
  deps?: string;
}>): Promise<void> {
  /**
   The build function body the fixture runs.
   */
  const build = failing
    ? [
      'build() {',
      String.raw`  printf "forced build failure\n" >&2`,
      '  return 1',
      '}',
    ].join('\n',)
    : [
      'build() {',
      `  printf "build\\n" >> ${BUILD_COUNT}`,
      '  release="$(uname -r)"',
      String.raw`  printf "debug /usr/lib/modules/%s/build/include/linux/version.h\n" "$release" > object.txt`,
      '}',
    ].join('\n',);
  /**
   The PKGBUILD text.
   */
  const text = [
    'pkgname=opensnitch-ebpf-module-git',
    'pkgver=1.8.0',
    'pkgrel=2',
    "arch=('any')",
    `makedepends=(${deps})`,
    'source=()',
    'sha256sums=()',
    build,
    'package() {',
    '  install -Dm644 object.txt "$pkgdir/usr/lib/opensnitchd/ebpf/opensnitch.o"',
    '  install -Dm644 object.txt "$pkgdir/usr/lib/opensnitchd/ebpf/opensnitch-procs.o"',
    '  install -Dm644 object.txt "$pkgdir/usr/lib/opensnitchd/ebpf/opensnitch-dns.o"',
    '}',
    '',
  ].join('\n',);
  await writeText({
    path: join(RECIPE_DIR, 'PKGBUILD',),
    text,
  },);
  await makeFolder(RECIPE_DIR,);
  await makeFolder(BUILDER_HOME,);
  await must([CHOWN, '-R', `${BUILDER_ID}:${BUILDER_ID}`, RECIPE_DIR,],);
  await must([CHOWN, '-R', `${BUILDER_ID}:${BUILDER_ID}`, BUILDER_HOME,],);
}

/**
 Writes a package folder and packs it as a pacman package file.

 @param options - package name, version and files keyed by their system path

 @returns the package file's path
 */
async function makePackage({
  name,
  version,
  files,
}: Readonly<{
  name: string;
  version: string;
  files: Readonly<Record<string, string>>;
}>): Promise<string> {
  /**
   The package's staging folder.
   */
  const folder = join(WORK, 'packages', `${name}-${version}`,);
  await makeFolder(folder,);
  /**
   The package's metadata text.
   */
  const pkginfo = [
    `pkgname = ${name}`,
    `pkgbase = ${name}`,
    `pkgver = ${version}-1`,
    'pkgdesc = stand-in package for the rebuild control',
    'url = none',
    'builddate = 1',
    'packager = control',
    'size = 1024',
    'arch = any',
    'license = custom:none',
    '',
  ].join('\n',);
  await writeText({
    path: join(folder, '.PKGINFO',),
    text: pkginfo,
  },);
  await makeFolder(join(folder, 'usr',),);
  const entries = Object.entries(files,);
  await Promise.all(entries.map(async function writesOne([path, text,]: readonly [
    string,
    string,
  ],) {
    await writeText({
      path: join(folder, path,),
      text,
    },);
  },),);
  /**
   The package file's path.
   */
  const output = join(WORK, 'packages', `${name}-${version}-1-any.pkg.tar.zst`,);
  await must([
    BSDTAR,
    '--create',
    '--zstd',
    '--file',
    output,
    '--directory',
    folder,
    '.PKGINFO',
    'usr',
  ],);
  return output;
}

/**
 Builds the headers package for one release.

 @param options - package name, package version and kernel release

 @returns the package file's path
 */
async function makeHeaders({
  name,
  version,
  release,
}: Readonly<{
  name: string;
  version: string;
  release: string;
}>): Promise<string> {
  /**
   The tree folder under `/usr/lib/modules`.
   */
  const tree = `usr/lib/modules/${release}/build`;
  return await makePackage({
    name,
    version,
    files: {
      [`${tree}/Makefile`]: 'all:\n',
      [`${tree}/include/config/kernel.release`]: `${release}\n`,
    },
  },);
}

/**
 Installs one or more local packages through pacman without the hook sandbox.

 @param packages - the package file paths

 @returns pacman's combined output
 */
async function installPackages(packages: readonly string[],): Promise<string> {
  return await must([
    PACMAN,
    '--disable-sandbox',
    '--upgrade',
    '--noconfirm',
    ...packages,
  ],);
}

/**
 Reads all three installed objects as text and reports whether each holds the release marker.

 @param release - the kernel release they must name

 @returns whether every object carries `/usr/lib/modules/<release>/build/`
 */
async function objectsName(release: string,): Promise<boolean> {
  /**
   The marker each object must carry.
   */
  const marker = `/usr/lib/modules/${release}/build/`;
  /**
   The contents of the three objects.
   */
  const texts = await Promise.all(OBJECT_NAMES.map(async function reads(name: string,) {
    return await readFile(join(OBJECT_DIR, name,), 'utf8',);
  },),);
  return texts.every(function holds(text: string,) {
    return text.includes(marker,);
  },);
}

/**
 Counts the lines the stand-in build appended to its counter.

 @returns the number of successful builds
 */
async function buildCount(): Promise<number> {
  try {
    /**
     The counter's contents.
     */
    const text = await readFile(BUILD_COUNT, 'utf8',);
    return text.split('\n',)
      .filter(function nonEmpty(line: string,) {
        return line !== '';
      },).length;
  }
  catch (_error) {
    return 0;
  }
}

/**
 Reads the rebuild log, or empty text when it does not exist.

 @returns the log's contents
 */
async function readLog(): Promise<string> {
  try {
    return await readFile(LOG_PATH, 'utf8',);
  }
  catch (_error) {
    return '';
  }
}

/**
 Removes the rebuild log and the build counter before one control.

 @returns nothing, after both are gone
 */
async function resetEvidence(): Promise<void> {
  await rm(LOG_PATH, {
    force: true,
  },);
  await rm(BUILD_COUNT, {
    force: true,
  },);
}

/**
 Installs the program, hook, configuration, build account and initial OpenSnitch package.

 @returns nothing, once the machine has an old OpenSnitch object set and no `bc`
 */
async function setUp(): Promise<void> {
  /**
   The image's passwd file.
   */
  const passwd = await readFile('/etc/passwd', 'utf8',);
  if (!passwd.includes(`${BUILDER}:`,)) {
    await appendFile(
      '/etc/passwd',
      `${BUILDER}:x:${BUILDER_ID}:${BUILDER_ID}:Builder:${BUILDER_HOME}:/bin/sh\n`,
      'utf8',
    );
  }
  /**
   The image's group file.
   */
  const group = await readFile('/etc/group', 'utf8',);
  if (!group.includes(`${BUILDER}:`,)) {
    await appendFile('/etc/group', `${BUILDER}:x:${BUILDER_ID}:\n`, 'utf8',);
  }
  await makeFolder(BUILDER_HOME,);
  await makeFolder(WORK,);
  await chmod(WORK, 0o755,);
  await symlink('/usr/local/bin/node', '/usr/bin/node',);
  await makeFolder(dirname(PROGRAM_PATH,),);
  await makeFolder(dirname(HOOK_PATH,),);
  await copyFile(join(PACKAGE_ROOT, 'dist/final/node/rebuild.mjs',), PROGRAM_PATH,);
  await chmod(PROGRAM_PATH, 0o644,);
  await copyFile(join(PACKAGE_ROOT, 'pacman/opensnitch-ebpf-module-rebuild.hook',), HOOK_PATH,);
  await chmod(HOOK_PATH, 0o644,);
  await writeText({
    path: CONFIG_PATH,
    text: `recipe_dir=${RECIPE_DIR}\nbuild_user=${BUILDER}\n`,
  },);
  await must([CHOWN, '-R', `${BUILDER_ID}:${BUILDER_ID}`, BUILDER_HOME,],);
  await makeFolder(RECIPE_DIR,);
  /**
   The initial OpenSnitch package folder.
   */
  const initialRecipe = join(WORK, 'initial-recipe',);
  await makeFolder(initialRecipe,);
  /**
   One old object's text.
   */
  const oldObject = `debug /usr/lib/modules/${OLD_RELEASE}/build/include/linux/version.h\n`;
  /**
   The initial recipe's PKGBUILD.
   */
  const initialPkgbuild = [
    'pkgname=opensnitch-ebpf-module-git',
    'pkgver=1.8.0.r224.a1353848',
    'pkgrel=2',
    "arch=('any')",
    'source=()',
    'sha256sums=()',
    'package() {',
    `  printf '%s' '${oldObject}' > object.txt`,
    '  install -Dm644 object.txt "$pkgdir/usr/lib/opensnitchd/ebpf/opensnitch.o"',
    '  install -Dm644 object.txt "$pkgdir/usr/lib/opensnitchd/ebpf/opensnitch-procs.o"',
    '  install -Dm644 object.txt "$pkgdir/usr/lib/opensnitchd/ebpf/opensnitch-dns.o"',
    '}',
    '',
  ].join('\n',);
  await writeText({
    path: join(initialRecipe, 'PKGBUILD',),
    text: initialPkgbuild,
  },);
  await must([CHOWN, '-R', `${BUILDER_ID}:${BUILDER_ID}`, initialRecipe,],);
  await must([
    RUNUSER,
    '--user',
    BUILDER,
    '--',
    ENV,
    `HOME=${BUILDER_HOME}`,
    'PATH=/usr/sbin:/usr/bin:/sbin:/bin',
    'LC_ALL=C',
    MAKEPKG,
    '--cleanbuild',
    '--force',
    '--nocolor',
    '--noconfirm',
  ], initialRecipe,);
  /**
   The initial package file's name.
   */
  const initialEntries = await readdir(initialRecipe,);
  /**
   The initial package's path.
   */
  const initialPackage = initialEntries.find(function isPackage(name: string,) {
    return name.endsWith('.pkg.tar.zst',);
  },);
  if (initialPackage === undefined) throw new Error('the initial recipe made no package',);
  await installPackages([join(initialRecipe, initialPackage,),],);
  await writeRecipe({},);
}

/**
 Runs the successful upgrade control, the second-run control, the failed build and the missing `bc` run.

 @returns nothing
 */
async function upgradeAndFailures(): Promise<void> {
  await resetEvidence();
  /**
   The first headers package.
   */
  const first = await makeHeaders({
    name: 'linux-cachyos-headers',
    version: '7.4.0',
    release: '7.4.0-1-cachyos',
  },);
  /**
   What pacman printed while the hook ran.
   */
  const upgraded = await installPackages([first,],);
  /**
   Whether pacman still names the package as the owner of the first object.
   */
  const owns = await must([
    PACMAN,
    '--query',
    '--owns',
    join(OBJECT_DIR, 'opensnitch.o',),
  ],);
  /**
   What pacman's full file check says about the replaced objects.
   */
  const check = await run([
    PACMAN,
    '--query',
    '--check',
    '--check',
    'opensnitch-ebpf-module-git',
  ],);
  report({
    name: 'GREEN: a default headers upgrade ends with the program built for the new kernel and installed',
    held: upgraded.includes('OpenSnitch kernel program was rebuilt against the headers of kernel 7.4.0-1-cachyos and installed.',)
      && await objectsName('7.4.0-1-cachyos',),
    detail: `output has rebuilt sentence: ${String(upgraded.includes('rebuilt against the headers',))}; objects name 7.4.0-1-cachyos: ${String(await objectsName('7.4.0-1-cachyos',))}; pacman output:\n${upgraded}`,
  },);
  /**
   The package file the first build produced in the recipe folder.
   */
  const recipeEntries = await readdir(RECIPE_DIR,);
  const builtPackage = recipeEntries.find(function isBuiltPackage(name: string,) {
    return name.endsWith('.pkg.tar.zst',);
  },);
  /**
   Whether the package file exists and is owned by the build account.
   */
  const packageOwner = builtPackage === undefined
    ? -1
    : (await stat(join(RECIPE_DIR, builtPackage,),)).uid;
  /**
   The owner of the build counter the recipe wrote.
   */
  const counterOwner = (await stat(BUILD_COUNT,)).uid;
  report({
    name: 'GREEN: the build ran as the recipe owner, never root, and produced a builder-owned package',
    held: (await buildCount() === 1)
      && ((await stat(RECIPE_DIR,)).uid === 12_345)
      && (packageOwner === 12_345)
      && (counterOwner === 12_345),
    detail: `successful builds: ${String(await buildCount())}; recipe owner uid: ${String((await stat(RECIPE_DIR,)).uid)}; package owner uid: ${String(packageOwner)}; build counter owner uid: ${String(counterOwner)}`,
  },);
  report({
    name: 'GREEN: pacman still owns every replaced object, and its full file check reports each one modified',
    held: owns.includes('opensnitch-ebpf-module-git',)
      && (!check.ok)
      && OBJECT_NAMES.every(function namesIn(name: string,) {
        return check.text.includes(join(OBJECT_DIR, name,),);
      },),
    detail: `pacman --query --owns: ${owns.trim()}; pacman --query --check --check: ${check.text.trim().replaceAll('\n', ' | ',)}`,
  },);
  /**
   A second headers package for the same release, so the hook runs again with nothing new to build.
   */
  const second = await makeHeaders({
    name: 'linux-cachyos-headers',
    version: '7.4.0.1',
    release: '7.4.0-1-cachyos',
  },);
  /**
   What pacman printed on the second run.
   */
  const repeated = await installPackages([second,],);
  report({
    name: 'GREEN: a second run with nothing new builds nothing and says so',
    held: repeated.includes('already built for kernel 7.4.0-1-cachyos; nothing was built.',)
      && (await buildCount() === 1),
    detail: `successful builds after second run: ${String(await buildCount())}; output has already-built sentence: ${String(repeated.includes('nothing was built',))}`,
  },);
  await writeRecipe({
    failing: true,
  },);
  /**
   A headers package for which the build fails.
   */
  const failing = await makeHeaders({
    name: 'linux-cachyos-headers',
    version: '7.5.0',
    release: '7.5.0-1-cachyos',
  },);
  /**
   What pacman printed while the failed build hook ran.
   */
  const failedRun = await installPackages([failing,],);
  /**
   The log written by the failed build.
   */
  const failedLog = await readLog();
  report({
    name: 'GREEN: a failed build does not fail the kernel update and leaves the program that was installed',
    held: failedRun.includes('OpenSnitch kernel program was not rebuilt for kernel 7.5.0-1-cachyos.',)
      && failedRun.includes('left as it was',)
      && await objectsName('7.4.0-1-cachyos',)
      && failedLog.includes('forced build failure',),
    detail: `pacman succeeded: ${String(failedRun.includes('OpenSnitch kernel program was not rebuilt',))}; old objects name 7.4.0-1-cachyos: ${String(await objectsName('7.4.0-1-cachyos',))}; log has build error: ${String(failedLog.includes('forced build failure',))}`,
  },);
  await writeRecipe({
    deps: "'bc'",
  },);
  /**
   A headers package installed while the recipe needs the missing `bc`.
   */
  const missingBcHeaders = await makeHeaders({
    name: 'linux-cachyos-headers',
    version: '7.6.0',
    release: '7.6.0-1-cachyos',
  },);
  /**
   What pacman printed while the missing-bc hook ran.
   */
  const missingBcRun = await installPackages([missingBcHeaders,],);
  /**
   The log written by the missing-bc attempt.
   */
  const missingBcLog = await readLog();
  report({
    name: 'GREEN: a missing bc names bc and its install command, keeps the old program, and still lets pacman succeed',
    held: missingBcRun.includes('The build stopped because the program bc is missing.',)
      && missingBcRun.includes('sudo pacman --sync --needed --asexplicit bc',)
      && await objectsName('7.4.0-1-cachyos',)
      && missingBcLog.includes('Missing dependencies:',)
      && missingBcLog.includes('-> bc',)
      && (!((await run(['bc', '--version',],)).ok)),
    detail: `output names bc: ${String(missingBcRun.includes('program bc is missing',))}; objects still name 7.4.0-1-cachyos: ${String(await objectsName('7.4.0-1-cachyos',))}; bc still absent: ${String(!((await run(['bc', '--version',],)).ok))}`,
  },);
}

/**
 Runs the two controls where more than one kernel is installed in one transaction.

 @returns nothing
 */
async function twoKernels(): Promise<void> {
  await writeRecipe({},);
  /**
   The default headers package for the next successful build.
   */
  const defaultHeaders = await makeHeaders({
    name: 'linux-cachyos-headers',
    version: '7.7.0',
    release: '7.7.0-1-cachyos',
  },);
  /**
   An LTS headers package installed in the same transaction, which the hook's target must not match.
   */
  const ltsHeaders = await makeHeaders({
    name: 'linux-cachyos-lts-headers',
    version: '6.19.0',
    release: '6.19.0-1-cachyos-lts',
  },);
  /**
   What pacman printed while both headers packages were installed.
   */
  const both = await installPackages([defaultHeaders, ltsHeaders,],);
  report({
    name: 'GREEN: a default and an LTS headers tree installed in one transaction build only for the default kernel',
    held: both.includes('OpenSnitch kernel program was rebuilt against the headers of kernel 7.7.0-1-cachyos and installed.',)
      && await objectsName('7.7.0-1-cachyos',)
      && (await buildCount() === 2),
    detail: `objects name 7.7.0-1-cachyos: ${String(await objectsName('7.7.0-1-cachyos',))}; successful builds: ${String(await buildCount())}`,
  },);
  /**
   A manual run for the release the installed objects already name.
   */
  const manualRepeat = await run([
    process.execPath,
    PROGRAM_PATH,
    '--release',
    '7.7.0-1-cachyos',
  ],);
  report({
    name: 'GREEN: a manual --release run with nothing new builds nothing and exits zero',
    held: manualRepeat.ok
      && manualRepeat.text.includes('OpenSnitch kernel program is already built for kernel 7.7.0-1-cachyos; nothing was built.',),
    detail: `exit ok: ${String(manualRepeat.ok)}; output: ${manualRepeat.text.trim()}`,
  },);

  /**
   The first of two default headers packages installed in one transaction.
   */
  const secondDefault = await makeHeaders({
    name: 'linux-cachyos-headers',
    version: '7.8.0',
    release: '7.8.0-1-cachyos',
  },);
  /**
   The second default headers package installed in the same transaction.
   */
  const altHeaders = await makeHeaders({
    name: 'linux-cachyos-headers-alt',
    version: '7.9.0',
    release: '7.9.0-1-cachyos',
  },);
  /**
   What pacman printed when two default trees were installed at once.
   */
  const ambiguous = await installPackages([secondDefault, altHeaders,],);
  report({
    name: 'GREEN: two default cachyos headers trees in one transaction refuse both and keep the old program',
    held: ambiguous.includes('more than one default kernel headers tree',)
      && await objectsName('7.7.0-1-cachyos',)
      && (await buildCount() === 2),
    detail: `output names the refusal: ${String(ambiguous.includes('more than one default kernel headers tree',))}; objects still name 7.7.0-1-cachyos: ${String(await objectsName('7.7.0-1-cachyos',))}; successful builds: ${String(await buildCount())}`,
  },);
}

/**
 Runs every control in order.

 @returns the process's status: 0 when every control held, 1 otherwise
 */
async function main(): Promise<number> {
  await setUp();
  report({
    name: 'setup: the old OpenSnitch objects are installed and name the old kernel',
    held: await objectsName(OLD_RELEASE,),
    detail: `objects name ${OLD_RELEASE}: ${String(await objectsName(OLD_RELEASE,))}`,
  },);
  await upgradeAndFailures();
  await twoKernels();
  /**
   A manual run naming a headers release that does not exist.
   */
  const manualMissing = await run([
    process.execPath,
    PROGRAM_PATH,
    '--release',
    '9.9.9-1-cachyos',
  ],);
  report({
    name: 'GREEN: a manual --release run that cannot build exits non-zero and prints the plain failure',
    held: (!manualMissing.ok)
      && manualMissing.text.includes('OpenSnitch kernel program was not rebuilt for kernel 9.9.9-1-cachyos.',),
    detail: `exit ok: ${String(manualMissing.ok)}; output: ${manualMissing.text.trim().replaceAll('\n', ' | ',)}`,
  },);
  return process.exitCode === 1 ? 1 : 0;
}

process.exitCode = await main();
