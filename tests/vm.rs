use phisemantics::{registry::*, relations::*, vm::*};

fn q(key: SchemaKey, value: i64) -> Quantity { Quantity::declare(key, value).unwrap() }
fn literal(dst: usize, key: SchemaKey, value: i64) -> Instruction<'static> {
    Instruction::Literal { dst, key, value }
}
fn machine() -> Machine {
    let mut g = Graph::new(369).unwrap();
    for (id, key, value) in [(1, METRE, 1), (2, CENTIMETRE, 100), (3, MILLIMETRE, 1000)] {
        g.insert(Object { id, quantity: q(key, value) }).unwrap();
    }
    Machine::new(g)
}
fn edge(id: u64, from: u64, to: u64, kind: RelationKind) -> Relation {
    Relation { id, from, to, kind, evidence: id + 100 }
}
fn fail(m: &mut Machine, p: &[Instruction<'_>], fuel: usize,
        pc: Option<usize>, spent: usize, fault: Fault) {
    let before = m.clone();
    assert_eq!(m.execute(p, fuel), Err(Failure { pc, spent, fault }));
    assert_eq!(*m, before);
}

#[test]
fn typed_execution_and_deterministic_replay() {
    let mut a = machine();
    let mut b = a.clone();
    let p = [
        Instruction::Load { dst: 0, id: 1 },
        Instruction::Convert { dst: 0, src: 0, target: CENTIMETRE },
        literal(1, CENTIMETRE, 50),
        Instruction::Add { dst: 2, left: 0, right: 1 },
        Instruction::Store { src: 2, id: 4 },
        Instruction::Halt,
    ];
    assert_eq!(a.execute(&p, 6), Ok(RunReceipt { spent: 6, object_count: 4, relation_count: 0 }));
    b.execute(&p, 6).unwrap();
    assert_eq!(a, b);
    assert_eq!(a.read(2), Ok(Value::Quantity(q(CENTIMETRE, 150))));
    assert_eq!(a.graph().object(4).unwrap().quantity, q(CENTIMETRE, 150));
}

#[test]
fn equivalence_and_assertion_distinguish_identity() {
    let mut m = machine();
    m.execute(&[
        Instruction::Load { dst: 0, id: 1 },
        Instruction::Load { dst: 1, id: 2 },
        Instruction::Equiv { dst: 2, left: 0, right: 1 },
        Instruction::Assert { src: 2 }, Instruction::Halt,
    ], 5).unwrap();
    assert_eq!(m.read(2), Ok(Value::Boolean(true)));
    assert_ne!(m.read(0), m.read(1));
}

#[test]
fn relationship_composition_and_refuted_claims() {
    let mut m = machine();
    let a = edge(10, 1, 2, RelationKind::ExactConversion);
    let b = edge(11, 2, 3, RelationKind::ExactConversion);
    m.execute(&[
        Instruction::Relate { relation: a }, Instruction::Relate { relation: b },
        Instruction::Compose { dst: 0, edges: &[10, 11] },
        Instruction::Verify { dst: 1, left: 1, right: 3 },
        Instruction::Assert { src: 1 }, Instruction::Halt,
    ], 6).unwrap();
    let Value::Path(path) = m.read(0).unwrap() else { panic!("expected path") };
    assert_eq!(path.edges(), &[10, 11]);
    assert_eq!(path.to().quantity, q(MILLIMETRE, 1000));
    m.execute(&[
        Instruction::Relate { relation: edge(12, 1, 2, RelationKind::ClaimsDifferent) },
        Instruction::Verify { dst: 1, left: 1, right: 2 }, Instruction::Halt,
    ], 3).unwrap();
    assert_eq!(m.read(1), Ok(Value::Boolean(false)));
    assert!(m.graph().assess(1, 2).unwrap().has_refuted_claim());
}

#[test]
fn failed_assertion_rolls_back_registers_objects_and_edges() {
    let mut m = machine();
    m.execute(&[literal(0, METRE, 7), Instruction::Halt], 2).unwrap();
    fail(&mut m, &[
        literal(0, METRE, 2), Instruction::Store { src: 0, id: 4 },
        Instruction::Relate { relation: edge(8, 1, 2, RelationKind::ExactConversion) },
        literal(1, METRE, 3), Instruction::Equiv { dst: 2, left: 0, right: 1 },
        Instruction::Assert { src: 2 }, Instruction::Halt,
    ], 7, Some(5), 6, Fault::AssertionFailed);
    assert_eq!(m.read(0), Ok(Value::Quantity(q(METRE, 7))));
    assert_eq!(m.graph().object(4), Err(GraphError::MissingObject));
    assert_eq!(m.graph().relation(8), Err(GraphError::MissingRelation));
}

#[test]
fn invalid_dimensions_and_arithmetic_are_fail_closed() {
    let mut m = machine();
    for (other, value, expected) in [
        (SECOND, 1, RegistryError::IncompatibleDimension),
        (CENTIMETRE, 1, RegistryError::ExplicitConversionRequired),
        (METRE, 1, RegistryError::Overflow),
    ] {
        fail(&mut m, &[literal(0, METRE, i64::MAX), literal(1, other, value),
            Instruction::Add { dst: 2, left: 0, right: 1 }, Instruction::Halt],
            4, Some(2), 3, Fault::Registry(expected));
    }
    fail(&mut m, &[literal(0, CENTIMETRE, 1),
        Instruction::Convert { dst: 1, src: 0, target: METRE }, Instruction::Halt],
        3, Some(1), 2, Fault::Registry(RegistryError::InexactConversion));
}

#[test]
fn register_and_value_types_are_checked() {
    let mut m = machine();
    assert_eq!(m.read(REGISTER_COUNT), Err(Fault::InvalidRegister));
    fail(&mut m, &[literal(REGISTER_COUNT, METRE, 1), Instruction::Halt],
        2, Some(0), 1, Fault::InvalidRegister);
    fail(&mut m, &[Instruction::Assert { src: 0 }, Instruction::Halt],
        2, Some(0), 1, Fault::EmptyRegister);
    fail(&mut m, &[literal(0, METRE, 1), Instruction::Assert { src: 0 }, Instruction::Halt],
        3, Some(1), 2, Fault::WrongValueKind);
    fail(&mut m, &[literal(0, METRE, 1), Instruction::Equiv { dst: 1, left: 0, right: 0 },
        Instruction::Store { src: 1, id: 4 }, Instruction::Halt],
        4, Some(2), 3, Fault::WrongValueKind);
}

#[test]
fn fuel_and_program_shape_are_bounded() {
    let mut m = machine();
    fail(&mut m, &[], 1, None, 0, Fault::EmptyProgram);
    fail(&mut m, &[literal(0, METRE, 1)], 1, None, 0, Fault::MissingHalt);
    fail(&mut m, &[Instruction::Halt, Instruction::Halt], 2, None, 0, Fault::EarlyHalt);
    fail(&mut m, &[Instruction::Halt; MAX_PROGRAM+1], usize::MAX, None, 0, Fault::ProgramTooLong);
    fail(&mut m, &[literal(0, METRE, 1), Instruction::Halt], 0, Some(0), 0, Fault::FuelExhausted);
    fail(&mut m, &[literal(0, METRE, 1), Instruction::Halt], 1, Some(1), 1, Fault::FuelExhausted);
    let mut max = [literal(0, METRE, 1); MAX_PROGRAM];
    max[MAX_PROGRAM-1] = Instruction::Halt;
    assert_eq!(m.execute(&max, MAX_PROGRAM).unwrap().spent, MAX_PROGRAM);
}

#[test]
fn graph_rejections_and_path_bounds_are_transactional() {
    let mut m = machine();
    fail(&mut m, &[literal(0, METRE, 2), Instruction::Store { src: 0, id: 1 }, Instruction::Halt],
        3, Some(1), 2, Fault::Graph(GraphError::DuplicateObject));
    fail(&mut m, &[Instruction::Load { dst: 0, id: 99 }, Instruction::Halt],
        2, Some(0), 1, Fault::Graph(GraphError::MissingObject));
    fail(&mut m, &[Instruction::Compose { dst: 0, edges: &[1; MAX_PATH+1] }, Instruction::Halt],
        2, Some(0), 1, Fault::Graph(GraphError::PathTooLong));
    fail(&mut m, &[Instruction::Relate { relation: edge(1, 1, 2, RelationKind::ExactConversion) },
        Instruction::Compose { dst: 0, edges: &[1, 99] }, Instruction::Halt],
        3, Some(1), 2, Fault::Graph(GraphError::MissingRelation));
}

#[test]
fn committed_registers_persist_but_receipt_is_not_authority() {
    let mut m = machine();
    m.execute(&[literal(0, SECOND, 1), Instruction::Halt], 2).unwrap();
    m.execute(&[Instruction::Convert { dst: 1, src: 0, target: MILLISECOND }, Instruction::Halt], 2).unwrap();
    assert_eq!(m.read(1), Ok(Value::Quantity(q(MILLISECOND, 1000))));
    fail(&mut m, &[Instruction::Store { src: 1, id: 4 }, Instruction::Halt],
        1, Some(1), 1, Fault::FuelExhausted);
    assert_eq!(m.graph().object_count(), 3);
}
