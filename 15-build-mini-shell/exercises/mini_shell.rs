/// # Mini Shell Kata
///
/// Build the core logic of a simple shell: parsing commands, identifying
/// builtins, and executing them. This is the "eval" part of the REPL loop.
///
/// ## Types to define:
///
/// - `struct Command { program: String, args: Vec<String> }`
/// - `struct Shell { builtins: Vec<String> }`
///
/// ## Functions to implement:
///
/// - `Shell::new() -> Shell` -- create a shell with default builtins ("echo", "pwd", "cd", "exit")
/// - `Shell::is_builtin(&self, cmd: &str) -> bool` -- check if a command is a builtin
/// - `parse_command(input: &str) -> Option<Command>` -- parse input into Command struct
/// - `Shell::execute_builtin(&self, cmd: &str, args: &[&str]) -> Result<String, String>`
///   -- execute "echo" (join args with space) and "pwd" (return current dir)
///   -- return Err for unknown builtins
///
/// ## Hints:
/// - `Shell::new()` should populate builtins with: "echo", "pwd", "cd", "exit"
/// - `parse_command` should split on whitespace; first word is program, rest are args
/// - Return None from `parse_command` if input is empty or only whitespace
/// - For "pwd" builtin, use `std::env::current_dir()`
/// - For "echo" builtin, join args with a single space
///
/// ## Tests: 10

use kata_harness::run_tests;

// --- Types ---

#[derive(Debug, PartialEq)]
struct Command {
    program: String,
    args: Vec<String>,
}

struct Shell {
    builtins: Vec<String>,
}

impl Shell {
    /// Create a new shell with default builtins: echo, pwd, cd, exit.
    fn new() -> Shell {
        // TODO: initialize Shell with a vec of builtin command names
        todo!()
    }

    /// Check if the given command name is a builtin.
    fn is_builtin(&self, _cmd: &str) -> bool {
        // TODO: check if cmd is in self.builtins
        todo!()
    }

    /// Execute a builtin command. Returns Ok(output) or Err(message).
    /// Supported builtins:
    /// - "echo": join args with spaces and return the result
    /// - "pwd": return the current working directory as a string
    /// - anything else: return Err("unknown builtin: <cmd>")
    fn execute_builtin(&self, _cmd: &str, _args: &[&str]) -> Result<String, String> {
        // TODO: match on cmd to handle "echo" and "pwd"
        todo!()
    }
}

/// Parse a raw input string into a Command struct.
/// Returns None if the input is empty or whitespace-only.
fn parse_command(_input: &str) -> Option<Command> {
    // TODO: split input on whitespace
    // - first token is the program
    // - remaining tokens are args
    // - return None if no tokens
    todo!()
}

// --- Tests ---

run_tests! {
    "Mini Shell",

    "Shell::new creates shell with builtins" => {
        let shell = Shell::new();
        assert!(shell.builtins.len() >= 4);
    },

    "is_builtin returns true for echo" => {
        let shell = Shell::new();
        assert!(shell.is_builtin("echo"));
    },

    "is_builtin returns true for pwd" => {
        let shell = Shell::new();
        assert!(shell.is_builtin("pwd"));
    },

    "is_builtin returns false for ls" => {
        let shell = Shell::new();
        assert!(!shell.is_builtin("ls"));
    },

    "parse_command simple command" => {
        let cmd = parse_command("ls -la").unwrap();
        assert_eq!(cmd.program, "ls");
        assert_eq!(cmd.args, vec!["-la".to_string()]);
    },

    "parse_command no args" => {
        let cmd = parse_command("pwd").unwrap();
        assert_eq!(cmd.program, "pwd");
        assert!(cmd.args.is_empty());
    },

    "parse_command multiple args" => {
        let cmd = parse_command("grep -r pattern src").unwrap();
        assert_eq!(cmd.program, "grep");
        assert_eq!(cmd.args, vec!["-r".to_string(), "pattern".to_string(), "src".to_string()]);
    },

    "parse_command empty input returns None" => {
        assert!(parse_command("").is_none());
        assert!(parse_command("   ").is_none());
    },

    "execute_builtin echo" => {
        let shell = Shell::new();
        let result = shell.execute_builtin("echo", &["hello", "world"]);
        assert_eq!(result, Ok("hello world".to_string()));
    },

    "execute_builtin pwd returns current directory" => {
        let shell = Shell::new();
        let result = shell.execute_builtin("pwd", &[]);
        assert!(result.is_ok());
        // pwd should return a non-empty string (the current directory)
        assert!(!result.unwrap().is_empty());
    },
}
