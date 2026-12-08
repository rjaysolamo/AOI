#![forbid(unsafe_code)]
//! Read-only Solana JSON-RPC contracts and strict response decoding.

use aoi_core::PublicAddress;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};

/// A JSON-RPC request prepared for a read-only Solana method.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RpcRequest {
    jsonrpc: &'static str,
    id: u64,
    method: &'static str,
    params: Vec<Value>,
}

impl RpcRequest {
    /// Creates a request for a supported read-only method.
    #[must_use]
    pub fn new(id: u64, method: &'static str, params: Vec<Value>) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            method,
            params,
        }
    }

    /// Encodes the request as JSON.
    pub fn encode(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Returns the request identifier.
    #[must_use]
    pub const fn id(&self) -> u64 {
        self.id
    }
}

/// Solana commitment levels supported by read-only queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Commitment {
    Processed,
    Confirmed,
    Finalized,
}

impl Commitment {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Processed => "processed",
            Self::Confirmed => "confirmed",
            Self::Finalized => "finalized",
        }
    }
}

/// Builds a `getHealth` request.
#[must_use]
pub fn get_health_request(id: u64) -> RpcRequest {
    RpcRequest::new(id, "getHealth", Vec::new())
}

/// Builds a `getSlot` request at the selected commitment.
#[must_use]
pub fn get_slot_request(id: u64, commitment: Commitment) -> RpcRequest {
    RpcRequest::new(
        id,
        "getSlot",
        vec![json!({ "commitment": commitment.as_str() })],
    )
}

/// Builds a `getBalance` request for a validated public address.
#[must_use]
pub fn get_balance_request(id: u64, address: &PublicAddress, commitment: Commitment) -> RpcRequest {
    RpcRequest::new(
        id,
        "getBalance",
        vec![
            Value::String(address.as_str().to_owned()),
            json!({ "commitment": commitment.as_str() }),
        ],
    )
}

/// Context metadata returned by Solana RPC.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RpcContext {
    pub slot: u64,
}

/// Balance response value, represented in integer lamports.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct BalanceValue {
    pub context: RpcContext,
    pub value: u64,
}

/// Structured error returned by a remote JSON-RPC server.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct RemoteRpcError {
    pub code: i64,
    pub message: String,
    #[serde(default)]
    pub data: Option<Value>,
}

/// Errors encountered while validating or decoding a JSON-RPC response.
#[derive(Debug, Clone, PartialEq)]
pub enum ResponseError {
    InvalidJson,
    InvalidVersion,
    MismatchedId,
    MissingOutcome,
    ConflictingOutcome,
    Remote(RemoteRpcError),
}

#[derive(Deserialize)]
struct RawResponse<T> {
    jsonrpc: String,
    id: u64,
    result: Option<T>,
    error: Option<RemoteRpcError>,
}

/// Decodes a response only when its protocol version and identifier match.
///
/// Responses containing both/neither `result` and `error` are rejected.
pub fn decode_response<T: DeserializeOwned>(
    body: &str,
    expected_id: u64,
) -> Result<T, ResponseError> {
    let response: RawResponse<T> =
        serde_json::from_str(body).map_err(|_| ResponseError::InvalidJson)?;

    if response.jsonrpc != "2.0" {
        return Err(ResponseError::InvalidVersion);
    }
    if response.id != expected_id {
        return Err(ResponseError::MismatchedId);
    }

    match (response.result, response.error) {
        (Some(result), None) => Ok(result),
        (None, Some(error)) => Err(ResponseError::Remote(error)),
        (None, None) => Err(ResponseError::MissingOutcome),
        (Some(_), Some(_)) => Err(ResponseError::ConflictingOutcome),
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod transport;
#[cfg(not(target_arch = "wasm32"))]
pub use transport::{
    HttpResponse, ReqwestTransport, RpcClient, RpcClientConfig, RpcError, RpcTransport,
    TransportError,
};

#[cfg(test)]
mod tests {
    use super::{
        decode_response, get_balance_request, get_health_request, get_slot_request, BalanceValue,
        Commitment, ResponseError, RpcRequest,
    };
    use aoi_core::PublicAddress;
    use serde_json::json;

    #[test]
    fn encodes_health_request() -> Result<(), Box<dyn std::error::Error>> {
        let encoded: serde_json::Value = serde_json::from_str(&get_health_request(7).encode()?)?;
        assert_eq!(
            encoded,
            json!({"jsonrpc":"2.0","id":7,"method":"getHealth","params":[]})
        );
        Ok(())
    }

    #[test]
    fn builds_slot_request_with_commitment() -> Result<(), Box<dyn std::error::Error>> {
        let encoded: serde_json::Value =
            serde_json::from_str(&get_slot_request(3, Commitment::Finalized).encode()?)?;
        assert_eq!(encoded["params"][0]["commitment"], "finalized");
        Ok(())
    }

    #[test]
    fn builds_balance_request_from_validated_address() -> Result<(), Box<dyn std::error::Error>> {
        let address = PublicAddress::parse("11111111111111111111111111111111")?;
        let encoded: serde_json::Value = serde_json::from_str(
            &get_balance_request(4, &address, Commitment::Confirmed).encode()?,
        )?;
        assert_eq!(encoded["method"], "getBalance");
        assert_eq!(encoded["params"][0], address.as_str());
        assert_eq!(encoded["params"][1]["commitment"], "confirmed");
        Ok(())
    }

    #[test]
    fn decodes_balance_as_integer_lamports() -> Result<(), ResponseError> {
        let response =
            r#"{"jsonrpc":"2.0","id":9,"result":{"context":{"slot":42},"value":123456}}"#;
        let balance: BalanceValue = decode_response(response, 9)?;
        assert_eq!(balance.context.slot, 42);
        assert_eq!(balance.value, 123456);
        Ok(())
    }

    #[test]
    fn rejects_mismatched_request_identifier() {
        let response = r#"{"jsonrpc":"2.0","id":10,"result":42}"#;
        assert_eq!(
            decode_response::<u64>(response, 9),
            Err(ResponseError::MismatchedId)
        );
    }

    #[test]
    fn rejects_invalid_protocol_version() {
        let response = r#"{"jsonrpc":"1.0","id":9,"result":42}"#;
        assert_eq!(
            decode_response::<u64>(response, 9),
            Err(ResponseError::InvalidVersion)
        );
    }

    #[test]
    fn rejects_missing_result_and_error() {
        let response = r#"{"jsonrpc":"2.0","id":9}"#;
        assert_eq!(
            decode_response::<u64>(response, 9),
            Err(ResponseError::MissingOutcome)
        );
    }

    #[test]
    fn propagates_remote_rpc_error() {
        let response =
            r#"{"jsonrpc":"2.0","id":9,"error":{"code":-32005,"message":"Node is unhealthy"}}"#;
        assert_eq!(
            decode_response::<u64>(response, 9),
            Err(ResponseError::Remote(super::RemoteRpcError {
                code: -32005,
                message: "Node is unhealthy".to_owned(),
                data: None,
            }))
        );
    }

    #[test]
    fn request_identifier_is_preserved() {
        let request = RpcRequest::new(88, "getHealth", Vec::new());
        assert_eq!(request.id(), 88);
    }
}
