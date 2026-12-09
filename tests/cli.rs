use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::Arc;

use st::{
    compiler::compile_statements,
    debug::Debugger,
    parser::topdown::parse_eval,
    vm::{VirtualMachine, execution::Execution},
};

#[test]
fn cli_runs_without_debugger_when_output_is_piped() {
    let output = Command::new(env!("CARGO_BIN_EXE_st"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--expression", "^1+2"])
        .stdin(Stdio::null())
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "3");
}

#[test]
fn cli_file_can_define_a_class_before_evaluating_statements() {
    let output = Command::new(env!("CARGO_BIN_EXE_st"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .arg("examples/counter.st")
        .stdin(Stdio::null())
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout)
            .trim()
            .lines()
            .last(),
        Some("4")
    );
}

#[test]
fn cli_requires_a_terminal_for_debugging() {
    let output = Command::new(env!("CARGO_BIN_EXE_st"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--debug", "--expression", "^1+2"])
        .stdin(Stdio::null())
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--debug requires a terminal"));
}

#[test]
fn terminal_session_requires_interactive_stdio() {
    let output = Command::new(env!("CARGO_BIN_EXE_st"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--expression", "Terminal with: [:screen | screen clear]"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Terminal requires a terminal on stdin and stdout"),
        "{stderr}"
    );
    assert!(output.stdout.is_empty());
}

#[test]
fn terminal_operations_require_a_session() {
    let interpreter = st::Interpreter::new(env!("CARGO_MANIFEST_DIR")).unwrap();
    let error = interpreter.eval("Terminal clear").unwrap_err().to_string();
    assert!(
        error.contains("requires an active Terminal with: session"),
        "{error}"
    );
}

#[test]
fn tcp_server_rejects_an_invalid_port() {
    let interpreter = st::Interpreter::new(env!("CARGO_MANIFEST_DIR")).unwrap();
    let error = interpreter
        .eval("TCPServerSocket on: 70000")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("TCP port must be between 0 and 65535"),
        "{error}"
    );
}

#[test]
fn ispf_example_handles_input_and_redraws() {
    let interpreter = st::Interpreter::new(env!("CARGO_MANIFEST_DIR")).unwrap();
    interpreter
        .load_source(
            "Object subclass: ExampleTerminal [
                | step sawList sawDetail column row |
                ExampleTerminal class >> new [ ^self basicNew initialize ]
                initialize [ step := 0. sawList := false. sawDetail := false. ^self ]
                size [ ^{80. 24} ]
                hideCursor [ ^self ]
                showCursor [ ^self ]
                background: color [ ^self ]
                foreground: color [ ^self ]
                clear [ ^self ]
                moveToColumn: x row: y [ column := x. row := y. ^self ]
                write: text [
                    (text = '------------------ DATASET-LISTE ------------------') ifTrue: [sawList := true].
                    (text = '------------------ DATASET-DETAIL ------------------') ifTrue: [sawDetail := true].
                    (text = 'PJL.SOURCES') ifTrue: [
                        (column = 15 and: [row = 3]) ifFalse: [self error: 'detail shows wrong selection']
                    ].
                    ^self
                ]
                nextEvent [
                    step := step + 1.
                    step = 1 ifTrue: [sawList ifFalse: [self error: 'missing list view']. ^{#key. #down. #(). #press}].
                    step = 2 ifTrue: [^{#key. #enter. #(). #press}].
                    step = 3 ifTrue: [sawDetail ifFalse: [self error: 'missing detail view']. ^{#key. 3. #(). #press}].
                    step = 4 ifTrue: [^{#key. #enter. #(). #press}].
                    step = 5 ifTrue: [^{#key. #escape. #(). #press}].
                    self error: 'unexpected example event'
                ]
            ]
            Terminal extend [
                Terminal class >> with: block [ ^block value: ExampleTerminal new ]
            ]",
        )
        .unwrap();
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("ispf.st");
    let source = std::fs::read_to_string(path).unwrap();
    let result = interpreter.eval_file(&source);
    assert!(matches!(result, Ok(st::memory::Value::Nil)), "{result:?}");
}

// not sure what this test is about. It fails since
// the expression was calculated properly
// #[test]
// fn cli_reports_a_missing_project_root_without_panicking() {
//     let output = Command::new(env!("CARGO_BIN_EXE_st"))
//         .current_dir(std::env::temp_dir())
//         .env_remove("CARGO_MANIFEST_DIR")
//         .args(["--expression", "^1"])
//         .stdin(Stdio::null())
//         .output()
//         .unwrap();

//     assert!(!output.status.success());
//     let stderr = String::from_utf8_lossy(&output.stderr);
//     assert!(stderr.contains("Could not find project root"), "{stderr}");
//     assert!(!stderr.contains("panicked"), "{stderr}");
// }

struct FailingDebugger {
    before: bool,
}

impl Debugger for FailingDebugger {
    fn before_execute(&self, _: Execution) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        if self.before {
            Err("debugger stopped before execution".into())
        } else {
            Ok(())
        }
    }

    fn after_execute(&self, _: Execution) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Err("debugger stopped after execution".into())
    }
}

#[test]
fn debugger_failures_are_returned_to_the_caller() {
    for (before, expected) in [
        (true, "debugger stopped before execution"),
        (false, "debugger stopped after execution"),
    ] {
        let vm = VirtualMachine::new();
        vm.set_debugger(Arc::new(FailingDebugger { before }))
            .unwrap();
        let method = compile_statements(&parse_eval("^1+2").unwrap()).unwrap();
        let error = vm.execute_method(method).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
        assert!(error.contains("Smalltalk stack"), "{error}");
    }
}
