use alloy_primitives::{keccak256, B256};

/// Calculates the 4-byte function selector from a canonical function signature.
/// 
/// # Arguments
/// * `signature` - The canonical function signature (e.g., "transfer(address,uint256)")
/// 
/// # Returns
/// A 4-byte array representing the function selector.

pub fn calculate_selector(signature: &str) -> [u8; 4] {
    // 1. Hash the signature using Keccak-256
    let hash: B256 = keccak256(signature.as_bytes());
    
    // 2. Take the first 4 bytes
    let mut selector = [0u8; 4];
    selector.copy_from_slice(&hash[0..4]);
    
    selector
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transfer_selector() {
        // The known selector for transfer(address,uint256) is 0xa9059cbb
        let sig = "transfer(address,uint256)";
        let selector = calculate_selector(sig);
        
        // Verify the bytes match
        assert_eq!(selector, [0xa9, 0x05, 0x9c, 0xbb]);
    }
}