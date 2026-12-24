// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Data
// SPDX-License-Identifier: Apache-2.0

//! OpenAPI spec assembly for Simul8:Data.

use utoipa::OpenApi;

/// The OpenAPI document for this service.
#[derive(OpenApi)]
#[openapi(
    info(title = "Simul8:Data", version = "1.0.0"),
    paths(crate::handlers::health, crate::mdoc::verify, crate::mdoc::request_description,
        crate::watchlist::snapshot, crate::watchlist::screen, crate::watchlist::update,
        crate::collateral::reading, crate::collateral::instruments)
)]
pub struct DataOpenApi;

/// Dump the OpenAPI document as JSON (for the registration printer).
#[must_use]
pub fn dump() -> serde_json::Value {
    serde_json::to_value(DataOpenApi::openapi()).unwrap_or(serde_json::Value::Null)
}
