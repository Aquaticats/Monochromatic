// Adaptive within-track sampling experiments: can spending part of the budget zooming
// around loud heard windows beat the evenly-placed probe? Anatomy says the worst tracks
// are isolated needles, so zoom should help the mid-tail, not the extreme tail.
import {
  db,
  gainErrors,
  loadTracks,
  quantile
} from './corpus.ts';
import {
  budgetBinCount,
  evenIndices,
  zoomProbe
} from './probe.ts';

const SHORT_MAX = 90;
const CEILING_DB = -1;
const TOO_LOUD = 0.5;
const BUDGET = 229_215.18996182326;

const tracks = await loadTracks(new URL(
  '../out/tracks-fine.jsonl',
  import.meta.url
).pathname);
const shortSecs = tracks.filter((t) => t.dur <= SHORT_MAX)
  .reduce(
  (
    s,
    t
  ) => s + t.dur,
  0
  );
const longTracks = tracks.filter((t) => t.dur > SHORT_MAX);
const longSecs = longTracks.reduce(
  (
    s,
    t
  ) => s + t.dur,
  0
);
// The most coverage the budget affords when every long track gets the same fraction.
const maxCoverage = (BUDGET - shortSecs) / longSecs;
console.log(`short=${shortSecs.toFixed(0)}s long=${longSecs.toFixed(0)}s maxCoverage=${maxCoverage.toFixed(4)}`);

/** Even probe with contiguous windows of `windowBins` (shipped 0.3s = 3 bins). */
function evenWindowsMax(
  t,
  coverage,
  windowBins
) {
  const {bins} = t;
  const n = bins.length;
  const count = Math.max(
    1,
    Math.round((coverage * n) / windowBins)
  );
  const span = Math.max(
    0,
    n - windowBins
  );
  let peak = 0;
  for (let index = 0; index < count; index += 1) {
    const start = count <= 1 ? Math.floor(span / 2) : Math.round((index / (count - 1)) * span);
    for (let j = start; j < Math.min(
      start + windowBins,
      n
    ); j += 1) peak = Math.max(
      peak,
      bins[j]
    );
  }
  return peak;
}

/**
 Frontier zoom: pass-1 even single bins at c1, then repeatedly decode the undecoded
 neighbors of the loudest decoded bin until the per-track bin budget is exhausted.
 */
function zoomMax(
  t,
  c1,
  cTotal
) {
  const {bins} = t;
  const n = bins.length;
  const budgetBins = budgetBinCount({
    binCount: n,
    coverage: cTotal,
    rounding: 'round'
  });
  const {
    peak,
    used
  } = zoomProbe({
    bins,
    pass1: evenIndices({
      binCount: n,
      coverage: c1,
      unique: true
    }),
    budgetBins
  });
  return {
    peak,
    usedSecs: used * t.binSecs
  };
}

/** Evaluate a policy (fn: track -> {peak, usedSecs}) over the corpus and print measures. */
function evaluate(
  label,
  probe
) {
  let decoded = shortSecs;
  const urs = [];
  const perTrack = [];
  for (const t of longTracks) {
    const {
      peak,
      usedSecs
    } = probe(t);
    decoded += usedSecs;
    const fullDb = db(t.full);
    const probeDb = db(peak);
    perTrack.push({
      fullDb,
      probeDb
    });
    if (fullDb > CEILING_DB) urs.push(fullDb - probeDb);
  }
  const inBudget = decoded <= (BUDGET
    + 1) ? 'IN' : 'OVER';
  const line = [
    0.5,
    0.9,
    0.99,
    1
  ].map((f) => `p${f * 100}=${quantile(
    urs,
    f
  )
    .toFixed(2)}`)
    .join(' ');
  console.log(`\n${label}: decoded=${decoded.toFixed(0)}s ${inBudget} | ur ${line}`);
  for (const margin of [
    0.3,
    0.4,
    0.5,
    0.8,
    1,
    1.2
  ]) {
    const clamped = urs.filter((u) => (u - margin) > TOO_LOUD)
      .length;
    let quietSum = 0;
    let quietWorst = 0;
    for (const {
      fullDb,
      probeDb
    } of perTrack) {
      const { quietDb } = gainErrors({
        fullDb,
        probeDb,
        marginDb: margin,
        ceilingDb: CEILING_DB
      });
      quietSum += quietDb;
      quietWorst = Math.max(
        quietWorst,
        quietDb
      );
    }
    console.log(
      `  margin=${margin.toFixed(1)}: clamped=${clamped} avgQuiet(all ${tracks.length})=${(quietSum / tracks.length).toFixed(3)} worstQuiet=${quietWorst.toFixed(2)}`,
    );
  }
}

// Baseline shape at shipped coverage, then at the full budget; window granularity effect;
// then zoom with several pass-1/total splits at the full budget.
evaluate(
  'even w=0.3s c=0.20 (shipped)',
  (t) => ({
    peak: evenWindowsMax(
      t,
      0.2,
      3
    ),
    usedSecs: 0.2 * t.dur,
  })
);
evaluate(
  `even w=0.3s c=${maxCoverage.toFixed(3)} (budget-max)`,
  (t) => ({
    peak: evenWindowsMax(
      t,
      maxCoverage,
      3
    ),
    usedSecs: maxCoverage * t.dur,
  })
);
evaluate(
  `even w=0.1s c=${maxCoverage.toFixed(3)} (budget-max, single-bin)`,
  (t) => ({
    peak: evenWindowsMax(
      t,
      maxCoverage,
      1
    ),
    usedSecs: maxCoverage * t.dur,
  })
);
for (const c1 of [
  0.05,
  0.1,
  0.15,
  0.2
]) {
  evaluate(
    `zoom c1=${c1} total=${maxCoverage.toFixed(3)}`,
    (t) => zoomMax(
      t,
      c1,
      maxCoverage
    )
  );
}
