/**
 The branch scan's controls: one line each refusing class must find and one it
 must not, the location each finding prints, and what the scan never prints.

 Every value here is made up for this file. An address that must be found is four
 invented numbers, joined here so the digits never stand in this file as an
 address; a documentation-range address is the one that must not be found; the
 labels are invented of the shape a round gives them; and the key material and the
 identifiers are joined from parts for the same reason. No provider was asked
 anything, and no machine was rented.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  addedLinesIn,
  type BranchScanDependencies,
  type BranchText,
  CLEAN_EXIT_STATUS,
  commitMessageLinesIn,
  FINDINGS_EXIT_STATUS,
  findingsIn,
  formatFinding,
  holdsIpv4Address,
  holdsIpv6Address,
  isAListingLine,
  keptListingsIn,
  treeLabelPlacesIn,
  machinesOfRound,
  newFileNamesIn,
  REFUSING_CLASSES,
  REFUSAL_EXIT_STATUS,
  refusingClassesInLine,
  runBranchScan,
  type ScannedText,
} from '@monochromatic-dev/mvm-cli';

//region The made-up lines and values these controls read

/**
 One public-looking address, invented for this file: four numbers joined here so
 the digits never stand in it as an address. No machine of this project, and no
 machine anywhere that this file knows of, holds it.
 */
const AN_INVENTED_ADDRESS = [
  '111',
  '222',
  '33',
  '44',
].join('.',);

/**
 One documentation-range address: the range a person writes when a value must be
 an address shape and must reach nothing, so a scan may never report it.
 */
const A_DOCUMENTATION_ADDRESS = '203.0.113.9';

/**
 One global-unicast IPv6 address, invented in hexadecimal words so no allocation
 is named: no link-local, loopback, unique-local or documentation range.
 */
const AN_INVENTED_IPV6_ADDRESS = [
  '2a03',
  'f00d',
  '1bad',
  'c0de',
  '',
  '1',
].join(':',);

/**
 A documentation-range IPv6 address, whose range is what keeps it out of a
 finding.
 */
const A_DOCUMENTATION_IPV6_ADDRESS = '2001:db8::1';

/**
 A provider identifier of a machine's shape: thirty-two hexadecimal digits made
 up here, never read from a provider.
 */
const AN_INVENTED_THIRTY_TWO_HEX = [
  '0f8fad5b',
  'd9cb469f',
  'a1657086',
  '7728950e',
].join('',);

/**
 A made-up version-4 identifier of a machine's shape, joined from its five groups
 so it never stands in this file whole.
 */
const AN_INVENTED_UUID = [
  '0f8fad5b',
  'd9cb',
  '469f',
  'a165',
  '70867728950e',
].join('-',);

/**
 The body of a made-up key fingerprint: base64 characters and nothing a real key
 would collide with.
 */
const AN_INVENTED_FINGERPRINT_BODY = 'AbCdEfGhIjKlMnOpQrStUvWxYz0123456789+/'.slice(
  0,
  43,
);

/**
 The name a key's digest is written under, split from the digest so the file holds
 no fingerprint whole.
 */
const DIGEST_NAME = 'SHA256:';

/**
 A key type's own name, split from the material after it for the same reason.
 */
const PUBLIC_KEY_TYPE = 'ssh-ed25519 ';

/**
 The material a public key carries, made up here and joined to its type at the
 point the control reads it.
 */
const PUBLIC_KEY_MATERIAL = 'AAAAC3NzaC1lZDI1NTE5AAAAIMVMstandinkey';

/**
 The two halves of a private key's own header, kept apart so the file holds no
 whole header.
 */
const PRIVATE_KEY_HEADER_START = '-----BEGIN ';

/**
 The second half of a private key's own header.
 */
const PRIVATE_KEY_HEADER_END = 'OPENSSH PRIVATE KEY-----';

/**
 A made-up account handle of the shape the provider's own account carries: two
 letters, digits, and the provider's name.
 */
const AN_INVENTED_ACCOUNT_HANDLE = [
  'zz',
  '12345',
  'ovh',
].join('-',);

/**
 The labels two of a listing's machines carry, invented so no round's machine is
 named. A missing machine's label is a third one, absent from the listing.
 */
const LIVE_NAMES: readonly string[] = [
  'zz-live-one',
  'zz-live-two',
];

/**
 The label of a machine the listing does not hold, which may stand in a branch and
 so may never be a finding.
 */
const A_GONE_LABEL = 'zz-gone-three';

/**
 A test file path: the place a made-up constant of a provider's shape is written
 down, which may stand in a branch.
 */
const A_TEST_FILE = 'src/example.unit.test.ts';

/**
 The path a scanned line of an evidence document stands in, which is not a test
 file, so no constant of a provider's shape is exempt there.
 */
const AN_EVIDENCE_FILE = 'doc/planning/example/README.md';

/**
 What a finding prints in place of a live machine's label, which a place it stands
 at may itself hold.
 */
const A_MASKED_LIVE_LABEL = '[a live machine\'s label]';

/**
 The folder a stand-in reader answers as the top of the checkout a scan was started
 in, which every Git read of a stand-in scan is given.
 */
const A_FOLDER_A_CHECKOUT_STANDS_AT = '/a/checkout';

/**
 The folder below that top a stand-in scan is started in, which is the shape of a
 package's own folder and is no folder Git may be asked in.
 */
const A_FOLDER_BELOW_THE_CHECKOUTS_TOP = '/a/checkout/package/mvm/cli';

/**
 Two prefixes a round may be given that no label of this file carries, which stand
 for the pair of letters every new round gets: the listing class reads a label's
 shape, so a prefix nobody has used yet is read as one too.
 */
const PREFIXES_NO_ROUND_HAS_USED: readonly string[] = [
  'za',
  'zb',
];

/**
 The line a forced act's arm prints, whose account word names a control and no
 number, and whose own count is a time in milliseconds.

 The words are copied from a real capture, `doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-forced-act/readings/inside-b3-16-flex-run1/guest-arm-shell.log.txt:42`,
 which stands beside three files of the same arm and in
 `package/git-policy/cli/e2e/README.md:1827`; the count is made up, and joined from
 its parts so this file holds no number a scan could read.
 */
const A_FORCED_ACTS_ARM_LINE = [
  'FORCEDACT phase=other-account-task-ended account=another control=refused',
  'end=exited-after-the-ask unmount=accepted destroy=gone caller-job=alive',
  `ms=${[
    '1234',
    '5',
  ].join('',)}`,
].join(' ',);

/**
 One quota answer of the provider's, whose project stands in a URL and whose numbers
 are the mebibytes of memory it reports.

 The words are copied from a real capture,
 `doc/troubleshooting/ovhcloud-public-cloud-lists-storage-only-regions-gpu-images-and-memory-labels-that-do-not-match-what-a-guest-holds.md:113`;
 the counts are made up, and joined from their parts so this file holds no number a
 scan could read.
 */
const A_QUOTA_ANSWER = [
  'mvm: OVHcloud POST /v1/cloud/project/<project>/instance answered',
  `${[
    '4',
    '00',
  ].join('',)}:`,
  'Quota exceeded for ram: Requested',
  [
    '40',
    '96',
  ].join('',),
  ', but already used',
  [
    '158',
    '72',
  ].join('',),
  'of',
  [
    '327',
    '68',
  ].join('',),
  'ram',
].join(' ',);

/**
 The classes one line of an evidence document is asked for.
 */
function classesInEvidence(line: string,): readonly string[] {
  return refusingClassesInLine({
    line,
    liveNames: LIVE_NAMES,
    path: AN_EVIDENCE_FILE,
  },);
}

//endregion The made-up lines and values these controls read

//region A listing kept in the branch

await describe({
  name: isAListingLine.name,
  children: [
    it({
      name: 'finds a line a whole listing prints: the label, the state, the size the machine was given',
      fn: async () => {
        /**
         One machine's line, as a whole listing prints it.
         */
        const line = listingLine({
          after: '(2 vCPUs, 8 GiB)',
          label: A_GONE_LABEL,
          state: 'active',
        },);
        expect(isAListingLine(line,),).toBe(true,);
      },
    },),

    it({
      name: 'finds the same line with the place the machine stands in, and no size',
      fn: async () => {
        /**
         One machine's line, as a listing with no size and a place prints it.
         */
        const line = listingLine({
          after: 'in BHS5',
          label: A_GONE_LABEL,
          state: 'deleting',
        },);
        expect(isAListingLine(line,),).toBe(true,);
      },
    },),

    it({
      name: 'finds a libvirt line, whose state is two words',
      fn: async () => {
        /**
         One machine's line, as a libvirt listing prints a state of two words.
         */
        const line = listingLine({
          after: '(4 vCPUs, 8 GiB)',
          label: A_GONE_LABEL,
          state: 'shut off',
        },);
        expect(isAListingLine(line,),).toBe(true,);
      },
    },),

    it({
      name: 'finds a row that ends in a shared name\'s identifier, which mvm list prints there and nowhere else',
      fn: async () => {
        /**
         One machine's line of a listing whose name another row also holds, as
         `mvm list` prints it: the identifier stands at the end.
         */
        const line = listingLine({
          after: `(2 vCPUs, 8 GiB)  in BHS5  ${AN_INVENTED_UUID}`,
          label: A_GONE_LABEL,
          state: 'active',
        },);
        expect(isAListingLine(line,),).toBe(true,);
      },
    },),

    it({
      name: 'finds a listing line whose round was given a prefix no listing here carries, because a label is read by its shape',
      fn: async () => {
        for (const prefix of PREFIXES_NO_ROUND_HAS_USED) {
          /**
           One machine's line of a round that was given that prefix.
           */
          const line = listingLine({
            after: '(2 vCPUs, 8 GiB)',
            label: `${prefix}-01`,
            state: 'active',
          },);
          expect(isAListingLine(line,),).toBe(true,);
        }
      },
    },),

    it({
      name: 'finds nothing for a command line that would print a listing',
      fn: async () => {
        expect(isAListingLine('mvm --backend ovh list --prefix yd-',),).toBe(false,);
      },
    },),

    it({
      name: 'finds nothing for a virsh table row, whose identifier stands first',
      fn: async () => {
        expect(isAListingLine(' 1    mvm-foo    running',),).toBe(false,);
      },
    },),

    it({
      name: 'finds nothing for a line that names a machine and gives no state or size',
      fn: async () => {
        expect(isAListingLine(`the log came from ${A_GONE_LABEL}`,),).toBe(false,);
      },
    },),

    it({
      name: 'finds nothing for the count a round may commit instead of a listing',
      fn: async () => {
        expect(isAListingLine("other rounds' machines are not shown: their names do not begin this round's prefix (2 left out)",),)
          .toBe(false,);
      },
    },),
  ],
},);

await describe({
  name: keptListingsIn.name,
  children: [
    it({
      name: 'finds a whole listing kept as evidence, one line among machines that are gone, with one that is alive',
      fn: async () => {
        /**
         A whole listing as a guest round kept one, built here from its parts: the
         first line is the machine of another round that is alive, and the two below
         it are machines of rounds that no longer hold one.
         */
        const kept = [
          listingLine({
            after: '(2 vCPUs, 8 GiB)',
            label: 'zz-live-one',
            state: 'active',
          },),
          listingLine({
            after: '(2 vCPUs, 8 GiB)',
            label: A_GONE_LABEL,
            state: 'active',
          },),
          listingLine({
            after: '(4 vCPUs, 8 GiB)',
            label: 'zz-gone-four',
            state: 'active',
          },),
        ].join('\n',)
          .concat('\n',);
        /**
         The branch's text, as the diff of one new evidence file.
         */
        const additions = addedLinesIn({
          diff: [
            'diff --git a/doc/planning/example/list-before-create.log.txt b/doc/planning/example/list-before-create.log.txt',
            '--- /dev/null',
            '+++ b/doc/planning/example/list-before-create.log.txt',
            '@@ -0,0 +1,3 @@',
            ...kept.trimEnd()
              .split('\n',)
              .map(function asAnAddedLine(line,) {
                return `+${line}`;
              },),
          ].join('\n',),
        },);
        // Every line of a kept listing is refused, whatever became of its machine:
        // that is what no liveness can answer and this class does not ask.
        expect(keptListingsIn({ additions, },).length,).toBe(3,);
        /**
         The findings the whole branch reports, listing class included.
         */
        const findings = findingsIn({
          additions,
          liveNames: LIVE_NAMES,
        },);
        expect(findings.map(function printed(finding,) {
          return formatFinding({
            finding,
            liveNames: LIVE_NAMES,
          },);
        },),).toEqual([
          `doc/planning/example/list-before-create.log.txt:1\tlive-machine-label`,
          `doc/planning/example/list-before-create.log.txt:1\tkept-listing`,
          `doc/planning/example/list-before-create.log.txt:2\tkept-listing`,
          `doc/planning/example/list-before-create.log.txt:3\tkept-listing`,
        ],);
      },
    },),

    it({
      name: 'finds a single kept line naming the round\'s own one machine, which a listing read before a create prints',
      fn: async () => {
        /**
         One line, as a round's own listing before it creates anything prints it.
         */
        const additions = addedLinesIn({
          diff: [
            '--- /dev/null',
            '+++ b/doc/planning/example/zz-gone-three-list-before-create.txt',
            '@@ -0,0 +1,1 @@',
            `+${listingLine({
              after: '(2 vCPUs, 8 GiB)',
              label: A_GONE_LABEL,
              state: 'active',
            },)}`,
          ].join('\n',),
        },);
        expect(keptListingsIn({ additions, },),).toHaveLength(1,);
      },
    },),
  ],
},);

//endregion A listing kept in the branch

//region The branch text a stand-in reader hands the scan

/**
 One recorded diff as `git diff --unified=0` writes it: two files, five added
 lines in all, with a removed line that the new side's counter must not count.
 This text is a stand-in written here, not a capture.
 */
const RECORDED_DIFF = [
  'diff --git a/doc/planning/example/README.md b/doc/planning/example/README.md',
  'index 1111111..2222222 100644',
  '--- a/doc/planning/example/README.md',
  '+++ b/doc/planning/example/README.md',
  '@@ -0,0 +1,3 @@',
  '+the build ran on the rented machine',
  `+and it answered on ${AN_INVENTED_ADDRESS}`,
  '+at the third line of the file',
  'diff --git a/src/example.ts b/src/example.ts',
  'index 3333333..4444444 100644',
  '--- a/src/example.ts',
  '+++ b/src/example.ts',
  '@@ -7,2 +8,2 @@ export function example(): void {',
  '-const before = 1;',
  '+const after = 2;',
  '+const later = 3;',
].join('\n',);

/**
 One recorded `git diff --name-only --diff-filter=A` answer: two new files, one
 of them named after a label the listing holds.
 */
const RECORDED_NAMES = [
  'doc/planning/example/README.md',
  'doc/planning/example/zz-live-one-build.log',
].join('\n',);

/**
 One recorded `git log --format=@%h%n%B` answer: two commits, the first holding
 the invented address in its second message line. A stand-in written here, not a
 capture.
 */
const RECORDED_LOG = [
  '@1a2b3c4d5e',
  'the driver ran on the rented machine',
  `and it answered on ${AN_INVENTED_ADDRESS}`,
  '',
  '@6f7a8b9c0d',
  'a second commit that says nothing of a machine',
].join('\n',);

/**
 The place one addition stands at, as `<path>:<line>`, which only an added line
 carries.
 
 @param addition - one addition the diff was cut into
 
 @returns the path and the line the addition lands on
 
 @throws Error when the addition is not an added line, which this file's fixtures
 never hold

 @example
 ```ts
 placeOf(addedLinesIn({ diff })[0]); // 'README.md:1'
 ```
 */
function placeOf(addition: ScannedText,): string {
  /**
   The location the addition carries.
   */
  const { location, } = addition;
  if (location.kind !== 'added-line') {
    throw new Error(`an addition named by the diff is not an added line: ${location.kind}`,);
  }
  return `${location.path}:${String(location.line,)}`;
}

/**
 The branch text the stand-in readers hand the scan.
 */
const RECORDED_BRANCH: BranchText = {
  diff: RECORDED_DIFF,
  log: RECORDED_LOG,
  names: RECORDED_NAMES,
};

/**
 Stand-in readers for the scan's own: each answers what it was given, so no
 process is started and no provider is asked.
 
 @param branch - what the branch's added text is read to be
 
 @param handedNames - the labels the handed listing holds, and half of the tree read
 
 @param providerNames - the labels the backend's listing holds
 
 @param treePlaces - the places the branch's tree is read to hold a standing name
 
 @param folderGitReadsIn - the folder the Git reads are read to run in, which is the
 top of a checkout
 
 @returns the readers a scan is run with

 @example
 ```ts
 await runBranchScan({ argv: [], dependencies: standInReaders({ branch }), });
 ```
 */
function standInReaders({
  branch,
  handedNames = [],
  providerNames = [],
  treePlaces = [],
  folderGitReadsIn = A_FOLDER_A_CHECKOUT_STANDS_AT,
}: {
  readonly branch: BranchText;
  readonly handedNames?: readonly string[];
  readonly providerNames?: readonly string[];
  readonly treePlaces?: readonly { readonly path: string; readonly line: number }[];
  readonly folderGitReadsIn?: string;
},): BranchScanDependencies {
  return {
    readHandedListing: async function readHandedListing() {
      return handedNames;
    },
    readProviderListing: async function readProviderListing() {
      return providerNames;
    },
    readTheBranch: async function readTheBranch() {
      return branch;
    },
    readTheFolderGitReadsIn: async function readTheFolderGitReadsIn() {
      return folderGitReadsIn;
    },
    readTheTree: async function readTheTree() {
      return treePlaces;
    },
    writeErr: function writeErr() {
      // The scan's own report is not what these cases assert on.
    },
    writeOut: function writeOut() {
      // The scan's own findings are what these cases assert on.
    },
  };
}

/**
 What one stand-in scan printed and what it exited with.
 */
type CapturedScan = {
  readonly err: readonly string[];
  readonly out: readonly string[];
  readonly status: number;
};

/**
 Runs the scan over stand-in readers, collecting what it printed.
 
 @param args - the arguments, the branch text and the listing each reader answers
 
 @returns the printed lines and the exit status

 @example
 ```ts
 const captured = await scanWithStandIns({ argv: ['--live-listing', 'names.txt'], branch: RECORDED_BRANCH });
 ```
 */
async function scanWithStandIns({
  argv,
  branch,
  handedNames,
  providerNames,
  treePlaces,
}: {
  readonly argv: readonly string[];
  readonly branch: BranchText;
  readonly handedNames?: readonly string[];
  readonly providerNames?: readonly string[];
  readonly treePlaces?: readonly { readonly path: string; readonly line: number }[];
},): Promise<CapturedScan> {
  /**
   Every line the scan wrote to standard output.
   */
  const out: string[] = [];
  /**
   Every line the scan wrote to standard error.
   */
  const err: string[] = [];
  /**
   The readers the scan is run with, which start nothing.
   */
  const readers = standInReaders({
    branch,
    ...(handedNames === undefined ? {} : { handedNames, }),
    ...(providerNames === undefined ? {} : { providerNames, }),
    ...(treePlaces === undefined ? {} : { treePlaces, }),
  },);
  /**
   The status the scan ended with.
   */
  const status = await runBranchScan({
    argv,
    dependencies: {
      ...readers,
      writeErr: function collectErr(line,) {
        err.push(line,);
      },
      writeOut: function collectOut(line,) {
        out.push(line,);
      },
    },
  },);
  return {
    err,
    out,
    status,
  };
}

//endregion The branch text a stand-in reader hands the scan

//region One line of a listing `mvm list` printed

/**
 Builds one line of a listing as `mvm list` prints it, from its own parts, so this
 file holds no listing line and the scan of this branch reports none.
 
 @param args - the label, the state, and what follows them
 
 @returns the line a listing would print

 @example
 ```ts
 listingLine({ label: 'zz-live-one', after: 'active (2 vCPUs, 8 GiB)', state: 'active' });
 ```
 */
function listingLine({
  after,
  label,
  state,
}: {
  readonly after: string;
  readonly label: string;
  readonly state: string;
},): string {
  return [
    label,
    state,
    after,
  ].join(' ',);
}

//endregion One line of a listing `mvm list` printed

//region A git grep answer

await describe({
  name: treeLabelPlacesIn.name,
  children: [
    it({
      name: 'keeps the file and the line of each match and drops the text git printed',
      fn: async () => {
        expect(treeLabelPlacesIn({
          grepAnswer: [
            `HEAD:doc/evidence.txt:3:${A_GONE_LABEL} active (2 vCPUs, 8 GiB)`,
            `HEAD:src/list.ts:12:const name = '${A_GONE_LABEL}';`,
          ].join('\n',),
          revision: 'HEAD',
        },),).toEqual([
          {
            line: 3,
            path: 'doc/evidence.txt',
          },
          {
            line: 12,
            path: 'src/list.ts',
          },
        ],);
      },
    },),

    it({
      name: 'reads a path that itself holds a colon, which only the line number separates',
      fn: async () => {
        expect(treeLabelPlacesIn({
          grepAnswer: `HEAD:doc/odd:name.txt:7:${A_GONE_LABEL} active`,
          revision: 'HEAD',
        },),).toEqual([{
          line: 7,
          path: 'doc/odd:name.txt',
        },],);
      },
    },),

    it({
      name: 'ignores an answer whose revision is another one',
      fn: async () => {
        expect(treeLabelPlacesIn({
          grepAnswer: `origin/main:doc/a.txt:3:${A_GONE_LABEL}`,
          revision: 'HEAD',
        },),).toEqual([],);
      },
    },),
  ],
},);

//endregion A git grep answer

//region The class set

await describe({
  name: 'the refusing classes',
  children: [
    it({
      name: 'are the rule\'s five, and the sixth the six files on main needed: a listing kept in the branch',
      fn: async () => {
        expect([...REFUSING_CLASSES,],).toEqual([
          'live-machine-label',
          'address',
          'machine-identifier',
          'project-or-account',
          'key',
          'kept-listing',
        ],);
      },
    },),
  ],
},);

//endregion The class set

//region One class's control at a time

await describe({
  name: refusingClassesInLine.name,
  children: [
    //region A live machine's label

    it({
      name: 'finds the label of a machine the listing holds, written bare',
      fn: async () => {
        expect(classesInEvidence('the log came from zz-live-one that night',),)
          .toContain('live-machine-label',);
      },
    },),

    it({
      name: 'finds the provider-side form, where the listing\'s label stands behind the tool\'s own prefix',
      fn: async () => {
        expect(classesInEvidence('domain mvm-zz-live-two answered',),)
          .toContain('live-machine-label',);
      },
    },),

    it({
      name: 'finds a label that stands as part of a path or a file name',
      fn: async () => {
        expect(classesInEvidence('doc/planning/example/zz-live-one-build.log',),)
          .toContain('live-machine-label',);
      },
    },),

    it({
      name: 'finds nothing for the label of a machine the listing does not hold, so a destroyed machine\'s label may stand',
      fn: async () => {
        expect(classesInEvidence(`the log came from ${A_GONE_LABEL} that night`,),)
          .not.toContain('live-machine-label',);
      },
    },),

    it({
      name: 'finds nothing for a machine whose label merely begins with a live label',
      fn: async () => {
        expect(classesInEvidence('the log came from zz-live-onex',),)
          .not.toContain('live-machine-label',);
      },
    },),

    it({
      name: 'finds a live label that a longer file name continues after a hyphen, as the evidence files are named',
      fn: async () => {
        expect(classesInEvidence('doc/planning/example/zz-live-one-guest-build.log.txt',),)
          .toContain('live-machine-label',);
      },
    },),

    //endregion A live machine's label

    //region An address

    it({
      name: 'finds an address outside every range a placeholder or this host uses',
      fn: async () => {
        expect(classesInEvidence(`it answered on ${AN_INVENTED_ADDRESS}`,),)
          .toContain('address',);
      },
    },),

    it({
      name: 'finds that address where it stands inside a URL with a port',
      fn: async () => {
        expect(classesInEvidence(`ssh://${AN_INVENTED_ADDRESS}:22/`,),)
          .toContain('address',);
      },
    },),

    it({
      name: 'finds a global-unicast IPv6 address',
      fn: async () => {
        expect(classesInEvidence(`it answered on [${AN_INVENTED_IPV6_ADDRESS}]`,),)
          .toContain('address',);
      },
    },),

    it({
      name: 'finds nothing for a documentation-range address, which reaches nothing',
      fn: async () => {
        expect(classesInEvidence(`it answered on ${A_DOCUMENTATION_ADDRESS}`,),)
          .not.toContain('address',);
      },
    },),

    it({
      name: 'finds nothing for a documentation-range, loopback, link-local or unique-local IPv6 address',
      fn: async () => {
        for (const address of [
          A_DOCUMENTATION_IPV6_ADDRESS,
          '::1',
          'fe80::1',
          'fd00::1',
        ]) {
          expect(classesInEvidence(`it answered on [${address}]`,),)
            .not.toContain('address',);
        }
      },
    },),

    it({
      name: 'finds nothing for a private, loopback, link-local or shared-range IPv4 address',
      fn: async () => {
        for (const address of [
          '10.0.0.5',
          '127.0.0.1',
          '172.16.4.4',
          '192.168.1.10',
          '169.254.1.1',
          '100.64.0.7',
        ]) {
          expect(classesInEvidence(`it answered on ${address}`,),)
            .not.toContain('address',);
        }
      },
    },),

    it({
      name: 'finds no address in a version number, a media access address or a clock time',
      fn: async () => {
        for (const text of [
          'the driver version 4.19.2 ran',
          'the interface 00:1a:2b:3c:4d:5e stayed up',
          'the step ended at 12:30:45',
        ]) {
          expect(holdsIpv4Address(text,),).toBe(false,);
          expect(holdsIpv6Address(text,),).toBe(false,);
        }
      },
    },),

    //endregion An address

    //region A provider's identifier

    it({
      name: 'finds thirty-two hexadecimal digits the line names as an identifier',
      fn: async () => {
        expect(classesInEvidence(`machine id ${AN_INVENTED_THIRTY_TWO_HEX}`,),)
          .toContain('machine-identifier',);
      },
    },),

    it({
      name: 'finds an identifier of the version-4 shape wherever it stands',
      fn: async () => {
        expect(classesInEvidence(`it was ${AN_INVENTED_UUID} in the listing`,),)
          .toContain('machine-identifier',);
      },
    },),

    it({
      name: 'finds a provider machine host name, whose first label carries a machine\'s own number',
      fn: async () => {
        /**
         A host name of the shape a provider's machine answers as, joined from its
         labels so this file holds no machine's name.
         */
        const host = [
          'vps',
          '1a2b3c4d',
          'vps',
          'ovh',
          'ca',
        ].join('.',);
        expect(classesInEvidence(`it answered as ${host} that night`,),)
          .toContain('machine-identifier',);
      },
    },),

    it({
      name: 'finds nothing for the provider\'s own public hosts, which name no machine',
      fn: async () => {
        for (const host of [
          'ca.api.ovh.com',
          'www.ovhcloud.com',
          'help.ovhcloud.com',
        ]) {
          expect(classesInEvidence(`the key came from ${host}`,),)
            .not.toContain('machine-identifier',);
        }
      },
    },),

    it({
      name: 'finds nothing for a longer hexadecimal run, which is a digest rather than an identifier',
      fn: async () => {
        expect(classesInEvidence(`sha256 ${'ab'.repeat(32,)} of the image`,),)
          .not.toContain('machine-identifier',);
      },
    },),

    it({
      name: 'finds nothing for made-up digits a test file defines as a constant',
      fn: async () => {
        expect(
          refusingClassesInLine({
            line: `const AN_INVENTED_MACHINE_ID = '${AN_INVENTED_THIRTY_TWO_HEX}';`,
            liveNames: LIVE_NAMES,
            path: A_TEST_FILE,
          },),
        ).not.toContain('machine-identifier',);
      },
    },),

    it({
      name: 'finds the same digits in an evidence document, where no constant is defined',
      fn: async () => {
        expect(classesInEvidence(`the machine was ${AN_INVENTED_THIRTY_TWO_HEX}`,),)
          .toContain('machine-identifier',);
      },
    },),

    //endregion A provider's identifier

    //region A project or an account

    it({
      name: 'finds the account handle of the provider\'s own shape',
      fn: async () => {
        expect(classesInEvidence(`the account ${AN_INVENTED_ACCOUNT_HANDLE}`,),)
          .toContain('project-or-account',);
      },
    },),

    it({
      name: 'finds a number the line names as an account\'s',
      fn: async () => {
        /**
         A number of an account's length, joined from its parts so this file holds
         no account's number whole.
         */
        const number = [
          '765',
          '4321',
        ].join('',);
        expect(classesInEvidence(`the account number ${number} billed it`,),)
          .toContain('project-or-account',);
      },
    },),

    it({
      name: 'finds nothing for an account word whose own value is another word, and a count the line prints far after it',
      fn: async () => {
        // The class reads the number a project's or an account's word names, never
        // every number of a line that happens to name one: the forced act's arm
        // prints `account=another` early and its own timing last.
        expect(classesInEvidence(A_FORCED_ACTS_ARM_LINE,),).not.toContain('project-or-account',);
      },
    },),

    it({
      name: 'finds nothing for a project named in a URL beside the mebibytes an answer reports',
      fn: async () => {
        // The provider's own refusal names the project in its URL and then prints
        // what a machine asked for and what the quota holds.
        expect(classesInEvidence(A_QUOTA_ANSWER,),).not.toContain('project-or-account',);
      },
    },),

    it({
      name: 'finds nothing for a region\'s public name, which a branch may hold',
      fn: async () => {
        for (const region of [
          'BHS5',
          'EU-WEST-PAR',
          'GRA11',
          'EU-SOUTH-MIL',
        ]) {
          expect(classesInEvidence(`the machine stood in ${region}`,),).toEqual([],);
        }
      },
    },),

    it({
      name: 'finds nothing for a made-up account number a test file defines as a constant',
      fn: async () => {
        expect(
          refusingClassesInLine({
            line: 'const AN_INVENTED_ACCOUNT = 7654321;',
            liveNames: LIVE_NAMES,
            path: A_TEST_FILE,
          },),
        ).not.toContain('project-or-account',);
      },
    },),

    //endregion A project or an account

    //region A key

    it({
      name: 'finds a fingerprint of the shape a key\'s own digest has',
      fn: async () => {
        expect(classesInEvidence(`the key was ${DIGEST_NAME}${AN_INVENTED_FINGERPRINT_BODY}`,),)
          .toContain('key',);
      },
    },),

    it({
      name: 'finds public key material',
      fn: async () => {
        expect(
          classesInEvidence(`${PUBLIC_KEY_TYPE}${PUBLIC_KEY_MATERIAL}`,),
        ).toContain('key',);
      },
    },),

    it({
      name: 'finds a private key\'s own header',
      fn: async () => {
        expect(
          classesInEvidence(`${PRIVATE_KEY_HEADER_START}${PRIVATE_KEY_HEADER_END}`,),
        ).toContain('key',);
      },
    },),

    it({
      name: 'finds the name a run\'s own ephemeral key carries',
      fn: async () => {
        expect(classesInEvidence(`the key was ${['ephemeral', '0a1b2c3d'].join('-',)}`,),)
          .toContain('key',);
      },
    },),

    it({
      name: 'finds nothing for the word a fingerprint\'s digest is named by, with no digest after it',
      fn: async () => {
        expect(classesInEvidence('the fingerprint is written SHA256: and nothing follows',),)
          .not.toContain('key',);
      },
    },),

    it({
      name: 'finds nothing for a key type named without material after it',
      fn: async () => {
        expect(classesInEvidence('the guest only takes ssh-ed25519 keys',),)
          .not.toContain('key',);
      },
    },),

    //endregion A key
  ],
},);

//endregion One class's control at a time

//region What the branch adds, and where each line stands

await describe({
  name: addedLinesIn.name,
  children: [
    it({
      name: 'numbers each added line as the file it lands in numbers it',
      fn: async () => {
        expect(
          addedLinesIn({ diff: RECORDED_DIFF, },).map(placeOf,),
        ).toEqual([
          'doc/planning/example/README.md:1',
          'doc/planning/example/README.md:2',
          'doc/planning/example/README.md:3',
          'src/example.ts:8',
          'src/example.ts:9',
        ],);
      },
    },),

    it({
      name: 'keeps the text of each added line, without the marker the diff puts in front of it',
      fn: async () => {
        expect(
          addedLinesIn({ diff: RECORDED_DIFF, },)[1],
        ).toEqual({
          location: {
            kind: 'added-line',
            line: 2,
            path: 'doc/planning/example/README.md',
          },
          text: `and it answered on ${AN_INVENTED_ADDRESS}`,
        },);
      },
    },),

    it({
      name: 'counts no removed line against the new side',
      fn: async () => {
        expect(
          addedLinesIn({ diff: RECORDED_DIFF, },).map(function textOf(addition,) {
            return addition.text;
          },),
        ).not.toContain('-const before = 1;',);
      },
    },),
  ],
},);

await describe({
  name: newFileNamesIn.name,
  children: [
    it({
      name: 'makes one line of each new file name, standing at that file',
      fn: async () => {
        expect(newFileNamesIn({ names: RECORDED_NAMES, },),).toEqual([
          {
            location: {
              kind: 'new-file-name',
              path: 'doc/planning/example/README.md',
            },
            text: 'doc/planning/example/README.md',
          },
          {
            location: {
              kind: 'new-file-name',
              path: 'doc/planning/example/zz-live-one-build.log',
            },
            text: 'doc/planning/example/zz-live-one-build.log',
          },
        ],);
      },
    },),

    it({
      name: 'makes no line of an empty answer',
      fn: async () => {
        expect(newFileNamesIn({ names: '', },),).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: commitMessageLinesIn.name,
  children: [
    it({
      name: 'numbers each message line against its own commit',
      fn: async () => {
        expect(commitMessageLinesIn({ log: RECORDED_LOG, },),).toEqual([
          {
            location: {
              commit: '1a2b3c4d5e',
              kind: 'commit-message-line',
              line: 1,
            },
            text: 'the driver ran on the rented machine',
          },
          {
            location: {
              commit: '1a2b3c4d5e',
              kind: 'commit-message-line',
              line: 2,
            },
            text: `and it answered on ${AN_INVENTED_ADDRESS}`,
          },
          {
            location: {
              commit: '1a2b3c4d5e',
              kind: 'commit-message-line',
              line: 3,
            },
            text: '',
          },
          {
            location: {
              commit: '6f7a8b9c0d',
              kind: 'commit-message-line',
              line: 1,
            },
            text: 'a second commit that says nothing of a machine',
          },
        ],);
      },
    },),
  ],
},);

//endregion What the branch adds, and where each line stands

//region Findings, how they print, and what they never print

await describe({
  name: findingsIn.name,
  children: [
    it({
      name: 'reports one finding for each added line, new file name and message line of a refusing class',
      fn: async () => {
        /**
         Every addition of the recorded branch, as a scan reads them.
         */
        const additions: readonly ScannedText[] = [
          ...addedLinesIn({ diff: RECORDED_DIFF, },),
          ...newFileNamesIn({ names: RECORDED_NAMES, },),
          ...commitMessageLinesIn({ log: RECORDED_LOG, },),
        ];
        expect(findingsIn({
          additions,
          liveNames: LIVE_NAMES,
        },).map(function printed(findings,) {
          return formatFinding({
            finding: findings,
            liveNames: LIVE_NAMES,
          },);
        },),).toEqual([
          `doc/planning/example/README.md:2\taddress`,
          `doc/planning/example/${A_MASKED_LIVE_LABEL}-build.log\tlive-machine-label\tnew file name`,
          `commit 1a2b3c4d5e:2\taddress\tcommit message`,
        ],);
      },
    },),

    it({
      name: 'prints the file, the line and the class, and never the text it matched',
      fn: async () => {
        /**
         The one finding the invented address makes.
         */
        const [finding,] = findingsIn({
          additions: addedLinesIn({ diff: RECORDED_DIFF, },),
          liveNames: LIVE_NAMES,
        },);
        /**
         The line the scan prints for it.
         */
        const printed = formatFinding({
          finding: finding as NonNullable<typeof finding>,
          liveNames: LIVE_NAMES,
        },);
        expect(printed,).toContain('doc/planning/example/README.md:2',);
        expect(printed,).toContain('address',);
        expect(printed,).not.toContain(AN_INVENTED_ADDRESS,);
      },
    },),
  ],
},);

await describe({
  name: runBranchScan.name,
  children: [
    it({
      name: 'reads the branch at the top of the checkout it was started in, never at the folder it was started in',
      fn: async () => {
        /**
         Every folder the scan asked the top of the checkout through, in the order
         it asked.
         */
        const foldersAsked: string[] = [];
        /**
         Every folder the scan's two Git reads were given.
         */
        const repositoriesRead: string[] = [];
        /**
         The status the scan ended with.
         */
        const status = await runBranchScan({
          argv: ['--live-listing', 'names.txt',],
          cwd: A_FOLDER_BELOW_THE_CHECKOUTS_TOP,
          dependencies: {
            ...standInReaders({ branch: RECORDED_BRANCH, }),
            readTheBranch: async function readTheBranch({ repo, },) {
              repositoriesRead.push(repo,);
              return RECORDED_BRANCH;
            },
            readTheFolderGitReadsIn: async function readTheFolderGitReadsIn({ folder, },) {
              foldersAsked.push(folder,);
              return A_FOLDER_A_CHECKOUT_STANDS_AT;
            },
            readTheTree: async function readTheTree({ repo, },) {
              repositoriesRead.push(repo,);
              return [];
            },
          },
        },);
        expect(foldersAsked,).toEqual([A_FOLDER_BELOW_THE_CHECKOUTS_TOP,],);
        // This repository's wrapper refuses a Git command run below the top of the
        // repository, so every read names that top and never the folder the scan was
        // started in.
        expect(repositoriesRead,).toEqual([
          A_FOLDER_A_CHECKOUT_STANDS_AT,
          A_FOLDER_A_CHECKOUT_STANDS_AT,
        ],);
        expect(status,).toBe(FINDINGS_EXIT_STATUS,);
      },
    },),

    it({
      name: 'exits with its own finding status, and prints one line per finding',
      fn: async () => {
        /**
         What the scan printed and exited with.
         */
        const captured = await scanWithStandIns({
          argv: ['--live-listing', 'names.txt',],
          branch: RECORDED_BRANCH,
          handedNames: LIVE_NAMES,
        },);
        expect(captured.status,).toBe(FINDINGS_EXIT_STATUS,);
        expect(captured.out,).toEqual([
          `doc/planning/example/README.md:2\taddress`,
          `doc/planning/example/${A_MASKED_LIVE_LABEL}-build.log\tlive-machine-label\tnew file name`,
          `commit 1a2b3c4d5e:2\taddress\tcommit message`,
        ],);
      },
    },),

    it({
      name: 'prints no name of the listing it read, which stays out of every line it prints',
      fn: async () => {
        /**
         What the scan printed and exited with.
         */
        const captured = await scanWithStandIns({
          argv: ['--live-listing', 'names.txt',],
          branch: RECORDED_BRANCH,
          handedNames: LIVE_NAMES,
        },);
        for (const printed of [
          ...captured.out,
          ...captured.err,
        ]) {
          for (const name of LIVE_NAMES) {
            expect(printed,).not.toContain(name,);
          }
        }
      },
    },),

    it({
      name: 'exits clean with nothing printed when the branch adds nothing of a refusing class',
      fn: async () => {
        /**
         What the scan printed and exited with.
         */
        const captured = await scanWithStandIns({
          argv: ['--live-listing', 'names.txt',],
          branch: {
            diff: '',
            log: '',
            names: '',
          },
          handedNames: LIVE_NAMES,
        },);
        expect(captured.status,).toBe(CLEAN_EXIT_STATUS,);
        expect(captured.out,).toEqual([],);
      },
    },),

    it({
      name: 'reads a listing it makes itself when it is handed none, and finds a machine of that listing',
      fn: async () => {
        /**
         What the scan printed and exited with.
         */
        const captured = await scanWithStandIns({
          argv: ['--backend', 'ovh',],
          branch: RECORDED_BRANCH,
          providerNames: LIVE_NAMES,
        },);
        expect(captured.status,).toBe(FINDINGS_EXIT_STATUS,);
        expect(captured.out,).toContain(
          `doc/planning/example/${A_MASKED_LIVE_LABEL}-build.log\tlive-machine-label\tnew file name`,
        );
      },
    },),

    it({
      name: 'asks no backend for a listing when a listing is handed to it',
      fn: async () => {
        /**
         What the scan printed and exited with.
         */
        const captured = await scanWithStandIns({
          argv: ['--live-listing', 'names.txt',],
          branch: RECORDED_BRANCH,
          handedNames: [],
        },);
        expect(captured.status,).toBe(FINDINGS_EXIT_STATUS,);
        expect(captured.out,).not.toContain(
          `doc/planning/example/${A_MASKED_LIVE_LABEL}-build.log\tlive-machine-label\tnew file name`,
        );
      },
    },),

    it({
      name: 'refuses a word it does not know, and exits with its refusal status',
      fn: async () => {
        /**
         What the call threw, which this case asserts on.
         */
        let caught: unknown;
        try {
          await scanWithStandIns({
            argv: ['--mend', 'everything',],
            branch: RECORDED_BRANCH,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toContain('--mend',);
        expect(REFUSAL_EXIT_STATUS,).not.toBe(FINDINGS_EXIT_STATUS,);
        expect(REFUSAL_EXIT_STATUS,).not.toBe(CLEAN_EXIT_STATUS,);
      },
    },),

    it({
      name: 'counts what it read on standard error, so a reader sees the listing was read and no name is printed',
      fn: async () => {
        /**
         What the scan printed and exited with.
         */
        const captured = await scanWithStandIns({
          argv: ['--live-listing', 'names.txt',],
          branch: RECORDED_BRANCH,
          handedNames: LIVE_NAMES,
        },);
        /**
         Everything the scan wrote to standard error, as one text.
         */
        const report = captured.err.join('\n',);
        expect(report,).toContain(String(LIVE_NAMES.length,),);
        expect(report,).toContain('address',);
        expect(report,).toContain('5 added lines',);
      },
    },),
  ],
},);

//endregion Findings, how they print, and what they never print

//region The round's own listing, as the command prints it

await describe({
  name: 'a round\'s view of rented machines',
  children: [
    it({
      name: 'shows only this round\'s machines out of a listing holding two rounds',
      fn: async () => {
        /**
         The listing, as a backend hands it: two rounds at once.
         */
        const listing = machinesOfRound({
          machines: [
            {
              name: 'yd-01',
              state: 'running',
            },
            {
              name: 'yz-02',
              state: 'running',
            },
          ],
          prefix: 'yd-',
        },);
        expect(listing.shown,).toEqual([{
          name: 'yd-01',
          state: 'running',
        },],);
        expect(listing.leftOut,).toBe(1,);
      },
    },),
  ],
},);

//endregion The round's own listing, as the command prints it
