// Fixture: computed member callees are not resolved to a static iterator name.
// The rule leaves this call alone because getStaticCallMemberName rejects a computed callee.

declare const receiver: {
  readonly items: readonly unknown[];
};

receiver.items['map'](hasIndexFootgun,);

export {};
