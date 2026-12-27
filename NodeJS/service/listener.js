// Validates inbound cargo events, builds the initial route and stores the shipment.
import { buildInitialRoute } from '../src/aggregator.js';

// Accept strings and numbers, as Jackson does for String fields.
function text(value) {
  if (value == null) return null;
  if (typeof value === 'string' || typeof value === 'number') return String(value);
  throw new TypeError(`expected a string, got ${typeof value}`);
}

export function handleShipment(repository, payload) {
  const event = JSON.parse(payload);
  const shipmentId = text(event.shipmentId);
  if (!shipmentId?.trim()) {
    console.warn('Dropping shipment with null/empty ID');
    return;
  }
  const originWarehouse = text(event.originWarehouse);
  const destinationStore = text(event.destinationStore);
  if (originWarehouse === null || destinationStore === null) {
    console.warn(`Dropping shipment ${shipmentId} - missing origin or destination`);
    return;
  }
  if (repository.findShipment(shipmentId)) return; // duplicate event

  const currentRoute = buildInitialRoute(originWarehouse, destinationStore);
  repository.addShipment({
    shipmentId,
    originWarehouse,
    destinationStore,
    driverId: text(event.driverId), // NOT NULL in the table
    products: (event.products ?? []).join(','),
    totalQuantity: Math.trunc(Number(event.totalQuantity ?? 0)),
    currentRoute,
  });
  console.log(`Persisted shipment ${shipmentId} with route: ${currentRoute}`);
}
