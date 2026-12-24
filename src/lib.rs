// SPDX-FileCopyrightText: Copyright Logically Magic Inc. <hello@logicallymagic.com>
// SPDX-FileCopyrightText: Copyright Hamid Jahanzad <Hamid@Jahanzad.com>
// SPDX-FileCopyrightText: Copyright Contributors to the Simul8:Data
// SPDX-License-Identifier: Apache-2.0

//! # Simul8:Data - the external data-feed outside world
//!
//! Owns the outside-world data feeds an environment needs to verify identity
//! and value collateral without a live provider (design of record §2.4):
//!
//! - **DATA-1**: the ISO/IEC 18013-5 mobile document (mdoc) verifier - the
//!   approve / refer / reject scene model over the mDL and PID documents.
//! - **DATA-2**: the sanctions and PEP watchlist feed - the snapshot, the
//!   lookup and the update feed.
//! - **DATA-4**: the securities position and price feed - the reading whose
//!   value is units * price, carrying the older observation time.
//!
//! Design reference: `simul8/DESIGN.md` and
//! `../../design/sentin8-simul8-simulators-design.md` §2.4.

#![deny(missing_docs)]
#![forbid(unsafe_code)]

/// The securities position and price feed (DATA-4).
pub mod collateral;
/// HTTP handlers: state, run recorder and health.
pub mod handlers;
/// The ISO/IEC 18013-5 mobile document verifier (DATA-1).
pub mod mdoc;
/// OpenAPI spec assembly.
pub mod openapi;
/// Service self-registration declarations.
pub mod registration;
/// Axum state construction and the router.
pub mod server;
/// The sanctions and PEP watchlist feed (DATA-2).
pub mod watchlist;
