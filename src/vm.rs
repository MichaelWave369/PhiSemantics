//! LOGOS R0.4: bounded, transactional semantic register interpreter.
//! No host calls, arbitrary native code, authority, or durable transactions.

use crate::registry::{Quantity, RegistryError, SchemaKey};
use crate::relations::{Graph, GraphError, Object, PathWitness, Relation};

pub const REGISTER_COUNT: usize = 8;
pub const MAX_PROGRAM: usize = 64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Value {
    Quantity(Quantity),
    Boolean(bool),
    Path(PathWitness),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Instruction<'a> {
    Literal { dst: usize, key: SchemaKey, value: i64 },
    Load { dst: usize, id: u64 },
    Store { src: usize, id: u64 },
    Convert { dst: usize, src: usize, target: SchemaKey },
    Add { dst: usize, left: usize, right: usize },
    Equiv { dst: usize, left: usize, right: usize },
    Relate { relation: Relation },
    Verify { dst: usize, left: u64, right: u64 },
    Compose { dst: usize, edges: &'a [u64] },
    Assert { src: usize },
    Halt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    EmptyProgram,
    ProgramTooLong,
    MissingHalt,
    EarlyHalt,
    FuelExhausted,
    InvalidRegister,
    EmptyRegister,
    WrongValueKind,
    AssertionFailed,
    Registry(RegistryError),
    Graph(GraphError),
}

impl From<RegistryError> for Fault {
    fn from(value: RegistryError) -> Self { Self::Registry(value) }
}
impl From<GraphError> for Fault {
    fn from(value: GraphError) -> Self { Self::Graph(value) }
}

/// pc is the zero-based failing instruction, or None for preflight errors.
/// spent counts attempted instructions, including a failed dispatched instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Failure {
    pub pc: Option<usize>,
    pub spent: usize,
    pub fault: Fault,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunReceipt {
    pub spent: usize,
    pub object_count: usize,
    pub relation_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    graph: Graph,
    registers: [Option<Value>; REGISTER_COUNT],
}

impl Machine {
    pub fn new(graph: Graph) -> Self {
        Self { graph, registers: [None; REGISTER_COUNT] }
    }

    pub const fn graph(&self) -> &Graph { &self.graph }

    pub fn read(&self, index: usize) -> Result<Value, Fault> {
        self.registers.get(index).ok_or(Fault::InvalidRegister)?
            .ok_or(Fault::EmptyRegister)
    }

    fn write(&mut self, index: usize, value: Value) -> Result<(), Fault> {
        *self.registers.get_mut(index).ok_or(Fault::InvalidRegister)? = Some(value);
        Ok(())
    }

    fn quantity(&self, index: usize) -> Result<Quantity, Fault> {
        match self.read(index)? {
            Value::Quantity(q) => Ok(q),
            _ => Err(Fault::WrongValueKind),
        }
    }

    fn dispatch(&mut self, ins: Instruction<'_>) -> Result<(), Fault> {
        match ins {
            Instruction::Literal { dst, key, value } =>
                self.write(dst, Value::Quantity(Quantity::declare(key, value)?)),
            Instruction::Load { dst, id } => {
                let value = self.graph.object(id)?.quantity;
                self.write(dst, Value::Quantity(value))
            }
            Instruction::Store { src, id } => {
                let quantity = self.quantity(src)?;
                self.graph.insert(Object { id, quantity })?;
                Ok(())
            }
            Instruction::Convert { dst, src, target } => {
                let value = self.quantity(src)?.convert(target)?.after();
                self.write(dst, Value::Quantity(value))
            }
            Instruction::Add { dst, left, right } => {
                let value = self.quantity(left)?.checked_add(self.quantity(right)?)?;
                self.write(dst, Value::Quantity(value))
            }
            Instruction::Equiv { dst, left, right } => {
                let value = self.quantity(left)?.equivalent(self.quantity(right)?)?;
                self.write(dst, Value::Boolean(value))
            }
            Instruction::Relate { relation } => {
                self.graph.link(relation)?;
                Ok(())
            }
            Instruction::Verify { dst, left, right } => {
                let assessment = self.graph.assess(left, right)?;
                // Local mathematical equivalence with no refuted direct claim.
                // This does not require or authenticate any evidence.
                self.write(dst, Value::Boolean(
                    assessment.computed_equivalent && !assessment.has_refuted_claim()
                ))
            }
            Instruction::Compose { dst, edges } => {
                let witness = self.graph.compose(edges)?;
                self.write(dst, Value::Path(witness))
            }
            Instruction::Assert { src } => match self.read(src)? {
                Value::Boolean(true) => Ok(()),
                Value::Boolean(false) => Err(Fault::AssertionFailed),
                _ => Err(Fault::WrongValueKind),
            },
            Instruction::Halt => Ok(()),
        }
    }

    /// Executes a straight-line program on a private snapshot. Registers persist
    /// across successful runs; no graph or register changes escape a failed run.
    /// One fuel unit per attempted instruction, including HALT. Not a time limit.
    pub fn execute(&mut self, program: &[Instruction<'_>], fuel: usize)
        -> Result<RunReceipt, Failure>
    {
        let preflight = |fault| Failure { pc: None, spent: 0, fault };
        if program.is_empty() { return Err(preflight(Fault::EmptyProgram)); }
        if program.len() > MAX_PROGRAM { return Err(preflight(Fault::ProgramTooLong)); }
        if !matches!(program.last(), Some(Instruction::Halt)) {
            return Err(preflight(Fault::MissingHalt));
        }
        if program[..program.len()-1].iter().any(|i| matches!(i, Instruction::Halt)) {
            return Err(preflight(Fault::EarlyHalt));
        }

        let mut staged = self.clone();
        for (pc, ins) in program.iter().copied().enumerate() {
            if pc >= fuel {
                return Err(Failure { pc: Some(pc), spent: pc, fault: Fault::FuelExhausted });
            }
            staged.dispatch(ins).map_err(|fault| Failure {
                pc: Some(pc), spent: pc + 1, fault,
            })?;
        }
        let receipt = RunReceipt {
            spent: program.len(),
            object_count: staged.graph.object_count(),
            relation_count: staged.graph.relation_count(),
        };
        *self = staged;
        Ok(receipt)
    }
}
