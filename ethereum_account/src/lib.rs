pub mod account;
pub mod decoder;
pub mod encoder;
pub mod opcodes;
pub mod selector;

pub use account::Account;
pub use decoder::{
    decode_address, decode_bool, decode_bytes, decode_bytes32, decode_string, decode_uint256,
};
pub use encoder::{encode_address, encode_bool, encode_bytes32, encode_static, encode_uint256};
pub use opcodes::{Opcode, build_opcode_table, lookup_by_name, lookup_opcode};
pub use selector::calculate_selector; // Add this line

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
