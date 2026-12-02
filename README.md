# felabs_protocol_labs

Rebuilding Ethereum's low-level building blocks from scratch in Rust, to understand exactly what tools like `cast` and Solidity do under the hood.

The first lab, [`ethereum_account`](ethereum_account), is a small library plus an `evm-lab` command-line tool.

## What's implemented

| Module | What it does |
|---|---|
| `account.rs` | Ethereum's account model: nonce, balance, storage root, code hash |
| `selector.rs` | Function selectors: first 4 bytes of `keccak256("transfer(address,uint256)")` |
| `encoder.rs` | ABI encoding of static types (`uint256`, `address`, `bool`, `bytes32`) into 32-byte words, **checked against `cast abi-encode` output** |
| `decoder.rs` | ABI decoding, including dynamic `string` and `bytes` via offsets, with round-trip tests |
| `opcodes.rs` | EVM opcode table: byte, mnemonic, base gas cost, stack inputs/outputs, description |

17 unit tests cover the encoder, decoder (including a round trip), selector, opcode table and account model.

## Use the CLI

```bash
cd ethereum_account

# Function selector
cargo run -- selector --sig "transfer(address,uint256)"
# 0xa9059cbb

# ABI-encode values
cargo run -- encode --types uint256,address,bool \
  --values 255,0x1234567890abcdef1234567890abcdef12345678,true

# Decode ABI data back
cargo run -- decode --types uint256,bool --data 0x...

# Look up an opcode by byte or by name
cargo run -- opcode --query 0x55
cargo run -- opcode --query SSTORE
```

Run the tests:

```bash
cargo test
```

## Stack

Rust 2024 · `alloy-primitives` (`U256`, `Address`, `keccak256`) · `clap`

## Next steps

- CLI support for dynamic types (`string`, `bytes`, arrays) in `encode`
- A tiny stack-based EVM interpreter on top of the opcode table
- RLP encoding and transaction signing
