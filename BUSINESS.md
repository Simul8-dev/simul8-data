# Simul8:Data - Business Requirements & Functionality

> Audience: product owners, business analysts, and anyone evaluating what
> Simul8:Data **does for the business**. For architecture read `README.md`;
> for wire-level detail read `DESIGN.md`.

## 1. Business Purpose

- Verify a mobile identity document through a simulated verifier without a
  live provider.
- Screen a subject against a simulated watchlist without a live feed.
- Value a collateral reading from a simulated position and price feed.

## 2. Business Scope (What the Service Provides)

| Capability | What it does |
|---|---|
| mdoc verifier | Plays one approve/refer/reject presentation scene |
| Watchlist feed | Serves the snapshot, the subject lookup and the update feed |
| Collateral feed | Computes a reading from a position and a price snapshot |

### What the service does NOT own

| Concern | Owner |
|---|---|
| The identity verification decision | bank8:compliance |
| The collateral valuation and credit decision | bank8:lending |
| The feed endpoint configuration | the environment |

## 3. Business Capabilities

| Area | Business rule |
|---|---|
| Scene fidelity | Each scene maps to the bank's check vocabulary |
| Exact valuation | The reading value is units * price in exact cents |
| Staleness | The reading carries the older observation time |

## 4. Business Events (Outbound)

| Event | When it fires |
|---|---|
| `simul8:data:presentation:verified` | An mdoc presentation is verified |
| `simul8:data:collateral:priced` | A collateral reading is computed |

## 5. Business Rules & Invariants

1. Every feed answer is deterministic.
2. A malformed value is refused.
3. The valuation is exact integer-cent arithmetic.
4. Every interaction is recorded.

## 6. Target-User Roles & Use Cases

| Persona | Use case |
|---|---|
| Compliance developer | Prove the identity verification path end to end |
| Lending developer | Prove the collateral valuation path end to end |
| Operator | Script a referral or rejection for a test environment |

## 7. KPIs / Success Criteria

- An identity verification completes with no live provider.
- A collateral reading is exact and reproducible.

## 8. Dependencies & Reliance on Other Services

| Reliance | Service |
|---|---|
| Store, RLS, outbox | PostgreSQL schema `data` |
| Management surface | simul8::runtime |

## 9. Acceptance Criteria

1. The mdoc verifier plays all three scenes.
2. The watchlist serves the snapshot and screens a subject.
3. The collateral reading computes units * price and carries the older time.

## 10. Open Business Questions

- Which sanctions program and instrument set an environment needs.
