/**
 Fitting serialized Advisor evidence to a reviewer's size limit.

 The package holds the omission marker, the head-and-tail context truncation,
 reading the sizes a provider's refusal states, shortening refused evidence
 for a retry, and fitting ordered whole messages to a character room.

 @module
 */

export * from './constants.ts';
export * from './context-truncation.ts';
export * from './size-refusal-numbers.ts';
export * from './evidence-shrink.ts';
export * from './whole-message-fit-result.ts';
export * from './whole-message-fit.ts';
