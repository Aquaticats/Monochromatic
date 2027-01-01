/**
 Golden render tests for the Catalan locale.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { defineCatalanLocale, } from '@monochromatic-dev/i18n-compose-core';
import {
  caLabels,
  caNouns,
  caSubjects,
  caVerbs,
} from './test-vocab/fixture.index.ts';

/** Catalan spec used by every test in this file. */
const ca = defineCatalanLocale({ labels: caLabels, subjects: caSubjects, nouns: caNouns,
  verbs: caVerbs, },);

/** Counts outside the non-negative-integer contract of `noun.counted` for boundary checks. */
const INVALID_COUNTS = [
  -1,
  1.5,
  Number.NaN,
  Number.POSITIVE_INFINITY,
] as const;

await describe({
  name: 'render-ca',
  children: [
    //region Noun phrases

    describe({
      name: 'noun phrases',
      children: [
        it({
          name: 'bare noun renders surface',
          fn: async () => {
            expect(ca.renderNounPhrase({ kind: 'noun.bare', noun: 'cat', },),).toBe(
              'gat',
            );
          },
        },),

        it({
          name: 'counted noun renders digit + singular at count 1',
          fn: async () => {
            expect(
              ca.renderNounPhrase({ kind: 'noun.counted', count: 1, noun: 'cat', },),
            )
              .toBe('1 gat',);
          },
        },),

        it({
          name: 'counted noun renders digit + plural at non-1 counts',
          fn: async () => {
            expect(
              ca.renderNounPhrase({ kind: 'noun.counted', count: 2, noun: 'cat', },),
            )
              .toBe('2 gats',);
          },
        },),

        it({
          name: 'counted noun without declared plural throws instead of appending English s',
          fn: async () => {
            /** Catalan spec whose `cat` entry omits `plural`; `cosa` would become English `cosas`. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: { ...caNouns, cat: { surface: 'cosa', }, },
              verbs: caVerbs,
            },);
            expect(() =>
              localSpec.renderNounPhrase({ kind: 'noun.counted', count: 2, noun: 'cat', },)
            )
              .toThrow("Catalan noun 'cat' has no declared plural",);
          },
        },),

        it({
          name: 'definite noun uses masculine singular article el',
          fn: async () => {
            expect(ca.renderNounPhrase({ kind: 'noun.definite', noun: 'cat', },),).toBe(
              'el gat',
            );
          },
        },),

        it({
          name: 'indefinite noun uses masculine singular article un',
          fn: async () => {
            expect(ca.renderNounPhrase({ kind: 'noun.indefinite', noun: 'cat', },),).toBe(
              'un gat',
            );
          },
        },),

        it({
          name: 'definite and indefinite feminine nouns without article tables use la and una',
          fn: async () => {
            /** Catalan spec whose feminine noun relies on the gender article fallback. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: { ...caNouns,
                cat: { surface: 'casa', plural: 'cases', gender: 'feminine', }, },
              verbs: caVerbs,
            },);
            expect(
              localSpec.renderNounPhrase({ kind: 'noun.definite', noun: 'cat', },),
            ).toBe('la casa',);
            expect(
              localSpec.renderNounPhrase({ kind: 'noun.indefinite', noun: 'cat', },),
            ).toBe('una casa',);
          },
        },),

        it({
          name: 'definite and indefinite masculine nouns without article tables keep el and un',
          fn: async () => {
            /** Catalan spec whose masculine noun relies on the gender article fallback. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: { ...caNouns,
                cat: { surface: 'gat', plural: 'gats', gender: 'masculine', }, },
              verbs: caVerbs,
            },);
            expect(
              localSpec.renderNounPhrase({ kind: 'noun.definite', noun: 'cat', },),
            ).toBe('el gat',);
            expect(
              localSpec.renderNounPhrase({ kind: 'noun.indefinite', noun: 'cat', },),
            ).toBe('un gat',);
          },
        },),

        it({
          name: 'gender fallback applies when an article table omits the singular form',
          fn: async () => {
            /** Catalan spec whose feminine noun article table has only a plural form. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: { ...caNouns,
                cat: { surface: 'casa', plural: 'cases', gender: 'feminine',
                  articles: { definite: { plural: 'les', }, }, }, },
              verbs: caVerbs,
            },);
            expect(
              localSpec.renderNounPhrase({ kind: 'noun.definite', noun: 'cat', },),
            ).toBe('la casa',);
          },
        },),

        it({
          name: 'rejects negative, fractional, NaN, and infinite counts',
          fn: async () => {
            for (const count of INVALID_COUNTS) {
              expect(() =>
                ca.renderNounPhrase({ kind: 'noun.counted', count, noun: 'cat', },)
              )
                .toThrow(
                `Cannot count noun 'cat' with count ${String(count,)}; expected a non-negative integer`,
                );
            }
          },
        },),

        it({
          name: "definite for item uses elided l'",
          fn: async () => {
            expect(ca.renderNounPhrase({ kind: 'noun.definite', noun: 'item', },),).toBe(
              `l'article`,
            );
          },
        },),

        it({
          name: 'mass nouns reject numeric counted phrases',
          fn: async () => {
            /** Catalan spec with one mass-only noun to exercise countability validation. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: { ...caNouns, cat: { ...caNouns.cat, countability: 'mass', }, },
              verbs: caVerbs,
            },);
            expect(() =>
              localSpec.renderNounPhrase({ kind: 'noun.counted', count: 2, noun: 'cat', },)
            )
              .toThrow('Cannot count mass noun',);
          },
        },),
      ],
    },),

    //endregion Noun phrases

    //region Declaratives

    describe({
      name: 'declaratives',
      children: [
        it({
          name: 'Jo tinc 1 gat. (1s present finite)',
          fn: async () => {
            expect(ca.renderSentence({
              kind: 'sentence.declarative',
              subject: { kind: 'subject.key', subject: 'I', },
              predicate: { kind: 'verbPhrase', verb: 'have',
                object: { kind: 'noun.counted', count: 1, noun: 'cat', }, },
            },),)
              .toBe('Jo tinc 1 gat.',);
          },
        },),

        it({
          name: 'past finite agreement for 1s tenir -> tenia',
          fn: async () => {
            expect(ca.renderSentence({
              kind: 'sentence.declarative',
              subject: { kind: 'subject.key', subject: 'I', },
              tense: 'past',
              predicate: { kind: 'verbPhrase', verb: 'have',
                object: { kind: 'noun.counted', count: 1, noun: 'cat', }, },
            },),)
              .toBe('Jo tenia 1 gat.',);
          },
        },),

        it({
          name: 'future finite agreement for 1s tenir -> tindré',
          fn: async () => {
            expect(ca.renderSentence({
              kind: 'sentence.declarative',
              subject: { kind: 'subject.key', subject: 'I', },
              tense: 'future',
              predicate: { kind: 'verbPhrase', verb: 'have',
                object: { kind: 'noun.counted', count: 1, noun: 'cat', }, },
            },),)
              .toBe('Jo tindré 1 gat.',);
          },
        },),

        it({
          name: '3p present uses tenen for they',
          fn: async () => {
            expect(ca.renderSentence({
              kind: 'sentence.declarative',
              subject: { kind: 'subject.key', subject: 'they', },
              predicate: { kind: 'verbPhrase', verb: 'have',
                object: { kind: 'noun.counted', count: 2, noun: 'cat', }, },
            },),)
              .toBe('Ells tenen 2 gats.',);
          },
        },),

        it({
          name: 'missing finite tense surface throws',
          fn: async () => {
            expect(() =>
              ca.renderSentence({
                kind: 'sentence.declarative',
                subject: { kind: 'subject.key', subject: 'I', },
                tense: 'future',
                predicate: { kind: 'verbPhrase', verb: 'see', },
              },)
            )
              .toThrow('no finite forms for tense',);
          },
        },),
      ],
    },),

    //endregion Declaratives

    //region Questions

    describe({
      name: 'yes/no questions',
      children: [
        it({
          name: 'capitalizes body when subject surface is lowercase',
          fn: async () => {
            /** Catalan spec whose subject surface is lowercase to exercise sentence-case fixup. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: { ...caSubjects, I: { ...caSubjects.I, surface: 'jo', }, },
              nouns: caNouns,
              verbs: caVerbs,
            },);
            expect(localSpec.renderSentence({
              kind: 'sentence.question.yesNo',
              subject: { kind: 'subject.key', subject: 'I', },
              predicate: { kind: 'verbPhrase', verb: 'have', },
            },),)
              .toBe('Jo tinc?',);
          },
        },),
      ],
    },),

    //endregion Questions

    //region Imperatives

    describe({
      name: 'imperatives',
      children: [
        it({
          name: 'imperative uses the supplied imperative surface',
          fn: async () => {
            expect(ca.renderSentence({
              kind: 'sentence.imperative',
              predicate: { kind: 'verbPhrase', verb: 'save',
                object: { kind: 'noun.counted', count: 1, noun: 'item', }, },
            },),)
              .toBe('Desa 1 article.',);
          },
        },),
      ],
    },),
    //endregion Imperatives

    //region Complements

    describe({
      name: 'complements',
      children: [
        it({
          name: 'sentence complements preserve nested objects',
          fn: async () => {
            expect(ca.renderSentence({
              kind: 'sentence.question.yesNo',
              subject: { kind: 'subject.key', subject: 'you', },
              predicate: {
                kind: 'verbPhrase',
                verb: 'want',
                complement: {
                  kind: 'complement.infinitive',
                  phrase: { kind: 'verbPhrase', verb: 'delete',
                    object: { kind: 'noun.externalText', text: 'README.md', }, },
                },
              },
            },),)
              .toBe('Tu vols esborrar README.md?',);
          },
        },),

        it({
          name: 'verb-phrase complements preserve nested objects',
          fn: async () => {
            expect(ca.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'want',
              complement: { kind: 'complement.infinitive',
                phrase: { kind: 'verbPhrase', verb: 'delete',
                  object: { kind: 'noun.externalText', text: 'README.md', }, }, },
            },),)
              .toBe('voler esborrar README.md',);
          },
        },),

        it({
          name: 'fragment complements preserve nested objects',
          fn: async () => {
            expect(ca.renderFragment({
              kind: 'fragment.verbPhrase',
              form: 'infinitive',
              phrase: {
                kind: 'verbPhrase',
                verb: 'want',
                complement: { kind: 'complement.infinitive',
                  phrase: { kind: 'verbPhrase', verb: 'delete',
                    object: { kind: 'noun.externalText', text: 'README.md', }, }, },
              },
            },),)
              .toBe('voler esborrar README.md',);
          },
        },),
      ],
    },),
    //endregion Complements

    //region Fragments

    describe({
      name: 'fragments',
      children: [
        it({
          name: 'sequence drops an empty external text part',
          fn: async () => {
            expect(ca.renderFragment({
              kind: 'fragment.sequence',
              parts: [
                { kind: 'part.label', label: 'noResults', },
                { kind: 'part.externalText', text: '', },
                { kind: 'part.externalText', text: '-', },
              ],
            },),)
              .toBe('Sense resultats -',);
          },
        },),

        it({
          name: 'verb-phrase fragment in gerund form derives -ar gerund',
          fn: async () => {
            expect(ca.renderFragment({
              kind: 'fragment.verbPhrase',
              phrase: { kind: 'verbPhrase', verb: 'save', },
              form: 'gerund',
            },),)
              .toBe('desant',);
          },
        },),

        it({
          name: 'verb-phrase fragment in gerund form derives -er gerund',
          fn: async () => {
            expect(ca.renderFragment({
              kind: 'fragment.verbPhrase',
              phrase: { kind: 'verbPhrase', verb: 'want', },
              form: 'gerund',
            },),)
              .toBe('volent',);
          },
        },),

        it({
          name: 'verb-phrase fragment in gerund form derives -ir gerund',
          fn: async () => {
            expect(ca.renderFragment({
              kind: 'fragment.verbPhrase',
              phrase: { kind: 'verbPhrase', verb: 'have', },
              form: 'gerund',
            },),)
              .toBe('tenint',);
          },
        },),

        it({
          name: 'verb-phrase fragment in gerund form derives -re gerund',
          fn: async () => {
            /** Catalan spec whose `save` key uses `perdre` to exercise the -re ending. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: caNouns,
              verbs: { ...caVerbs,
                save: { ...caVerbs.save, infinitive: 'perdre', }, },
            },);
            expect(localSpec.renderFragment({
              kind: 'fragment.verbPhrase',
              phrase: { kind: 'verbPhrase', verb: 'save', },
              form: 'gerund',
            },),)
              .toBe('perdent',);
          },
        },),

        it({
          name: 'verb-phrase fragment in gerund form prefers explicit gerund',
          fn: async () => {
            /** Catalan spec whose `see` key supplies the irregular gerund of `veure`. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: caNouns,
              verbs: { ...caVerbs,
                see: { ...caVerbs.see, gerund: 'veient', }, },
            },);
            expect(localSpec.renderFragment({
              kind: 'fragment.verbPhrase',
              phrase: { kind: 'verbPhrase', verb: 'see', },
              form: 'gerund',
            },),)
              .toBe('veient',);
          },
        },),

        it({
          name: 'verb-phrase fragment in gerund form throws for an unknown infinitive ending',
          fn: async () => {
            /** Catalan spec whose `save` infinitive has no Catalan conjugation ending. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: caNouns,
              verbs: { ...caVerbs,
                save: { ...caVerbs.save, infinitive: 'xyz', }, },
            },);
            expect(() =>
              localSpec.renderFragment({
                kind: 'fragment.verbPhrase',
                phrase: { kind: 'verbPhrase', verb: 'save', },
                form: 'gerund',
              },)
            )
              .toThrow("Cannot derive a Catalan gerund from infinitive 'xyz'",);
          },
        },),
      ],
    },),

    //endregion Fragments

    //region Adverbials

    describe({
      name: 'adverbials',
      children: [
        it({
          name: 'location at plus definite article contracts a el to al',
          fn: async () => {
            expect(ca.renderSentence({
              kind: 'sentence.declarative',
              subject: { kind: 'subject.key', subject: 'I', },
              predicate: {
                kind: 'verbPhrase',
                verb: 'have',
                adverbials: [{
                  kind: 'adverbial.location',
                  relation: 'at',
                  place: { kind: 'noun.definite', noun: 'cat', },
                },],
              },
            },),)
              .toBe('Jo tinc al gat.',);
          },
        },),

        it({
          name: 'location from plus definite article contracts de el to del',
          fn: async () => {
            expect(ca.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.location',
                relation: 'from',
                place: { kind: 'noun.definite', noun: 'cat', },
              },],
            },),)
              .toBe('tenir del gat',);
          },
        },),

        it({
          name: 'location in keeps en el uncontracted',
          fn: async () => {
            expect(ca.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.location',
                relation: 'in',
                place: { kind: 'noun.definite', noun: 'cat', },
              },],
            },),)
              .toBe('tenir en el gat',);
          },
        },),

        it({
          name: 'location at leaves a bare noun and an elided article uncontracted',
          fn: async () => {
            expect(ca.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.location',
                relation: 'at',
                place: { kind: 'noun.bare', noun: 'cat', },
              },],
            },),)
              .toBe('tenir a gat',);
            expect(ca.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.location',
                relation: 'at',
                place: { kind: 'noun.definite', noun: 'item', },
              },],
            },),)
              .toBe("tenir a l'article",);
          },
        },),

        it({
          name: 'time before and after plus definite article contract trailing de',
          fn: async () => {
            expect(ca.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.time',
                relation: 'before',
                time: { kind: 'noun.definite', noun: 'cat', },
              },],
            },),)
              .toBe('tenir abans del gat',);
            expect(ca.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.time',
                relation: 'after',
                time: { kind: 'noun.definite', noun: 'cat', },
              },],
            },),)
              .toBe('tenir després del gat',);
          },
        },),

        it({
          name: 'time before with external text keeps the preposition uncontracted',
          fn: async () => {
            expect(ca.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.time',
                relation: 'before',
                time: { kind: 'externalText', text: '12:00', },
              },],
            },),)
              .toBe('tenir abans de 12:00',);
          },
        },),

        it({
          name: 'plural definite article contracts a els to als and de els to dels',
          fn: async () => {
            /** Catalan spec whose `cat` entry supplies the plural article the AST has no plural variant for. */
            const localSpec = defineCatalanLocale({
              labels: caLabels,
              subjects: caSubjects,
              nouns: { ...caNouns,
                cat: { ...caNouns.cat,
                  surface: 'gats',
                  articles: { ...caNouns.cat.articles,
                    definite: { singular: 'els', plural: 'els', }, }, }, },
              verbs: caVerbs,
            },);
            expect(localSpec.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.location',
                relation: 'at',
                place: { kind: 'noun.definite', noun: 'cat', },
              },],
            },),)
              .toBe('tenir als gats',);
            expect(localSpec.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.location',
                relation: 'from',
                place: { kind: 'noun.definite', noun: 'cat', },
              },],
            },),)
              .toBe('tenir dels gats',);
            expect(localSpec.renderVerbPhrase({
              kind: 'verbPhrase',
              verb: 'have',
              adverbials: [{
                kind: 'adverbial.time',
                relation: 'before',
                time: { kind: 'noun.definite', noun: 'cat', },
              },],
            },),)
              .toBe('tenir abans dels gats',);
          },
        },),
      ],
    },),

    //endregion Adverbials
  ],
},);
