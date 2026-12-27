//! In-memory SQLite storage. One connection, guarded by a mutex.
use std::sync::{Mutex, MutexGuard};

use chrono::{SecondsFormat, Utc};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::Serialize;

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Micros, true)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipmentRecord {
    pub shipment_id: String,
    pub origin_warehouse: String,
    pub destination_store: String,
    pub driver_id: String,
    pub products: String,
    pub total_quantity: i64,
    pub current_route: String,
    /// ACTIVE, REROUTED or DELIVERED.
    pub status: String,
    pub created_at: String,
    pub last_updated_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RouteDecision {
    pub id: i64,
    pub shipment_id: String,
    pub driver_id: String,
    pub previous_route: String,
    pub new_route: String,
    pub previous_risk: f64,
    pub new_risk: f64,
    pub trigger: String,
    pub decided_at: String,
}

const SCHEMA: &str = r#"
CREATE TABLE shipment_record (
  shipment_id TEXT PRIMARY KEY, origin_warehouse TEXT NOT NULL, destination_store TEXT NOT NULL,
  driver_id TEXT NOT NULL, products TEXT, total_quantity INTEGER, current_route TEXT,
  status TEXT NOT NULL, created_at TEXT NOT NULL, last_updated_at TEXT);
CREATE TABLE route_decision (
  id INTEGER PRIMARY KEY AUTOINCREMENT, shipment_id TEXT NOT NULL, driver_id TEXT NOT NULL,
  previous_route TEXT, new_route TEXT, previous_risk REAL, new_risk REAL,
  "trigger" TEXT NOT NULL, decided_at TEXT NOT NULL);
"#;

fn shipment(row: &Row) -> rusqlite::Result<ShipmentRecord> {
    Ok(ShipmentRecord {
        shipment_id: row.get(0)?,
        origin_warehouse: row.get(1)?,
        destination_store: row.get(2)?,
        driver_id: row.get(3)?,
        products: row.get(4)?,
        total_quantity: row.get(5)?,
        current_route: row.get(6)?,
        status: row.get(7)?,
        created_at: row.get(8)?,
        last_updated_at: row.get(9)?,
    })
}

pub struct Repository {
    connection: Mutex<Connection>,
}

impl Repository {
    pub fn new() -> rusqlite::Result<Self> {
        let connection = Connection::open_in_memory()?;
        connection.execute_batch(SCHEMA)?;
        Ok(Self {
            connection: Mutex::new(connection),
        })
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().expect("database lock poisoned")
    }

    pub fn find_shipment(&self, id: &str) -> rusqlite::Result<Option<ShipmentRecord>> {
        self.connection()
            .query_row(
                "SELECT * FROM shipment_record WHERE shipment_id = ?",
                [id],
                shipment,
            )
            .optional()
    }

    /// ACTIVE shipments followed by REROUTED ones.
    pub fn monitored_shipments(&self) -> rusqlite::Result<Vec<ShipmentRecord>> {
        let connection = self.connection();
        let mut query = connection.prepare("SELECT * FROM shipment_record WHERE status = ?")?;
        let mut result = Vec::new();
        for status in ["ACTIVE", "REROUTED"] {
            for row in query.query_map([status], shipment)? {
                result.push(row?);
            }
        }
        Ok(result)
    }

    /// `driver_id` is separate because a missing one must violate NOT NULL.
    pub fn add_shipment(
        &self,
        record: &ShipmentRecord,
        driver_id: Option<&str>,
    ) -> rusqlite::Result<()> {
        let created = now();
        self.connection().execute(
            "INSERT INTO shipment_record VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'ACTIVE', ?8, ?8)",
            params![
                record.shipment_id,
                record.origin_warehouse,
                record.destination_store,
                driver_id,
                record.products,
                record.total_quantity,
                record.current_route,
                created
            ],
        )?;
        Ok(())
    }

    /// Marks the shipment REROUTED and stores the audit record in one transaction.
    pub fn reroute(&self, decision: &RouteDecision) -> rusqlite::Result<()> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        transaction.execute(
            "UPDATE shipment_record SET current_route = ?, status = 'REROUTED', last_updated_at = ? WHERE shipment_id = ?",
            params![decision.new_route, now(), decision.shipment_id],
        )?;
        transaction.execute(
            r#"INSERT INTO route_decision
               (shipment_id, driver_id, previous_route, new_route, previous_risk, new_risk, "trigger", decided_at)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?)"#,
            params![
                decision.shipment_id, decision.driver_id, decision.previous_route, decision.new_route,
                decision.previous_risk, decision.new_risk, decision.trigger, now()
            ],
        )?;
        transaction.commit()
    }

    /// Newest first.
    pub fn decisions(&self, shipment_id: &str) -> rusqlite::Result<Vec<RouteDecision>> {
        let connection = self.connection();
        let mut query = connection.prepare(
            "SELECT * FROM route_decision WHERE shipment_id = ? ORDER BY decided_at DESC",
        )?;
        let rows = query.query_map([shipment_id], |row| {
            Ok(RouteDecision {
                id: row.get(0)?,
                shipment_id: row.get(1)?,
                driver_id: row.get(2)?,
                previous_route: row.get(3)?,
                new_route: row.get(4)?,
                previous_risk: row.get(5)?,
                new_risk: row.get(6)?,
                trigger: row.get(7)?,
                decided_at: row.get(8)?,
            })
        })?;
        rows.collect()
    }
}
