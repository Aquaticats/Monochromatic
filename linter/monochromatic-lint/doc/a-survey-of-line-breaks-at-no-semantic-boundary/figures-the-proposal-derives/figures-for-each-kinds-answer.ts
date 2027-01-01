// figures-for-each-kinds-answer.ts
// Recomputes every figure the proposal prints from the survey's own rows, so that a reader can check
// each one against output.txt beside this folder:
//   - each kind's count in each predicate (a kind permitted is a row subtracted from every predicate),
//   - each predicate's share of ordinary-class findings under two kinds answers,
//   - each predicate's coverage of ordinary-class breaks, and the share a modeled join clears,
//   - each scope's count in each predicate's unit,
//   - the sums that must hold (each class column adds to its predicate's row; the dash row is one row).
// Run from this folder:
//   node figures-for-each-kinds-answer.ts ../output.txt
// Every figure it prints is a sum or a quotient of rows of that file; it reads no other input.
// This is the TypeScript the round of 2026-11-28 rewrote from `figures-for-each-kinds-answer.py`;
// both print the same bytes on ../output.txt.

import { readFile, } from 'node:fs/promises';

import { readSurvey, } from './figures-survey-reading.ts';
import { printFigures, } from './figures-survey-printing.ts';

/**
 Argument slot holding the survey output path.
 */
const SURVEY_ARGUMENT = 2;

/**
 Survey output path, taken from the script's first argument.
 */
const surveyPath: string = process.argv[SURVEY_ARGUMENT] ?? '';

/**
 Every row read from the survey output.
 */
const surveyText: string = await readFile(
  surveyPath,
  'utf8',
);

printFigures(readSurvey(surveyText,),);
