//! Blocking (synchronous) client for the Wwise Authoring API (WAAPI).
//!
//! [`WaapiClient`] is the default client type. It owns a tokio runtime internally
//! and exposes every WAAPI call, subscription, and namespace method as a plain
//! blocking function. This is the recommended entry point for scripts, CLIs, and
//! applications that do not need fine-grained async control.
//!
//! For the underlying async engine, see [`crate::WaapiClientAsync`].

use serde_json::Value;
use tokio::sync::mpsc;

use crate::waapi_client::{Event, WaapiClientAsync, WaapiResult};
use crate::waapi_function_api::WaapiFunction;
use crate::waapi_topics_api::WaapiTopic;

/// Blocking, synchronous client for the Wwise Authoring API (WAAPI).
///
/// Owns a tokio runtime and an underlying [`WaapiClientAsync`]; every method
/// blocks the calling thread until the WAAPI round-trip completes. Topic
/// subscriptions keep flowing on the runtime's worker threads between calls, so
/// no dedicated thread is required.
///
/// # Panics
///
/// Methods panic if called from within an async context (e.g. inside
/// `tokio::spawn` or an `async fn`), because they use [`tokio::runtime::Runtime::block_on`].
/// Use [`WaapiClientAsync`] there instead.
pub struct WaapiClient {
    runtime: tokio::runtime::Runtime,
    client: WaapiClientAsync,
}

impl WaapiClient {
    /// Connect to WAAPI on the default local endpoint (`ws://127.0.0.1:8080/waapi`).
    pub fn connect() -> WaapiResult<Self> {
        Self::new(None)
    }

    /// Connect to WAAPI at a custom WebSocket URL (`ws://host:port/waapi`) or `host:port`.
    pub fn connect_to(url: &str) -> WaapiResult<Self> {
        Self::new(Some(url))
    }

    /// Connect to WAAPI.
    ///
    /// `url` may be a full WebSocket URI (`ws://host:port/waapi`) or just
    /// `host:port`, in which case `ws://host:port/waapi` is used.
    /// Defaults to `ws://127.0.0.1:8080/waapi`.
    pub fn new(url: Option<&str>) -> WaapiResult<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .map_err(|e| crate::waapi_client::WaapiError::Connection(e.to_string()))?;
        let client = runtime.block_on(WaapiClientAsync::new(url))?;
        Ok(Self { runtime, client })
    }

    /// Borrow the underlying asynchronous client, for interoperating with async code.
    pub fn async_client(&self) -> &WaapiClientAsync {
        &self.client
    }

    /// WAAPI call using a known [`WaapiFunction`] and raw JSON arguments/options.
    pub fn call(
        &self,
        uri: WaapiFunction,
        args: Option<Value>,
        options: Option<Value>,
    ) -> WaapiResult<Value> {
        self.runtime.block_on(self.client.call(uri, args, options))
    }

    /// Low-level WAAPI call taking a raw URI string.
    pub fn call_raw(
        &self,
        uri: &str,
        args: Option<Value>,
        options: Option<Value>,
    ) -> WaapiResult<Value> {
        self.runtime
            .block_on(self.client.call_raw(uri, args, options))
    }

    /// Type-safe WAAPI call.
    pub(crate) fn call_typed<Args, Options, Response>(
        &self,
        uri: WaapiFunction,
        args: Option<Args>,
        options: Option<Options>,
    ) -> WaapiResult<Response>
    where
        Args: serde::Serialize,
        Options: serde::Serialize,
        Response: serde::de::DeserializeOwned,
    {
        self.runtime
            .block_on(self.client.call_typed(uri, args, options))
    }

    /// Type-safe WAAPI call that discards the response.
    pub(crate) fn call_typed_void<Args, Options>(
        &self,
        uri: WaapiFunction,
        args: Option<Args>,
        options: Option<Options>,
    ) -> WaapiResult<()>
    where
        Args: serde::Serialize,
        Options: serde::Serialize,
    {
        self.runtime
            .block_on(self.client.call_typed_void(uri, args, options))
    }

    /// Subscribe to a known [`WaapiTopic`] with optional subscription options.
    pub fn subscribe(
        &self,
        topic: WaapiTopic,
        options: Option<Value>,
    ) -> WaapiResult<(u64, BlockingReceiver<Event>)> {
        let (id, rx) = self
            .runtime
            .block_on(self.client.subscribe(topic, options))?;
        Ok((id, BlockingReceiver(rx)))
    }

    /// Low-level WAAPI topic subscription taking a raw topic string.
    pub fn subscribe_raw(
        &self,
        topic: &str,
        options: Option<Value>,
    ) -> WaapiResult<(u64, BlockingReceiver<Event>)> {
        let (id, rx) = self
            .runtime
            .block_on(self.client.subscribe_raw(topic, options))?;
        Ok((id, BlockingReceiver(rx)))
    }

    /// Type-safe WAAPI subscription.
    pub fn subscribe_typed<Options>(
        &self,
        topic: WaapiTopic,
        options: Option<Options>,
    ) -> WaapiResult<(u64, BlockingReceiver<Event>)>
    where
        Options: serde::Serialize,
    {
        let (id, rx) = self
            .runtime
            .block_on(self.client.subscribe_typed(topic, options))?;
        Ok((id, BlockingReceiver(rx)))
    }

    /// Type-safe WAAPI subscription that deserializes each event into a typed payload.
    pub(crate) fn subscribe_payload<Options, Payload>(
        &self,
        topic: WaapiTopic,
        options: Option<Options>,
    ) -> WaapiResult<(u64, BlockingReceiver<Payload>)>
    where
        Options: serde::Serialize,
        Payload: serde::de::DeserializeOwned + Send + 'static,
    {
        let (id, rx) = self
            .runtime
            .block_on(self.client.subscribe_payload(topic, options))?;
        Ok((id, BlockingReceiver(rx)))
    }

    /// Unsubscribe from a previously subscribed topic.
    pub fn unsubscribe(&self, subscription_id: u64) -> WaapiResult<()> {
        self.runtime
            .block_on(self.client.unsubscribe(subscription_id))
    }

    /// Gracefully close the WAMP session.
    pub fn shutdown(self) -> WaapiResult<()> {
        let Self { runtime, client } = self;
        runtime.block_on(client.shutdown())
    }
}

/// Blocking receiver of subscription events/payloads.
///
/// Wraps a tokio [`mpsc::UnboundedReceiver`]; [`BlockingReceiver::recv`] blocks the
/// calling thread until the next value arrives or the channel is closed.
pub struct BlockingReceiver<T>(pub(crate) mpsc::UnboundedReceiver<T>);

impl<T> BlockingReceiver<T> {
    /// Block until the next value arrives, or return `None` if the channel is closed.
    pub fn recv(&mut self) -> Option<T> {
        self.0.blocking_recv()
    }

    /// Attempt to return a pending value immediately without blocking.
    pub fn try_recv(&mut self) -> Result<T, mpsc::error::TryRecvError> {
        self.0.try_recv()
    }

    /// Consume this wrapper and return the underlying [`mpsc::UnboundedReceiver`].
    pub fn into_inner(self) -> mpsc::UnboundedReceiver<T> {
        self.0
    }
}
