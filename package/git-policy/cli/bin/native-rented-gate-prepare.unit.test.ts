/**
 The one program a rented gate's checks start by name, held in the preparation that installs it.

 `package/git-policy/cli/bin/the-crate-split-rounds-left-linter-reading.ts` starts the repository linter by the name
 `monochromatic-lint`, which this workstation resolves through the gitignored `.cache/chromapm-bin` folder on the
 repository search path. A rented machine carries neither that folder nor a distribution package of the program,
 and the post-split checks run of 2026-12-10 answered every reading of it with `spawn monochromatic-lint ENOENT`.

 The three readings below hold the three halves of the fix: the release, its archive and that archive's digest come from
 `chromapm.lock.json` and never from a version typed here (`AGENTS.md` rule `OLR`), the preparation unpacks the release
 from that archive and links the program on the machine, and the directory the link stands in is one both of the gate's
 scripts hand the checks.

 Unapproved and non-final: the owner declares completion.
 */
import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  GATE_PREPARATION_ALREADY_LINE,
  gatePreparationScriptOf,
} from './native-rented-gate-prepare.ts';
import {
  checksScriptOf,
  gateScriptOf,
} from './native-rented-gate-script.ts';
import {
  RENTED_LAUNCHER_PATH,
  RENTED_LINTER_PREFIX,
  RENTED_PANTS_PREFIX,
} from './native-rented-machine-prepare.ts';
import {
  type RentedMachinePins,
  rentedMachinePins,
  TOOLCHAIN_LOCK_PATH,
} from './native-rented-machine-pins.ts';

/**
 The releases a control's script names, which are no machine's own and no repository's: the lock is what a real call
 reads, and the reading of it is a case of its own below.
 */
const FIXTURE_PINS: RentedMachinePins = {
  rust: 'nightly-2026-11-30',
  nextest: '0.9.152',
  pnpm: {
    release: '12.23.0',
    tarballUrl: 'https://example.invalid/pnpm-12.23.0.tar.gz',
    tarballSha256: 'b515e29f2ac1adc0fbe63173414a6682827baff24f17e7ad3476821bdef236ac',
  },
  node: {
    release: '26.13.1',
    tarballUrl: 'https://example.invalid/node-26.13.1.tar.gz',
    tarballSha256: '518674de2b621728a5e4486f5fb3b7d2900bb3cc4aa97969edaa463db99f9778',
  },
  lint: {
    release: '0.5.2-alpha.31',
    tarballUrl: 'https://example.invalid/monochromatic-lint-0.5.2-alpha.31.tar.gz',
    tarballSha256: '5aeb06f82056800ac23cd2d30c5172d23d33640923a1b8664b62bb2c1f845784',
  },
  pants: {
    release: '2.33.2',
    tarballUrl: 'https://example.invalid/pants.2.33.2-cp314-linux_x86_64',
    tarballSha256: '07621034273e2f61a1c532dd7d7124da32596a096ae3b794582bd87e3ceba112',
  },
};

/**
 The directory the checks' own search path holds at its tail, which is where a program linked by the preparation is
 found by the name a reading starts it with.
 */
const SYSTEM_PROGRAM_DIRECTORY = '/usr/local/bin';

/**
 The file the linter's archive is downloaded to on the machine before it is unpacked, as the preparation's own lines
 write it.
 */
const TARBALL_PATH = '/root/monochromatic-lint.tar.gz';

await describe({
  name: 'the gate preparation a rented machine runs',
  children: [
    it({
      name: 'unpacks the repository linter from the lock\'s archive, links it by name, and says which release it is',
      fn: async () => {
        /**
         The preparation's whole text.
         */
        const script = gatePreparationScriptOf({ pins: FIXTURE_PINS, },);
        expect(script,).toContain(`curl --fail --location --retry 2 --max-time 600 --output ${TARBALL_PATH} ${FIXTURE_PINS.lint.tarballUrl}`,);
        expect(script,).toContain(`printf '%s  %s\\n' ${FIXTURE_PINS.lint.tarballSha256} ${TARBALL_PATH} | sha256sum --check --strict -`,);
        expect(script,).toContain(`tar --extract --gzip --file ${TARBALL_PATH} --directory ${RENTED_LINTER_PREFIX} --strip-components=1`,);
        expect(script,).toContain(`ln --force --symbolic ${RENTED_LINTER_PREFIX}/monochromatic-lint ${SYSTEM_PROGRAM_DIRECTORY}/monochromatic-lint`,);
        expect(script,).toContain('monochromatic-lint --version',);
        expect(script,).toContain(GATE_PREPARATION_ALREADY_LINE,);
      },
    },),

    it({
      name: 'installs the locked Pants release and the environment launcher command',
      fn: async () => {
        /**
         The preparation's whole text.
         */
        const script = gatePreparationScriptOf({ pins: FIXTURE_PINS, },);
        expect(script,).toContain(FIXTURE_PINS.pants.tarballUrl,);
        expect(script,).toContain(`printf '%s  %s\\n' ${FIXTURE_PINS.pants.tarballSha256} /root/pants | sha256sum --check --strict -`,);
        expect(script,).toContain(`if test ! -x ${RENTED_PANTS_PREFIX}/pants; then`,);
        expect(script,).toContain(`ln --force --symbolic ${RENTED_PANTS_PREFIX}/pants /usr/local/bin/pants`,);
        expect(script,).toContain('pants --version',);
        expect(script,).toContain(RENTED_LAUNCHER_PATH,);
      },
    },),

    it({
      name: 'reads the linter release, its archive and that archive\'s digest out of the lock',
      fn: async () => {
        /**
         The lock as the file itself writes it, which the reading is compared against rather than a version typed here.
         */
        const lock = JSON.parse(await readFile(
          TOOLCHAIN_LOCK_PATH,
          'utf8',
        ),) as {
          readonly tools: Readonly<Record<string, {
            readonly version: string;
            readonly artifacts: Readonly<Record<string, { readonly url: string; readonly sha256: string; }>>;
          }>>;
        };
        /**
         The row of the lock that names the repository linter.
         */
        const row = lock.tools['cargo:monochromatic-lint'];
        if (row === undefined)
          throw new Error('chromapm.lock.json names no row for the repository linter',);
        /**
         The archive row a `c3-16-flex` machine installs.
         */
        const artifact = row.artifacts['linux-x64'];
        if (artifact === undefined)
          throw new Error('chromapm.lock.json names no linux-x64 archive for the repository linter',);
        /**
         What a real call reads.
         */
        const pins = await rentedMachinePins({},);
        expect(pins.lint.release,).toBe(row.version,);
        expect(pins.lint.tarballUrl,).toBe(artifact.url,);
        expect(pins.lint.tarballSha256,).toBe(artifact.sha256,);
      },
    },),

    it({
      name: 'links the linter into a directory both of the gate\'s scripts hand their checks',
      fn: async () => {
        /**
         The whole gate's script, whose checks run beside the gate.
         */
        const gate = gateScriptOf({
          archivePath: '/mnt/shared/subject.tar.gz',
          checksDeadlineSeconds: 900,
        },);
        /**
         The checks-only script, which is what a round runs while it mends one.
         */
        const checks = checksScriptOf({
          archivePath: '/mnt/shared/subject.tar.gz',
          checksDeadlineSeconds: 900,
        },);
        expect(gate,).toContain(`:${SYSTEM_PROGRAM_DIRECTORY}:`,);
        expect(checks,).toContain(`:${SYSTEM_PROGRAM_DIRECTORY}:`,);
      },
    },),
  ],
},);
