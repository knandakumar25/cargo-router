// Command cargo-router is the Go port of the weather-aware cargo routing service.
package main

import (
	"context"
	"errors"
	"log"
	"net/http"
	"os"
	"os/signal"
	"strings"
	"sync"
	"time"

	cargorouter "github.com/knandakumar25/cargo-router/Go"
	"github.com/twmb/franz-go/pkg/kgo"
)

func main() {
	settings := loadSettings()
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()

	repository, err := newRepository()
	if err != nil {
		log.Fatal(err)
	}

	brokers := kgo.SeedBrokers(strings.Split(settings.KafkaBootstrapServers, ",")...)
	producer, err := kgo.NewClient(brokers)
	if err != nil {
		log.Fatal(err)
	}
	defer producer.Close()

	offset := kgo.NewOffset().AtEnd()
	if settings.KafkaAutoOffsetReset == "earliest" {
		offset = kgo.NewOffset().AtStart()
	}
	consumer, err := kgo.NewClient(brokers,
		kgo.ConsumerGroup(settings.KafkaGroupID),
		kgo.ConsumeTopics(settings.KafkaInboundTopic),
		kgo.ConsumeResetOffset(offset))
	if err != nil {
		log.Fatal(err)
	}

	weather := cargorouter.NewOpenMeteo(settings.WeatherAPIURL)
	weather.OnError = func(city string, err error) {
		log.Printf("Weather API unavailable for %s (%v), defaulting to zero risk", city, err)
	}
	agent := &agenticLoop{
		repository: repository,
		router: &cargorouter.Router{Weather: weather, RiskThreshold: settings.RiskThreshold,
			MinImprovement: settings.MinImprovementThreshold},
		decider:  &rerouteDecider{repository: repository, producer: producer, settings: settings},
		settings: settings,
	}

	server := &http.Server{Addr: ":" + settings.ServerPort, Handler: newAPI(repository), ReadHeaderTimeout: 10 * time.Second}

	var workers sync.WaitGroup
	workers.Go(func() { listen(ctx, consumer, repository) })
	workers.Go(func() { agent.run(ctx) })
	go func() {
		<-ctx.Done()
		shutdown, cancel := context.WithTimeout(context.Background(), 10*time.Second)
		defer cancel()
		_ = server.Shutdown(shutdown)
	}()

	log.Printf("cargo-router listening on port %s", settings.ServerPort)
	if err := server.ListenAndServe(); !errors.Is(err, http.ErrServerClosed) {
		log.Fatal(err)
	}
	workers.Wait()
	consumer.Close()
	flush, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	_ = producer.Flush(flush)
}
