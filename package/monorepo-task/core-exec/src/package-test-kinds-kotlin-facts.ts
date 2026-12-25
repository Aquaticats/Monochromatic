/**
 Loads the facts of every Kotlin test file of a checkout for the package test kinds check.

 @module
 */

import {
  kotlinFactsOf,
  type KotlinFacts,
} from './package-test-kinds-kotlin.ts';
import type { TestLanguage, } from './package-test-kinds-test-files.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';

/**
 Reads each Kotlin test file's text once and returns its facts.

 @param tree - the checkout

 @param testFiles - every test file with its language

 @returns the facts by path from the repository root

 @example
 ```ts
 await kotlinFactsFromTree({ tree, testFiles });
 ```
 */
export async function kotlinFactsFromTree({
  tree,
  testFiles,
}: {
  readonly tree: CheckoutTree;
  readonly testFiles: ReadonlyMap<string, TestLanguage>;
},): Promise<ReadonlyMap<string, KotlinFacts>> {
  /**
   The Kotlin test files of the tree.
   */
  const paths = [...testFiles,]
    .filter(function isKotlin([, language,]: readonly [
      string,
      TestLanguage,
    ],): boolean {
      return language === 'kotlin';
    },)
    .map(function pathOf([path,]: readonly [
      string,
      TestLanguage,
    ],): string {
      return path;
    },);
  /**
   Their texts.
   */
  const texts = await textsOf({
    tree,
    paths,
  },);
  return new Map<string, KotlinFacts>([...texts,]
    .map(function factsOfKotlin([path, text,]: readonly [
      string,
      string,
    ],): readonly [
      string,
      KotlinFacts,
    ] {
      return [
        path,
        kotlinFactsOf({ sourceText: text, },),
      ];
    },),);
}
