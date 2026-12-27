import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createRouteRanker } from '../src/router.js';

const ranker = (alternatives, risk) => createRouteRanker(
  { score: async (w) => ({ riskScore: risk(w), trigger: 'TEST' }) },
  { buildAlternatives: () => alternatives },
);
const composite = (risk, count, baseline) =>
  risk * 0.7 + (Math.max(0, Math.min((count - baseline) * 1.5, 24)) / 24) * 0.3;
const close = (actual, expected) => assert.ok(Math.abs(actual - expected) < 1e-9, `${actual} != ${expected}`);

for (const route of ['', 'Chicago', ' ']) {
  test(`empty or single waypoint "${route}" returns null`, async () => {
    assert.equal(await ranker([], () => 0).rank('SHP-EMPTY', route, 1), null);
  });
}

for (const lengths of [[2], [2, 4], [2, 3, 4, 5], [2, 3, 4, 5, 6, 7, 8, 9]]) {
  test(`${lengths.length} candidate(s) with identical risk: minimum score wins`, async () => {
    const candidates = lengths.map((n) => [...'ABCDEFGHI'.slice(0, n)]);
    const best = await ranker(candidates, () => 0.5).rank('SHP-HEAP', 'X,Y,Z', 3);
    close(best.compositeScore, Math.min(...lengths.map((n) => composite(0.5, n, 3))));
    close(best.weatherRisk, 0.5);
  });
}

test('varying risk returns the lowest composite score', async () => {
  const risks = { ABC: 0.9, ADE: 0.1, AFGH: 0.5 };
  const best = await ranker(Object.keys(risks).map((k) => [...k]), (w) => risks[w.join('')]).rank('SHP-RISK', 'X,Y,Z', 3);
  close(best.weatherRisk, 0.1);
});

test('a single alternative is always returned', async () => {
  const only = [...'ABC'];
  const best = await ranker([only], () => 0.75).rank('SHP-SOLO', 'X,Y,Z', 3);
  assert.deepEqual(best.waypoints, only);
});
