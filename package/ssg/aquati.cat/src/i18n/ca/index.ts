import type { Label, } from '../labels-types.ts';

/**
 Catalan label table.
 */
const ca: Record<Label, string> = {
  siteName: 'Aquaticat',
  siteDescription: 'Canviant el món, un disseny a la vegada',
  chooseALang: 'tria un idioma',
  searchPlaceholder: 'Cerca paraula clau, tema, text',
  searchNoResults: 'Cap pàgina coincideix amb aquesta cerca.',
  searchFailed: 'No s\'ha pogut carregar l\'índex de cerca. Torna-ho a provar.',
  postNotInLang: 'La publicació no existeix en l\'idioma especificat',
  postNotInLangBody: 'Aquesta publicació existeix en els idiomes següents. Tria\'n un per llegir-la:',
  notFoundTitle: 'Pàgina no trobada',
  notFoundBody: 'Aquesta pàgina no és en aquest lloc. Pot haver canviat de nom o ja no existir.',
  interestingSitesTitle: 'Llocs interessants',
  interestingSitesIntro: 'Altres llocs que val la pena visitar.',
  themeToggle: 'Inverteix el tema',
  langSwitcher: 'Canvia d\'idioma',
  published: 'Publicat',
  updated: 'Actualitzat',
  brandImageAlt: 'Avatar',
  alertCaution: 'Compte',
  alertImportant: 'Important',
  alertNote: 'Nota',
  alertTip: 'Consell',
  alertWarning: 'Avís',
  verdictCorrect: 'Correcte',
  verdictWrong: 'Aquesta no',
};

export default ca;
