pub mod account;
pub mod selector;
pub mod encoder;

pub use account::Account;
pub use selector::calculate_selector;
pub use encoder::{encode_uint256, encode_address, encode_bool, encode_bytes32, encode_static}; 





#[cfg(test)]
mod tests {
    use super::*;

    use alloy_primitives::{U256, B256};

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