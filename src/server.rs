// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Data
// SPDX-License-Identifier: Apache-2.0

//! Axum state and router for Simul8:Data (`simul8/DESIGN.md` §2.1).

use std::collections::HashMap;
use std::sync::Arc;

use axum::routing::{get, post};
use uuid::Uuid;

use crate::handlers::AppState;

/// The simulator ids this family owns.
pub const SIMULATORS: &[&str] = &["mdoc-verifier", "watchlist-feed", "collateral-feed"];

/// The schema this family owns.
pub const SCHEMA: &str = "data";

/// Build the service state.
///
/// # Errors
///
/// Returns the error from any boot step the shell surfaces.
pub async fn build_state(core: sentin8::shell::ServiceCore) -> anyhow::Result<AppState> {
    let workload_registry =
        match sentin8::auth::workload_registry::WorkloadMap::boot_load("simul8:data").await {
            Ok(map) => map,
            Err(e) => {
                tracing::warn!(error = %e, "simul8-data: workload registry unavailable at boot");
                sentin8::auth::workload_registry::WorkloadMap::boot_load_empty("simul8:data")
            }
        };

    let runtime = simul8::runtime::SimulatorState {
        config: Arc::new(simul8::runtime::SimulatorConfig::new(
            "simul8:data",
            simul8::contracts::SimulatorFamily::Data,
            SIMULATORS,
            SCHEMA,
        )
            .declaring(simul8::contracts::ProviderConfigDeclaration {
                provider_kind: "watchlist".to_string(),
                config_keys: vec!["endpoint".to_string()],
                target: "compliance.watchlist.endpoint".to_string(),
                description: "A compliance watchlist source endpoint".to_string(),
            })
            .declaring(simul8::contracts::ProviderConfigDeclaration {
                provider_kind: "collateral".to_string(),
                config_keys: vec!["endpoint".to_string()],
                target: "lending.collateral.feed_endpoint".to_string(),
                description: "A lending collateral feed endpoint".to_string(),
            })),
        pool: core.pool.clone(),
        shell_config: core.config.clone(),
        workload_registry,
        policy: core.admin.policy.clone(),
        admin: core.admin.clone(),
        scenarios: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
        opt_ins: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
    };

    let env_id = std::env::var("SIMUL8_DATA_ENV_ID")
        .ok()
        .and_then(|v| Uuid::parse_str(v.trim()).ok());

    // Load this environment's opt-in at boot (best effort; the
    // enabled rows below remain the gate authority).
    simul8::runtime::boot_load_opt_in(&runtime, env_id).await;

    Ok(AppState { runtime, env_id })
}

/// Add this service's routes onto the shell-provided router.
pub fn routes(router: axum::Router<AppState>) -> axum::Router<AppState> {
    router
        .route("/v1/health", get(crate::handlers::health))
        // DATA-1: the mdoc verifier.
        .route("/v1/mdoc/verify", post(crate::mdoc::verify))
        .route("/v1/mdoc/request", get(crate::mdoc::request_description))
        // DATA-2: the watchlist feed.
        .route("/v1/watchlist/snapshot", get(crate::watchlist::snapshot))
        .route("/v1/watchlist/screen/{subject}", get(crate::watchlist::screen))
        .route("/v1/watchlist/update", post(crate::watchlist::update))
        // DATA-4: the collateral feed.
        .route("/v1/collateral/reading", post(crate::collateral::reading))
        .route("/v1/collateral/instruments", get(crate::collateral::instruments))
        .merge(simul8::runtime::management_routes(axum::Router::new()))
        .route(
            "/v1/admin/policy-sets",
            get(sentin8::shield::admin::list_policy_sets::<AppState>),
        )
        .route(
            "/v1/admin/policy-sets/{name}",
            get(sentin8::shield::admin::get_policy_set::<AppState>)
                .put(sentin8::shield::admin::put_policy_set::<AppState>)
                .delete(sentin8::shield::admin::delete_policy_set::<AppState>),
        )
        .route(
            "/v1/admin/policy-sets/{name}/test",
            post(sentin8::shield::admin::test_policy_set::<AppState>),
        )
}
