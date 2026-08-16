use std::collections::HashMap;

/// Represents an EVM opcode with its properties
#[derive(Debug, Clone, PartialEq)]
pub struct Opcode {
    pub byte: u8,
    pub name: &'static str,
    pub gas_cost: u64,
    pub stack_inputs: u8,
    pub stack_outputs: u8,
    pub description: &'static str,
}

pub fn build_opcode_table() -> HashMap<u8, Opcode> {
    let mut table = HashMap::new();

    let opcodes = vec![
        // Arithmetic
        Opcode {
            byte: 0x01,
            name: "ADD",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Addition",
        },
        Opcode {
            byte: 0x02,
            name: "MUL",
            gas_cost: 5,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Multiplication",
        },
        Opcode {
            byte: 0x03,
            name: "SUB",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Subtraction",
        },
        Opcode {
            byte: 0x04,
            name: "DIV",
            gas_cost: 5,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Integer division",
        },
        Opcode {
            byte: 0x06,
            name: "MOD",
            gas_cost: 5,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Modulo remainder",
        },
        Opcode {
            byte: 0x0a,
            name: "EXP",
            gas_cost: 10,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Exponential",
        },
        // Comparison & Bitwise
        Opcode {
            byte: 0x10,
            name: "LT",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Less than",
        },
        Opcode {
            byte: 0x11,
            name: "GT",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Greater than",
        },
        Opcode {
            byte: 0x14,
            name: "EQ",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Equal",
        },
        Opcode {
            byte: 0x15,
            name: "ISZERO",
            gas_cost: 3,
            stack_inputs: 1,
            stack_outputs: 1,
            description: "Is zero",
        },
        Opcode {
            byte: 0x16,
            name: "AND",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Bitwise AND",
        },
        Opcode {
            byte: 0x17,
            name: "OR",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Bitwise OR",
        },
        Opcode {
            byte: 0x18,
            name: "XOR",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 1,
            description: "Bitwise XOR",
        },
        Opcode {
            byte: 0x19,
            name: "NOT",
            gas_cost: 3,
            stack_inputs: 1,
            stack_outputs: 1,
            description: "Bitwise NOT",
        },
        // Stack, Memory, Storage
        Opcode {
            byte: 0x35,
            name: "CALLDATALOAD",
            gas_cost: 3,
            stack_inputs: 1,
            stack_outputs: 1,
            description: "Load calldata word",
        },
        Opcode {
            byte: 0x36,
            name: "CALLDATASIZE",
            gas_cost: 2,
            stack_inputs: 0,
            stack_outputs: 1,
            description: "Calldata size",
        },
        Opcode {
            byte: 0x50,
            name: "POP",
            gas_cost: 2,
            stack_inputs: 1,
            stack_outputs: 0,
            description: "Pop stack",
        },
        Opcode {
            byte: 0x51,
            name: "MLOAD",
            gas_cost: 3,
            stack_inputs: 1,
            stack_outputs: 1,
            description: "Load from memory",
        },
        Opcode {
            byte: 0x52,
            name: "MSTORE",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 0,
            description: "Store to memory",
        },
        Opcode {
            byte: 0x54,
            name: "SLOAD",
            gas_cost: 2100,
            stack_inputs: 1,
            stack_outputs: 1,
            description: "Load from storage",
        },
        Opcode {
            byte: 0x55,
            name: "SSTORE",
            gas_cost: 2900,
            stack_inputs: 2,
            stack_outputs: 0,
            description: "Store to storage",
        },
        // Control Flow
        Opcode {
            byte: 0x56,
            name: "JUMP",
            gas_cost: 8,
            stack_inputs: 1,
            stack_outputs: 0,
            description: "Jump to destination",
        },
        Opcode {
            byte: 0x57,
            name: "JUMPI",
            gas_cost: 10,
            stack_inputs: 2,
            stack_outputs: 0,
            description: "Conditional jump",
        },
        Opcode {
            byte: 0x5b,
            name: "JUMPDEST",
            gas_cost: 1,
            stack_inputs: 0,
            stack_outputs: 0,
            description: "Jump destination",
        },
        Opcode {
            byte: 0x00,
            name: "STOP",
            gas_cost: 0,
            stack_inputs: 0,
            stack_outputs: 0,
            description: "Stop execution",
        },
        Opcode {
            byte: 0xf3,
            name: "RETURN",
            gas_cost: 0,
            stack_inputs: 2,
            stack_outputs: 0,
            description: "Return data",
        },
        Opcode {
            byte: 0xfd,
            name: "REVERT",
            gas_cost: 0,
            stack_inputs: 2,
            stack_outputs: 0,
            description: "Revert with data",
        },
        // PUSH operations
        Opcode {
            byte: 0x60,
            name: "PUSH1",
            gas_cost: 3,
            stack_inputs: 0,
            stack_outputs: 1,
            description: "Push 1 byte",
        },
        Opcode {
            byte: 0x7f,
            name: "PUSH32",
            gas_cost: 3,
            stack_inputs: 0,
            stack_outputs: 1,
            description: "Push 32 bytes",
        },
        // DUP operations
        Opcode {
            byte: 0x80,
            name: "DUP1",
            gas_cost: 3,
            stack_inputs: 1,
            stack_outputs: 2,
            description: "Duplicate 1st",
        },
        // SWAP operations
        Opcode {
            byte: 0x90,
            name: "SWAP1",
            gas_cost: 3,
            stack_inputs: 2,
            stack_outputs: 2,
            description: "Swap 1st and 2nd",
        },
        // System
        Opcode {
            byte: 0xf1,
            name: "CALL",
            gas_cost: 700,
            stack_inputs: 7,
            stack_outputs: 1,
            description: "Call another contract",
        },
        Opcode {
            byte: 0xf0,
            name: "CREATE",
            gas_cost: 32000,
            stack_inputs: 3,
            stack_outputs: 1,
            description: "Create contract",
        },
        Opcode {
            byte: 0xff,
            name: "SELFDESTRUCT",
            gas_cost: 5000,
            stack_inputs: 1,
            stack_outputs: 0,
            description: "Destroy contract",
        },
    ];

    for opcode in opcodes {
        table.insert(opcode.byte, opcode);
    }

    table
}

/// Looks up an opcode by its byte value
pub fn lookup_opcode(table: &HashMap<u8, Opcode>, byte: u8) -> Option<&Opcode> {
    table.get(&byte)
}

/// Looks up an opcode by name
pub fn lookup_by_name<'a>(table: &'a HashMap<u8, Opcode>, name: &str) -> Option<&'a Opcode> {
    table.values().find(|op| op.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_table() {
        let table = build_opcode_table();
        // We inserted 35 opcodes
        assert_eq!(table.len(), 34);
    }

    #[test]
    fn test_lookup_add() {
        let table = build_opcode_table();
        let opcode = lookup_opcode(&table, 0x01).unwrap();
        assert_eq!(opcode.name, "ADD");
        assert_eq!(opcode.gas_cost, 3);
        assert_eq!(opcode.stack_inputs, 2);
        assert_eq!(opcode.stack_outputs, 1);
    }

    #[test]
    fn test_lookup_sstore() {
        let table = build_opcode_table();
        let opcode = lookup_opcode(&table, 0x55).unwrap();
        assert_eq!(opcode.name, "SSTORE");
        assert_eq!(opcode.gas_cost, 2900);
    }

    #[test]
    fn test_lookup_by_name() {
        let table = build_opcode_table();
        let opcode = lookup_by_name(&table, "SLOAD").unwrap();
        assert_eq!(opcode.byte, 0x54);
        assert_eq!(opcode.gas_cost, 2100);
    }

    #[test]
    fn test_storage_vs_stack_cost() {
        let table = build_opcode_table();
        let add = lookup_by_name(&table, "ADD").unwrap();
        let sstore = lookup_by_name(&table, "SSTORE").unwrap();

        // SSTORE should be much more expensive than ADD
        assert!(sstore.gas_cost > add.gas_cost * 100);
    }
}
