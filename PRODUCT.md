# Simul8:Data - the identity verification, watchlist and collateral feeds

The outside-world data feeds an environment needs to verify identity and value
collateral without a live provider.

## What it stands in for

- **An ISO/IEC 18013-5 mobile document verifier** - the mDL and PID documents,
  the engagement methods, and the approve / refer / reject scene model
- **A sanctions and PEP watchlist feed** - the snapshot, the subject lookup and
  the update feed, with two deterministic entries
- **A securities position and price feed** - the reading whose value is
  `units * price` and whose observation time is the older of the two inputs

## How an environment adopts it

A compliance watchlist source, a lending collateral feed endpoint, or an
identity-verification endpoint points at the simulator. The bank's compliance
and lending services are unchanged.

## What it guarantees

The collateral value is exact: decimal-cent arithmetic, never a float, and the
same position and price always produce the same reading. The watchlist answers
only for subjects it seeds - it never fabricates a screening result.

## Full documentation

- [Architecture (DDD)](design)
- [Business rules (BRD)](business)
- [Security](security)
- [Overview (repo README)](/docs/reference/data/)
