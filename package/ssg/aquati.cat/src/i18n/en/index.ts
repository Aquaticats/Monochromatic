import type { Label, } from '../labels-types.ts';

/**
 English (base locale) label table.
 */
const en: Record<Label, string> = {
  siteName: 'Aquaticat',
  siteDescription: 'Changing the world, one design at a time',
  chooseALang: 'choose a language',
  searchPlaceholder: 'Search keyword, topic, text',
  postNotInLang: "Post doesn't exist in specified language",
  postNotInLangBody: 'This post exists in the languages below. Choose one to read it:',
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
