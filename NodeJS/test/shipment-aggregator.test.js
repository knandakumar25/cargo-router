import assert from 'node:assert/strict';
import { test } from 'node:test';
import { buildAlternatives, buildInitialRoute, resolveCity } from '../src/aggregator.js';

const CHICAGO = 'd5566b15-b071-4acf-8e8e-c98433083b2d';
const NASHVILLE = '50d33715-4c77-4dd9-8b9d-ff1ca372a2a2';
const DALLAS = 'c42f0de8-b4f0-4167-abd1-ae79e5e18eea';
const HOUSTON = '172eb8f3-1033-4fb6-b66b-d0df09df3161';
const ROUTE = 'Chicago,Indianapolis,Louisville,Nashville';

for (const route of ['', 'Chicago', ' ']) {
  test(`no alternatives for "${route}"`, () => assert.deepEqual(buildAlternatives(route), []));
}

test('a valid route has alternatives', () => assert.ok(buildAlternatives('Chicago,Nashville').length > 0));

test('alternatives do not repeat the current first hop', () => {
  const alternatives = buildAlternatives(ROUTE);
  assert.ok(alternatives.length > 0);
  for (const alt of alternatives) assert.notEqual(alt[1], 'Indianapolis');
});

test('alternatives share origin and destination', () => {
  for (const alt of buildAlternatives(ROUTE)) assert.deepEqual([alt[0], alt.at(-1)], ['Chicago', 'Nashville']);
});

for (const id of [null, '']) {
  test(`resolveCity defaults for ${JSON.stringify(id)}`, () => assert.equal(resolveCity(id), 'Chicago'));
}

for (const id of ['a', 'ab', 'abc', 'abcd', 'abcde']) {
  test(`resolveCity defaults for short id "${id}"`, () => assert.equal(resolveCity(id), 'Chicago'));
}

for (const [id, city] of [
  [CHICAGO, 'Chicago'],
  [DALLAS, 'Dallas'],
  ['b145f396-de9b-42f1-9cc9-f5b52c3a941c', 'Atlanta'],
  ['f4372224-759f-43b3-bc83-ca6106bba1af', 'Los Angeles'],
  [NASHVILLE, 'Nashville'],
  [HOUSTON, 'Houston'],
  ['65e4544d-42ae-4751-9580-bdcb90e5fcda', 'Denver'],
  ['745bee4e-710c-4538-8df1-5c146e1092a6', 'Philadelphia'],
]) {
  test(`resolveCity maps the catalog id for ${city}`, () => assert.equal(resolveCity(id), city));
}

for (const [origin, destination] of [[null, NASHVILLE], [CHICAGO, null], [null, null]]) {
  test(`initial route tolerates null fields (${origin}, ${destination})`, () => {
    assert.ok(buildInitialRoute(origin, destination));
  });
}

for (const [origin, destination, first, last] of [
  [CHICAGO, NASHVILLE, 'Chicago', 'Nashville'],
  [DALLAS, HOUSTON, 'Dallas', 'Houston'],
]) {
  test(`initial route runs from ${first} to ${last}`, () => {
    const hops = buildInitialRoute(origin, destination).split(',');
    assert.deepEqual([hops[0], hops.at(-1)], [first, last]);
  });
}

test('initial route has at least two hops', () => {
  assert.ok(buildInitialRoute(CHICAGO, NASHVILLE).split(',').length >= 2);
});
