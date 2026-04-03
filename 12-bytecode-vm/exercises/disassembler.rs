/// # Bytecode Disassembler Kata
///
/// Build a disassembler that converts a program (a slice of `Op` values) into
/// human-readable strings. This is the inverse of an assembler: it takes
/// machine-level instructions and produces text a human can read.
///
/// ## Functions to implement:
/// - `format_op(op: &Op) -> String` --- format a single opcode as a string
///   e.g., `Op::Push(42)` -> "PUSH 42", `Op::Add` -> "ADD"
/// - `disassemble(code: &[Op]) -> Vec<String>` --- format an entire program
///   with addresses, e.g., "0000: PUSH 42", "0001: ADD"
///
/// ## Hints:
/// - Use `format!("{:04}: {}", addr, format_op(op))` for address-prefixed lines
/// - Op variants with data: Push(n) -> "PUSH n", Jmp(n) -> "JMP n", etc.
/// - Op variants without data: Add -> "ADD", Halt -> "HALT", etc.
///
/// ## Tests: 8

use kata_harness::run_tests;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Push(i64),
    Pop,
    Dup,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Neg,
    Eq,
    Lt,
    Gt,
    Not,
    And,
    Or,
    Jmp(usize),
    Jz(usize),
    Jnz(usize),
    Print,
    Halt,
}

/// Format a single opcode as a human-readable string.
///
/// Examples:
///   Op::Push(42)  -> "PUSH 42"
///   Op::Add       -> "ADD"
///   Op::Jmp(10)   -> "JMP 10"
///   Op::Halt      -> "HALT"
fn format_op(_op: &Op) -> String {
    // TODO: match on the op variant and return the appropriate string
    // - For Push(n): format!("PUSH {}", n)
    // - For Jmp(n): format!("JMP {}", n)
    // - For simple ops: return the name, e.g., "ADD", "SUB", "HALT"
    todo!()
}

/// Disassemble an entire program into addressed lines.
///
/// Each line has the format: "NNNN: INSTRUCTION"
/// where NNNN is the zero-padded 4-digit address.
///
/// Example output:
///   ["0000: PUSH 3", "0001: PUSH 4", "0002: ADD", "0003: HALT"]
fn disassemble(_code: &[Op]) -> Vec<String> {
    // TODO: iterate over code with enumerate, format each line with address prefix
    // Use format!("{:04}: {}", index, format_op(op))
    todo!()
}

// --- Tests ---

run_tests! {
    "Bytecode Disassembler",

    "format_op: simple opcodes" => {
        assert_eq!(format_op(&Op::Add), "ADD");
        assert_eq!(format_op(&Op::Sub), "SUB");
        assert_eq!(format_op(&Op::Mul), "MUL");
        assert_eq!(format_op(&Op::Halt), "HALT");
    },

    "format_op: Push carries its value" => {
        assert_eq!(format_op(&Op::Push(42)), "PUSH 42");
        assert_eq!(format_op(&Op::Push(-1)), "PUSH -1");
        assert_eq!(format_op(&Op::Push(0)), "PUSH 0");
    },

    "format_op: jump instructions carry addresses" => {
        assert_eq!(format_op(&Op::Jmp(10)), "JMP 10");
        assert_eq!(format_op(&Op::Jz(0)), "JZ 0");
        assert_eq!(format_op(&Op::Jnz(99)), "JNZ 99");
    },

    "format_op: all remaining opcodes" => {
        assert_eq!(format_op(&Op::Pop), "POP");
        assert_eq!(format_op(&Op::Dup), "DUP");
        assert_eq!(format_op(&Op::Div), "DIV");
        assert_eq!(format_op(&Op::Mod), "MOD");
        assert_eq!(format_op(&Op::Neg), "NEG");
        assert_eq!(format_op(&Op::Eq), "EQ");
        assert_eq!(format_op(&Op::Lt), "LT");
        assert_eq!(format_op(&Op::Gt), "GT");
        assert_eq!(format_op(&Op::Not), "NOT");
        assert_eq!(format_op(&Op::And), "AND");
        assert_eq!(format_op(&Op::Or), "OR");
        assert_eq!(format_op(&Op::Print), "PRINT");
    },

    "disassemble: empty program" => {
        let result = disassemble(&[]);
        assert!(result.is_empty());
    },

    "disassemble: single instruction" => {
        let result = disassemble(&[Op::Halt]);
        assert_eq!(result, vec!["0000: HALT"]);
    },

    "disassemble: simple arithmetic program" => {
        let code = vec![Op::Push(3), Op::Push(4), Op::Add, Op::Print, Op::Halt];
        let result = disassemble(&code);
        assert_eq!(result, vec![
            "0000: PUSH 3",
            "0001: PUSH 4",
            "0002: ADD",
            "0003: PRINT",
            "0004: HALT",
        ]);
    },

    "disassemble: program with jumps" => {
        let code = vec![
            Op::Push(5),
            Op::Dup,
            Op::Print,
            Op::Push(1),
            Op::Sub,
            Op::Dup,
            Op::Jnz(1),
            Op::Halt,
        ];
        let result = disassemble(&code);
        assert_eq!(result, vec![
            "0000: PUSH 5",
            "0001: DUP",
            "0002: PRINT",
            "0003: PUSH 1",
            "0004: SUB",
            "0005: DUP",
            "0006: JNZ 1",
            "0007: HALT",
        ]);
    },
}
