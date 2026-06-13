use std::time::{SystemTime, UNIX_EPOCH};

pub fn unix_timestamp_millis() -> u128 {
    SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("We time travelled!")
            .as_millis()
}
