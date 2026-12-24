# Simul8:Data - Detailed Design Document

## 1. Scope & Context

Simul8:Data owns the outside-world data feeds an environment needs to verify
identity and value collateral (design of record
`../../design/sentin8-simul8-simulators-design.md` §2.4). It owns the mdoc
verifier, the watchlist feed and the collateral feed, and the simulator
records, scenario store, run log and audit journal in schema `data`.

It explicitly does NOT own:

| Concern | Owner |
|---|---|
| The identity verification flow and decision | bank8:compliance |
| The collateral valuation and credit decision | bank8:lending |
| The feed endpoint configuration | the environment (Sentin8:Sys config) |

### System Context

```mermaid
graph TD
    ENV["environment config (feed endpoints)"] -->|"watchlist / collateral URL"| C["Simul8:Data"]
    COMP["bank8:compliance"] -->|"mdoc / watchlist"| C
    LEND["bank8:lending"] -->|"position + price"| C
    C --> DB[("PostgreSQL schema `data`")]
```

## 2. Runtime Architecture

```mermaid
graph TD
    subgraph "simul8-data"
        R["server::routes"] --> M["mdoc"]
        R --> W["watchlist"]
        R --> C["collateral"]
        M --> H["handlers::record_simulated"]
        W --> H
        C --> H
        H --> RT["simul8::runtime"]
    end
    RT --> DB[("data.* tables")]
```

### Request lifecycle - collateral reading

```mermaid
sequenceDiagram
    participant Lending as bank8:lending
    participant D as Simul8:Data
    participant DB as data schema
    Lending->>D: POST /v1/collateral/reading {position, price}
    D->>D: parse cents, verify symbols match
    D->>D: value = units * price; observed_at = older
    D->>DB: INSERT data.runs
    DB-->>D: run id
    D-->>Lending: 200 { computed_value, observed_at, run_id }
```

## 3. Data Model

```mermaid
erDiagram
    SIMULATORS {
        uuid id PK
        uuid env_id
        text simulator
    }
    SCENARIOS {
        uuid id PK
        uuid env_id
        text simulator
        jsonb script
    }
    RUNS {
        uuid id PK
        uuid env_id
        text simulator
        jsonb request
        jsonb response
    }
    SIMULATORS ||--o{ RUNS : "records"
```

## 4. API Surface

| Endpoint | Feed | Auth |
|---|---|---|
| `POST /v1/mdoc/verify` | mdoc presentation verification | M2M / caller token |
| `GET /v1/mdoc/request` | The mdoc request description | public |
| `GET /v1/watchlist/snapshot` | The watchlist snapshot | M2M / caller token |
| `GET /v1/watchlist/screen/{subject}` | The screening result | M2M / caller token |
| `POST /v1/watchlist/update` | A scripted update | M2M / caller token |
| `POST /v1/collateral/reading` | Computed collateral reading | M2M / caller token |
| `GET /v1/collateral/instruments` | Instrument price table | public |
| `GET /v1/health` | Liveness | public |

## 5. Cross-Cutting Concerns

- **Tenant isolation**: RLS `ENABLE` + `FORCE` on every table.
- **Run recording**: every simulated interaction writes one `data.runs` row.
- **Determinism**: pure arithmetic; no clock, no randomness.

## 6. Failure Modes & Recovery

- An unknown scene or engagement method is refused 422.
- A malformed decimal value or symbol mismatch is refused 422.
- An unknown update action is refused 422.

## 7. Concurrency & Performance Model

Every feed function is pure and lock-free.

## 8. Invariants, Insecure-Defaults Rejected, Unsafe Rationale

1. Every feed answer is deterministic.
2. The collateral value is exact integer-cent arithmetic.
3. The collateral reading carries the older observation time.
4. No table has RLS without `FORCE`.

## 9. Testing Strategy

The unit tests cover the mdoc scene vocabulary and device request, the
watchlist snapshot and kind filter, and the cents parser and collateral
reading (9 tests).

## 10. Open Questions

- Which sanctions program an environment needs beyond the simulated entries.
