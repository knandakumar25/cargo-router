//! Kafka consumer: validates cargo events, builds the initial route and stores the shipment.
use std::sync::Arc;

use rdkafka::consumer::{Consumer, StreamConsumer};
use rdkafka::error::KafkaResult;
use rdkafka::{ClientConfig, Message};
use serde::Deserialize;

use crate::config::Settings;
use crate::repository::{Repository, ShipmentRecord};
use cargo_router::aggregator::build_initial_route;

/// Accepts JSON strings and numbers, as Jackson does for String fields.
#[derive(Deserialize)]
#[serde(untagged)]
enum Text {
    String(String),
    Number(serde_json::Number),
}

impl From<Text> for String {
    fn from(text: Text) -> String {
        match text {
            Text::String(value) => value,
            Text::Number(value) => value.to_string(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CargoShipment {
    shipment_id: Option<Text>,
    origin_warehouse: Option<Text>,
    destination_store: Option<Text>,
    driver_id: Option<Text>,
    products: Option<Vec<Text>>,
    total_quantity: Option<i64>,
}

pub fn consumer(settings: &Settings) -> KafkaResult<StreamConsumer> {
    let consumer: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", &settings.kafka_bootstrap_servers)
        .set("group.id", &settings.kafka_group_id)
        .set("auto.offset.reset", &settings.kafka_auto_offset_reset)
        .create()?;
    consumer.subscribe(&[&settings.kafka_inbound_topic])?;
    Ok(consumer)
}

pub async fn listen(consumer: StreamConsumer, repository: Arc<Repository>) {
    loop {
        match consumer.recv().await {
            Ok(message) => {
                if let Err(error) = handle(&repository, message.payload().unwrap_or_default()) {
                    log::error!("Dropping unprocessable message: {error}");
                }
            }
            Err(error) => log::warn!("Kafka error: {error}"),
        }
    }
}

fn handle(repository: &Repository, payload: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let event: CargoShipment = serde_json::from_slice(payload)?;
    let Some(shipment_id) = event
        .shipment_id
        .map(String::from)
        .filter(|id| !id.trim().is_empty())
    else {
        log::warn!("Dropping shipment with null/empty ID");
        return Ok(());
    };
    let (Some(origin), Some(destination)) = (
        event.origin_warehouse.map(String::from),
        event.destination_store.map(String::from),
    ) else {
        log::warn!("Dropping shipment {shipment_id} - missing origin or destination");
        return Ok(());
    };
    if repository.find_shipment(&shipment_id)?.is_some() {
        return Ok(()); // duplicate event
    }

    let route = build_initial_route(Some(&origin), Some(&destination))
        .ok_or("cannot derive a city from the ID")?;
    let products: Vec<String> = event
        .products
        .unwrap_or_default()
        .into_iter()
        .map(String::from)
        .collect();
    let record = ShipmentRecord {
        shipment_id,
        origin_warehouse: origin,
        destination_store: destination,
        driver_id: String::new(),
        products: products.join(","),
        total_quantity: event.total_quantity.unwrap_or(0),
        current_route: route,
        status: String::new(),
        created_at: String::new(),
        last_updated_at: String::new(),
    };
    repository.add_shipment(&record, event.driver_id.map(String::from).as_deref())?;
    log::info!(
        "Persisted shipment {} with route: {}",
        record.shipment_id,
        record.current_route
    );
    Ok(())
}
