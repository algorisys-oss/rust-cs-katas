/// # Mini Shell Kata
///
/// Build the core components of a mini shell, combining tokenizing, command
/// parsing, builtin execution, prompt formatting, and path expansion.
///
/// ## Types:
/// ```
/// enum Command {
///     Simple { program: String, args: Vec<String> },
///     Pipeline(Vec<Command>),
///     Builtin { name: String, args: Vec<String> },
/// }
/// ```
///
/// ## Functions to implement:
/// - `parse_input(input: &str) -> Vec<Command>` -- tokenize and parse into commands
/// - `is_builtin(cmd: &str) -> bool` -- check if cmd is a builtin
/// - `execute_builtin(cmd: &str, args: &[String]) -> Result<String, String>`
/// - `format_prompt(cwd: &str) -> String` -- format shell prompt
/// - `expand_home(path: &str, home: &str) -> String` -- replace ~ with home
///
/// ## Hints:
/// - parse_input: split on "|" first, then split each segment on whitespace
/// - is_builtin: check against known set: echo, cd, pwd, exit
/// - execute_builtin: match on cmd name, handle each builtin
/// - format_prompt: return "cwd$ " format
/// - expand_home: check if path starts with "~", replace with home dir
///
/// ## Tests: 10

use kata_harness::run_tests;

#[derive(Debug, Clone, PartialEq)]
enum Command {
    Simple { program: String, args: Vec<String> },
    Pipeline(Vec<Command>),
    Builtin { name: String, args: Vec<String> },
}

/// Parse a shell input line into a list of Commands.
/// Pipes (`|`) create a Pipeline; builtin commands are detected automatically.
fn parse_input(_input: &str) -> Vec<Command> {
    // TODO: 1. Split input on "|"
    // 2. For each segment, trim and split on whitespace
    // 3. First token is the program, rest are args
    // 4. If is_builtin(program), create Command::Builtin
    //    else create Command::Simple
    // 5. If there are multiple segments, wrap in Command::Pipeline
    todo!()
}

/// Returns true if the command name is a shell builtin.
fn is_builtin(_cmd: &str) -> bool {
    // TODO: check if cmd is one of: "echo", "cd", "pwd", "exit"
    todo!()
}

/// Execute a builtin command and return its output or an error.
fn execute_builtin(_cmd: &str, _args: &[String]) -> Result<String, String> {
    // TODO: match on cmd:
    //   "echo" => join args with spaces
    //   "pwd"  => return args[0] if provided (simulated cwd), else "/"
    //   "cd"   => return Ok(target directory path) -- just validate it's given
    //   "exit" => return Ok("exit")
    //   _      => return Err("unknown builtin")
    todo!()
}

/// Format the shell prompt string: "{cwd}$ ".
fn format_prompt(_cwd: &str) -> String {
    // TODO: return format!("{}$ ", cwd)
    todo!()
}

/// Expand ~ at the beginning of a path to the home directory.
/// "~" -> home, "~/foo" -> home + "/foo", "/abs/path" -> unchanged.
fn expand_home(_path: &str, _home: &str) -> String {
    // TODO: if path == "~", return home
    // if path starts with "~/", replace "~" with home
    // otherwise return path unchanged
    todo!()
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
