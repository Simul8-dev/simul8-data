# Simul8:Data

**Website: [simul8.sentin8.dev](https://simul8.sentin8.dev/)** - the product
pages, the per-service design of record, and the security model.

The external data-feed outside world (DATA-1, DATA-2, DATA-4).

## 1. Summary

Simul8:Data serves the outside-world data feeds an environment needs to verify
identity and value collateral without a live provider:

- an **ISO/IEC 18013-5 mobile document verifier**: the mDL and PID documents,
  the engagement methods, and the approve / refer / reject scene model;
- a **sanctions and PEP watchlist feed**: the snapshot, the subject lookup and
  the update feed;
- a **securities position and price feed**: the reading whose value is
  units * price and whose observation time is the older of the two inputs.

## 2. Motivation

`bank8:compliance`'s identity verification and `bank8:lending`'s collateral
valuation both read outside-world data feeds. None of those providers exists
in a sandbox, and the scripts that stood in for them lived inside the bank's
services. Simul8:Data is that outside world as its own service, reached by
pointing a compliance watchlist source or a lending collateral feed endpoint
at it.

## 3. Architecture & High-Level Design

```mermaid
graph TD
    COMP["bank8:compliance identity verification"] -->|"mdoc presentation"| M["/v1/mdoc/verify"]
    COMP -->|"watchlist screen"| W["/v1/watchlist/snapshot"]
    LEND["bank8:lending collateral feed"] -->|"position + price"| C["/v1/collateral/reading"]
    M --> RUN[("data.runs")]
    W --> RUN
    C --> RUN
    OP["operator console / Dash"] --> MGMT["shared management surface"]
```

## 4. Key Traits and Data Structures

- **`Scene`** (mdoc): `Approve` (verified, live), `Refer` (needs_review, live),
  `Reject` (failed, replay).
- **mDL constants**: `DOC_TYPE_MDL`, `DOC_TYPE_PID`, `NS_MDL`, the seven
  known mDL elements and the four engagement methods.
- **`WatchlistEntry`**: the name, aliases, program, authority and kind
  (`sanction` or `pep`); the simulator serves two deterministic entries.
- **The collateral reading**: a decimal-cent parser and formatter, the
  instrument price table, and the older-observation-time rule.

## 5. Rationale, Trade-offs, and Alternatives

- **Why deterministic cents arithmetic**: the value must be exact and the same
  for the same inputs, so the feed uses integer cents rather than floating
  point.
- **Why the older observation time wins**: a stale half makes the valuation
  stale; the feed must not hide that behind the newer half.

## 6. Internal Implementation & Invariants

- Every feed answer is deterministic.
- A malformed decimal value is refused 422.
- A position/price symbol mismatch is refused 422.
- The collateral reading carries the older observation time.
- Every interaction is recorded in the run log and audit journal.

## 7. Unresolved Questions / Future Designs

- The full sanctions list is a provider concern; the simulator carries two
  deterministic entries covering both list kinds.
