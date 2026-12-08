# AGENTS.md

Rust client library for the Wwise Authoring API (WAAPI) over WAMP/WebSocket.

## Quick commands

```bash
cargo build
cargo test                              # runs unit, roundtrip, and live Wwise sequence tests
cargo test --test typed_api_roundtrip   # offline serialization/deserialization tests only
cargo test --test wwise_sequences       # live sequence tests (requires Wwise open with a project on 127.0.0.1:8080)
cargo test <test_name>
cargo run --example get_info            # requires Wwise running with WAAPI on 127.0.0.1:8080
cargo run --example register_and_post_event  # requires Wwise running with WAAPI and event "Play_EventTestSound"
RUST_LOG=info cargo run --example get_info
```

## Layout

- `src/wamp/` — Private, minimal WAMP v2 client (JSON/WebSocket only). Not a submodule.
- `src/waapi_client.rs` — `WaapiClientAsync` wraps `WampClient` (async engine); default URL is `ws://127.0.0.1:8080/waapi`.
- `src/blocking.rs` — `WaapiClient` (blocking facade owning a `tokio::runtime::Runtime` + `WaapiClientAsync`) and `BlockingReceiver`.
- `src/types.rs` — Re-exports of `serde_json::Value`/`Map` for convenience.
- `src/waapi_function_api.rs` / `src/waapi_topics_api.rs` — Auto-generated const strings (`ak::...`) and typed URI enums (`WaapiFunction` / `WaapiTopic`) for all WAAPI RPC endpoints and subscription topics.
- `src/api/` — Hand-written helper types (`primitives.rs` — canonical home for `ChildObject`, `ListMode`, `ObjectRef`, `OnNameConflict`, `PlatformRef`, `Position`, `PropertyValue`, `Vector3`) and generated typed bindings (`generated/`, including `ObjectType` and `Property` from `WObjects.xml`, shared `primitives.rs`, endpoint modules under `ak/`, chained async namespace clients in `clients.rs`, and chained blocking namespace clients in `blocking_clients.rs`).
- `tools/generator/` & `tools/overrides.json` — Modular schema-driven typed API generator (`config.py`, `schema_loader.py`, `type_mapper.py`, `rust_emitter.py`, `client_emitter.py`) invoked by `tools/generate_typed_api.py`, plus externalized schema overrides in `tools/overrides.json`.
- `tests/wwise_sequences.rs` & `tests/sequences/` — End-to-end WAAPI command sequence tests against a live Wwise instance. Every sequence test must start with `let _guard = sequence_lock().await;` (from `tests/sequences/mod.rs`): Wwise has a single global undo stack and transport list, so live tests are serialized through a shared `tokio::sync::Mutex`.

## Important patterns

- `wwise_waapi::WaapiClient` is **blocking by default** (owns an internal multi-thread `tokio` runtime). `WaapiClient::connect()`, `WaapiClient::connect_to(url)`, and `WaapiClient::new(Option<&str>)` are synchronous and return `WaapiResult<WaapiClient>`; every chained method and `subscribe_*` returns synchronously (no `.await`), and topic payloads arrive via `BlockingReceiver::recv()`.
- `wwise_waapi::WaapiClientAsync` is the **async** client (opt-in): `WaapiClientAsync::connect().await`, all methods `.await`, topic payloads via `tokio::sync::mpsc::UnboundedReceiver`. Both are always compiled (no feature flags). Blocking methods panic if invoked inside an async context (use `WaapiClientAsync` there).
- Always call `client.shutdown()` (blocking) / `client.shutdown().await` (async) before dropping; `Drop` prints a warning if you do not.
- `wwise_waapi::prelude::*` re-exports common client, query, object, property, and SoundEngine types for single-line imports (including both `WaapiClient` and `WaapiClientAsync`).
- `client.call(WaapiFunction, Option<serde_json::Value>, Option<serde_json::Value>) -> WaapiResult<serde_json::Value>` and `client.subscribe(WaapiTopic, Option<serde_json::Value>)` take typed URI enums (whose `.as_str()` returns the `ak::...` `&str` constants). Use `call_raw` / `subscribe_raw` if a raw `&str` URI is needed.
- The typed API exposes a chained namespace hierarchy on `WaapiClient`/`WaapiClientAsync` (`client.ak().wwise()...` plus `client.wwise()`, `client.core()`, `client.object()`, `client.ui()`, and `client.soundengine()` shortcuts) that mirrors WAAPI URI dot-notation (e.g. `ak.wwise.core.object.get` → `client.object().get(...)` or `client.wwise().core().object().get(...)` with types in `api::ak::wwise::core::object`). Namespace client structs take `&self` (`Copy`). Each module exports canonical `<Base>{Args,Options,Response,Payload}` types (`CoreObjectGetArgs`, `CoreObjectGetOptions`, `CoreObjectGetResponse`), and domain reference/query types use explicit named constructors (`ObjectRef::path/id/name`, `ObjectQuery::path/id/of_type/search`, `CoreObjectGetArgs::waql`, `SoundEngineObjectRef::name/guid/short_id`, `GameObjectRef::id`, `PlatformRef::name/guid`, `LanguageRef::name/guid`, `CoreObjectSetArgs::from_item`). Each method delegates to the async engine's `call_typed` / `call_typed_void` / `subscribe_typed` using `WaapiFunction` / `WaapiTopic`.
- Topics have generated payload structs (`<Base>Payload`) and `subscribe_*` chained methods returning `WaapiResult<(u64, UnboundedReceiver<Payload>)>` (async) or `WaapiResult<(u64, BlockingReceiver<Payload>)>` (blocking); these delegate to `subscribe_payload<Options, Payload>`, which deserializes each `event.kwargs` into the payload (skipping malformed events with a warning).
- `pub use serde_json;` is re-exported from the crate root, so `wwise_waapi::serde_json::json!` works without an explicit `serde_json` dependency.
- `wwise_waapi::json!` is also exported directly for the same purpose (it delegates to `serde_json::json!`).

## Regenerating the WAAPI bindings

Requires Wwise running with WAAPI enabled and the Python `waapi-client` package installed.

```bash
python tools/get_waapi_definitions.py  # writes tools/waapi_schemas/<version>/
python tools/generate_waapi_uri.py    # overwrites src/waapi_function_api.rs and src/waapi_topics_api.rs
python tools/generate_typed_api.py    # overwrites src/api/generated/
cargo build && cargo test
```

Both `generate_waapi_uri.py` and `generate_typed_api.py` read the versioned schemas in `tools/waapi_schemas/<version>/` offline (no running Wwise instance needed once schemas are fetched). They generate a **union** across every version directory present (currently `2024.1.7/` + `2025.1.12/` + `2026.1.5/`), producing a single API that serves all versions: renamed object types are kept as aliases (`ObjectType::ActorMixer` and `ObjectType::PropertyContainer` share `class_id()` `524304`), 2024-only return fields are retained, and response `required` lists are intersected across versions (a response field is required only if every version requires it) while field existence and types stay canonical to the latest version. To add a new version, fetch its schemas into a new `tools/waapi_schemas/<version>/` directory and re-run both generators.
