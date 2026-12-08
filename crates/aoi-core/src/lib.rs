#![forbid(unsafe_code)]
//! Chain-independent domain types shared by AOI applications and services.

/// A validated base58-encoded Solana public address.
///
/// This type represents public address data only. It never contains signing
/// material, private keys, or wallet credentials.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PublicAddress(String);

/// Errors returned when parsing a public address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressError {
    /// The address length is outside the supported Solana public-key range.
    InvalidLength,
    /// The address contains a character outside the Bitcoin/Solana base58 alphabet.
    InvalidCharacter,
}

impl std::fmt::Display for AddressError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLength => formatter.write_str("public address length is invalid"),
            Self::InvalidCharacter => {
                formatter.write_str("public address contains a non-base58 character")
            },
        }
    }
}

impl std::error::Error for AddressError {}

impl PublicAddress {
    /// Parses a base58 public address without performing network access.
    pub fn parse(value: impl Into<String>) -> Result<Self, AddressError> {
        let value = value.into();
        if !(32..=44).contains(&value.len()) {
            return Err(AddressError::InvalidLength);
        }
        if !value.bytes().all(|byte| {
            b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz".contains(&byte)
        }) {
            return Err(AddressError::InvalidCharacter);
        }
        Ok(Self(value))
    }

    /// Returns the public address as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::{AddressError, PublicAddress};

    #[test]
    fn accepts_a_base58_public_address() -> Result<(), AddressError> {
        let address = PublicAddress::parse("11111111111111111111111111111111")?;
        assert_eq!(address.as_str(), "11111111111111111111111111111111");
        Ok(())
    }

    #[test]
    fn rejects_invalid_length() {
        assert_eq!(
            PublicAddress::parse("short"),
            Err(AddressError::InvalidLength)
        );
    }

    #[test]
    fn rejects_non_base58_characters() {
        assert_eq!(
            PublicAddress::parse("1111111111111111111111111111111O"),
            Err(AddressError::InvalidCharacter)
        );
    }
}
