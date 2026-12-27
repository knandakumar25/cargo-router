import assert from 'node:assert/strict';
import { test } from 'node:test';
import { createCargoRouter } from '../src/index.js';

const ROUTE = 'Chicago,Indianapolis,Louisville,Nashville';
const weather = (risks) => ({
  assess: async (city) => ({ location: city, windSpeedKph: 0, weatherCode: 95, riskScore: risks[city] ?? 0 }),
});

test('recommends a safer route around a storm', async () => {
  const advice = await createCargoRouter({ weather: weather({ Indianapolis: 0.9 }) }).recommend(ROUTE);
  assert.equal(advice.previousRoute, ROUTE);
  assert.notEqual(advice.newRoute.split(',')[1], 'Indianapolis');
  assert.equal(advice.trigger, 'WEATHER_THUNDERSTORM@INDIANAPOLIS');
  assert.ok(advice.newRisk < advice.previousRisk);
});

test('keeps a route below the threshold', async () => {
  assert.equal(await createCargoRouter({ weather: weather({}) }).recommend(ROUTE), null);
});

test('keeps a route when no alternative is better enough', async () => {
  assert.equal(await createCargoRouter({ weather: weather({ Chicago: 0.9 }) }).recommend(ROUTE), null);
});

test('builds a route', () => {
  assert.equal(createCargoRouter().buildRoute('Chicago', 'Nashville').split(',').at(-1), 'Nashville');
});
