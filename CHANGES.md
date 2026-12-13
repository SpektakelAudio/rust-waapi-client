# Changelog

All notable changes to `wwise-waapi` are documented in this file.

## [0.3.1]

Fix the CI codegen-verification failure caused by an unformatted example.

### Fixed
- **`examples/create_object.rs` formatted**: the file was committed in a
  non-`rustfmt`-compliant state, so the CI step that regenerates the bindings
  and then runs `git diff --exit-code` (the generator ends with a `cargo fmt`
  pass) reported it as modified. It is now `cargo fmt`-clean.

## [0.3.0]

Seal the public variants of reference/query/value enums so construction is
forced through their named constructor functions. Mainly adding support for Wwise 2026.

### Added
- **`ObjectRef::as_str()`** and **`PlatformRef::as_str()`**: return the
  underlying string value of a reference without exposing its variants.
- **`WwiseObject::object_ref()`**: returns an `Option<ObjectRef>` identifying the
  object (preferring `Id`, then `Path`, then `Name`), so a returned object can be
  passed straight back into object references without manually rebuilding an
  `ObjectRef` from its `id`/`path`/`name` strings.
- **Wwise 2026.1.5 support**: the multi-version union now also covers Wwise
  2026.1.5, adding 11 new endpoints (`ak.wwise.core.exit`,
  `ak.wwise.core.getBackgroundTaskCount`, `ak.wwise.core.object.searchProperties`,
  `ak.wwise.core.profiler.captureLog.getItems`,
  `ak.wwise.core.profiler.exportAudioAsWav`,
  `ak.wwise.core.profiler.startReplay`, `ak.wwise.core.profiler.stopReplay`,
  `ak.wwise.mcp.getToolExamples`, `ak.wwise.ui.getAvailableThemes`,
  `ak.wwise.ui.getObjectColorPalette`, `ak.wwise.ui.loadTheme`) and 10 renamed
  `ObjectType` aliases (`Segment`, `Track`, `Transition`, `Stinger`, `Fade`,
  `TrackSequence`, `Cue`, `AudioClip`, `MidiClip`, `EventCue`).

### Changed
- **Sealed the variants of 7 reference/query/value enums** with
  `#[non_exhaustive]`: `ObjectQuery`, `ObjectRef`, `PlatformRef`, `PropertyValue`
  (hand-written) and `SoundEngineObjectRef`, `GameObjectRef`, `LanguageRef`
  (generated). Their variants can no longer be constructed or matched
  externally, so callers must use the named constructors (`ObjectQuery::path(...)`,
  `ObjectRef::id(...)`, `GameObjectRef::id(...)`, etc.). The generator now emits
  `#[non_exhaustive]` for these types, so the seal survives regeneration.
- **Renamed `ObjectRef::Guid` -> `Id`** and the `ObjectRef::guid()` constructor
  -> `ObjectRef::id()`, matching the `Id` naming used elsewhere for object IDs.
- **Collapsed `GameObjectRef` to a single `id()` constructor**: removed the
  redundant `new()` and `game_object()` constructors, which all produced the
  same `GameObjectRef::Id(u64)` value. Callers now use `GameObjectRef::id(...)`.
- **Collapsed `CoreObjectGetArgs` to one constructor per query source**: removed
  the redundant `new()`/`from()` pair and `from_waql()`/`waql()` pair. The
  mutually-exclusive query source is now set exactly once via a constructor -
  `CoreObjectGetArgs::waql(...)` (WAQL string) or `CoreObjectGetArgs::from(...)`
  (structured `ObjectQuery`) - with `transform(...)` as the only chainable
  builder. This makes overwriting the source (e.g.
  `new(s).from(u).waql(...)`) impossible.
- **Turned mutually-exclusive `oneOf` argument groups into per-option
  constructors**: `SoundengineSeekOnEventArgs` (`position` XOR `percent`),
  `CoreObjectGetPropertyAndReferenceNamesArgs` (`object` XOR `classId`), and
  `CoreObjectGetPropertyInfoArgs` (`object` XOR `classId`) previously exposed
  `new()` plus chainable builders that let callers set both alternatives at once.
  They now expose one constructor per alternative (e.g.
  `SoundengineSeekOnEventArgs::position(...)` / `::percent(...)`,
  `CoreObjectGetPropertyInfoArgs::object(...)` / `::class_id(...)`), each taking
  the fields required by that alternative. The generator detects top-level
  `oneOf` argument schemas and emits these constructors, so the fix survives
  regeneration.
- **`ObjectReturnOptions` now uses a `from_return_fields(...)` constructor**:
  removed the redundant `new()` and the chainable `return_fields(...)` /
  `return_()` builders. The return fields are now set once via
  `ObjectReturnOptions::from_return_fields([...])` (or `.basic()` for the
  `[Id, Name, Type, Path]` preset), with `platform(...)` / `language(...)` as the
  remaining chainable builders.
- **Made the internal typed plumbing crate-private**: `call_typed`,
  `call_typed_void`, and `subscribe_payload` on both `WaapiClient` and
  `WaapiClientAsync` are now `pub(crate)` instead of `pub`. They were exposed as
  implementation details used by the generated namespace clients; users should
  call the namespace methods (`client.wwise().core().object().get(...)`,
  `client.wwise().core().object().subscribe_created(...)`, etc.) or the raw
  `call`/`call_raw`/`subscribe`/`subscribe_raw` escape hatches. `subscribe_typed`
  remains public (it is a user-facing convenience, not used by the generated
  code).
- **`getPropertyInfo` now supports `objectType` and return-field options**:
  Wwise 2026 added `objectType` (a third `oneOf` alternative alongside `object`
  and `classId`) and an `optionsSchema` (`return` fields). `CoreObjectGetPropertyInfoArgs`
  now exposes `object()`, `object_type()`, and `class_id()` constructors, and
  `get_property_info` takes a `CoreObjectGetPropertyInfoOptions` argument (pass
  `Default` when calling older Wwise versions, which ignore it).

### Fixed
- **`$ref` resolution in topic payload schemas**: the generator now
  dereferences top-level `$ref` in `publishSchema` and resolves local
  `#/definitions/...` references against the shared definition files. This fixes
  the 2026 `ak.wwise.core.profiler.captureLog.itemAdded` payload, whose schema
  moved to `waapi_definitions.json#/definitions/captureLogItem`; the payload now
  correctly carries its fields (including the new `typeId`) and types
  `gameObjectId` as `GameObjectRef` again.
- **`resolve_authoring_dir` checks the system-wide library path**: the schema
  fetch script now searches `/Library/Application Support/Audiokinetic` in
  addition to `~/Library`, so it finds the Authoring definition files Wwise
  installs on macOS.
- **Response `required` fields are intersected across schema versions**: the
  generator now keeps a response field required only if every covered version
  requires it. This prevents fields added in a newer Wwise (such as
  `getProjectInfo` `platforms[].shortId` in 2026) from being emitted as
  mandatory and failing deserialization of older-version responses; such fields
  now become `Option` with a serde default.

## [0.2.1]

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

## [0.2.0]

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

## [0.1.1]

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

## [0.1.0]

Initial release: a minimal typed WAAPI client over WAMP/WebSocket.
