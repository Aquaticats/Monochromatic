// Fixture: direct array callback references should be banned.
// Each line carrying the expect marker must report no-restricted-syntax(no-array-callback-reference).

function isBig(value: number,): boolean {
  return value > 1;
}

function makePredicate(
  fn: (value: number,) => boolean,
): (value: number,) => boolean {
  return fn;
}

const probe = {
  hasIndexFootgun(value: number, index: number,): boolean {
    return value > index;
  },
};

const hasIndexFootgun = probe.hasIndexFootgun;
const direct = [1, 2, 3,].findIndex(hasIndexFootgun,); // expect: no-array-callback-reference
const member = [1, 2, 3,].filter(probe.hasIndexFootgun,); // expect: no-array-callback-reference
const unknownCallWrapper = [1, 2, 3,].some(makePredicate(isBig,),); // expect: no-array-callback-reference

declare const flag: boolean;

declare function makeReceiver(): unknown;

const holder = {
  callback: isBig,
};

const withThisArgument = [1, 2, 3,].map(hasIndexFootgun, holder,); // expect: no-array-callback-reference
const conditionalConsequent = [1, 2, 3,].filter(flag ? hasIndexFootgun : isBig,); // expect: no-array-callback-reference
const conditionalAlternate = [1, 2, 3,].filter(flag ? isBig : hasIndexFootgun,); // expect: no-array-callback-reference
const sequenceCallback = [1, 2, 3,].map((isBig, hasIndexFootgun),); // expect: no-array-callback-reference

function* yieldCallbackGenerator() {
  return [1, 2, 3,].map((yield hasIndexFootgun),); // expect: no-array-callback-reference
}

const assignedCallback = [1, 2, 3,].map(holder.callback = hasIndexFootgun,); // expect: no-array-callback-reference
const logicalCallback = [1, 2, 3,].map(hasIndexFootgun || isBig,); // expect: no-array-callback-reference
const binaryCallback = [1, 2, 3,].map(hasIndexFootgun === isBig,); // expect: no-array-callback-reference
const unaryCallback = [1, 2, 3,].map(!hasIndexFootgun,); // expect: no-array-callback-reference

function updateCallback(counter: { value: number; },) {
  return [1, 2, 3,].map(counter.value++,); // expect: no-array-callback-reference
}

const newCallback = [1, 2, 3,].map(new Date(),); // expect: no-array-callback-reference
const callReceiver = makeReceiver().map(hasIndexFootgun,); // expect: no-array-callback-reference
const reactOtherReceiver = React.Other.map(hasIndexFootgun,); // expect: no-array-callback-reference

void direct;
void member;
void unknownCallWrapper;
void withThisArgument;
void conditionalConsequent;
void conditionalAlternate;
void sequenceCallback;
void yieldCallbackGenerator;
void assignedCallback;
void logicalCallback;
void binaryCallback;
void unaryCallback;
void updateCallback;
void newCallback;
void callReceiver;
void reactOtherReceiver;

export {};
