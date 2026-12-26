import {
  describe,
  expect,
  it
} from '../../../test-harness/core/src/index.ts';

import {
  budgetBinCount,
  evenIndices,
  makeMaxHeap,
  zoomProbe
} from './probe.ts';

await describe({
  name: '',
  children: [
    describe({
      name: makeMaxHeap.name,
      children: [
        it({
          name: 'pops bin indices from loudest to quietest',
          fn: async () => {
            const bins = [0.1, 0.5, 0.3, 0.5];
            const heap = makeMaxHeap(bins);
            for (let i = 0; i < bins.length; i += 1) heap.push(i);
            expect(heap.size()).toBe(4);
            const order = [];
            while (heap.size() > 0) order.push(heap.pop());
            expect(order.map((i) => bins[i])).toStrictEqual([0.5, 0.5, 0.3, 0.1]);
            expect(heap.size()).toBe(0);
          }
        })
      ]
    }),
    describe({
      name: evenIndices.name,
      children: [
        it({
          name: 'places the even pass as a unique Set by default',
          fn: async () => {
            const indices = evenIndices({
              binCount: 10,
              coverage: 0.3
            });
            expect(indices).toBeInstanceOf(Set);
            expect([...indices]).toStrictEqual([0, 5, 9]);
          }
        }),
        it({
          name: 'keeps array duplicates when unique is false',
          fn: async () => {
            const indices = evenIndices({
              binCount: 3,
              coverage: 2,
              unique: false
            });
            expect(indices).toStrictEqual([0, 0, 1, 1, 2, 2]);
          }
        })
      ]
    }),
    describe({
      name: budgetBinCount.name,
      children: [
        it({
          name: 'floors the budget by default and rounds on request',
          fn: async () => {
            expect(budgetBinCount({
              binCount: 400,
              coverage: 0.2499
            })).toBe(99);
            expect(budgetBinCount({
              binCount: 400,
              coverage: 0.2499,
              rounding: 'round'
            })).toBe(100);
            expect(budgetBinCount({
              binCount: 10,
              coverage: 0
            })).toBe(1);
          }
        })
      ]
    }),
    describe({
      name: zoomProbe.name,
      children: [
        it({
          name: 'decodes bones, the even pass, then the loudest neighbours',
          fn: async () => {
            const bins = [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1];
            const result = zoomProbe({
              bins,
              pass1: [0, 9],
              budgetBins: 4,
              bonesSlots: [5],
              bonesPad: 0,
              radius: 1
            });
            expect(result.used).toBe(4);
            expect(result.peak).toBe(1);
            expect([...result.decoded]).toStrictEqual([1, 0, 0, 0, 0, 1, 0, 0, 1, 1]);
          }
        })
      ]
    })
  ]
});
