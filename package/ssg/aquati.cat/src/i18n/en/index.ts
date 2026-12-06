import type { Label, } from '../labels-types.ts';

/**
 English (base locale) label table.
 */
const en: Record<Label, string> = {
  siteName: 'Aquaticat',
  siteDescription: 'Changing the world, one design at a time',
  chooseALang: 'choose a language',
  searchPlaceholder: 'Search keyword, topic, text',
  searchNoResults: 'No page matches that search.',
  searchFailed: 'The search index could not be loaded. Try again.',
  postNotInLang: "Post doesn't exist in specified language",
  postNotInLangBody: 'This post exists in the languages below. Choose one to read it:',
  notFoundTitle: 'Page not found',
  notFoundBody: 'That page is not on this site. It may have been renamed or removed.',
  interestingSitesTitle: 'Interesting sites',
  interestingSitesIntro: 'Other sites worth a visit.',
  themeToggle: 'Invert theme',
  langSwitcher: 'Switch language',
  published: 'Published',
  updated: 'Updated',
  brandImageAlt: 'Avatar',
  alertCaution: 'Caution',
  alertImportant: 'Important',
  alertNote: 'Note',
  alertTip: 'Tip',
  alertWarning: 'Warning',
  verdictCorrect: 'Correct',
  verdictWrong: 'Not this one',
};

export default en;
