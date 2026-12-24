// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Data
// SPDX-License-Identifier: Apache-2.0

//! The ISO/IEC 18013-5 mobile document (mdoc) verifier simulator (DATA-1,
//! `../../design/sentin8-simul8-simulators-design.md` §2.4).
//!
//! `bank8:compliance`'s identity-verification flow requests a mobile driving
//! licence or PID and verifies the presentation. This module serves the same
//! deterministic scene model extracted from the bank's simulator: `approve`
//! (genuine, live), `refer` (a field needs review) and `reject` (mismatch,
//! unreadable, or a replay).

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use serde_json::{json, Value};

use crate::handlers::{record_simulated, AppState};

/// The document type of a mobile driving licence (ISO/IEC 18013-5).
pub const DOC_TYPE_MDL: &str = "org.iso.18013.5.1.mDL";
/// The document type of a mobile identity document (PID).
pub const DOC_TYPE_PID: &str = "org.iso.23220.1.pid";
/// The mDL element namespace.
pub const NS_MDL: &str = "org.iso.18013.5.1";

/// The engagement methods the specification names for retrieving a document.
pub const ENGAGEMENT_METHODS: &[&str] = &["nfc", "qr", "wifi_aware", "ble"];

/// The elements of the mDL namespace the simulator knows.
pub const MDL_ELEMENTS: &[&str] = &[
    "family_name",
    "given_name",
    "birth_date",
    "document_number",
    "issuing_authority",
    "expiry_date",
    "age_over_18",
];

/// The scripted outcomes an applicant can produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scene {
    /// The document is genuine and the presentation is live.
    Approve,
    /// The document reads but a field needs a human to look at it.
    Refer,
    /// The document does not match, is unreadable, or the presentation is a
    /// replay.
    Reject,
}

impl Scene {
    /// Parse a scene from the API's word (`approve`, `refer`, `reject`).
    #[must_use]
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "approve" | "approved" | "ok" => Some(Self::Approve),
            "refer" | "referred" | "review" => Some(Self::Refer),
            "reject" | "rejected" | "declined" => Some(Self::Reject),
            _ => None,
        }
    }

    /// The scene's own word.
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Approve => "approve",
            Self::Refer => "refer",
            Self::Reject => "reject",
        }
    }

    /// The document check result the scene produces.
    #[must_use]
    pub fn document_check(&self) -> &'static str {
        match self {
            Self::Approve => "verified",
            Self::Refer => "needs_review",
            Self::Reject => "failed",
        }
    }

    /// Whether the presentation is treated as live (`live` or `not_live`,
    /// the bank's check vocabulary).
    #[must_use]
    pub fn liveness(&self) -> &'static str {
        match self {
            Self::Approve => "live",
            Self::Refer => "live",
            Self::Reject => "not_live",
        }
    }

    /// The overall outcome the scene produces.
    #[must_use]
    pub fn outcome(&self) -> &'static str {
        match self {
            Self::Approve => "approved",
            Self::Refer => "referred",
            Self::Reject => "rejected",
        }
    }
}

/// Build the device request a verifier sends for an mdoc presentation.
#[must_use]
pub fn build_device_request(doc_type: &str, method: &str, nonce: &str) -> Value {
    json!({
        "version": "1.0",
        "docRequests": [{
            "itemsRequest": {
                "docType": doc_type,
                "nameSpaces": { NS_MDL: MDL_ELEMENTS },
            },
            "readerAuth": null,
        }],
        "engagementMethod": method,
        "nonce": nonce,
    })
}

/// `POST /v1/mdoc/verify` - verify one mdoc presentation scene (DATA-1).
///
/// # Errors
/// Returns 422 when the scene word or the engagement method is unknown.
#[utoipa::path(post, path = "/v1/mdoc/verify", tag = "mdoc",
    request_body = serde_json::Value,
    responses((status = 200, description = "Presentation verified"),
              (status = 422, description = "Unknown scene or method")))]
pub async fn verify(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<Value>,
) -> Result<Json<Value>, (StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "mdoc-verifier")
            .await
    {
        return Err((status, msg));
    }

    let scene_word = req.get("scene").and_then(|v| v.as_str()).unwrap_or("approve");
    let scene = Scene::parse(scene_word)
        .ok_or((StatusCode::UNPROCESSABLE_ENTITY, format!("unknown scene '{scene_word}'")))?;
    let method = req.get("engagement_method").and_then(|v| v.as_str()).unwrap_or("nfc");
    if !ENGAGEMENT_METHODS.contains(&method) {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            format!("unknown engagement method '{method}': expected one of {}", ENGAGEMENT_METHODS.join(", ")),
        ));
    }
    let doc_type = req.get("doc_type").and_then(|v| v.as_str()).unwrap_or(DOC_TYPE_MDL);
    let nonce = req.get("nonce").and_then(|v| v.as_str()).unwrap_or("simul8-nonce");
    let device_request = build_device_request(doc_type, method, nonce);

    let response = json!({
        "simulator": "mdoc-verifier",
        "doc_type": doc_type,
        "engagement_method": method,
        "document_check": scene.document_check(),
        "liveness": scene.liveness(),
        "outcome": scene.outcome(),
        "device_request": device_request,
        "simulated": true,
    });
    let run_id = record_simulated(&state, "mdoc-verifier", req, response.clone(), scene.outcome()).await;
    let mut out = response;
    out["run_id"] = json!(run_id);
    Ok(Json(out))
}

/// `GET /v1/mdoc/request` - describe the elements a verifier asks for.
#[utoipa::path(get, path = "/v1/mdoc/request", tag = "mdoc",
    responses((status = 200, description = "The mdoc request description")))]
pub async fn request_description(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<Json<Value>, (axum::http::StatusCode, String)> {
    if let Err((status, msg)) =
        simul8::runtime::gate_protocol(&state.runtime, state.env_id, &headers, "mdoc-verifier").await
    {
        return Err((status, msg));
    }
    Ok(Json(json!({
        "simulator": "mdoc-verifier",
        "doc_types": [DOC_TYPE_MDL, DOC_TYPE_PID],
        "namespace": NS_MDL,
        "elements": MDL_ELEMENTS,
        "engagement_methods": ENGAGEMENT_METHODS,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scenes_map_to_the_bank_check_vocabulary() {
        assert_eq!(Scene::Approve.document_check(), "verified");
        assert_eq!(Scene::Refer.document_check(), "needs_review");
        assert_eq!(Scene::Reject.document_check(), "failed");
        assert_eq!(Scene::Approve.liveness(), "live");
        assert_eq!(Scene::Reject.liveness(), "not_live");
        assert_eq!(Scene::parse("reject"), Some(Scene::Reject));
        assert_eq!(Scene::parse("nope"), None);
    }

    #[test]
    fn the_device_request_names_the_doc_type_and_elements() {
        let req = build_device_request(DOC_TYPE_MDL, "qr", "nonce-1");
        assert_eq!(req["docRequests"][0]["itemsRequest"]["docType"], DOC_TYPE_MDL);
        assert_eq!(req["engagementMethod"], "qr");
        assert_eq!(req["nonce"], "nonce-1");
        let names = req["docRequests"][0]["itemsRequest"]["nameSpaces"][NS_MDL]
            .as_array()
            .unwrap();
        assert!(names.iter().any(|v| v == "age_over_18"));
    }

    #[test]
    fn every_documented_element_is_in_the_namespace() {
        assert_eq!(MDL_ELEMENTS.len(), 7);
        assert!(MDL_ELEMENTS.contains(&"family_name"));
        assert!(MDL_ELEMENTS.contains(&"expiry_date"));
    }
}
