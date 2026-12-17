/**
 The one owner of the question "what is this member expression's static name?".

 A member expression names a property statically only when the access is not
 computed and its property is an `Identifier`. Computed accesses, whether
 written as `member[key]` or `member['key']`, read a value the runtime computes
 and are not static names; private identifiers name no public property.

 @module
 */

/**
 Sentinel for member expressions without a static property name.
 */
export const NO_STATIC_MEMBER_NAME: unique symbol = Symbol('member expression has no static property name',);

/**
 Returns the static property name of a member expression.

 @param member - member expression whose property name is read

 @returns identifier name when the access is non-computed and names an `Identifier`, or {@link NO_STATIC_MEMBER_NAME}

 @example
 ```ts
 staticMemberName({ member: node.callee }); // 'push' for values.push
 ```
 */
export function staticMemberName({
  member,
}: {
  /**
   Member expression to inspect.
   */
  readonly member: {
    /**
     Whether the access uses computed bracket syntax.
     */
    readonly computed: boolean;
    /**
     Property node whose identifier name is read.
     */
    readonly property: {
      /**
       AST node kind; only `Identifier` names a member statically.
       */
      readonly type: string;
      /**
       Identifier name when the property node is an `Identifier`.
       */
      readonly name?: unknown;
      /**
       Literal value when the property node is a `Literal`; not read here.
       */
      readonly value?: unknown;
    };
  };
},): string | typeof NO_STATIC_MEMBER_NAME {
  if (member.computed)
    return NO_STATIC_MEMBER_NAME;
  /**
   Property node of the non-computed member expression.
   */
  const { property, } = member;
  if (property.type !== 'Identifier')
    return NO_STATIC_MEMBER_NAME;
  if ((typeof property.name) !== 'string')
    return NO_STATIC_MEMBER_NAME;
  return property.name;
}
