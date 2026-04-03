/// # Mini Shell Kata -- Solution
///
/// Core shell logic: parsing commands, identifying builtins, and executing them.

use kata_harness::run_tests;

#[derive(Debug, PartialEq)]
struct Command {
    program: String,
    args: Vec<String>,
}

struct Shell {
    builtins: Vec<String>,
}

impl Shell {
    fn new() -> Shell {
        Shell {
            builtins: vec![
                "echo".to_string(),
                "pwd".to_string(),
                "cd".to_string(),
                "exit".to_string(),
            ],
        }
    }

    fn is_builtin(&self, cmd: &str) -> bool {
        self.builtins.iter().any(|b| b == cmd)
    }

    fn execute_builtin(&self, cmd: &str, args: &[&str]) -> Result<String, String> {
        match cmd {
            "echo" => Ok(args.join(" ")),
            "pwd" => {
                match std::env::current_dir() {
                    Ok(path) => Ok(path.to_string_lossy().to_string()),
                    Err(e) => Err(format!("pwd error: {}", e)),
                }
            }
            _ => Err(format!("unknown builtin: {}", cmd)),
        }
    }
}

fn parse_command(input: &str) -> Option<Command> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        return None;
    }
    Some(Command {
        program: parts[0].to_string(),
        args: parts[1..].iter().map(|s| s.to_string()).collect(),
    })
}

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
        assert!(!result.unwrap().is_empty());
    },
}
