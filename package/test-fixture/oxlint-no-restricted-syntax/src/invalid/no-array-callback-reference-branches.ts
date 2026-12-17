// Fixture: branch families of no-restricted-syntax/no-array-callback-reference.
// Each line carrying the expect marker below must report that rule on that line.

function isBig(value: number,): boolean {
  return value > 1;
}

declare function hasIndexFootgun(value: number, index: number): boolean;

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
