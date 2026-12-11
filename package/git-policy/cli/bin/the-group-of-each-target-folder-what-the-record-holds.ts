/**
 The paths of the four record files, the shapes one reading of the group file answers with, and the refusal a reading
 throws when a row or a shelf breaks those shapes.

 What a shelf is, and why a group of the crate split's target tree holds two or more folders, is
 `layout-placement/the-group-of-each-target-folder.json` and `layout-placement/README.md`. This module holds only the
 shapes and the paths: no file is read here, and the files that read one import these.

 Unapproved and non-final: the owner declares completion.
 */
import { isAnObject, } from './the-crate-split-rounds-left-data-shapes.ts';

//region Where the records stand

/**
 The record this module checks: one row for each target folder of the placement data, and the shelf it stands under.
 */
export const THE_GROUP_FILE: string
  = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';

/**
 The decision naming the five libraries lifted later and the four folded into the program.
 */
export const THE_LIFTED_LIBRARIES: string
  = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The plan's placement data, whose `after_the_reformat` rows name every target folder the record must hold.
 */
export const THE_PLACEMENT_DATA: string = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The rows the coordinating session decided, whose target folders the record must hold like any other.
 */
export const THE_DECIDED_ROWS: string = 'package/git-policy/cli/layout-placement/decided';

//endregion Where the records stand

//region What the record holds

/**
 Whether a shelf is a group of two or more folders, or an entry of one folder that sits directly in `src/`.
 */
export type ShelfKind = 'group' | 'entry';

/**
 One shelf: its kind, the sentence saying what it is for, and the folders it holds.
 */
export type Shelf = {
  readonly kind: ShelfKind;
  readonly purpose: string;
  readonly children: readonly string[];
};

/**
 One library crate: how its name is spelled as a folder, whether it is lifted or folded, and whether the data places a
 target folder under it.
 */
export type Library = {
  readonly spelled_as: string;
  readonly stands: string;
  readonly holds_target_folders: boolean;
};

/**
 One row of the record: the crate and folder the placement data gives, the shelf, the sentence saying why, and the
 sentence saying what the folder holds.

 `what_it_holds` is the sentence the tool that moves folders writes as the first line of a target folder's new index, and
 it is optional here for one reason: a row without it is a finding this check names by the folder, where a throw from
 reading the row would answer with nothing a person can act on.
 */
export type TargetRow = {
  readonly crate: string;
  readonly folder: string;
  readonly stands_under: string;
  readonly why: string;
  readonly what_it_holds?: string;
};

/**
 The record as a reading uses it.
 */
export type TheGroupOfEachTargetFolder = {
  readonly shelves: ReadonlyMap<string, Shelf>;
  readonly libraries: ReadonlyMap<string, Library>;
  readonly rows: ReadonlyMap<string, TargetRow>;
};

/**
 The lists the placement data, the decided rows and the lifts file give the check.
 */
export type PlacementLists = {
  /**
   every target folder the four row sources name, written `crate/folder`
   */
  readonly targets: ReadonlySet<string>;
  /**
   the crate names that fold into the program
   */
  readonly folded: ReadonlySet<string>;
  /**
   the crate names lifted later, in lift order
   */
  readonly lifted: readonly string[];
};

/**
 A record that does not hold every target folder, or holds one it should not.

 The message names each finding, one to a line, so a person reads what stands wrong rather than that something does.
 */
export class TheGroupOfEachTargetFolderError extends Error {
  /**
   The findings this check made, in the order it made them.
   */
  readonly findings: readonly string[];

  /**
   @param findings - the findings to report, each naming the folder or the name it is about
   */
  constructor(findings: readonly string[],) {
    super([
      `${THE_GROUP_FILE} does not hold what the placement data, the decided rows and the lifts file ask of it:`,
      ...findings.map(function oneLine(finding) {
        return `  ${finding}`;
      },),
    ].join('\n',),);
    this.name = 'TheGroupOfEachTargetFolderError';
    this.findings = findings;
  }
}

/**
 Whether a value is an object whose members a reading may name by their key.

 An array answers true here, because the shape test this guard stands on admits one, and a reading that names a member
 of a list finds none, which every caller already reads as no member at all.

 @param value - the value to judge

 @returns whether the value may be read by member name

 @example
 ```ts
 const members = isARecord(value) ? value : {};
 ```
 */
export function isARecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return isAnObject(value,);
}

//endregion What the record holds
