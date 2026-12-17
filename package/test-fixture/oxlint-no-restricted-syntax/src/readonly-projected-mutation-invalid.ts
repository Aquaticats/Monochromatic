/**
 State object carrying both mutable data and a callable member, so a readonly
 projection over it retains callable capability while its data half stays
 reachable from a writer.
 */
type ProjectedMutableState = {
  value: string;
  run: () => void;
};

/**
 Writes the state's data half through a mutable parameter.

 @param state - State whose value changes.

 @example
 ```ts
 writeProjectedState({ value: 'before', run() {} });
 ```
 */
function writeProjectedState(state: ProjectedMutableState,): void {
  state.value = 'changed';
}

/**
 Mutates a readonly projection that retains a callable member.

 @param projectedState - Readonly projection over state with a callable member.

 @mutates projectedState - Writer replaces value.

 @example
 ```ts
 mutateProjectedReadonly({ value: 'before', run() {} });
 ```
 */
export function mutateProjectedReadonly(
  projectedState: Readonly<ProjectedMutableState>,
): void {
  writeProjectedState(projectedState,);
}
