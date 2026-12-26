use std::sync::Arc;

use crate::{memory::Value, vm::error::RuntimeError};

use super::Execution;

/// A finished frame or block created below it, with its outgoing references.
struct Node {
    execution: Execution,
    handles: usize,
    edges: Vec<usize>,
}

impl Execution {
    /// Break reference cycles between this finished frame and its blocks.
    ///
    /// A block refers to its defining frame, whose registers refer to the block. Blocks
    /// that are still referenced from elsewhere keep the frames they need.
    pub(super) fn release_blocks(&self) -> Result<(), RuntimeError> {
        if !self
            .lock()?
            .registers
            .iter()
            .any(|value| matches!(value, Value::Execution(_)))
        {
            return Ok(());
        }
        // One handle belongs to the caller of `execute`, one to the node itself.
        let mut nodes = vec![Node {
            execution: self.clone(),
            handles: 2,
            edges: vec![],
        }];
        let mut next = 0;
        while next < nodes.len() {
            let targets: Vec<Execution> = {
                let exec = nodes[next].execution.lock()?;
                let blocks = exec.registers.iter().filter_map(|value| match value {
                    Value::Execution(block) => Some(block),
                    _ => None,
                });
                exec.home
                    .iter()
                    .chain(&exec.display)
                    .chain(blocks)
                    .cloned()
                    .collect()
            };
            for target in targets {
                let known = nodes
                    .iter()
                    .position(|n| n.execution.same_activation(&target));
                let index = match known {
                    Some(index) => index,
                    None if target.is_defined_below(self)? => {
                        nodes.push(Node {
                            execution: target,
                            handles: 1,
                            edges: vec![],
                        });
                        nodes.len() - 1
                    }
                    // Frames and blocks of callers clean up after themselves.
                    None => continue,
                };
                nodes[next].edges.push(index);
            }
            next += 1;
        }

        let mut internal: Vec<usize> = nodes.iter().map(|node| node.handles).collect();
        for &target in nodes.iter().flat_map(|node| &node.edges) {
            internal[target] += 1;
        }
        let mut pending: Vec<usize> = (0..nodes.len())
            .filter(|&index| Arc::strong_count(&nodes[index].execution.0) > internal[index])
            .collect();
        let mut retained = vec![false; nodes.len()];
        while let Some(index) = pending.pop() {
            if !std::mem::replace(&mut retained[index], true) {
                pending.extend(&nodes[index].edges);
            }
        }

        // Dropped only after all locks are released.
        let mut released = Vec::new();
        for (index, node) in nodes.iter().enumerate() {
            if retained[index] {
                continue;
            }
            for value in &mut node.execution.lock()?.registers {
                let garbage = matches!(value, Value::Execution(block) if nodes
                    .iter()
                    .any(|n| n.execution.same_activation(block)));
                if garbage {
                    released.push(std::mem::replace(value, Value::Nil));
                }
            }
        }
        Ok(())
    }

    fn is_defined_below(&self, frame: &Execution) -> Result<bool, RuntimeError> {
        Ok(self
            .lock()?
            .display
            .iter()
            .any(|outer| outer.same_activation(frame)))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::{
        compiler::compile_statements,
        memory::Value,
        parser::topdown::parse_eval,
        vm::{VirtualMachine, execution::Execution},
    };

    /// Runs the source and reports whether its frame was freed.
    fn run(source: &str) -> (Value, bool) {
        let vm = VirtualMachine::new();
        let method = compile_statements(&parse_eval(source).unwrap()).unwrap();
        let execution = Execution::new(&vm, Value::Nil, vec![], method, 0);
        let frame = Arc::downgrade(&execution.0);
        let result = execution.execute().unwrap();
        drop(execution);
        (result, frame.upgrade().is_none())
    }

    #[test]
    fn frames_with_blocks_are_freed() {
        for source in [
            "| b | b := [:x | x]. ^3",
            "| a b | a := [ b := [ a ] ]. ^3",
            "| a b | a := [:x | x]. b := a. ^3",
        ] {
            assert!(run(source).1, "{source}");
        }
    }

    #[test]
    fn escaping_block_keeps_its_frame() {
        let (result, freed) = run("| a b | a := 42. b := [ a ]. ^b");
        assert!(matches!(result, Value::Execution(_)));
        assert!(!freed);
    }
}
