/// # Bytecode Virtual Machine Kata
///
/// Build a stack-based bytecode VM that executes a program of `Op` instructions.
/// This is the fetch-decode-execute cycle from Module 00, implemented in Rust.
///
/// ## Types to use (already defined below):
/// - `Op` enum with ~20 instruction variants
/// - `Vm` struct with code, ip, stack, and output fields
///
/// ## Functions to implement:
/// - `Vm::new(code: Vec<Op>) -> Vm`
/// - `Vm::run(&mut self)` --- execute instructions until Halt
/// - `Vm::stack_top(&self) -> Option<i64>`
///
/// ## Hints:
/// - In `run()`, loop over `self.code[self.ip]`, match on the opcode, advance ip
/// - For binary ops: pop b first (top), then pop a (second). Push result.
/// - For Sub: result is a - b (not b - a)
/// - For jump instructions: set ip to the target and `continue` (skip ip += 1)
/// - For Jz/Jnz: pop the top value, then conditionally jump
/// - For Print: pop the top value and push it onto self.output
/// - `stack_top()` returns the last element of the stack without removing it
///
/// ## Tests: 12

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

struct Vm {
    code: Vec<Op>,
    ip: usize,
    stack: Vec<i64>,
    output: Vec<i64>,
}

impl Vm {
    /// Create a new VM loaded with the given program.
    fn new(_code: Vec<Op>) -> Vm {
        // TODO: initialize all fields. ip starts at 0, stack and output are empty.
        todo!()
    }

    /// Execute the program until a Halt instruction is reached.
    ///
    /// The main dispatch loop:
    /// 1. Fetch the instruction at self.code[self.ip]
    /// 2. Match on the opcode and execute it
    /// 3. Advance self.ip by 1 (unless a jump changed it)
    /// 4. Repeat
    fn run(&mut self) {
        // TODO: implement the fetch-decode-execute loop
        //
        // loop {
        //     match self.code[self.ip] {
        //         Op::Push(val) => self.stack.push(val),
        //         Op::Pop       => { self.stack.pop(); }
        //         Op::Dup       => { let v = *self.stack.last().unwrap(); self.stack.push(v); }
        //         Op::Add       => { let b = self.stack.pop().unwrap();
        //                            let a = self.stack.pop().unwrap();
        //                            self.stack.push(a + b); }
        //         ...
        //         Op::Jmp(addr) => { self.ip = addr; continue; }
        //         Op::Jz(addr)  => { let v = self.stack.pop().unwrap();
        //                            if v == 0 { self.ip = addr; continue; } }
        //         Op::Print     => { let v = self.stack.pop().unwrap();
        //                            self.output.push(v); }
        //         Op::Halt      => break,
        //     }
        //     self.ip += 1;
        // }
        todo!()
    }

    /// Return the value on top of the stack without removing it, or None if empty.
    fn stack_top(&self) -> Option<i64> {
        // TODO: return the last element of self.stack
        todo!()
    }
}

// --- Tests ---

run_tests! {
    "Bytecode Virtual Machine",

    "push a single value" => {
        let mut vm = Vm::new(vec![Op::Push(42), Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(42));
    },

    "push two values, top is last pushed" => {
        let mut vm = Vm::new(vec![Op::Push(10), Op::Push(20), Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(20));
        assert_eq!(vm.stack.len(), 2);
    },

    "add: 3 + 4 = 7" => {
        let mut vm = Vm::new(vec![Op::Push(3), Op::Push(4), Op::Add, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(7));
        assert_eq!(vm.stack.len(), 1);
    },

    "sub: 10 - 3 = 7 (second minus top)" => {
        let mut vm = Vm::new(vec![Op::Push(10), Op::Push(3), Op::Sub, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(7));
    },

    "mul and div" => {
        let mut vm = Vm::new(vec![
            Op::Push(6), Op::Push(7), Op::Mul,  // 42
            Op::Push(6), Op::Div,                // 42 / 6 = 7
            Op::Halt,
        ]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(7));
    },

    "mod and neg" => {
        let mut vm = Vm::new(vec![
            Op::Push(17), Op::Push(5), Op::Mod,  // 17 % 5 = 2
            Op::Neg,                              // -2
            Op::Halt,
        ]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(-2));
    },

    "pop and dup" => {
        let mut vm = Vm::new(vec![
            Op::Push(10), Op::Push(20),
            Op::Pop,   // remove 20, top is now 10
            Op::Dup,   // duplicate 10
            Op::Halt,
        ]);
        vm.run();
        assert_eq!(vm.stack.len(), 2);
        assert_eq!(vm.stack[0], 10);
        assert_eq!(vm.stack[1], 10);
    },

    "comparison: Eq, Lt, Gt" => {
        // 5 == 5 -> 1
        let mut vm = Vm::new(vec![Op::Push(5), Op::Push(5), Op::Eq, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(1));

        // 3 < 5 -> 1
        let mut vm = Vm::new(vec![Op::Push(3), Op::Push(5), Op::Lt, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(1));

        // 3 > 5 -> 0
        let mut vm = Vm::new(vec![Op::Push(3), Op::Push(5), Op::Gt, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(0));
    },

    "logic: Not, And, Or" => {
        let mut vm = Vm::new(vec![Op::Push(0), Op::Not, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(1));

        let mut vm = Vm::new(vec![Op::Push(7), Op::Not, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(0));

        let mut vm = Vm::new(vec![Op::Push(1), Op::Push(1), Op::And, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(1));

        let mut vm = Vm::new(vec![Op::Push(0), Op::Push(0), Op::Or, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(0));
    },

    "print captures output" => {
        let mut vm = Vm::new(vec![
            Op::Push(10), Op::Print,
            Op::Push(20), Op::Print,
            Op::Halt,
        ]);
        vm.run();
        assert_eq!(vm.output, vec![10, 20]);
        assert!(vm.stack.is_empty());
    },

    "Jz: jump when zero, fall through when nonzero" => {
        // Push 0, Jz jumps over Push(999) to Push(1)
        let mut vm = Vm::new(vec![
            Op::Push(0),        // 0
            Op::Jz(4),         // 1: jump to 4 because top is 0
            Op::Push(999),      // 2: skipped
            Op::Halt,           // 3: skipped
            Op::Push(1),        // 4: land here
            Op::Halt,           // 5
        ]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(1));

        // Push 1, Jz does NOT jump (top is nonzero)
        let mut vm = Vm::new(vec![
            Op::Push(1),        // 0
            Op::Jz(4),         // 1: does NOT jump, top is nonzero
            Op::Push(42),       // 2: executed
            Op::Halt,           // 3: stop here
            Op::Push(999),      // 4: not reached
            Op::Halt,           // 5
        ]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(42));
    },

    "countdown loop: print 5,4,3,2,1 using Jnz" => {
        // counter starts at 5, loop prints and decrements until 0
        let mut vm = Vm::new(vec![
            Op::Push(5),        // 0: counter = 5
            // loop top (address 1):
            Op::Dup,            // 1: dup counter for printing
            Op::Print,          // 2: print counter
            Op::Push(1),        // 3: push 1
            Op::Sub,            // 4: counter = counter - 1
            Op::Dup,            // 5: dup counter for Jnz test
            Op::Jnz(1),        // 6: if counter != 0, jump back to 1
            Op::Halt,           // 7: done
        ]);
        vm.run();
        assert_eq!(vm.output, vec![5, 4, 3, 2, 1]);
    },
}
