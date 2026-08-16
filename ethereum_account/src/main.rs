pub mod account;
pub mod encoder;
pub mod selector;
pub mod decoder;
pub mod opcodes;


pub use account::Account;
pub use encoder::{encode_address, encode_bool, encode_bytes32, encode_static, encode_uint256};
pub use selector::calculate_selector;
pub use decoder::{decode_uint256, decode_address, decode_bool, decode_bytes32, decode_string, decode_bytes};
pub use opcodes::{Opcode, build_opcode_table, lookup_opcode, lookup_by_name}; // Add this line



#[cfg(test)]
mod tests {
    use super::*;

    use alloy_primitives::{B256, U256};

    #[test]
    fn test_new_eoa() {
        let acc = Account::new_eoa();

        // verify that new account start with zero nonce and empty code storage
        assert_eq!(acc.nonce, U256::ZERO);
        assert_eq!(acc.balance, U256::ZERO);
        assert_eq!(acc.storage_root, B256::ZERO);
        assert_eq!(acc.code_hash, B256::ZERO);
    }
}
