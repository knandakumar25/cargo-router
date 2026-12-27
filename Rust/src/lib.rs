//! Weather-aware cargo routing: assess a route's weather risk and get a safer one.
//!
//! Start with [`Router`].
pub mod agents;
pub mod aggregator;
pub mod router;
pub mod weather;

pub use router::{Recommendation, Router};
pub use weather::{OpenMeteo, WeatherReport, WeatherSource};
