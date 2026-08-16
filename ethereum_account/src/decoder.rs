use alloy_primitives::{Address, U256, B256};

/// Decodes a uint256 from a 32-byte ABI word
pub fn decode_uint256(data: &[u8]) -> U256 {
    U256::from_be_slice(&data[0..32])
}

/// Decodes an address from a 32-byte ABI word
/// The address is in the last 20 bytes
pub fn decode_address(data: &[u8]) -> Address {
    Address::from_slice(&data[12..32])
}

/// Decodes a boolean from a 32-byte ABI word
pub fn decode_bool(data: &[u8]) -> bool {
    data[31] == 1
}


/// Decodes a bytes32 from a 32-byte ABI word
pub fn decode_bytes32(data: &[u8]) -> B256 {
    B256::from_slice(&data[0..32])
}



/// Decodes a dynamic string from ABI-encoded data
/// 
/// # Arguments
/// * `data` - The full ABI-encoded byte array
/// * `offset` - The byte offset where the offset-pointer is located in the head
/// 
/// # Returns
/// The decoded string

pub fn decode_string(data: &[u8], offset: usize) -> String {
    // Step 1: Read the offset pointer from the head
    let data_offset = decode_uint256(&data[offset..offset + 32]);
    let data_start: usize = data_offset.as_limbs()[0] as usize;
    
    // Step 2: Read the length at the tail position
    let length = decode_uint256(&data[data_start..data_start + 32]);
    let len: usize = length.as_limbs()[0] as usize;
    
    // Step 3: Read the actual string bytes (right after the length)
    let string_start = data_start + 32;
    let string_bytes = &data[string_start..string_start + len];
    
    String::from_utf8(string_bytes.to_vec()).unwrap_or_default()
}

/// Decodes dynamic bytes from ABI-encoded data
pub fn decode_bytes(data: &[u8], offset: usize) -> Vec<u8> {
    let data_offset = decode_uint256(&data[offset..offset + 32]);
    let data_start: usize = data_offset.as_limbs()[0] as usize;
    
    let length = decode_uint256(&data[data_start..data_start + 32]);
    let len: usize = length.as_limbs()[0] as usize;
    
    let bytes_start = data_start + 32;
    data[bytes_start..bytes_start + len].to_vec()
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoder::{encode_uint256, encode_address, encode_bool, encode_static};
    use std::str::FromStr;

    #[test]
    fn test_decode_uint256() {
        let encoded = encode_uint256(U256::from(255));
        let decoded = decode_uint256(&encoded);
        assert_eq!(decoded, U256::from(255));
    }

    #[test]
    fn test_decode_address() {
        let addr = Address::from_str("0x1234567890abcdef1234567890abcdef12345678").unwrap();
        let encoded = encode_address(addr);
        let decoded = decode_address(&encoded);
        assert_eq!(decoded, addr);
    }

    #[test]
    fn test_decode_bool() {
        let encoded_true = encode_bool(true);
        let encoded_false = encode_bool(false);
        assert_eq!(decode_bool(&encoded_true), true);
        assert_eq!(decode_bool(&encoded_false), false);
    }

    #[test]
    fn test_round_trip() {
        // Encode
        let value = U256::from(42);
        let addr = Address::from_str("0x1234567890abcdef1234567890abcdef12345678").unwrap();
        let flag = true;
        
        let words = vec![
            encode_uint256(value),
            encode_address(addr),
            encode_bool(flag),
        ];
        let encoded = encode_static(&words);
        
        // Decode
        let decoded_value = decode_uint256(&encoded[0..32]);
        let decoded_addr = decode_address(&encoded[32..64]);
        let decoded_flag = decode_bool(&encoded[64..96]);
        
        // Verify round-trip
        assert_eq!(decoded_value, value);
        assert_eq!(decoded_addr, addr);
        assert_eq!(decoded_flag, flag);
    }

    #[test]
    fn test_decode_string() {
        // Manually construct ABI encoding for ("hello")
        // Head: offset to string data (32 bytes from start)
        // Tail: length (5) + "hello" right-padded
        
        let mut data = Vec::new();
        
        // Head: offset = 32 (0x20)
        let mut offset_word = [0u8; 32];
        offset_word[31] = 32;
        data.extend_from_slice(&offset_word);
        
        // Tail: length = 5
        let mut len_word = [0u8; 32];
        len_word[31] = 5;
        data.extend_from_slice(&len_word);
        
        // Tail: "hello" right-padded to 32 bytes
        let mut string_word = [0u8; 32];
        string_word[0..5].copy_from_slice(b"hello");
        data.extend_from_slice(&string_word);
        
        let decoded = decode_string(&data, 0);
        assert_eq!(decoded, "hello");
    }
}
