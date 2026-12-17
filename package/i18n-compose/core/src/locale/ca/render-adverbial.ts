/**
 Catalan adverbial renderer factory.
 
 @module
 */

import type {
  Adverbial,
  ExternalText,
  NounPhrase,
} from '../../ast.ts';

/**
 Picks the Catalan preposition for a location relation.
 
 @param relation - location relation from the AST
 
 @returns surface preposition
 */
function locationPreposition(relation: 'at' | 'in' | 'to' | 'from',): string {
  if (relation === 'at')
    return 'a';
  if (relation === 'in')
    return 'en';
  if (relation === 'to')
    return 'a';
  return 'de';
}

/**
 Picks the Catalan preposition/phrase for a time relation.
 
 @param relation - time relation from the AST
 
 @returns surface preposition
 */
function timePreposition(relation: 'at' | 'before' | 'after',): string {
  if (relation === 'at')
    return 'a';
  if (relation === 'before')
    return 'abans de';
  return 'després de';
}

/**
 Joins a Catalan preposition with a rendered noun phrase, applying the mandatory
 contractions `a + el = al`, `a + els = als`, `de + el = del` and
 `de + els = dels`, including when the preposition is a multiword phrase ending
 in `de` such as `abans de` or `després de`.
 
 @param options - preposition and rendered noun phrase wrapped for named-parameter calls
 
 @returns joined surface with any mandatory contraction applied
 
 @example
 ```ts
 joinPrepositionAndNounPhrase({ preposition: 'a', nounPhrase: 'el gat' }); // 'al gat'
 joinPrepositionAndNounPhrase({ preposition: 'abans de', nounPhrase: 'el gat' }); // 'abans del gat'
 ```
 */
function joinPrepositionAndNounPhrase(
  options: {
    readonly preposition: string;
    readonly nounPhrase: string;
  },
): string {
  /**
   Preposition and rendered noun phrase for contraction selection.
   */
  const {
    preposition,
    nounPhrase,
  } = options;
  /**
   Definite article the noun phrase starts with, when it is a contractable one.
   */
  const article = nounPhrase.startsWith('els ',)
    ? 'els'
    : nounPhrase.startsWith('el ',)
      ? 'el'
      : undefined;
  if (article === undefined)
    return `${preposition} ${nounPhrase}`;
  /**
   Remaining noun phrase after its definite article.
   */
  const rest = nounPhrase.slice(`${article} `.length,);
  if (preposition === 'a')
    return `${article === 'el' ? 'al' : 'als'} ${rest}`;
  if (preposition === 'de')
    return `${article === 'el' ? 'del' : 'dels'} ${rest}`;
  if (preposition.endsWith(' de',))
    return `${preposition}${article === 'el' ? 'l' : 'ls'} ${rest}`;
  return `${preposition} ${nounPhrase}`;
}

/**
 Builds a Catalan adverbial renderer that consumes already-built noun-phrase rendering.
 
 @param renderNounPhrase - noun-phrase render function
 
 @returns render function for adverbial clusters
 
 @example
 ```ts
 const renderAdverbials = makeCatalanAdverbialRenderer({ renderNounPhrase });
 ```
 */
export function makeCatalanAdverbialRenderer<S extends string, N extends string,>(
  {
    renderNounPhrase,
  }: {
    readonly renderNounPhrase: (phrase: NounPhrase<S, N>,) => string;
  },
): (advs?: readonly Adverbial<S, N>[],) => string {
  /**
   Renders a time operand handling both noun-phrase and external-text variants.
   
   @param operand - operand AST node
   
   @returns rendered surface
   */
  function renderTimeOperand(operand: NounPhrase<S, N> | ExternalText,): string {
    return operand.kind
      === 'externalText' ? operand.text : renderNounPhrase(operand,);
  }

  /**
   Renders a single adverbial node using Catalan prepositions.
   
   @param adv - adverbial AST node
   
   @returns rendered surface
   */
  function renderAdverbial(adv: Adverbial<S, N>,): string {
    if (adv.kind
      === 'adverbial.location') {
      return joinPrepositionAndNounPhrase({
        preposition: locationPreposition(adv.relation,),
        nounPhrase: renderNounPhrase(adv.place,),
      },);
    }
    return joinPrepositionAndNounPhrase({
      preposition: timePreposition(adv.relation,),
      nounPhrase: renderTimeOperand(adv.time,),
    },);
  }

  /**
   Renders an adverbial cluster as a single space-joined string.
   
   @param advs - optional adverbial list
   
   @returns joined surface, or empty string for empty input
   */
  function renderAdverbials(
    advs?: readonly Adverbial<S, N>[],
  ): string {
    if ((advs === undefined) || (advs.length
      === 0))
      return '';
    return advs
      .map(function renderOne(adv,): string {
        return renderAdverbial(adv,);
      },)
      .join(' ',);
  }

  return renderAdverbials;
}
