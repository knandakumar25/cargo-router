// In-memory SQLite storage using Node's built-in driver.
import { DatabaseSync } from 'node:sqlite';

const now = () => new Date().toISOString();

export function createRepository() {
  const db = new DatabaseSync(':memory:');
  db.exec(`
    CREATE TABLE shipment_record (
      shipmentId TEXT PRIMARY KEY, originWarehouse TEXT NOT NULL, destinationStore TEXT NOT NULL,
      driverId TEXT NOT NULL, products TEXT, totalQuantity INTEGER, currentRoute TEXT,
      status TEXT NOT NULL, createdAt TEXT NOT NULL, lastUpdatedAt TEXT);
    CREATE TABLE route_decision (
      id INTEGER PRIMARY KEY AUTOINCREMENT, shipmentId TEXT NOT NULL, driverId TEXT NOT NULL,
      previousRoute TEXT, newRoute TEXT, previousRisk REAL, newRisk REAL,
      "trigger" TEXT NOT NULL, decidedAt TEXT NOT NULL);
  `);
  const byId = db.prepare('SELECT * FROM shipment_record WHERE shipmentId = ?');
  const byStatus = db.prepare('SELECT * FROM shipment_record WHERE status = ?');
  const insert = db.prepare(`INSERT INTO shipment_record VALUES (
    :shipmentId, :originWarehouse, :destinationStore, :driverId, :products, :totalQuantity,
    :currentRoute, 'ACTIVE', :createdAt, :createdAt)`);
  const update = db.prepare('UPDATE shipment_record SET currentRoute = ?, status = ?, lastUpdatedAt = ? WHERE shipmentId = ?');
  const insertDecision = db.prepare(`INSERT INTO route_decision
    (shipmentId, driverId, previousRoute, newRoute, previousRisk, newRisk, "trigger", decidedAt)
    VALUES (:shipmentId, :driverId, :previousRoute, :newRoute, :previousRisk, :newRisk, :trigger, :decidedAt)`);
  const decisionsById = db.prepare('SELECT * FROM route_decision WHERE shipmentId = ? ORDER BY decidedAt DESC');
  const row = (value) => (value ? { ...value } : null);

  return {
    findShipment: (id) => row(byId.get(id)),
    // ACTIVE shipments followed by REROUTED ones.
    monitoredShipments: () => [...byStatus.all('ACTIVE'), ...byStatus.all('REROUTED')].map(row),
    addShipment: (record) => insert.run({ ...record, createdAt: now() }),
    reroute(shipment, decision) {
      update.run(shipment.currentRoute, shipment.status, now(), shipment.shipmentId);
      insertDecision.run({ ...decision, decidedAt: now() });
    },
    decisions: (id) => decisionsById.all(id).map(row), // newest first
  };
}
