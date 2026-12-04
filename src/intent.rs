//! LOGOS R0.5: bounded Vibe native identity projection adapter.
//! Numeric-only subset; supplied projections and unit bindings are untrusted declarations.
use crate::registry::{Quantity, RegistryError, SchemaKey};
use crate::relations::Graph;
use crate::vm::{Failure, Instruction, Machine, RunReceipt, Value, REGISTER_COUNT};

pub const MAX_FIELDS: usize = REGISTER_COUNT;
pub const MAX_BYTES: usize = 4096;
pub const MAX_EXACT: f64 = 9_007_199_254_740_992.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeError {
    Encoding, Version, Identifier, Goal, Field, UnsupportedType,
    Capacity, Duplicate, Interface, Binding, NumericDomain,
    Registry(RegistryError), CandidateMismatch, Execution(Failure), ResultMismatch,
}

fn identifier(s: &str) -> bool {
    const RESERVED: &str = "as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try gen union";
    let mut b = s.bytes();
    s.len() <= 128 && s != "_" &&
        matches!(b.next(), Some(b'a'..=b'z' | b'A'..=b'Z' | b'_')) &&
        b.all(|x| x.is_ascii_alphanumeric() || x == b'_') &&
        !RESERVED.split_ascii_whitespace().any(|word| word == s)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contract<'a> {
    function: &'a str,
    inputs: [&'a str; MAX_FIELDS],
    outputs: [&'a str; MAX_FIELDS],
    len: usize,
}

impl<'a> Contract<'a> {
    pub fn parse(text: &'a str) -> Result<Self, BridgeError> {
        if text.len() > MAX_BYTES || !text.is_ascii() || text.contains('\r') || !text.ends_with('\n') {
            return Err(BridgeError::Encoding);
        }
        let mut lines = text.strip_suffix('\n').ok_or(BridgeError::Encoding)?.split('\n');
        if lines.next() != Some("vibe-native-contract-v1") { return Err(BridgeError::Version); }
        let function = lines.next().and_then(|l| l.strip_prefix("function\t")).ok_or(BridgeError::Field)?;
        if !identifier(function) { return Err(BridgeError::Identifier); }
        if lines.next() != Some("goal\tidentity") { return Err(BridgeError::Goal); }
        let mut inputs = [""; MAX_FIELDS];
        let mut outputs = [""; MAX_FIELDS];
        let (mut ni, mut no) = (0, 0);
        for line in lines {
            let mut parts = line.split('\t');
            let role = parts.next().ok_or(BridgeError::Field)?;
            let name = parts.next().ok_or(BridgeError::Field)?;
            let kind = parts.next().ok_or(BridgeError::Field)?;
            if parts.next().is_some() { return Err(BridgeError::Field); }
            if !identifier(name) { return Err(BridgeError::Identifier); }
            if kind != "number" { return Err(BridgeError::UnsupportedType); }
            let (fields, len) = match role {
                "input" if no == 0 => (&mut inputs, &mut ni),
                "output" => (&mut outputs, &mut no),
                _ => return Err(BridgeError::Field),
            };
            if *len == MAX_FIELDS { return Err(BridgeError::Capacity); }
            if fields[..*len].contains(&name) { return Err(BridgeError::Duplicate); }
            fields[*len] = name;
            *len += 1;
        }
        if ni == 0 || ni != no || outputs[..no].iter().any(|name| !inputs[..ni].contains(name)) {
            return Err(BridgeError::Interface);
        }
        Ok(Self { function, inputs, outputs, len: ni })
    }
    pub const fn function(&self) -> &'a str { self.function }
    pub fn inputs(&self) -> &[&'a str] { &self.inputs[..self.len] }
    pub fn outputs(&self) -> &[&'a str] { &self.outputs[..self.len] }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Binding<'a> {
    pub name: &'a str,
    pub schema: SchemaKey,
    pub number: f64,
}

fn exact_integer(value: f64) -> Result<i64, BridgeError> {
    if !value.is_finite() || value < -MAX_EXACT || value > MAX_EXACT {
        return Err(BridgeError::NumericDomain);
    }
    let integer = value as i64;
    if (integer as f64).to_bits() != value.to_bits() {
        return Err(BridgeError::NumericDomain);
    }
    Ok(integer)
}

fn binding<'a, 'b>(bindings: &'b [Binding<'a>], name: &str) -> Result<&'b Binding<'a>, BridgeError> {
    let mut matches = bindings.iter().filter(|b| b.name == name);
    let found = matches.next().ok_or(BridgeError::Binding)?;
    if matches.next().is_some() { return Err(BridgeError::Binding); }
    Ok(found)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    code: [Instruction<'static>; MAX_FIELDS + 1],
    len: usize,
}

impl Plan {
    pub fn instructions(&self) -> &[Instruction<'static>] { &self.code[..self.len] }
}

/// Lower the bounded numeric subset; one literal per input in input order.
/// Bindings are explicit named arguments, not types inferred from Vibe.
pub fn lower(contract: &Contract<'_>, bindings: &[Binding<'_>]) -> Result<Plan, BridgeError> {
    if bindings.len() != contract.len { return Err(BridgeError::Binding); }
    let mut code = [Instruction::Halt; MAX_FIELDS + 1];
    for (dst, name) in contract.inputs().iter().enumerate() {
        let b = binding(bindings, name)?;
        let value = exact_integer(b.number)?;
        Quantity::declare(b.schema, value).map_err(BridgeError::Registry)?;
        code[dst] = Instruction::Literal { dst, key: b.schema, value };
    }
    Ok(Plan { code, len: contract.len + 1 })
}

/// Check the candidate directly against the declared interface and bindings.
/// Do not execute a noncanonical program, even if it might return equal values.
pub fn verify_candidate(contract: &Contract<'_>, bindings: &[Binding<'_>],
                        candidate: &[Instruction<'_>]) -> Result<(), BridgeError> {
    if bindings.len() != contract.len { return Err(BridgeError::Binding); }
    if candidate.len() != contract.len + 1 || candidate.last() != Some(&Instruction::Halt) {
        return Err(BridgeError::CandidateMismatch);
    }
    for (i, name) in contract.inputs().iter().enumerate() {
        let b = binding(bindings, name)?;
        let value = exact_integer(b.number)?;
        Quantity::declare(b.schema, value).map_err(BridgeError::Registry)?;
        match candidate[i] {
            Instruction::Literal { dst, key, value: actual }
                if dst == i && key == b.schema && actual == value => (),
            _ => return Err(BridgeError::CandidateMismatch),
        }
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResultSet<'a> {
    names: [&'a str; MAX_FIELDS],
    values: [Option<Quantity>; MAX_FIELDS],
    len: usize,
    pub receipt: RunReceipt,
}

impl<'a> ResultSet<'a> {
    pub fn outputs(&self) -> impl Iterator<Item = (&'a str, Quantity)> + '_ {
        self.names[..self.len].iter().copied().zip(self.values[..self.len].iter().copied().flatten())
    }
}

/// Fresh machine, no caller-state mutation. Verify before execution and check
/// actual output bits and unit keys against named input bindings afterward.
pub fn execute<'a>(contract: &Contract<'a>, bindings: &[Binding<'_>],
                   candidate: &[Instruction<'_>], fuel: usize) -> Result<ResultSet<'a>, BridgeError> {
    verify_candidate(contract, bindings, candidate)?;
    let mut vm = Machine::new(Graph::new(1).map_err(|_| BridgeError::ResultMismatch)?);
    let receipt = vm.execute(candidate, fuel).map_err(BridgeError::Execution)?;
    let mut values = [None; MAX_FIELDS];
    for (out, name) in contract.outputs().iter().enumerate() {
        let source = contract.inputs().iter().position(|n| n == name).ok_or(BridgeError::Interface)?;
        let Value::Quantity(q) = vm.read(source).map_err(|_| BridgeError::ResultMismatch)? else {
            return Err(BridgeError::ResultMismatch);
        };
        let b = binding(bindings, name)?;
        if q.key() != b.schema || (q.value() as f64).to_bits() != b.number.to_bits() {
            return Err(BridgeError::ResultMismatch);
        }
        values[out] = Some(q);
    }
    Ok(ResultSet { names: contract.outputs, values, len: contract.len, receipt })
}
