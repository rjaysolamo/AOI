# AOI — Autonomous Onchain Intelligence

**See the signal. Trace the network. Understand the market.**

AOI is a Rust-first, intelligence-driven platform for discovering emerging onchain assets, analyzing token and wallet activity, evaluating risk, and testing systematic trading strategies.

The project starts with **Solana** and **paper trading**. Its architecture is designed to support additional blockchain networks over time without coupling the intelligence and strategy layers to one chain.

> **Development status:** Early-stage project. Features described in this README are goals and planned capabilities, not claims of an already operational trading system. AOI does not currently promise profitable signals or autonomous live trading.

## Project goals

- Discover newly created tokens, pools, and relevant onchain activity across supported Solana launchpads and DEXs.
- Build transparent token intelligence from liquidity, holders, transactions, market activity, and supply distribution.
- Analyze public wallet activity, wallet histories, whale movements, and evidence-based wallet relationships.
- Identify suspicious patterns and communicate risk with traceable evidence and confidence levels.
- Backtest strategies and paper-trade against real market data before considering live execution.
- Provide a clear Dioxus web interface, with reusable visual styling and motion powered by the user's Rust-native KATANG project.

## Core subsystems

| Subsystem | Responsibility |
| --- | --- |
| **AOI Data Engine** | Ingest, parse, normalize, validate, and deduplicate blockchain data. |
| **AOI Discovery** | Detect new tokens, liquidity pools, launches, and market events. |
| **AOI Token Intelligence** | Analyze token metadata, liquidity, supply distribution, holders, and trading activity. |
| **AOI Wallet Intelligence** | Inspect public wallet holdings and history; track whale activity and wallet-level behavior. |
| **AOI Graph Intelligence** | Map observable funding, transfer, and interaction relationships between wallets. |
| **AOI Risk Engine** | Detect risk indicators, anomalies, concentration, and suspicious activity. |
| **AOI Market Intelligence** | Evaluate liquidity, volume, price movement, slippage, and market conditions. |
| **AOI Strategy Engine** | Evaluate configurable entry, sizing, and exit rules using validated data. |
| **AOI Paper Execution** | Simulate orders, fees, slippage, failed transactions, and execution constraints. |
| **AOI Portfolio** | Track simulated positions, exposure, PnL, drawdown, and strategy performance. |
| **AOI Web** | Present discovery, token reports, wallet profiles, network graphs, alerts, and portfolio analytics. |

## Wallet intelligence

AOI is intended to support two distinct workflows:

1. **Public wallet analysis:** Analyze any publicly observable Solana address without requiring a wallet connection.
2. **Connected wallet analysis:** Let a user connect a supported wallet to inspect their own balances, positions, and transaction activity.

A wallet connection must never require or request a seed phrase or private key. AOI should use public addresses and wallet-standard signing/connection interfaces only when a future feature explicitly requires user authorization. The initial product does not need transaction signing.

Wallet relationship analysis must remain evidence-based. Shared funding sources, transfers, counterparties, or similar behavior can indicate a possible relationship; they do not prove common ownership or identity. Reports should show the underlying observations, timestamps, and confidence rather than making unsupported accusations.

## Technology

| Area | Direction |
| --- | --- |
| Primary language | Rust |
| Blockchain, initial | Solana |
| Data ingestion | Solana RPC and streaming providers; protocol-specific adapters |
| API | Axum (planned) |
| Web application | Dioxus (Rust) |
| Animation and visual system | KATANG Rust crates through a thin Dioxus integration layer |
| Storage | PostgreSQL (planned) |
| Async runtime | Tokio (planned) |
| CI | GitHub Actions |
| Trading mode | Paper trading first |

### Dioxus + KATANG

Dioxus is the application framework for AOI's web interface: components, application state, events, routing, and rendering.

KATANG is the platform-independent Rust visual and animation system. AOI should integrate the relevant KATANG crates—such as `katang-style`, `katang-visual`, `katang-core`, `katang-easing`, and `katang-tween`—through a small adapter at the UI boundary.

The separation is intentional:

- AOI's domain and intelligence crates must not depend on Dioxus.
- KATANG's core crates must remain independent of Dioxus and browser APIs.
- The Dioxus adapter translates typed KATANG style and animation values into UI properties.
- Avoid spreading handwritten CSS or platform-specific animation logic through application components.
- Do not invent KATANG APIs: integrate only against APIs present in the selected KATANG revision and cover the adapter with tests.

KATANG repository: https://github.com/rjaysolamo/Katang

Dioxus documentation: https://dioxuslabs.com/learn/0.7/

## Architecture principles

1. **Rust-first and modular:** Keep domain logic in small, independently testable crates.
2. **Chain adapters:** Keep chain-specific RPC, account, and protocol parsing behind explicit interfaces.
3. **Validate at boundaries:** Treat RPC responses, transaction data, metadata, and external provider responses as untrusted input.
4. **Fail closed:** Reject malformed, incomplete, stale, or unverifiable data when it could affect a risk decision or simulated order.
5. **Evidence over labels:** Every risk flag and wallet relationship should be explainable from observable data.
6. **Deterministic domain logic:** Keep scoring, accounting, and strategy evaluation testable with fixed inputs and timestamps.
7. **Least privilege:** Separate read-only data ingestion from any future transaction-signing component.
8. **No secrets in source:** Never commit RPC credentials, API keys, wallet secrets, seed phrases, or private keys.
9. **No unsafe shortcuts:** Prefer safe Rust, explicit types, checked arithmetic, and structured errors.
10. **Simulation before execution:** Live trading remains disabled until extensive testing, security review, and explicit operator controls exist.

## Roadmap

| Phase | Scope | Exit criteria |
| --- | --- | --- |
| **P0 — Foundation** | Repository standards, Rust workspace, CI, configuration, and data contracts. | Reproducible builds, documented architecture, passing quality gates. |
| **P1 — Solana ingestion** | RPC/stream connection, transaction parsing, normalized events, deduplication, reconnect behavior. | Fixture-backed parser tests and resilient ingestion behavior. |
| **P2 — Discovery and holders** | Token/pool discovery, holder indexing, supply and liquidity snapshots. | Correctness tests against known onchain fixtures and source metadata. |
| **P3 — Wallet intelligence** | Wallet profiles, history, whale monitoring, and relationship graph. | Evidence-backed reports with explicit confidence and limitations. |
| **P4 — Risk and market intelligence** | Risk indicators, liquidity analysis, market metrics, and alerts. | Deterministic tests, documented scoring, hard-risk overrides. |
| **P5 — Strategy and backtesting** | Strategy rules, historical replay, fee/slippage models. | Reproducible backtests and safeguards against look-ahead bias. |
| **P6 — Paper trading** | Simulated orders, portfolio accounting, monitoring, and reporting. | Reconciled accounting and realistic execution constraints. |
| **P7 — Controlled execution research** | Threat modeling, signing isolation, operator controls, and independent review. | Separate approval before any live-trading implementation or enablement. |

## Safe development requirements

All contributions must follow these rules:

- Use safe Rust; forbid `unsafe` in AOI application crates unless a separately reviewed, documented exception is approved.
- Do not use `unwrap()`, `expect()`, `panic!`, or unchecked indexing in production paths. Return structured errors and validate external input.
- Use checked arithmetic for balances, token amounts, fees, and PnL.
- Keep monetary and token quantities in integer base units where possible; avoid floating-point arithmetic for accounting.
- Apply timeouts, bounded retries with backoff, rate limits, and response-size limits to external calls.
- Deduplicate events using stable chain identifiers and make ingestion idempotent.
- Never treat missing metadata or provider failure as evidence that an asset is safe.
- Never store or log private keys, seed phrases, access tokens, or authorization headers.
- Keep wallet connections read-only by default. Any future signing flow must be explicit, user-authorized, and isolated.
- Include unit tests for parsing, validation, risk rules, accounting, and failure cases.
- Review dependency changes and keep `Cargo.lock` committed for application/workspace builds.

## Development

The repository is being bootstrapped. Once the Rust workspace and application crates are added, use the following quality gates from the repository root:

```bash
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

The GitHub Actions workflow runs these checks when a Cargo workspace is present. Until the initial Rust workspace is committed, the workflow reports Rust checks as not yet applicable rather than pretending that application code has been tested.

## P1 — Solana RPC foundation

The `aoi-solana` crate owns typed, read-only Solana JSON-RPC contracts. Its first milestone covers request encoding, response validation, remote RPC errors, and typed health, slot, and balance results. The transport boundary is deliberately separate so HTTP/WebSocket providers can be added without coupling RPC parsing to a particular client.

RPC responses are untrusted input. AOI validates the JSON-RPC version and request identifier, rejects missing or conflicting outcomes, and keeps lamport values as integers. The native HTTP client applies a request timeout, a bounded retry policy for transport failures and retryable server responses, and a strict response-body size limit. Its transport interface supports deterministic mock tests. This milestone does not connect wallets, sign transactions, submit transactions, or enable live trading.

## Configuration and secrets

Use environment variables or a dedicated secret manager for credentials. Commit only a sanitized `.env.example`; never commit a real `.env`.

Suggested future configuration names:

- `AOI_SOLANA_RPC_URL`
- `AOI_SOLANA_WS_URL`
- `AOI_DATABASE_URL`
- `AOI_LOG_LEVEL`

Do not put secrets in command-line arguments, logs, screenshots, issue reports, or test fixtures. Use public/local endpoints for tests wherever possible.

## Contributing

Contributions should include focused tests and documentation for behavior changes. Keep pull requests small and reviewable. Do not add live trading, wallet signing, or secret-bearing configuration as part of routine discovery or analytics work.

## License

License: **not yet selected**. A license will be added before public distribution.
