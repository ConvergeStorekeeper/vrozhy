> 🚀 **free trading signals — daily picks** — [start here](https://194-242-56-10.sslip.io/m/gh)

# ssx-valuation

The event-driven pricing engine that powers [Mirai Trade](https://miraitrade.xyz) — leveraged perpetuals on real football clubs, priced by the sport itself.

This is a true mirror of the engine’s actual development history, extracted from the private application monorepo with `git subtree split`. It is not a polished snapshot written after the fact for public display. What you see here — bugs included, along with the commits that fixed them — is what actually shipped.

## What this is

- **Event-driven valuation** (`src/lib.rs`) — goals, cards, transfers, and injuries are replayed through deterministic handlers the moment they occur, with each one scaled by a rivalry multiplier for genuine derbies.
- **Ambient volatility around the fundamental** (`HeartbeatNoise`) — noise that keeps a price moving between real events while always pulling back toward what results say the club is worth (a mean-reverting process, not a random walk). It replaced a calibrated random walk that, once compounded over weeks in production, ended up driving almost all movement between clubs; `heartbeat_noise_tests` pins the band, the half-life, and the expectation that “a month without matches stays near the fundamental.” `heartbeat_drift_tests` documents an earlier bug: a systematic downward drift caused by Jensen’s inequality.
- **Fading results** (`ResultFade`) — every event multiplies a club’s value, so on its own a value becomes the running total of every goal ever scored and conceded, and the gap between clubs grows without limit. Instead, each club’s value drifts back toward its anchor (last season’s value), halving its distance every 60 days by default, so recent form counts most and every goal is worth the same to every club at the same point in time.
- **Transfers by squad strength** (`src/transfer_impact.rs`) — a transfer moves each club by the change in its best XI and bench, plus a smaller business term for how far the fee sat from the player’s rating. Losing your best player hurts far more in a thin squad than in a deep one. Each side is capped at ±25% per transfer, loans count for less, and the move fades over the season (81-day half-life). No club can fall below 1.
- **Player ratings** (`src/ratings.rs`) — ratings drift back to their seed, injuries heal (14-day half-life) instead of stacking, clean sheets lift keepers and defenders, and ratings are shown on a 0-100 scale per position line, to one decimal place.
- **The vAMM** (`src/trading/vamm.rs`) — constant-product (`x·y=k`) liquidity for every club pair, with periodic repeg toward the index price.
- **Risk math** (`src/trading/risk.rs`) — maintenance margin and liquidation triggers.
- **The full roster** (`src/setup/`) — the 96 clubs of the 2026/27 Premier League, La Liga, Serie A, Bundesliga, and Ligue 1, with real rivalry weightings and no hidden favouritism; relegated clubs stay in the roster, marked inactive (`ClubMeta::active`).

## What this deliberately isn't

This is the pricing engine only. It does not include — and never has, in this repo — custody/wallet code, the trading API, admin tooling, database or Redis integration, or anything that touches real funds. That code lives in a private repo alongside this engine, for the reason you’d expect: security through actual access control, not security through obscurity of the math, which is the whole point of open-sourcing this part specifically.

## Where the starting numbers in `src/setup/` come from
Every club and player's starting `intrinsic_value` is a **real, computed baseline** -
not hand-picked, not arbitrary, and not invented by this engine out of nothing.

The starting point traces back to real transfer fees and market values (see the
conversion comment in `transfers.rs` - a disclosed fee like "€75M" maps directly onto
the engine's internal valuation-unit scale, chosen specifically to line up with
real-data-backfilled player values already on that same scale). From there, the
numbers you see in `src/setup/` are produced by `ssx-backfill` - a one-off tool in the
private application repo (not included here, since it writes directly to Postgres,
QuestDB, and Redis) - which:

1. Seeds this exact engine from its previous baseline.
2. Fetches every real fixture, match event (goals, cards), and per-player match
   statistic for the completed season across all five leagues from API-Football.
3. Replays those real events **chronologically, through this exact engine** -
   deterministically, with the ambient heartbeat noise turned off - so a real goal
   moves a club's value by precisely the same formula that runs live in production,
   nothing softer or hand-tuned for the backfill.
4. Updates each player's `form_weight` from real per-match performance stats.
5. Mechanically rewrites just the two numbers per club/player (`intrinsic_value`,
   `form_weight`) in these seed files to the resulting end-of-season state. Names,
   positions, captain flags, and rivalry weightings are never touched by this process -
   set once, independently, and left alone.

This is a repeatable process, not a one-time guess: re-running
`ssx-backfill fetch|replay|apply` is how the baseline gets refreshed going forward.

## Verify it yourself

```sh
cargo build
cargo test
```

78 tests, standalone, no external services required - the same suite this engine has
to pass in the private monorepo before any change ships.

```sh
make visualize   # renders simulation_results.csv - a real calibration run's output
```

## License

MIT - see [LICENSE](./LICENSE).


---

### 📡 Daily signals

- free trading signals — daily picks → https://194-242-56-10.sslip.io/m/gh
- [Get the picks →](https://194-242-56-10.sslip.io/m/gh)
