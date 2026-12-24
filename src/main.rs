// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Data
// SPDX-License-Identifier: Apache-2.0

//! Simul8:Data - the external data-feed outside world.
//!
//! Design: DESIGN.md; design of record: design/sentin8-simul8-simulators-design.md.

use utoipa::OpenApi;

#[allow(dead_code)]
mod collateral;
mod handlers;
#[allow(dead_code)]
mod mdoc;
mod openapi;
mod registration;
mod server;
#[allow(dead_code)]
mod watchlist;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    sentin8::shell::serve(
        sentin8::shell::Sentin8Shell::new("simul8:data", "SIMUL8_DATA")
            .with_registration(registration::print)
            .with_state(server::build_state)
            .with_own_health()
            .with_router(|router, _state| server::routes(router))
            .with_openapi(openapi::DataOpenApi::openapi()),
    )
    .await
}
