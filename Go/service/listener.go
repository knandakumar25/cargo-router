package main

// Kafka consumer: validates cargo events, builds the initial route and stores the shipment.

import (
	"context"
	"encoding/json"
	"errors"
	"log"
	"strings"

	cargorouter "github.com/knandakumar25/cargo-router/Go"
	"github.com/twmb/franz-go/pkg/kgo"
)

// text accepts JSON strings and numbers, as Jackson does for String fields.
type text string

func (t *text) UnmarshalJSON(data []byte) error {
	var value string
	if err := json.Unmarshal(data, &value); err == nil {
		*t = text(value)
		return nil
	}
	var number json.Number
	err := json.Unmarshal(data, &number)
	*t = text(number)
	return err
}

type cargoShipment struct {
	ShipmentID       *text  `json:"shipmentId"`
	OriginWarehouse  *text  `json:"originWarehouse"`
	DestinationStore *text  `json:"destinationStore"`
	DriverID         *text  `json:"driverId"`
	Products         []text `json:"products"`
	TotalQuantity    int    `json:"totalQuantity"`
}

func listen(ctx context.Context, consumer *kgo.Client, repository *repository) {
	for ctx.Err() == nil {
		fetches := consumer.PollFetches(ctx)
		fetches.EachError(func(topic string, _ int32, err error) {
			if ctx.Err() == nil {
				log.Printf("Kafka error on %s: %v", topic, err)
			}
		})
		fetches.EachRecord(func(record *kgo.Record) {
			if err := handleShipment(repository, record.Value); err != nil {
				log.Printf("Dropping unprocessable message: %v", err)
			}
		})
	}
}

func handleShipment(repository *repository, payload []byte) error {
	var event cargoShipment
	if err := json.Unmarshal(payload, &event); err != nil {
		return err
	}
	if event.ShipmentID == nil || strings.TrimSpace(string(*event.ShipmentID)) == "" {
		log.Print("Dropping shipment with null/empty ID")
		return nil
	}
	id := string(*event.ShipmentID)
	if event.OriginWarehouse == nil || event.DestinationStore == nil {
		log.Printf("Dropping shipment %s - missing origin or destination", id)
		return nil
	}
	if _, err := repository.findShipment(id); !errors.Is(err, errNotFound) {
		return err // nil means a duplicate event
	}

	origin, destination := string(*event.OriginWarehouse), string(*event.DestinationStore)
	products := make([]string, len(event.Products))
	for i, product := range event.Products {
		products[i] = string(product)
	}
	route, err := cargorouter.New().BuildRoute(origin, destination)
	if err != nil {
		return err
	}
	record := ShipmentRecord{
		ShipmentID: id, OriginWarehouse: origin, DestinationStore: destination,
		Products: strings.Join(products, ","), TotalQuantity: event.TotalQuantity,
		CurrentRoute: route,
	}
	if err := repository.addShipment(record, (*string)(event.DriverID)); err != nil {
		return err
	}
	log.Printf("Persisted shipment %s with route: %s", id, record.CurrentRoute)
	return nil
}
