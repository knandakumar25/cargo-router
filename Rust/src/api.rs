//! REST API for shipment state and decision history.
use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Serialize;

use crate::repository::Repository;

fn reply<T: Serialize>(result: rusqlite::Result<T>) -> Response {
    match result {
        Ok(body) => Json(body).into_response(),
        Err(error) => {
            log::error!("Request failed: {error}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

pub fn router(repository: Arc<Repository>) -> Router {
    Router::new()
        .route(
            "/shipment/active",
            get(|State(repo): State<Arc<Repository>>| async move { reply(repo.monitored_shipments()) }),
        )
        .route(
            "/shipment/{id}/route",
            get(|State(repo): State<Arc<Repository>>, Path(id): Path<String>| async move {
                match repo.find_shipment(&id) {
                    Ok(None) => StatusCode::NOT_FOUND.into_response(),
                    found => reply(found),
                }
            }),
        )
        .route(
            "/shipment/{id}/decisions",
            get(|State(repo): State<Arc<Repository>>, Path(id): Path<String>| async move {
                reply(repo.decisions(&id))
            }),
        )
        .with_state(repository)
}
