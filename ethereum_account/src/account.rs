use alloy_primitives::{B256, U256};

/// representing the state of the ethereum account or contract

pub struct Account {
    /// number of transactions sent or contracts created
    pub nonce: U256,

    /// balance in wei
    pub balance: U256,

    /// hash of the root of the accounts storage, Mercle patricia trie
    pub storage_root: B256,

    /// hash of the account code (EOAs) have none
    pub code_hash: B256,
}

impl Account {
    /// create a default empty externally owned account
    pub fn new_eoa() -> Self {
        Self {
            nonce: U256::ZERO,
            balance: U256::ZERO,
            storage_root: B256::ZERO,
            code_hash: B256::ZERO,
        }
    }
}
