/**
 What a branch's added lines, new file names and commit messages hold that may not
 be published, as the rule names each kind, and the one line a scan prints for
 each finding.

 The rule is the project's own (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
 "A destroyed machine's label may stay in evidence"): never the label of a machine
 that is alive, and never an address, a provider's identifier, a project, an
 account or a key; a machine that no longer exists may keep its label, and a
 region's public name may stand.

 A scan prints a finding's place and its class and nothing of what it matched, so
 the log of a scan is as publishable as the branch it read. Whether a label belongs
 to a live machine is the one thing no shape can answer, so it comes from a listing
 (`./branch-scan-main.ts`), and a shape alone never reports a label.

 @module
 */

import {
  locationText,
  pathOf,
  type ScannedText,
} from './branch-scan-additions.ts';
import {
  holdsIpv4Address,
  holdsIpv6Address,
} from './branch-scan-addresses.ts';
import {
  holdsAMachineIdentifierWord,
  holdsAProviderMachineHostName,
  identifierShapesIn,
} from './branch-scan-identifiers.ts';
import { holdsKeyMaterial, } from './branch-scan-keys.ts';
import {
  isAListingPlace,
  keptListingsIn,
} from './branch-scan-kept-listings.ts';
import { holdsALiveName, } from './branch-scan-live-names.ts';
import {
  holdsAProjectOrAccountShape,
  holdsAProjectOrAccountWord,
} from './branch-scan-projects-and-accounts.ts';

//region The classes a scan refuses

/**
 The kinds of finding a scan refuses, named as the rule names them.
 
 `live-machine-label` is a label the listing holds; `address` is an address a
 machine answered on; `machine-identifier` is a provider's identifier of a machine,
 an image, a volume, a snapshot, a flavor, a key or a server; `project-or-account`
 is a project's or an account's own identifier; `key` is a key, a key's digest or
 the name of the key a run made for one machine; and `kept-listing` is one line of a
 listing of rented machines kept in the branch, refused by its shape and not by
 whether its machine is alive when the scan runs.
 */
export const REFUSING_CLASSES = [
  'live-machine-label',
  'address',
  'machine-identifier',
  'project-or-account',
  'key',
  'kept-listing',
] as const;

/**
 One kind of finding a scan refuses.
 */
export type RefusingClass = (typeof REFUSING_CLASSES)[number];

/**
 What a scan found at one place: which class it is, and never the text behind it.
 */
export type Finding = {
  readonly class: RefusingClass;
  readonly location: ScannedText['location'];
};

/**
 What a scan exits with when it found nothing of a refusing class.
 */
export const CLEAN_EXIT_STATUS = 0;

/**
 What a scan exits with when it found something of a refusing class, which is a
 status of its own so the caller can tell a finding from a failure.
 */
export const FINDINGS_EXIT_STATUS = 1;

/**
 What a scan exits with when it could not read the branch it was asked about, so
 a failure to scan never reads as a clean branch.
 */
export const REFUSAL_EXIT_STATUS = 2;

//endregion The classes a scan refuses

//region The constants a test file defines

/**
 The suffixes a test file's own name ends with, whose made-up values stand in the
 branch without naming anything.
 */
const TEST_FILE_SUFFIXES: readonly string[] = [
  '.test.cjs',
  '.test.js',
  '.test.mjs',
  '.test.mts',
  '.test.ts',
  '.test.tsx',
];

/**
 The prefixes a fixture's or a stand-in's own name starts with, which hold made-up
 answers of a provider's shapes.
 */
const FIXTURE_FILE_PREFIXES: readonly string[] = [
  'fixture.',
  'stand-in-',
];

/**
 Whether a file is one where a made-up value of a provider's shape is written down:
 a test's own file, a fixture, or a stand-in's.
 
 @param path - the place a piece of text stands at, empty for a commit's message
 
 @returns whether the file's own name says it holds made-up values

 @example
 ```ts
 isATestOrFixtureFile('src/list.unit.test.ts');           // true
 isATestOrFixtureFile('src/fixture.ovh-api-stand-in.ts');  // true
 isATestOrFixtureFile('doc/planning/example/README.md');   // false
 ```
 */
function isATestOrFixtureFile(path: string,): boolean {
  /**
   The file's own name, without the folders it stands in.
   */
  const base = path.slice(path.lastIndexOf('/',) + 1,);
  /**
   Whether the file's own name ends with a test's own suffix.
   */
  const endsATestName = TEST_FILE_SUFFIXES.some(function endsTheName(suffix,) {
    return base.endsWith(suffix,);
  },);
  if (endsATestName) return true;
  return FIXTURE_FILE_PREFIXES.some(function startsTheName(prefix,) {
    return base.startsWith(prefix,);
  },);
}

/**
 Whether the line defines one of its values as a constant a test file makes up.
 
 An identifier's shape cannot tell a value a provider wrote from a value a test
 invented, and the record of 2026-11-30 counted the second as a finding that needed
 a ruling. So a test file's own definition, where the value is assigned to a name,
 is no finding; the same digits in a place that records a machine's answer still
 are.
 
 @param line - the line to read

 @param path - the place the line stands at

 @param shapes - the identifier shapes the line holds
 
 @returns whether the line defines such a constant in a test's own file

 @example
 ```ts
 const shapes = [{ at: 12, shape: 'thirty-two-hex' as const }];
 definesAConstantInATestFile({ line: "const ID = '0f8f';", path: 'a.test.ts', shapes }); // true
 ```
 */
function definesAConstantInATestFile({
  line,
  path,
  shapes,
}: {
  readonly line: string;
  readonly path: string;
  readonly shapes: readonly { readonly at: number; }[];
},): boolean {
  if (!isATestOrFixtureFile(path,)) return false;
  /**
   The first shape the line holds, which a definition stands in front of.
   */
  const [firstShape,] = shapes;
  if (firstShape === undefined) return false;
  /**
   Where the line's first assignment stands, or -1 when it assigns nothing.
   */
  const assignment = line.indexOf('=',);
  if (assignment === (-1)) return false;
  return assignment < firstShape.at;
}

//endregion The constants a test file defines

//region One line's classes

/**
 Which of the refusing classes one line holds.
 
 A line may hold more than one class, and each stands once: an answer that carries
 a machine's identifier and its address is both, and a scan that printed the same
 class twice for one line would send a person to the same place twice.
 
 @param line - the line to read

 @param liveNames - every label the listing holds, in either of the two forms a
 branch writes one in

 @param path - the place the line stands at
 
 @returns each class the line holds, in the order {@link REFUSING_CLASSES} names
 them

 @example
 ```ts
 // Joined from its groups, so this file holds no address a scan reports.
 const answered = ['111', '222', '33', '44'].join('.');
 refusingClassesInLine({ line: `it answered on ${answered}`, liveNames: [], path: 'README.md' });
 // ['address']
 ```
 */
export function refusingClassesInLine({
  line,
  liveNames,
  path,
}: {
  readonly line: string;
  readonly liveNames: readonly string[];
  readonly path: string;
},): readonly RefusingClass[] {
  /**
   The classes this line holds.
   */
  const classes: RefusingClass[] = [];
  if (holdsALiveName({
    line,
    names: liveNames,
  },)) classes.push('live-machine-label',);
  if (holdsIpv4Address(line,) || holdsIpv6Address(line,)) classes.push('address',);
  /**
   Every identifier shape the line holds, whose position tells a test file's own
   definition from a recorded answer.
   */
  const shapes = identifierShapesIn(line,);
  /**
   Whether those shapes are a test file's own constants, which may stand.
   */
  const exempt = definesAConstantInATestFile({
    line,
    path,
    shapes,
  },);
  if (!exempt) {
    /**
     Whether the line names an identifier in words, which an anonymous run of
     thirty-two hexadecimal digits needs before it is a provider's.
     */
    const namesAnIdentifier = holdsAMachineIdentifierWord(line,);
    /**
     Whether one of the line's shapes is a provider's own identifier of
     something: a version-4 identifier stands alone, and thirty-two hexadecimal
     digits need the words beside them.
     */
    const holdsAnIdentifierShape = shapes.some(function isAProviderIdentity(shape,) {
      return (shape.shape === 'uuid') || namesAnIdentifier;
    },);
    if (holdsAProviderMachineHostName(line,) || holdsAnIdentifierShape)
      classes.push('machine-identifier',);
    /**
     Whether a project's or an account's identifier is named in words beside a
     thirty-two-digit shape.
     */
    const namesAProjectIdentifier = shapes.some(function isAProjectShape(shape,) {
      return shape.shape === 'thirty-two-hex';
    },) && holdsAProjectOrAccountWord(line,);
    if (holdsAProjectOrAccountShape(line,) || namesAProjectIdentifier)
      classes.push('project-or-account',);
  }
  if (holdsKeyMaterial(line,)) classes.push('key',);
  return classes;
}

/**
 Every label a listing holds, in the two forms a branch writes one in: the name the
 listing prints, and the name the provider's side carries with the tool's own
 prefix in front.
 
 @param names - the labels a listing holds
 
 @returns each label twice, once bare and once prefixed, with no empty label

 @example
 ```ts
 nameFormsOf({ names: ['yd-01'] }); // ['yd-01', 'mvm-yd-01']
 ```
 */
function nameFormsOf({
  names,
}: {
  readonly names: readonly string[];
},): readonly string[] {
  /**
   Every form found so far, in the order the listing holds its names.
   */
  const forms: string[] = [];
  for (const name of names) {
    if (name === '') continue;
    forms.push(
      name,
      `mvm-${name}`,
    );
  }
  return forms;
}

//endregion One line's classes

//region What a branch's text reports

/**
 Everything one branch's text reports, one finding for each place and class.
 
 The kept-listing class is decided for the whole branch first, because that class
 answers a question about a listing's shape and never about a machine's life.
 
 @param additions - every piece of the branch's text, as the place it stands at

 @param liveNames - every label the listing holds
 
 @returns each finding, in the order the places were handed in

 @example
 ```ts
 findingsIn({ additions: addedLinesIn({ diff }), liveNames: ['yd-01'] });
 // [{ class: 'live-machine-label', location: { kind: 'added-line', path: 'a.log', line: 3 } }]
 ```
 */
export function findingsIn({
  additions,
  liveNames,
}: {
  readonly additions: readonly ScannedText[];
  readonly liveNames: readonly string[];
},): readonly Finding[] {
  /**
   Every form of every label the listing holds, made once for the whole scan.
   */
  const forms = nameFormsOf({ names: liveNames, },);
  /**
   Every place a listing of rented machines stands at, decided once for the branch.
   */
  const listingPlaces = keptListingsIn({ additions, },);
  /**
   The findings found so far, in the order the places were handed in.
   */
  const findings: Finding[] = [];
  for (const addition of additions) {
    /**
     The classes this piece of text holds, the kept-listing class last.
     */
    const classes = [
      ...refusingClassesInLine({
        line: addition.text,
        liveNames: forms,
        path: pathOf({ location: addition.location, },),
      },),
      ...(isAListingPlace({
        place: addition.location,
        places: listingPlaces,
      },)
        ? ['kept-listing' as const]
        : []),
    ];
    for (const refusingClass of classes) {
      findings.push({
        class: refusingClass,
        location: addition.location,
      },);
    }
  }
  return findings;
}

/**
 What a finding prints in place of a live machine's label, which the place it
 stands at may itself hold: a file the branch makes can be named after the machine
 it recorded, and printing that name would publish the label the scan reported.
 */
const MASK_OF_A_LIVE_LABEL = '[a live machine\'s label]';

/**
 A text with every live machine's label in it replaced by
 {@link MASK_OF_A_LIVE_LABEL}.
 
 @param names - every label the listing holds

 @param text - the text to mask
 
 @returns the text, with no label the listing holds left in it

 @example
 ```ts
 maskedTextOf({ text: 'zz-live-one-build.log', names: ['zz-live-one'] });
 // '[a live machine's label]-build.log'
 ```
 */
function maskedTextOf({
  names,
  text,
}: {
  readonly names: readonly string[];
  readonly text: string;
},): string {
  return names.reduce(
    function withoutTheLabel(
      masked,
      name,
    ) {
      if (name === '') return masked;
      return masked.replaceAll(
        name,
        MASK_OF_A_LIVE_LABEL,
      );
    },
    text,
  );
}

/**
 The one line a scan prints for a finding: where it stands, which class it is, and
 for a place that is not an added line, which kind of place it is.
 
 A place can hold a live machine's label, because a file a round makes may be
 named after the machine it recorded. So every label the listing holds is masked in
 what this prints: the round still reads which file to mend by the rest of its
 name, and the line it reads carries no label that is alive.
 
 @param finding - the finding to print

 @param liveNames - every label the listing holds
 
 @returns the place, the class, and the kind of place where one needs saying

 @example
 ```ts
 formatFinding({ finding: { class: 'address', location: { kind: 'added-line', path: 'a.log', line: 3 } }, liveNames: [] });
 // 'a.log:3\taddress'
 ```
 */
export function formatFinding({
  finding,
  liveNames,
}: {
  readonly finding: Finding;
  readonly liveNames: readonly string[];
},): string {
  /**
   The finding's place, which this run reads for itself below.
   */
  const { location, } = finding;
  /**
   The finding's place as the first column, with every live label masked.
   */
  const place = maskedTextOf({
    names: liveNames,
    text: locationText({ location, },),
  },);
  if (location.kind === 'added-line') return `${place}\t${finding.class}`;
  if (location.kind === 'tree-line') return `${place}\t${finding.class}\tin the tree`;
  /**
   What kind of place stands where an added line would have a number, which a
   person reading the line needs to find it.
   */
  const kind = (location.kind === 'new-file-name') ? 'new file name' : 'commit message';
  return `${place}\t${finding.class}\t${kind}`;
}

//endregion What a branch's text reports
