use super::*;

#[test]
fn source_loading_excludes_evaluation_and_poison_is_reported() {
    let interpreter = Interpreter::new(env!("CARGO_MANIFEST_DIR")).unwrap();
    let lease = interpreter.source_lease().unwrap();
    assert!(matches!(
        interpreter.eval("^1"),
        Err(InterpreterError::Busy(_))
    ));
    assert!(matches!(
        interpreter.load_source("Object subclass: BusyClass []"),
        Err(InterpreterError::Busy(_))
    ));
    drop(lease);
    assert!(matches!(interpreter.eval("^1"), Ok(Value::Integer(1))));

    assert!(
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _lease = interpreter.source_lease().unwrap();
            panic!("simulate a panic while loading");
        }))
        .is_err()
    );
    assert!(matches!(
        interpreter.eval("^1"),
        Err(InterpreterError::StatePoisoned)
    ));
    assert!(matches!(
        interpreter.load_source("Object subclass: PoisonedClass []"),
        Err(InterpreterError::StatePoisoned)
    ));
}
