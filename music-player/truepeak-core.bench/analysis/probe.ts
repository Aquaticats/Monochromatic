// Shared probe pieces for the offline analysis scripts: the binary max-heap keyed by
// bin loudness, the even pass-1 placement, the budget-bin count and the frontier-zoom
// loop. Each script keeps its own policy, corpus joins and reporting.

/** Binary max-heap of bin indices ordered by the loudness of `bins[index]`. */
export function makeMaxHeap(bins: ArrayLike<number>) {
  const heap: number[] = [];
  function less(
    a: number,
    b: number
  ): boolean { return bins[a] < bins[b]; }
  function push(i: number): void {
    heap.push(i);
    let c = heap.length - 1;
    while (c > 0) {
      const p = (c - 1) >> 1;
      if (less(
        heap[p],
        heap[c]
      )) {
        [heap[p], heap[c]] = [
          heap[c],
          heap[p]
        ];
        c = p;
      } else break;
    }
  }
  function pop(): number {
    const top = heap[0];
    const last = heap.pop() ?? 0;
    if (heap.length > 0) {
      heap[0] = last;
      let p = 0;
      for (;;) {
        const l = (2 * p) + 1;
        const r = l + 1;
        let biggest = p;
        if ((l < heap.length) && less(
          heap[biggest],
          heap[l]
        )) biggest = l;
        if ((r < heap.length) && less(
          heap[biggest],
          heap[r]
        )) biggest = r;
        if (biggest === p) break;
        [heap[p], heap[biggest]] = [
          heap[biggest],
          heap[p]
        ];
        p = biggest;
      }
    }
    return top;
  }
  return {
    push,
    pop,
    size: (): number => heap.length
  };
}

/**
 Evenly spaced pass-1 bin indices at `coverage` of `binCount` bins.
 `unique` keeps the Set the original copies used; `false` keeps the array shape of the
 others, so a duplicate index (possible when coverage exceeds one) stays a duplicate.
 */
export function evenIndices({
  binCount,
  coverage,
  unique = true
}: {
  binCount: number;
  coverage: number;
  unique?: boolean;
}) {
  const count = Math.max(
    1,
    Math.round(coverage * binCount)
  );
  const span = binCount - 1;
  const indices: Set<number> | number[] = unique ? new Set<number>() : [];
  for (let index = 0; index < count; index += 1) {
    const i = count <= 1 ? Math.floor(span / 2) : Math.round((index / (count - 1)) * span);
    if (indices instanceof Set) indices.add(i);
    else indices.push(i);
  }
  return indices;
}

/**
 Per-track bin budget at `coverage` of `binCount` bins.
 `rounding` keeps the copies' results: adaptive.ts rounded the budget, the others
 floored it.
 */
export function budgetBinCount({
  binCount,
  coverage,
  rounding = 'floor'
}: {
  binCount: number;
  coverage: number;
  rounding?: 'floor' | 'round';
}): number {
  const raw = rounding === 'round' ? Math.round(coverage * binCount) : Math.floor(coverage * binCount);
  return Math.max(
    1,
    raw
  );
}

/** Frontier-zoom probe of `bins` under a pass-1 iterable and a bin budget. */
export function zoomProbe({
  bins,
  pass1,
  budgetBins,
  bonesSlots = [],
  bonesPad = 1,
  radius = 1
}: {
  bins: ArrayLike<number>;
  pass1: Iterable<number>;
  budgetBins: number;
  bonesSlots?: Iterable<number>;
  bonesPad?: number;
  radius?: number;
}) {
  const n = bins.length;
  const decoded = new Uint8Array(n);
  const heap = makeMaxHeap(bins);
  let used = 0;
  let peak = 0;
  function decode(i: number): void {
    decoded[i] = 1;
    used += 1;
    if (bins[i] > peak) peak = bins[i];
    heap.push(i);
  }
  for (const slot of bonesSlots) {
    for (let j = Math.max(
      0,
      slot - bonesPad
    ); j <= Math.min(
      n - 1,
      slot + bonesPad
    ); j += 1) {
      if ((!decoded[j]) && (used < budgetBins)) decode(j);
    }
  }
  for (const i of pass1) {
    if (used >= budgetBins) break;
    if (!decoded[i]) decode(i);
  }
  while ((used < budgetBins) && (heap.size() > 0)) {
    const i = heap.pop();
    for (let d = 1; d <= radius; d += 1) {
      if (((i - d) >= 0) && (!decoded[i - d])
        && (used < budgetBins)) decode(i - d);
      if (((i + d) < n) && (!decoded[i + d])
        && (used < budgetBins)) decode(i + d);
    }
  }
  return {
    peak,
    used,
    decoded
  };
}
