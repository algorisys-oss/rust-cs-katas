/// # Bytecode Virtual Machine Kata -- Solution
///
/// A stack-based bytecode VM with ~20 instructions.
/// Implements the fetch-decode-execute cycle in Rust using enum matching.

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
    fn new(code: Vec<Op>) -> Vm {
        Vm {
            code,
            ip: 0,
            stack: Vec::new(),
            output: Vec::new(),
        }
    }

    fn run(&mut self) {
        loop {
            match self.code[self.ip] {
                // --- Stack operations ---
                Op::Push(val) => self.stack.push(val),
                Op::Pop => {
                    self.stack.pop().unwrap();
                }
                Op::Dup => {
                    let val = *self.stack.last().unwrap();
                    self.stack.push(val);
                }

                // --- Arithmetic ---
                Op::Add => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(a + b);
                }
                Op::Sub => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(a - b);
                }
                Op::Mul => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(a * b);
                }
                Op::Div => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(a / b);
                }
                Op::Mod => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(a % b);
                }
                Op::Neg => {
                    let val = self.stack.pop().unwrap();
                    self.stack.push(-val);
                }

                // --- Comparison ---
                Op::Eq => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(if a == b { 1 } else { 0 });
                }
                Op::Lt => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(if a < b { 1 } else { 0 });
                }
                Op::Gt => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(if a > b { 1 } else { 0 });
                }

                // --- Logic ---
                Op::Not => {
                    let val = self.stack.pop().unwrap();
                    self.stack.push(if val == 0 { 1 } else { 0 });
                }
                Op::And => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(if a != 0 && b != 0 { 1 } else { 0 });
                }
                Op::Or => {
                    let b = self.stack.pop().unwrap();
                    let a = self.stack.pop().unwrap();
                    self.stack.push(if a != 0 || b != 0 { 1 } else { 0 });
                }

                // --- Control flow ---
                Op::Jmp(addr) => {
                    self.ip = addr;
                    continue;
                }
                Op::Jz(addr) => {
                    let val = self.stack.pop().unwrap();
                    if val == 0 {
                        self.ip = addr;
                        continue;
                    }
                }
                Op::Jnz(addr) => {
                    let val = self.stack.pop().unwrap();
                    if val != 0 {
                        self.ip = addr;
                        continue;
                    }
                }

                // --- I/O and control ---
                Op::Print => {
                    let val = self.stack.pop().unwrap();
                    self.output.push(val);
                }
                Op::Halt => break,
            }
            self.ip += 1;
        }
    }

    fn stack_top(&self) -> Option<i64> {
        self.stack.last().copied()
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
        let mut vm = Vm::new(vec![Op::Push(5), Op::Push(5), Op::Eq, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(1));

        let mut vm = Vm::new(vec![Op::Push(3), Op::Push(5), Op::Lt, Op::Halt]);
        vm.run();
        assert_eq!(vm.stack_top(), Some(1));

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
