/// # Bytecode Disassembler Kata -- Solution
///
/// Converts a program of Op values into human-readable disassembly strings.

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
fn format_op(op: &Op) -> String {
    match op {
        Op::Push(n) => format!("PUSH {}", n),
        Op::Pop => "POP".to_string(),
        Op::Dup => "DUP".to_string(),
        Op::Add => "ADD".to_string(),
        Op::Sub => "SUB".to_string(),
        Op::Mul => "MUL".to_string(),
        Op::Div => "DIV".to_string(),
        Op::Mod => "MOD".to_string(),
        Op::Neg => "NEG".to_string(),
        Op::Eq => "EQ".to_string(),
        Op::Lt => "LT".to_string(),
        Op::Gt => "GT".to_string(),
        Op::Not => "NOT".to_string(),
        Op::And => "AND".to_string(),
        Op::Or => "OR".to_string(),
        Op::Jmp(addr) => format!("JMP {}", addr),
        Op::Jz(addr) => format!("JZ {}", addr),
        Op::Jnz(addr) => format!("JNZ {}", addr),
        Op::Print => "PRINT".to_string(),
        Op::Halt => "HALT".to_string(),
    }
}

/// Disassemble an entire program into addressed lines.
fn disassemble(code: &[Op]) -> Vec<String> {
    code.iter()
        .enumerate()
        .map(|(i, op)| format!("{:04}: {}", i, format_op(op)))
        .collect()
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
