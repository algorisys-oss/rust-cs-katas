/// # Mini Shell Kata -- Solution
///
/// Core components of a mini shell: parsing, builtins, prompt, path expansion.

use kata_harness::run_tests;

#[derive(Debug, Clone, PartialEq)]
enum Command {
    Simple { program: String, args: Vec<String> },
    Pipeline(Vec<Command>),
    Builtin { name: String, args: Vec<String> },
}

fn parse_input(input: &str) -> Vec<Command> {
    let segments: Vec<&str> = input.split('|').collect();

    let commands: Vec<Command> = segments
        .iter()
        .map(|seg| {
            let tokens: Vec<&str> = seg.trim().split_whitespace().collect();
            if tokens.is_empty() {
                return Command::Simple {
                    program: String::new(),
                    args: Vec::new(),
                };
            }
            let program = tokens[0];
            let args: Vec<String> = tokens[1..].iter().map(|s| s.to_string()).collect();
            if is_builtin(program) {
                Command::Builtin {
                    name: program.to_string(),
                    args,
                }
            } else {
                Command::Simple {
                    program: program.to_string(),
                    args,
                }
            }
        })
        .collect();

    if commands.len() == 1 {
        commands
    } else {
        vec![Command::Pipeline(commands)]
    }
}

fn is_builtin(cmd: &str) -> bool {
    matches!(cmd, "echo" | "cd" | "pwd" | "exit")
}

fn execute_builtin(cmd: &str, args: &[String]) -> Result<String, String> {
    match cmd {
        "echo" => Ok(args.join(" ")),
        "pwd" => {
            if args.is_empty() {
                Ok("/".to_string())
            } else {
                Ok(args[0].clone())
            }
        }
        "cd" => {
            if args.is_empty() {
                Ok("~".to_string())
            } else {
                Ok(args[0].clone())
            }
        }
        "exit" => Ok("exit".to_string()),
        _ => Err(format!("unknown builtin: {}", cmd)),
    }
}

fn format_prompt(cwd: &str) -> String {
    format!("{}$ ", cwd)
}

fn expand_home(path: &str, home: &str) -> String {
    if path == "~" {
        home.to_string()
    } else if let Some(rest) = path.strip_prefix("~/") {
        format!("{}/{}", home, rest)
    } else {
        path.to_string()
    }
}

// --- Tests ---

run_tests! {
    "Mini Shell",

    "is_builtin: known builtins" => {
        assert!(is_builtin("echo"));
        assert!(is_builtin("cd"));
        assert!(is_builtin("pwd"));
        assert!(is_builtin("exit"));
    },

    "is_builtin: non-builtins" => {
        assert!(!is_builtin("ls"));
        assert!(!is_builtin("grep"));
        assert!(!is_builtin("cat"));
    },

    "parse_input: simple command" => {
        let cmds = parse_input("ls -la /tmp");
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0], Command::Simple {
            program: "ls".to_string(),
            args: vec!["-la".to_string(), "/tmp".to_string()],
        });
    },

    "parse_input: builtin command" => {
        let cmds = parse_input("echo hello world");
        assert_eq!(cmds.len(), 1);
        assert_eq!(cmds[0], Command::Builtin {
            name: "echo".to_string(),
            args: vec!["hello".to_string(), "world".to_string()],
        });
    },

    "parse_input: pipeline" => {
        let cmds = parse_input("ls -la | grep .rs | wc -l");
        assert_eq!(cmds.len(), 1);
        if let Command::Pipeline(ref stages) = cmds[0] {
            assert_eq!(stages.len(), 3);
        } else {
            panic!("expected Pipeline");
        }
    },

    "execute_builtin: echo" => {
        let result = execute_builtin("echo", &["hello".to_string(), "world".to_string()]);
        assert_eq!(result, Ok("hello world".to_string()));
    },

    "execute_builtin: exit" => {
        let result = execute_builtin("exit", &[]);
        assert_eq!(result, Ok("exit".to_string()));
    },

    "format_prompt: home directory" => {
        assert_eq!(format_prompt("/home/user"), "/home/user$ ");
    },

    "expand_home: tilde replacement" => {
        let home = "/home/user";
        assert_eq!(expand_home("~", home), "/home/user");
        assert_eq!(expand_home("~/Documents", home), "/home/user/Documents");
        assert_eq!(expand_home("~/", home), "/home/user/");
    },

    "expand_home: no tilde" => {
        let home = "/home/user";
        assert_eq!(expand_home("/tmp/foo", home), "/tmp/foo");
        assert_eq!(expand_home("relative/path", home), "relative/path");
    },
}
