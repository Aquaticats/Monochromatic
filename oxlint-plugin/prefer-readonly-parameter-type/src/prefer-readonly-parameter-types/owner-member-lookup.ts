/**
 Lookup indexes from owner name to member name for verified authority tables.
 
 Channel and result-provenance authorities keep separate tables on purpose, but
 both expose the same nested owner-member lookup. Building that index is one
 operation and is kept here rather than copied into each authority.
 
 @module
 */

//region Owner-member index
// The generic conversion from nested owner/member records to nested maps.

/**
 Indexes nested owner-member records as nested readonly maps.
 
 @param membersByOwner - Table keyed by declaring owner then member name.
 
 @returns lookup keyed by owner then member, preserving table order.
 
 @example
 ```ts
 indexOwnerMembers({ membersByOwner: { Array: { at: memberChannel } } });
 ```
 */
export function indexOwnerMembers<Member,>({
  membersByOwner,
}: {
  readonly membersByOwner: Readonly<Record<string, Readonly<Record<string, Member>>>>;
},): ReadonlyMap<string, ReadonlyMap<string, Member>> {
  return new Map(Object.entries(membersByOwner,)
    .map(function ownerMembers(
      [ownerName, members,],
    ): readonly [
      string,
      ReadonlyMap<string, Member>,
    ] {
      return [
        ownerName,
        new Map(Object.entries(members,),),
      ];
    },),);
}

//endregion Owner-member index
