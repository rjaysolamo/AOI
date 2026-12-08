use crate::{
    decode_response, get_balance_request, get_health_request, get_slot_request, BalanceValue,
    Commitment, ResponseError, RpcRequest,
};
use aoi_core::PublicAddress;
use serde::de::DeserializeOwned;
use std::{future::Future, pin::Pin, time::Duration};

const MAX_RETRIES: u8 = 5;
const MAX_RESPONSE_BYTES: usize = 1_048_576;
const MAX_TIMEOUT: Duration = Duration::from_secs(60);
const MIN_TIMEOUT: Duration = Duration::from_millis(100);

/// A bounded HTTP response returned by an RPC transport.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Transport-level failures. Messages must not include credentials or request headers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransportError {
    Request(String),
    ResponseTooLarge,
}

/// Boxed future returned by an RPC transport implementation.
pub type TransportFuture<'a> =
    Pin<Box<dyn Future<Output = Result<HttpResponse, TransportError>> + Send + 'a>>;

/// Minimal HTTP boundary, allowing deterministic mock transports in tests.
pub trait RpcTransport: Send + Sync {
    fn post<'a>(&'a self, endpoint: &'a str, body: String) -> TransportFuture<'a>;
}

/// Configuration for a read-only RPC client.
#[derive(Debug, Clone)]
pub struct RpcClientConfig {
    pub timeout: Duration,
    pub max_retries: u8,
    pub retry_delay: Duration,
    pub max_response_bytes: usize,
}

impl Default for RpcClientConfig {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(10),
            max_retries: 2,
            retry_delay: Duration::from_millis(200),
            max_response_bytes: MAX_RESPONSE_BYTES,
        }
    }
}

/// Errors returned by the RPC client.
#[derive(Debug, Clone, PartialEq)]
pub enum RpcError {
    InvalidEndpoint,
    InvalidConfig,
    Encode,
    Transport(TransportError),
    HttpStatus(u16),
    ResponseTooLarge,
    InvalidUtf8,
    Decode(ResponseError),
}

/// Reqwest-backed transport using TLS validation and bounded response reads.
pub struct ReqwestTransport {
    client: reqwest::Client,
    max_response_bytes: usize,
}

impl ReqwestTransport {
    fn new(timeout: Duration, max_response_bytes: usize) -> Result<Self, RpcError> {
        let client = reqwest::Client::builder()
            .timeout(timeout)
            .https_only(false)
            .build()
            .map_err(|_| RpcError::InvalidConfig)?;
        Ok(Self {
            client,
            max_response_bytes,
        })
    }
}

impl RpcTransport for ReqwestTransport {
    fn post<'a>(&'a self, endpoint: &'a str, body: String) -> TransportFuture<'a> {
        Box::pin(async move {
            let mut response = self
                .client
                .post(endpoint)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body)
                .send()
                .await
                .map_err(|_| TransportError::Request("HTTP request failed".to_owned()))?;

            let status = response.status().as_u16();
            if response
                .content_length()
                .is_some_and(|size| size > self.max_response_bytes as u64)
            {
                return Err(TransportError::ResponseTooLarge);
            }

            let mut body = Vec::new();
            while let Some(chunk) = response
                .chunk()
                .await
                .map_err(|_| TransportError::Request("HTTP response read failed".to_owned()))?
            {
                let new_len = body
                    .len()
                    .checked_add(chunk.len())
                    .ok_or(TransportError::ResponseTooLarge)?;
                if new_len > self.max_response_bytes {
                    return Err(TransportError::ResponseTooLarge);
                }
                body.extend_from_slice(&chunk);
            }
            Ok(HttpResponse { status, body })
        })
    }
}

/// Read-only Solana JSON-RPC client with bounded retries and request timeouts.
pub struct RpcClient<T> {
    endpoint: String,
    transport: T,
    config: RpcClientConfig,
}

impl RpcClient<ReqwestTransport> {
    /// Creates a client for an HTTP(S) endpoint.
    pub fn new(endpoint: impl Into<String>, config: RpcClientConfig) -> Result<Self, RpcError> {
        let endpoint = endpoint.into();
        let parsed = reqwest::Url::parse(&endpoint).map_err(|_| RpcError::InvalidEndpoint)?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
            return Err(RpcError::InvalidEndpoint);
        }
        validate_config(&config)?;
        let transport = ReqwestTransport::new(config.timeout, config.max_response_bytes)?;
        Ok(Self {
            endpoint,
            transport,
            config,
        })
    }
}

impl<T: RpcTransport> RpcClient<T> {
    /// Constructs a client with an injected transport, primarily for tests.
    pub fn with_transport(
        endpoint: impl Into<String>,
        transport: T,
        config: RpcClientConfig,
    ) -> Result<Self, RpcError> {
        let endpoint = endpoint.into();
        let parsed = reqwest::Url::parse(&endpoint).map_err(|_| RpcError::InvalidEndpoint)?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
            return Err(RpcError::InvalidEndpoint);
        }
        validate_config(&config)?;
        Ok(Self {
            endpoint,
            transport,
            config,
        })
    }

    /// Sends a read-only JSON-RPC request and validates its response.
    pub async fn call<R: DeserializeOwned>(&self, request: &RpcRequest) -> Result<R, RpcError> {
        let body = request.encode().map_err(|_| RpcError::Encode)?;
        for attempt in 0..=self.config.max_retries {
            let response = self.transport.post(&self.endpoint, body.clone()).await;
            match response {
                Err(TransportError::ResponseTooLarge) => return Err(RpcError::ResponseTooLarge),
                Err(_) if attempt < self.config.max_retries => {
                    self.pause(attempt).await;
                }
                Err(error) => return Err(RpcError::Transport(error)),
                Ok(response) if response.body.len() > self.config.max_response_bytes => {
                    return Err(RpcError::ResponseTooLarge);
                }
                Ok(response)
                    if should_retry(response.status) && attempt < self.config.max_retries =>
                {
                    self.pause(attempt).await;
                }
                Ok(response) if !(200..300).contains(&response.status) => {
                    return Err(RpcError::HttpStatus(response.status));
                }
                Ok(response) => {
                    let body =
                        String::from_utf8(response.body).map_err(|_| RpcError::InvalidUtf8)?;
                    return decode_response(&body, request.id()).map_err(RpcError::Decode);
                }
            }
        }
        Err(RpcError::InvalidConfig)
    }

    /// Queries the node's health endpoint.
    pub async fn get_health(&self, id: u64) -> Result<String, RpcError> {
        self.call(&get_health_request(id)).await
    }

    /// Queries the current slot at the requested commitment.
    pub async fn get_slot(&self, id: u64, commitment: Commitment) -> Result<u64, RpcError> {
        self.call(&get_slot_request(id, commitment)).await
    }

    /// Queries a public address balance in integer lamports.
    pub async fn get_balance(
        &self,
        id: u64,
        address: &PublicAddress,
        commitment: Commitment,
    ) -> Result<BalanceValue, RpcError> {
        self.call(&get_balance_request(id, address, commitment))
            .await
    }

    async fn pause(&self, attempt: u8) {
        let multiplier = 1_u32 << attempt;
        tokio::time::sleep(self.config.retry_delay.saturating_mul(multiplier)).await;
    }
}

fn validate_config(config: &RpcClientConfig) -> Result<(), RpcError> {
    if !(MIN_TIMEOUT..=MAX_TIMEOUT).contains(&config.timeout)
        || config.max_retries > MAX_RETRIES
        || config.retry_delay > Duration::from_secs(5)
        || config.max_response_bytes == 0
        || config.max_response_bytes > MAX_RESPONSE_BYTES
    {
        return Err(RpcError::InvalidConfig);
    }
    Ok(())
}

const fn should_retry(status: u16) -> bool {
    status == 429 || (status >= 500 && status <= 599)
}

#[cfg(test)]
mod tests {
    use super::{
        HttpResponse, RpcClient, RpcClientConfig, RpcError, RpcTransport, TransportError,
        TransportFuture,
    };
    use crate::get_health_request;
    use std::{collections::VecDeque, sync::Mutex};

    struct MockTransport {
        responses: Mutex<VecDeque<Result<HttpResponse, TransportError>>>,
        calls: Mutex<usize>,
    }

    impl MockTransport {
        fn new(responses: Vec<Result<HttpResponse, TransportError>>) -> Self {
            Self {
                responses: Mutex::new(responses.into()),
                calls: Mutex::new(0),
            }
        }

        fn calls(&self) -> Result<usize, RpcError> {
            self.calls
                .lock()
                .map(|calls| *calls)
                .map_err(|_| RpcError::InvalidConfig)
        }
    }

    impl RpcTransport for MockTransport {
        fn post<'a>(&'a self, _endpoint: &'a str, _body: String) -> TransportFuture<'a> {
            Box::pin(async move {
                let mut calls = self
                    .calls
                    .lock()
                    .map_err(|_| TransportError::Request("mock lock failed".to_owned()))?;
                *calls += 1;
                drop(calls);
                match self
                    .responses
                    .lock()
                    .map_err(|_| TransportError::Request("mock lock failed".to_owned()))?
                    .pop_front()
                {
                    Some(response) => response,
                    None => Err(TransportError::Request("no mock response".to_owned())),
                }
            })
        }
    }

    fn response(status: u16, body: &str) -> Result<HttpResponse, TransportError> {
        Ok(HttpResponse {
            status,
            body: body.as_bytes().to_vec(),
        })
    }

    fn config(retries: u8) -> RpcClientConfig {
        RpcClientConfig {
            timeout: std::time::Duration::from_secs(1),
            max_retries: retries,
            retry_delay: std::time::Duration::ZERO,
            max_response_bytes: 1024,
        }
    }

    #[tokio::test]
    async fn returns_decoded_health_result() -> Result<(), RpcError> {
        let transport = MockTransport::new(vec![response(
            200,
            r#"{"jsonrpc":"2.0","id":1,"result":"ok"}"#,
        )]);
        let client = RpcClient::with_transport("https://rpc.example", transport, config(0))?;
        assert_eq!(client.get_health(1).await?, "ok");
        Ok(())
    }

    #[tokio::test]
    async fn retries_server_errors_within_limit() -> Result<(), RpcError> {
        let transport = MockTransport::new(vec![
            response(503, "unavailable"),
            response(200, r#"{"jsonrpc":"2.0","id":2,"result":"ok"}"#),
        ]);
        let client = RpcClient::with_transport("https://rpc.example", transport, config(1))?;
        assert_eq!(client.get_health(2).await?, "ok");
        assert_eq!(client.transport.calls()?, 2);
        Ok(())
    }

    #[tokio::test]
    async fn does_not_retry_client_errors() -> Result<(), RpcError> {
        let transport = MockTransport::new(vec![response(400, "bad request")]);
        let client = RpcClient::with_transport("https://rpc.example", transport, config(3))?;
        assert_eq!(client.get_health(3).await, Err(RpcError::HttpStatus(400)));
        assert_eq!(client.transport.calls()?, 1);
        Ok(())
    }

    #[tokio::test]
    async fn rejects_oversized_mock_response() -> Result<(), RpcError> {
        let transport = MockTransport::new(vec![response(200, &"x".repeat(1025))]);
        let client = RpcClient::with_transport("https://rpc.example", transport, config(0))?;
        assert_eq!(client.get_health(4).await, Err(RpcError::ResponseTooLarge));
        Ok(())
    }

    #[test]
    fn rejects_unbounded_retry_configuration() {
        let transport = MockTransport::new(Vec::new());
        assert!(matches!(
            RpcClient::with_transport("https://rpc.example", transport, config(6)),
            Err(RpcError::InvalidConfig)
        ));
    }
}
