/**
 Claiming the name of an AWS machine for one create, refusing one another
 machine or another create holds.

 @module
 */

import { AwsCreateFailureError, } from './refusal-kinds.ts';
import {
  claimAwsRecord,
  makerRuns,
  NO_AWS_RECORD,
  readAwsRecord,
  writeAwsRecord,
  type AwsMachineRecord,
} from './kept-on-this-computer.ts';
import { awsMachinesIn, } from './machines-found.ts';

//region Name

/**
 Takes the name for this create, refusing one a machine or another create holds.

 @param endsAt - when the machine would end

 @param name - machine name

 @returns the record written

 @throws {@link AwsCreateFailureError} when the name is held

 @example
 ```ts
 const record = await claimName({ endsAt, name: 'dev' });
 ```
 */
export async function claimName({
  commandUser,
  endsAt,
  name,
}: {
  readonly commandUser?: string;
  readonly endsAt: string;
  readonly name: string;
},): Promise<AwsMachineRecord> {
  /**
   The record of this create.
   */
  const record: AwsMachineRecord = {
    ...(commandUser === undefined ? {} : { commandUser, }),
    endsAt,
    makerProcess: process.pid,
    name,
    region: '',
  };
  if (await claimAwsRecord(record,))
    return record;
  /**
   The record that stands.
   */
  const held = await readAwsRecord(name,);
  if (held !== NO_AWS_RECORD) {
    if (makerRuns(held,)) {
      throw new AwsCreateFailureError({
        kind: 'name-taken',
        message: `another mvm, process ${String(held.makerProcess,)}, is making a machine named ${name}: wait for that create to finish, then run mvm --backend aws destroy ${name} to end it, or wait and create the machine later`,
      },);
    }
    if ((held.region !== '') && ((await awsMachinesIn({
      name,
      region: held.region,
    },)).length > 0)) {
      throw new AwsCreateFailureError({
        kind: 'name-taken',
        message: `a machine named ${name} already stands in ${held.region}: end it with mvm --backend aws destroy ${name}`,
      },);
    }
  }
  await writeAwsRecord(record,);
  return record;
}

//endregion Name
