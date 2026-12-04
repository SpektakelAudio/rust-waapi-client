# Changelog

All notable changes to `wwise-waapi` are documented in this file.

## [0.2.1] - 2026-12-04

Example and tooling polish. No API surface changes.

### Added
- **`scripts/bump-version.sh`** to bump the crate version (`major`/`minor`/
  `patch`), update `Cargo.toml` and both `README.md` install snippets, and tag
  the release with a bare version number (e.g. `0.2.1`).

### Changed
- **Examples use the logger consistently**: all 14 examples now emit output via
  `log`/`env_logger` (`info!` / `error!`) instead of a mix of `println!` /
  `eprintln!`, and all use an `info` default filter level.
- **Examples and README/doc snippets separate args and options onto their own
  lines** before the call, so the `args`, `options`, and the call itself are
  visually distinct.

## [0.2.0] - 2026-12-04

Blocking-by-default client, with the async engine still available as an opt-in
`WaapiClientAsync`. This is the headline change: the crate now works from plain
synchronous `fn main()` code without any user-side tokio setup.

### Added
- **Blocking-by-default `WaapiClient`** (`wwise_waapi::WaapiClient`): owns an
  internal multi-thread `tokio::runtime::Runtime` and a `WaapiClientAsync`.
  Every `call`, `call_typed`, `subscribe_*`, namespace method, and `shutdown`
  is now a plain synchronous function that blocks the calling thread until the
  WAAPI round-trip completes.
- **`WaapiClientAsync`**: the renamed async engine (previously named
  `WaapiClient`), exposing the same API with `.await`.
- **`BlockingReceiver<T>`** for synchronous topic consumption:
  `recv()`, `try_recv()`, and `into_inner()` (wraps a tokio
  `UnboundedReceiver<T>`).
- **Generated blocking namespace clients** (`api::blocking_clients`) mirroring
  the async `api::clients` chain, so `client.wwise().core().object().get(...)`
  works identically on both client types.
- **`WaapiErrorReason`** (untagged enum) so `WaapiErrorDetails::reasons` can
  hold both plain string reasons (`ak.wwise.locked`) and structured nested
  detail objects (`ak.wwise.schema_validation_failed`).
- **`WaapiErrorDetails::topic_uri`** (wire `topicUri`) for topic-subscription
  errors, alongside the existing `procedure_uri`.

### Changed
- `wwise_waapi::WaapiClient` now refers to the **blocking** client (previously
  the async client). Async callers must use `WaapiClientAsync`.
- `prelude` re-exports both `WaapiClient` and `WaapiClientAsync`.
- All existing examples and crate-level rustdoc examples migrated to the
  blocking API.
- `tokio` dependency now pulls the `rt-multi-thread` feature (required by the
  blocking facade's owned runtime).

### Fixed
- `ak.wwise.locked` errors (string `reasons`) no longer fail to deserialize
  into `WaapiErrorDetails`; the whole `details` payload is now preserved.

## [0.1.1] - 2026-11-27

The first feature-complete release of the crate (renamed from `waapi-client` to
`wwise-waapi`): a fully typed, schema-driven client covering every WAAPI
endpoint.

### Added
- **Schema-driven typed API generation** for all 215 WAAPI endpoints (180 RPC
  functions + 35 subscription topics) across Wwise 2024.1.7 and 2025.1.12.
- **Multi-version union generation**: renamed object types are kept as aliases
  (`ObjectType::ActorMixer` and `ObjectType::PropertyContainer` share
  `class_id()`), 2024-only return fields are retained, and the latest schema is
  canonical for field requiredness.
- **Chained namespace client** mirroring WAAPI URI dot-notation
  (`client.wwise().core().object().get(...)`, `client.soundengine()`, and
  `client.core()`/`client.object()`/`client.ui()` shortcuts).
- **Typed URI enums** (`WaapiFunction`, `WaapiTopic`) plus `call_raw` /
  `subscribe_raw` escape hatches.
- **Typed domain model**: `ObjectType`, `Property`, `ObjectQuery`, `ObjectRef`,
  `WwiseObject`, `Transform`/`TransformSelect`, and hundreds of endpoint
  `*Args`/`*Options`/`*Response`/`*Payload` types.
- **Structured WAAPI error details**: `WaapiErrorKind` (typed over all 29
  WAAPI/WAMP error URIs), `WaapiErrorDetails`, and `WaapiCallError` with
  `procedure()`, `error_kind()`, and `structured_details()` accessors.
- **Typed topic subscriptions** via `subscribe_payload`, returning
  `UnboundedReceiver<Payload>` with per-topic payload structs.
- **Full Tier 1-3 domain typing** for profiler, remote, source-control,
  media-pool, debug, and UI endpoints (no more `serde_json::Value` fallbacks
  except the handful of intentionally dynamic payloads).
- **Performance optimizations**: `TCP_NODELAY`, single-pass JSON
  serialization/deserialization via `serde_json::raw_value`, batched WebSocket
  writes, and zero-allocation `Deserialize` for enums and references.
- **Rustdoc generated from WAAPI schemas** with a `WAAPI API Namespaces` sidebar
  section, plus GitHub Pages deployment.
- **14 runnable examples** and a CI workflow building on Linux/macOS/Windows.

### Changed
- Crate renamed from `waapi-client` to `wwise-waapi` (Rust crate `wwise_waapi`).
- Domain reference/query types use explicit named constructors
  (`ObjectRef::path/guid/name`, `ObjectQuery::path/id/of_type/search`,
  `SoundEngineObjectRef::name/guid/short_id`) instead of implicit string/`Into`
  conversions.
- Endpoint types use canonical `<Base>{Args,Options,Response,Payload}` names.
- Detailed endpoint tables moved from `README.md` to `docs/API_REFERENCE.md`.

### Fixed
- Correct `captureLog.itemAdded` enum values and `getPropertyInfo`
  dependency/restriction shapes matched against the official schemas.
- `getSwitch`/`getState` responses (object `return` wrapped under a top-level
  `"return"` key) now deserialize correctly.
- `ak.wwise.core.object.create` response `children` recursion typed correctly.

## [0.1.0] - 2026-10-16

Initial release: a minimal typed WAAPI client over WAMP/WebSocket.
