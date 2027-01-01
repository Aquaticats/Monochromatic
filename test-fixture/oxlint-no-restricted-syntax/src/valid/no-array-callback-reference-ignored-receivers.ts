// Fixture: receiver shapes no-restricted-syntax/no-array-callback-reference ignores.
// None of these calls may report that rule.

Promise.map(hasIndexFootgun,);
lodash.map(hasIndexFootgun,);
underscore.map(hasIndexFootgun,);
_.map(hasIndexFootgun,);
React.map(hasIndexFootgun,);
Vue.map(hasIndexFootgun,);
Async.map(hasIndexFootgun,);
async.map(hasIndexFootgun,);
$.map(hasIndexFootgun,);
jQuery.map(hasIndexFootgun,);
Children.map(hasIndexFootgun,);
types.map(hasIndexFootgun,);

// jQuery call receivers are ignored.
$().map(hasIndexFootgun,);
jQuery().map(hasIndexFootgun,);

// React.Children member receiver is ignored.
React.Children.map(children, hasIndexFootgun,);

export {};
