package main

import (
	"encoding/json"
	"errors"
	"log"
	"net/http"
)

// newAPI serves shipment state and decision history.
func newAPI(repository *repository) http.Handler {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /shipment/active", func(w http.ResponseWriter, _ *http.Request) {
		shipments, err := repository.monitoredShipments()
		reply(w, shipments, err)
	})
	mux.HandleFunc("GET /shipment/{id}/route", func(w http.ResponseWriter, r *http.Request) {
		record, err := repository.findShipment(r.PathValue("id"))
		reply(w, record, err)
	})
	mux.HandleFunc("GET /shipment/{id}/decisions", func(w http.ResponseWriter, r *http.Request) {
		decisions, err := repository.decisions(r.PathValue("id"))
		reply(w, decisions, err)
	})
	return mux
}

func reply(w http.ResponseWriter, body any, err error) {
	switch {
	case errors.Is(err, errNotFound):
		w.WriteHeader(http.StatusNotFound)
	case err != nil:
		log.Printf("Request failed: %v", err)
		w.WriteHeader(http.StatusInternalServerError)
	default:
		w.Header().Set("Content-Type", "application/json")
		_ = json.NewEncoder(w).Encode(body)
	}
}
