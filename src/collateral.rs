// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Data
// SPDX-License-Identifier: Apache-2.0

//! The securities position and price feed simulator (DATA-4,
//! `../../design/sentin8-simul8-simulators-design.md` §2.4).
//!
//! `bank8:lending`'s borrowing-base endpoint reads a position snapshot and a
//! price snapshot for the same instrument and composes the reading's value.
//! This module serves that feed at the provider's own shape: the position and
//! price snapshots (`PositionSnapshotBody` and `PriceSnapshotBody`) and the
//! computed value.

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde_json::{json, Value};

use crate::handlers::{record_simulated, AppState};

/// A deterministic instrument price table.
pub const INSTRUMENTS: &[(&str, &str)] = &[
    ("SIMUL8-EQ-A", "100.00"),
    ("SIMUL8-EQ-B", "250.50"),
    ("SIMUL8-BOND-1", "1000.00"),
];

/// The default price for an unknown instrument (still deterministic).
pub const DEFAULT_PRICE: &str = "10.00";

/// The price of one unit of an instrument, from the deterministic table.
#[must_use]
pub fn price_for(symbol: &str) -> &'static str {
    INSTRUMENTS
        .iter()
        .find(|(s, _)| *s == symbol)
        .map(|(_, p)| *p)
        .unwrap_or(DEFAULT_PRICE)
}

/// Parse a decimal string as a fixed-point value in cents.
///
/// # Errors
/// Returns a message when the value is not a decimal number.
pub fn parse_cents(value: &str) -> Result<i128, String> {
    let trimmed = value.trim();
    // Accept an optional sign and up to two decimal places.
    let (sign, rest) = match trimmed.strip_prefix('-') {
        Some(r) => (-1i128, r),
        None => (1i128, trimmed),
    };
    let (whole, frac) = match rest.split_once('.') {
        Some((w, f)) => (w, f),
        None => (rest, ""),
    };
    let whole: i128 = whole
        .parse()
        .map_err(|_| format!("'{value}' is not a decimal number"))?;
    let frac = match frac.len() {
        0 => 0i128,
        1 => frac.parse::<i128>().map_err(|_| format!("'{value}' is not a decimal number"))? * 10,
        2 => frac.parse::<i128>().map_err(|_| format!("'{value}' is not a decimal number"))?,
        _ => return Err(format!("'{value}' has more than two decimal places")),
    };
    Ok(sign * (whole * 100 + frac))
}

/// Format a cents value as a decimal string.
#[must_use]
pub fn format_cents(cents: i128) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.abs();
    format!("{sign}{}.{:02}", abs / 100, abs % 100)
}

/// `POST /v1/collateral/reading` - compute one collateral reading from a
/// position and a price snapshot (DATA-4).
///
/// # Errors
/// Returns 422 when a value is not a decimal number or the symbols differ.
#[utoipa::path(post, path = "/v1/collateral/reading", tag = "collateral",
    request_body = serde_json::Value,
    responses((status = 200, description = "The computed reading"),
              (status = 422, description = "Malformed position or price")))]
pub async fn reading(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "collateral-feed")
            .await
    {
        return Err((status, msg));
    }

    let position = req.get("position").cloned().unwrap_or(Value::Null);
    let price = req.get("price").cloned().unwrap_or(Value::Null);

    let pos_symbol = position.get("symbol").and_then(|v| v.as_str()).unwrap_or("SIMUL8-EQ-A");
    let price_symbol = price.get("symbol").and_then(|v| v.as_str()).unwrap_or(pos_symbol);
    if pos_symbol != price_symbol {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("position symbol '{pos_symbol}' does not match price symbol '{price_symbol}'"),
        ));
    }
    let units_str = position.get("units").and_then(|v| v.as_str()).unwrap_or("0");
    let price_str = price
        .get("price")
        .and_then(|v| v.as_str())
        .map(str::to_string)
        .unwrap_or_else(|| price_for(pos_symbol).to_string());

    let units = parse_cents(units_str).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
    let unit_price = parse_cents(&price_str).map_err(|e| (StatusCode::UNPROCESSABLE_ENTITY, e))?;
    // cents * cents -> value in cents (divide by 100).
    let value_cents = units * unit_price / 100;
    let computed_value = format_cents(value_cents);

    let observed_at = older_observed(
        position.get("observed_at").and_then(|v| v.as_str()),
        price.get("observed_at").and_then(|v| v.as_str()),
    );

    let response = json!({
        "simulator": "collateral-feed",
        "symbol": pos_symbol,
        "units": units_str,
        "price": price_str,
        "computed_value": computed_value,
        "observed_at": observed_at,
        "simulated": true,
    });
    let run_id = record_simulated(&state, "collateral-feed", req, response.clone(), "priced").await;
    let mut out = response;
    out["run_id"] = json!(run_id);
    Ok(Json(out))
}

/// The observation time the reading carries: the older of the two inputs, so a
/// stale half makes the valuation stale (design of record §2.4).
#[must_use]
pub fn older_observed(a: Option<&str>, b: Option<&str>) -> String {
    match (a, b) {
        (Some(a), Some(b)) => {
            if a <= b {
                a.to_string()
            } else {
                b.to_string()
            }
        }
        (Some(a), None) => a.to_string(),
        (None, Some(b)) => b.to_string(),
        (None, None) => "2000-01-01T00:00:00Z".to_string(),
    }
}

/// `GET /v1/collateral/instruments` - the deterministic instrument price table.
#[utoipa::path(get, path = "/v1/collateral/instruments", tag = "collateral",
    responses((status = 200, description = "The instrument price table")))]
pub async fn instruments(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<Json<Value>, (axum::http::StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "collateral-feed").await
    {
        return Err((status, msg));
    }
    let entries: Vec<Value> = INSTRUMENTS
        .iter()
        .map(|(symbol, price)| json!({ "symbol": symbol, "price": price }))
        .collect();
    Ok(Json(json!({
        "simulator": "collateral-feed",
        "instruments": entries,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cents_round_trip_and_refuse_malformed_values() {
        assert_eq!(parse_cents("10.00").unwrap(), 1000);
        assert_eq!(parse_cents("0.5").unwrap(), 50);
        assert_eq!(parse_cents("100").unwrap(), 10000);
        assert_eq!(parse_cents("-2.25").unwrap(), -225);
        assert!(parse_cents("abc").is_err());
        assert!(parse_cents("1.234").is_err());
        assert_eq!(format_cents(1000), "10.00");
        assert_eq!(format_cents(-225), "-2.25");
    }

    #[test]
    fn a_reading_multiplies_units_by_price() {
        let units = parse_cents("10").unwrap();
        let price = parse_cents(price_for("SIMUL8-EQ-B")).unwrap();
        assert_eq!(format_cents(units * price / 100), "2505.00");
    }

    #[test]
    fn the_reading_carries_the_older_observation_time() {
        assert_eq!(
            older_observed(Some("2026-01-02T00:00:00Z"), Some("2026-01-01T00:00:00Z")),
            "2026-01-01T00:00:00Z"
        );
        assert_eq!(older_observed(None, Some("2026-01-01T00:00:00Z")), "2026-01-01T00:00:00Z");
    }

    #[test]
    fn the_instrument_table_is_deterministic() {
        assert_eq!(price_for("SIMUL8-EQ-A"), "100.00");
        assert_eq!(price_for("UNKNOWN"), DEFAULT_PRICE);
    }
}
