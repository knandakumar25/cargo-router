package main

import (
	"database/sql"
	"errors"
	"time"

	_ "modernc.org/sqlite"
)

// Fixed width, so that text order is time order.
const timestampLayout = "2006-01-02T15:04:05.000000Z"

func now() string { return time.Now().UTC().Format(timestampLayout) }

type ShipmentRecord struct {
	ShipmentID       string `json:"shipmentId"`
	OriginWarehouse  string `json:"originWarehouse"`
	DestinationStore string `json:"destinationStore"`
	DriverID         string `json:"driverId"`
	Products         string `json:"products"`
	TotalQuantity    int    `json:"totalQuantity"`
	CurrentRoute     string `json:"currentRoute"`
	Status           string `json:"status"` // ACTIVE, REROUTED or DELIVERED
	CreatedAt        string `json:"createdAt"`
	LastUpdatedAt    string `json:"lastUpdatedAt"`
}

type RouteDecision struct {
	ID            int64   `json:"id"`
	ShipmentID    string  `json:"shipmentId"`
	DriverID      string  `json:"driverId"`
	PreviousRoute string  `json:"previousRoute"`
	NewRoute      string  `json:"newRoute"`
	PreviousRisk  float64 `json:"previousRisk"`
	NewRisk       float64 `json:"newRisk"`
	Trigger       string  `json:"trigger"`
	DecidedAt     string  `json:"decidedAt"`
}

const schema = `
CREATE TABLE shipment_record (
  shipmentId TEXT PRIMARY KEY, originWarehouse TEXT NOT NULL, destinationStore TEXT NOT NULL,
  driverId TEXT NOT NULL, products TEXT, totalQuantity INTEGER, currentRoute TEXT,
  status TEXT NOT NULL, createdAt TEXT NOT NULL, lastUpdatedAt TEXT);
CREATE TABLE route_decision (
  id INTEGER PRIMARY KEY AUTOINCREMENT, shipmentId TEXT NOT NULL, driverId TEXT NOT NULL,
  previousRoute TEXT, newRoute TEXT, previousRisk REAL, newRisk REAL,
  "trigger" TEXT NOT NULL, decidedAt TEXT NOT NULL);`

const shipmentColumns = `SELECT shipmentId, originWarehouse, destinationStore, driverId, products,
  totalQuantity, currentRoute, status, createdAt, lastUpdatedAt FROM shipment_record `

type repository struct{ db *sql.DB }

func newRepository() (*repository, error) {
	db, err := sql.Open("sqlite", ":memory:")
	if err != nil {
		return nil, err
	}
	db.SetMaxOpenConns(1) // one connection keeps the in-memory database and serialises access
	_, err = db.Exec(schema)
	return &repository{db}, err
}

func (r *repository) shipments(where string, argument any) ([]ShipmentRecord, error) {
	rows, err := r.db.Query(shipmentColumns+where, argument)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	result := []ShipmentRecord{}
	for rows.Next() {
		var s ShipmentRecord
		if err := rows.Scan(&s.ShipmentID, &s.OriginWarehouse, &s.DestinationStore, &s.DriverID, &s.Products,
			&s.TotalQuantity, &s.CurrentRoute, &s.Status, &s.CreatedAt, &s.LastUpdatedAt); err != nil {
			return nil, err
		}
		result = append(result, s)
	}
	return result, rows.Err()
}

var errNotFound = errors.New("shipment not found")

func (r *repository) findShipment(id string) (ShipmentRecord, error) {
	found, err := r.shipments("WHERE shipmentId = ?", id)
	if err == nil && len(found) == 0 {
		err = errNotFound
	}
	if err != nil {
		return ShipmentRecord{}, err
	}
	return found[0], nil
}

// monitoredShipments returns ACTIVE shipments followed by REROUTED ones.
func (r *repository) monitoredShipments() ([]ShipmentRecord, error) {
	active, err := r.shipments("WHERE status = ?", "ACTIVE")
	if err != nil {
		return nil, err
	}
	rerouted, err := r.shipments("WHERE status = ?", "REROUTED")
	return append(active, rerouted...), err
}

// addShipment takes driverID separately because a missing one must violate NOT NULL.
func (r *repository) addShipment(s ShipmentRecord, driverID *string) error {
	created := now()
	_, err := r.db.Exec(`INSERT INTO shipment_record VALUES (?, ?, ?, ?, ?, ?, ?, 'ACTIVE', ?, ?)`,
		s.ShipmentID, s.OriginWarehouse, s.DestinationStore, driverID, s.Products, s.TotalQuantity,
		s.CurrentRoute, created, created)
	return err
}

func (r *repository) reroute(s ShipmentRecord, d RouteDecision) error {
	transaction, err := r.db.Begin()
	if err != nil {
		return err
	}
	defer func() { _ = transaction.Rollback() }()
	if _, err := transaction.Exec(`UPDATE shipment_record SET currentRoute = ?, status = ?, lastUpdatedAt = ? WHERE shipmentId = ?`,
		s.CurrentRoute, s.Status, now(), s.ShipmentID); err != nil {
		return err
	}
	if _, err := transaction.Exec(`INSERT INTO route_decision
		(shipmentId, driverId, previousRoute, newRoute, previousRisk, newRisk, "trigger", decidedAt)
		VALUES (?, ?, ?, ?, ?, ?, ?, ?)`,
		d.ShipmentID, d.DriverID, d.PreviousRoute, d.NewRoute, d.PreviousRisk, d.NewRisk, d.Trigger, now()); err != nil {
		return err
	}
	return transaction.Commit()
}

// decisions returns the newest first.
func (r *repository) decisions(shipmentID string) ([]RouteDecision, error) {
	rows, err := r.db.Query(`SELECT id, shipmentId, driverId, previousRoute, newRoute, previousRisk, newRisk,
		"trigger", decidedAt FROM route_decision WHERE shipmentId = ? ORDER BY decidedAt DESC`, shipmentID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	result := []RouteDecision{}
	for rows.Next() {
		var d RouteDecision
		if err := rows.Scan(&d.ID, &d.ShipmentID, &d.DriverID, &d.PreviousRoute, &d.NewRoute,
			&d.PreviousRisk, &d.NewRisk, &d.Trigger, &d.DecidedAt); err != nil {
			return nil, err
		}
		result = append(result, d)
	}
	return result, rows.Err()
}
