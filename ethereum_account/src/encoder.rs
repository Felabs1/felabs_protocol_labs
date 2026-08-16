use alloy_primitives::{Address, B256, U256};

/// Encodes a uint256 value into a 32-byte ABI word (left-padded)
pub fn encode_uint256(value: U256) -> [u8; 32] {
    value.to_be_bytes()
}

/// Encodes an address into a 32-byte ABI word (left-padded)
/// An address is 20 bytes, so we pad 12 zero bytes on the left

pub fn encode_address(addr: Address) -> [u8; 32] {
    let mut encoded = [0u8; 32];
    // Address is 20 bytes, place it at bytes 12..32
    encoded[12..32].copy_from_slice(addr.as_slice());
    encoded
}

/// Encodes a boolean into a 32-byte ABI word (left-padded)

pub fn encode_bool(value: bool) -> [u8; 32] {
    let mut encoded = [0u8; 32];
    if value {
        encoded[31] = 1
    }

    encoded
}

/// Encodes a bytes32 value into a 32-byte ABI word (right-padded)
/// bytes32 is already 32 bytes, so no padding needed
pub fn encode_bytes32(value: B256) -> [u8; 32] {
    value.0
}

/// Encodes multiple ABI words into a single byte vector
pub fn encode_static(words: &[[u8; 32]]) -> Vec<u8> {
    let mut result = Vec::with_capacity(words.len() * 32);

    for word in words {
        result.extend_from_slice(word);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_encode_uint256() {
        let value = U256::from(255);
        let encoded = encode_uint256(value);
        // 255 = 0xff, should be left-padded to 32 bytes
        assert_eq!(encoded[31], 0xff);
        assert_eq!(encoded[0], 0x00);
    }

    #[test]
    fn test_encode_address() {
        let addr = Address::from_str("0x1234567890abcdef1234567890abcdef12345678").unwrap();
        let encoded = encode_address(addr);
        // First 12 bytes should be zeros (left-padding)
        assert_eq!(&encoded[0..12], &[0u8; 12]);
        // Last 20 bytes should be the address
        assert_eq!(&encoded[12..32], addr.as_slice());
    }

    #[test]
    fn test_encode_bool() {
        let true_encoded = encode_bool(true);
        let false_encoded = encode_bool(false);

        assert_eq!(true_encoded[31], 1);
        assert_eq!(false_encoded[31], 0);
        // All other bytes should be zero
        assert_eq!(true_encoded[0], 0);
    }

    #[test]
    fn test_encode_multiple() {
        let value = U256::from(1);
        let addr = Address::from_str("0x0000000000000000000000000000000000000001").unwrap();
        let flag = true;

        let words = vec![
            encode_uint256(value),
            encode_address(addr),
            encode_bool(flag),
        ];

        let encoded = encode_static(&words);
        // 3 words * 32 bytes = 96 bytes total
        assert_eq!(encoded.len(), 96);
    }

    #[test]
    fn test_matches_cast_output() {
        use std::str::FromStr;

        let value = U256::from(255);
        let addr = Address::from_str("0x1234567890abcdef1234567890abcdef12345678").unwrap();
        let flag = true;

        let words = vec![
            encode_uint256(value),
            encode_address(addr),
            encode_bool(flag),
        ];

        let encoded = encode_static(&words);

        // Convert to hex string for comparison
        let hex_string = encoded
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();

        let expected = "00000000000000000000000000000000000000000000000000000000000000ff0000000000000000000000001234567890abcdef1234567890abcdef123456780000000000000000000000000000000000000000000000000000000000000001";

        assert_eq!(hex_string, expected);
    }
}
