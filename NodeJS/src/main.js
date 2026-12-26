// Entry point: wires the components, starts Kafka, the agent loop and the REST API.
import kafkaLibrary from '@confluentinc/kafka-javascript';
import * as aggregator from './aggregator.js';
import { createAgenticLoop, createRerouteDecider, createRiskAssessor, createRouteRanker } from './agents.js';
import { createApi } from './api.js';
import { loadSettings } from './config.js';
import { handleShipment } from './listener.js';
import { createRepository } from './repository.js';
import { createWeatherMonitor } from './weather.js';

const settings = loadSettings();
const repository = createRepository();
const kafka = new kafkaLibrary.KafkaJS.Kafka({ kafkaJS: { brokers: settings.kafkaBootstrapServers.split(',') } });

const producer = kafka.producer();
await producer.connect();

const consumer = kafka.consumer({
  kafkaJS: { groupId: settings.kafkaGroupId, fromBeginning: settings.kafkaAutoOffsetReset === 'earliest' },
});
await consumer.connect();
await consumer.subscribe({ topic: settings.kafkaInboundTopic });
await consumer.run({
  eachMessage: async ({ message }) => {
    try {
      handleShipment(repository, message.value.toString());
    } catch (error) {
      console.error(`Dropping unprocessable message: ${error.message}`);
    }
  },
});

const assessor = createRiskAssessor(createWeatherMonitor(settings.weatherApiUrl));
const loop = createAgenticLoop(
  repository,
  assessor,
  createRouteRanker(assessor, aggregator),
  createRerouteDecider(repository, producer, settings),
  settings,
);
loop.start();

const server = createApi(repository).listen(settings.serverPort, () =>
  console.log(`cargo-router listening on port ${settings.serverPort}`));

async function shutdown() {
  loop.stop();
  server.close();
  await consumer.disconnect();
  await producer.disconnect();
  process.exit(0);
}
process.once('SIGINT', shutdown);
process.once('SIGTERM', shutdown);
