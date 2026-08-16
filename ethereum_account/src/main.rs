use alloy_primitives::{Address, U256};
use clap::{Parser, Subcommand};
use ethereum_account::calculate_selector;
use ethereum_account::{build_opcode_table, lookup_by_name, lookup_opcode};
use ethereum_account::{decode_address, decode_bool, decode_uint256};
use ethereum_account::{encode_address, encode_bool, encode_static, encode_uint256};
use std::str::FromStr;

#[derive(Parser)]
#[command(name = "evm-lab")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Encode {
        #[arg(short, long)]
        types: String,
        #[arg(short, long)]
        values: String,
    },

    Decode {
        #[arg(short, long)]
        types: String,
        #[arg(short, long)]
        data: String,
    },

    Selector {
        #[arg(short, long)]
        sig: String,
    },

    Opcode {
        #[arg(short, long)]
        query: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Encode { types, values } => {
            // 1. Split the comma-separated strings into lists
            let type_list: Vec<&str> = types.split(',').map(|s| s.trim()).collect();
            let value_list: Vec<&str> = values.split(',').map(|s| s.trim()).collect();

            // 2. Make sure we have the same number of types and values
            if type_list.len() != value_list.len() {
                eprintln!(
                    "Error: {} types but {} values",
                    type_list.len(),
                    value_list.len()
                );
                return;
            }

            // 3. Encode each type/value pair
            let mut words: Vec<[u8; 32]> = Vec::new();

            for (ty, val) in type_list.iter().zip(value_list.iter()) {
                match *ty {
                    "uint256" | "uint" => {
                        let num = U256::from_str(val).expect("Invalid uint256");
                        words.push(encode_uint256(num));
                    }
                    "address" => {
                        let addr = Address::from_str(val).expect("Invalid address");
                        words.push(encode_address(addr));
                    }
                    "bool" => {
                        let b = val.parse::<bool>().expect("Invalid bool");
                        words.push(encode_bool(b));
                    }
                    _ => {
                        eprintln!("Unsupported type: {}", ty);
                        return;
                    }
                }
            }

            // 4. Concatenate all words and print as hex
            let encoded = encode_static(&words);
            let hex_string: String = encoded.iter().map(|b| format!("{:02x}", b)).collect();
            println!("0x{}", hex_string);
        }

        Commands::Decode { types, data } => {
            // 1. Split the types
            let type_list: Vec<&str> = types.split(',').map(|s| s.trim()).collect();

            // 2. Strip the "0x" prefix if it exists
            let hex_data = data.strip_prefix("0x").unwrap_or(&data);

            // 3. Convert hex string to actual bytes
            let data_bytes = hex::decode(hex_data).expect("Invalid hex data");

            // 4. Decode each 32-byte chunk
            let mut offset = 0;

            for ty in type_list {
                // Make sure we have enough bytes left
                if offset + 32 > data_bytes.len() {
                    eprintln!("Error: not enough data to decode {}", ty);
                    return;
                }

                // Get the current 32-byte chunk
                let chunk = &data_bytes[offset..offset + 32];

                match ty {
                    "uint256" | "uint" => {
                        let val = decode_uint256(chunk);
                        println!("uint256: {}", val);
                    }
                    "address" => {
                        let val = decode_address(chunk);
                        println!("address: {:?}", val);
                    }
                    "bool" => {
                        let val = decode_bool(chunk);
                        println!("bool: {}", val);
                    }
                    _ => {
                        eprintln!("Unsupported type: {}", ty);
                        return;
                    }
                }

                // Move to the next 32-byte chunk
                offset += 32;
            }
        }

        Commands::Selector { sig } => {
            let selector = calculate_selector(&sig);
            let hex_string: String = selector.iter().map(|b| format!("{:02x}", b)).collect();
            println!("0x{}", hex_string);
        }

        Commands::Opcode { query } => {
            let table = build_opcode_table();

            // First, try to parse the query as a hex byte (e.g., "0x01" or "01")
            let cleaned = query.strip_prefix("0x").unwrap_or(&query);
            if let Ok(byte) = u8::from_str_radix(cleaned, 16) {
                if let Some(opcode) = lookup_opcode(&table, byte) {
                    println!("Opcode: {}", opcode.name);
                    println!("Byte:   0x{:02x}", opcode.byte);
                    println!("Gas:    {}", opcode.gas_cost);
                    println!(
                        "Stack:  {} inputs → {} outputs",
                        opcode.stack_inputs, opcode.stack_outputs
                    );
                    println!("Desc:   {}", opcode.description);
                    return;
                }
            }

            // If that didn't work, try to look it up by name (e.g., "ADD")
            if let Some(opcode) = lookup_by_name(&table, &query) {
                println!("Opcode: {}", opcode.name);
                println!("Byte:   0x{:02x}", opcode.byte);
                println!("Gas:    {}", opcode.gas_cost);
                println!(
                    "Stack:  {} inputs → {} outputs",
                    opcode.stack_inputs, opcode.stack_outputs
                );
                println!("Desc:   {}", opcode.description);
                return;
            }

            // If neither worked, tell the user
            eprintln!("Opcode not found: {}", query);
        }
    }
}
