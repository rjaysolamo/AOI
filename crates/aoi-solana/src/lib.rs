#![forbid(unsafe_code)]
//! Read-only Solana JSON-RPC contracts and strict response decoding.

use anyhow::{anyhow, bail, ensure, Context, Result};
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
    fn new(id: u64, method: &'static str, params: Vec<Value>) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            method,
            params,
        }
    }

    /// Encodes the request as JSON.
    pub fn encode(&self) -> Result<String> {
        serde_json::to_string(self).context("failed to encode Solana RPC request")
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
pub fn decode_response<T: DeserializeOwned>(body: &str, expected_id: u64) -> Result<T> {
    let response: RawResponse<T> =
        serde_json::from_str(body).context("invalid Solana JSON-RPC response JSON")?;

    ensure!(response.jsonrpc == "2.0", "invalid JSON-RPC version");
    ensure!(
        response.id == expected_id,
        "JSON-RPC request identifier mismatch"
    );

    match (response.result, response.error) {
        (Some(result), None) => Ok(result),
        (None, Some(error)) => Err(anyhow!(
            "Solana RPC error {}: {}",
            error.code,
            error.message
        )),
        (None, None) => bail!("JSON-RPC response is missing both result and error"),
        (Some(_), Some(_)) => bail!("JSON-RPC response contains both result and error"),
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod transport;
#[cfg(not(target_arch = "wasm32"))]
pub use transport::{HttpResponse, ReqwestTransport, RpcClient, RpcClientConfig, RpcTransport};

#[cfg(test)]
mod tests {
    use super::{
        decode_response, get_balance_request, get_health_request, get_slot_request, BalanceValue,
        Commitment, RpcRequest,
    };
    use anyhow::Result;
    use aoi_core::PublicAddress;
    use serde_json::json;

    #[test]
    fn encodes_health_request() -> Result<()> {
        let encoded: serde_json::Value = serde_json::from_str(&get_health_request(7).encode()?)?;
        assert_eq!(
            encoded,
            json!({"jsonrpc":"2.0","id":7,"method":"getHealth","params":[]})
        );
        Ok(())
    }

    #[test]
    fn builds_slot_request_with_commitment() -> Result<()> {
        let encoded: serde_json::Value =
            serde_json::from_str(&get_slot_request(3, Commitment::Finalized).encode()?)?;
        assert_eq!(encoded["params"][0]["commitment"], "finalized");
        Ok(())
    }

    #[test]
    fn builds_balance_request_from_validated_address() -> Result<()> {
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
    fn decodes_balance_as_integer_lamports() -> Result<()> {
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
        assert!(decode_response::<u64>(response, 9).is_err());
    }

    #[test]
    fn rejects_invalid_protocol_version() {
        let response = r#"{"jsonrpc":"1.0","id":9,"result":42}"#;
        assert!(decode_response::<u64>(response, 9).is_err());
    }

    #[test]
    fn rejects_missing_result_and_error() {
        let response = r#"{"jsonrpc":"2.0","id":9}"#;
        assert!(decode_response::<u64>(response, 9).is_err());
    }

    #[test]
    fn propagates_remote_rpc_error() {
        let response = r#"{"jsonrpc":"2.0","id":9,"error":{"code":-32005,"message":"Node is unhealthy"}}"#;
        let result = decode_response::<u64>(response, 9);
        assert!(result.is_err_and(|error| {
            error.to_string().contains("-32005")
                && error.to_string().contains("Node is unhealthy")
        }));
    }

    #[test]
    fn request_identifier_is_preserved() {
        let request = RpcRequest::new(88, "getHealth", Vec::new());
        assert_eq!(request.id(), 88);
    }
}
