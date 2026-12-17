import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { nullRecord, } from '../dist/final/neutral/index.mjs';

await describe({
  name: nullRecord.name,
  children: [
    //region Prototype and shape

    it({
      name: 'returns an empty record with no prototype',
      fn: async () => {
        const record = nullRecord();

        expect(Object.getPrototypeOf(record,),).toBeNull();
        expect(Object.keys(record,),).toEqual([],);
      },
    },),

    it({
      name: 'answers nothing for an inherited-looking key it was not given',
      fn: async () => {
        const record = nullRecord<string, string>();

        expect(Object.hasOwn(record, 'constructor',),).toBe(false,);
        expect(Reflect.get(
          record,
          'constructor',
        ),).toBeUndefined();
        expect(Reflect.get(
          record,
          'toString',
        ),).toBeUndefined();
      },
    },),

    it({
      name: 'has no prototype methods, so Object.hasOwn is the membership check',
      fn: async () => {
        const record = nullRecord<string, string>();
        record.kept = 'value';

        expect(Reflect.get(
          record,
          'hasOwnProperty',
        ),).toBeUndefined();
        expect(Object.hasOwn(record, 'kept',),).toBe(true,);
      },
    },),

    //endregion

    //region Untrusted keys

    it({
      name: 'keeps __proto__ as an own property without changing Object.prototype',
      fn: async () => {
        const record = nullRecord();
        const payload = { polluted: true, };

        Reflect.set(
          record,
          '__proto__',
          payload,
        );

        expect(Object.hasOwn(record, '__proto__',),).toBe(true,);
        expect(Reflect.get(
          record,
          '__proto__',
        ),).toBe(payload,);
        expect(Object.getPrototypeOf(record,),).toBeNull();
        expect(Reflect.get(
          {},
          'polluted',
        ),).toBeUndefined();
      },
    },),

    it({
      name: 'keeps constructor and toString as ordinary own properties',
      fn: async () => {
        const record = nullRecord<string, string>();
        Reflect.set(
          record,
          'constructor',
          'constructor value',
        );
        Reflect.set(
          record,
          'toString',
          'toString value',
        );

        expect(Object.keys(record,),).toEqual([
          'constructor',
          'toString',
        ],);
        expect(Reflect.get(
          record,
          'constructor',
        ),).toBe('constructor value',);
        expect(Reflect.get(
          record,
          'toString',
        ),).toBe('toString value',);
        expect(Object.getPrototypeOf(record,),).toBeNull();
      },
    },),

    //endregion
  ],
},);
