// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Data
// SPDX-License-Identifier: Apache-2.0

//! The sanctions and PEP watchlist feed simulator (DATA-2,
//! `../../design/sentin8-simul8-simulators-design.md` §2.4).
//!
//! `bank8:compliance` screens a subject against a watchlist snapshot. This
//! module serves the snapshot and the update feed at the provider's own shapes:
//! a list of subjects with identifiers, sanctions programs and aliases, and a
//! deterministic lookup answer.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde_json::{json, Value};

use crate::handlers::{record_simulated, AppState};

/// One watchlist entry.
#[derive(Debug, Clone)]
pub struct WatchlistEntry {
    /// The subject name.
    pub name: &'static str,
    /// Alternative names.
    pub aliases: &'static [&'static str],
    /// The sanctions program or PEP list.
    pub program: &'static str,
    /// The issuing authority.
    pub authority: &'static str,
    /// The list kind: `sanction` or `pep`.
    pub kind: &'static str,
}

/// The deterministic watchlist the simulator serves.
pub const ENTRIES: &[WatchlistEntry] = &[
    WatchlistEntry {
        name: "Simulated Sanctioned Person",
        aliases: &["S. S. Person", "Sanction Person"],
        program: "SIMUL8-SDN-1",
        authority: "SIMUL8 Simulated Authority",
        kind: "sanction",
    },
    WatchlistEntry {
        name: "Simulated Politically Exposed Person",
        aliases: &["S. P. E. Person"],
        program: "SIMUL8-PEP-1",
        authority: "SIMUL8 Simulated Authority",
        kind: "pep",
    },
];

/// `GET /v1/watchlist/snapshot` - the full watchlist snapshot.
///
/// Supports an optional `kind` filter (`sanction` or `pep`).
#[utoipa::path(get, path = "/v1/watchlist/snapshot", tag = "watchlist",
    params(("kind" = Option<String>, Query, description = "sanction | pep")),
    responses((status = 200, description = "The watchlist snapshot")))]
pub async fn snapshot(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
    Query(q): Query<std::collections::HashMap<String, String>>,
) -> Result<Json<Value>, (axum::http::StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "watchlist-feed").await
    {
        return Err((status, msg));
    }
    Ok(Json(snapshot_document(q.get("kind").map(|k| k.as_str()))))
}

/// Build the snapshot document for an optional `kind` filter.
fn snapshot_document(kind: Option<&str>) -> Value {
    let entries: Vec<Value> = ENTRIES
        .iter()
        .filter(|e| kind.is_none_or(|k| e.kind == k))
        .map(entry_json)
        .collect();
    json!({
        "simulator": "watchlist-feed",
        "snapshot_version": "simul8-1",
        "count": entries.len(),
        "entries": entries,
    })
}

fn entry_json(entry: &WatchlistEntry) -> Value {
    json!({
        "name": entry.name,
        "aliases": entry.aliases,
        "program": entry.program,
        "authority": entry.authority,
        "kind": entry.kind,
    })
}

/// `GET /v1/watchlist/screen/{subject}` - screen one subject against the
/// snapshot (DATA-2).
///
/// A `sensitive` query flag (or a subject matching a name or alias
/// case-insensitively) returns a hit; otherwise the subject is clear.
#[utoipa::path(get, path = "/v1/watchlist/screen/{subject}", tag = "watchlist",
    params(("subject" = String, Path, description = "The subject name to screen")),
    responses((status = 200, description = "The screening result")))]
pub async fn screen(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(subject): Path<String>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "watchlist-feed")
            .await
    {
        return Err((status, msg));
    }
    let needle = subject.trim().to_ascii_lowercase();
    let hit = ENTRIES.iter().find(|e| {
        e.name.to_ascii_lowercase() == needle
            || e.aliases
                .iter()
                .any(|a| a.to_ascii_lowercase() == needle)
    });
    let result = match hit {
        Some(entry) => entry_json(entry),
        None => Value::Null,
    };
    let response = json!({
        "simulator": "watchlist-feed",
        "subject": subject,
        "match": hit.is_some(),
        "entry": result,
        "simulated": true,
    });
    let run_id = record_simulated(&state, "watchlist-feed", json!({ "subject": subject }), response.clone(), if hit.is_some() { "hit" } else { "clear" }).await;
    let mut out = response;
    out["run_id"] = json!(run_id);
    Ok(Json(out))
}

/// `POST /v1/watchlist/update` - land a scripted watchlist update (DATA-2).
///
/// # Errors
/// Returns 422 when the action is not a known update verb.
#[utoipa::path(post, path = "/v1/watchlist/update", tag = "watchlist",
    request_body = serde_json::Value,
    responses((status = 200, description = "Update recorded"),
              (status = 422, description = "Unknown action")))]
pub async fn update(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "watchlist-feed")
            .await
    {
        return Err((status, msg));
    }

    let action = req
        .get("action")
        .and_then(|v| v.as_str())
        .unwrap_or("add")
        .to_string();
    if !["add", "remove", "amend"].contains(&action.as_str()) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("unknown action '{action}': expected one of add, remove, amend"),
        ));
    }
    let response = json!({
        "simulator": "watchlist-feed",
        "action": action,
        "applied": true,
        "snapshot_version": "simul8-1",
        "simulated": true,
    });
    let run_id =
        record_simulated(&state, "watchlist-feed", req, response.clone(), &action).await;
    let mut out = response;
    out["run_id"] = json!(run_id);
    Ok(Json(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_snapshot_serves_both_list_kinds() {
        let js = snapshot_document(None);
        assert_eq!(js["count"], 2);
        let kinds: Vec<&str> = js["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["kind"].as_str().unwrap())
            .collect();
        assert!(kinds.contains(&"sanction"));
        assert!(kinds.contains(&"pep"));
    }

    #[test]
    fn the_kind_filter_narrows_the_snapshot() {
        let js = snapshot_document(Some("pep"));
        assert_eq!(js["count"], 1);
        assert_eq!(js["entries"][0]["kind"], "pep");
    }
}
