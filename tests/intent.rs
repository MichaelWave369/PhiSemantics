use phisemantics::{intent::*, registry::*, vm::*};

const TEXT: &str = include_str!("../fixtures/bridge_identity.contract");
fn args() -> [Binding<'static>; 2] {
    [Binding { name: "distance", schema: CENTIMETRE, number: 369.0 },
     Binding { name: "elapsed", schema: MILLISECOND, number: -9.0 }]
}

#[test]
fn exact_identity_preserves_named_values_units_and_output_order() {
    let c = Contract::parse(TEXT).unwrap();
    assert_eq!(c.function(), "bridge_identity");
    assert_eq!(c.inputs(), &["distance", "elapsed"]);
    assert_eq!(c.outputs(), &["elapsed", "distance"]);
    let a = args();
    let plan = lower(&c, &a).unwrap();
    let result = execute(&c, &a, plan.instructions(), 3).unwrap();
    let out: Vec<_> = result.outputs().collect();
    assert_eq!(out, vec![("elapsed", Quantity::declare(MILLISECOND, -9).unwrap()),
                         ("distance", Quantity::declare(CENTIMETRE, 369).unwrap())]);
    assert_eq!(result.receipt.spent, 3);
    assert_eq!(result.receipt.object_count, 0);
    assert_eq!(result.receipt.relation_count, 0);
    assert_eq!(execute(&c, &a, plan.instructions(), 3), Ok(result));
    let mut reordered = a;
    reordered.swap(0, 1);
    assert_eq!(lower(&c, &reordered), Ok(plan));
}

#[test]
fn malformed_projection_rejected() {
    for bad in [
        TEXT.replace("v1", "v2"), TEXT.replace("identity\n", "compute\n"),
        TEXT.replace("function\tbridge_identity", "function\tunsafe"),
        TEXT.replace('\n', "\r\n"), format!("{TEXT}\n"),
        TEXT.trim_end().to_owned(), TEXT.replace("distance\tnumber", "dîstance\tnumber"),
        TEXT.replace("input\tdistance", "input\t_"), "x".repeat(MAX_BYTES + 1),
    ] { assert!(Contract::parse(&bad).is_err(), "{bad:?}"); }
}

#[test]
fn unsupported_types_and_interface_changes_refused() {
    for kind in ["boolean", "string", "borrowed_string", "quantity"] {
        assert_eq!(Contract::parse(&TEXT.replace("number", kind)), Err(BridgeError::UnsupportedType));
    }
    assert_eq!(Contract::parse(&TEXT.replace("output\tdistance", "output\tother")), Err(BridgeError::Interface));
    assert_eq!(Contract::parse(&TEXT.replace("output\tdistance", "output\telapsed")), Err(BridgeError::Duplicate));
    assert_eq!(Contract::parse(&TEXT.replace("input\telapsed", "input\tdistance")), Err(BridgeError::Duplicate));
}

#[test]
fn exact_numeric_domain_and_signed_zero() {
    let c = Contract::parse(TEXT).unwrap();
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0, 1.5, -1.5,
              f64::MIN_POSITIVE, MAX_EXACT + 2.0, -MAX_EXACT - 2.0] {
        let mut a = args(); a[0].number = n;
        assert_eq!(lower(&c, &a), Err(BridgeError::NumericDomain));
    }
    for n in [-MAX_EXACT, MAX_EXACT, 0.0, -1.0, 1.0] {
        let mut a = args(); a[0].number = n;
        let p = lower(&c, &a).unwrap();
        let result = execute(&c, &a, p.instructions(), 3).unwrap();
        let q = result.outputs().nth(1).unwrap().1;
        assert_eq!((q.value() as f64).to_bits(), n.to_bits());
    }
}

#[test]
fn bindings_require_exact_names_and_registered_units() {
    let c = Contract::parse(TEXT).unwrap();
    let mut a = args();
    assert_eq!(lower(&c, &a[..1]), Err(BridgeError::Binding));
    a[1].name = "distance";
    assert_eq!(lower(&c, &a), Err(BridgeError::Binding));
    a = args(); a[1].name = "other";
    assert_eq!(lower(&c, &a), Err(BridgeError::Binding));
    a = args(); a[0].schema.revision = 2;
    assert_eq!(lower(&c, &a), Err(BridgeError::Registry(RegistryError::UnsupportedRevision)));
}

#[test]
fn candidate_tampering_rejected_before_execution() {
    let c = Contract::parse(TEXT).unwrap();
    let a = args();
    let p = lower(&c, &a).unwrap();
    let mut code = p.instructions().to_vec();
    for bad in [
        Instruction::Literal { dst: 0, key: CENTIMETRE, value: 370 },
        Instruction::Literal { dst: 0, key: MILLISECOND, value: 369 },
        Instruction::Literal { dst: 1, key: CENTIMETRE, value: 369 },
        Instruction::Store { src: 0, id: 1 },
    ] {
        code[0] = bad;
        assert_eq!(execute(&c, &a, &code, 0), Err(BridgeError::CandidateMismatch));
    }
    assert_eq!(verify_candidate(&c, &a, &p.instructions()[..2]), Err(BridgeError::CandidateMismatch));
}

#[test]
fn fuel_failure_has_no_result() {
    let c = Contract::parse(TEXT).unwrap();
    let a = args(); let p = lower(&c, &a).unwrap();
    assert_eq!(execute(&c, &a, p.instructions(), 2),
        Err(BridgeError::Execution(Failure { pc: Some(2), spent: 2, fault: Fault::FuelExhausted })));
}

#[test]
fn eight_field_bound_and_reordered_interface() {
    let mut text = "vibe-native-contract-v1\nfunction\tid\ngoal\tidentity\n".to_owned();
    for i in 0..MAX_FIELDS { text.push_str(&format!("input\tx{i}\tnumber\n")); }
    let input_only = text.clone();
    for i in (0..MAX_FIELDS).rev() { text.push_str(&format!("output\tx{i}\tnumber\n")); }
    let c = Contract::parse(&text).unwrap();
    let names: Vec<_> = (0..MAX_FIELDS).map(|i| format!("x{i}")).collect();
    let a: Vec<_> = names.iter().enumerate().map(|(i, n)| Binding { name: n, schema: METRE, number: i as f64 }).collect();
    let p = lower(&c, &a).unwrap();
    assert_eq!(p.instructions().len(), 9);
    let result = execute(&c, &a, p.instructions(), 9).unwrap();
    assert_eq!(result.outputs().next().unwrap().1.value(), 7);
    assert_eq!(result.outputs().last().unwrap().1.value(), 0);
    assert_eq!(Contract::parse(&(input_only + "input\tx8\tnumber\n")), Err(BridgeError::Capacity));
}

#[test]
fn representation_binding_is_not_derived_from_vibe() {
    let c = Contract::parse(TEXT).unwrap();
    let mut a = args();
    let p = lower(&c, &a).unwrap();
    a[0].schema = SECOND;
    assert_eq!(verify_candidate(&c, &a, p.instructions()), Err(BridgeError::CandidateMismatch));
    let new_plan = lower(&c, &a).unwrap();
    let r = execute(&c, &a, new_plan.instructions(), 3).unwrap();
    assert_eq!(r.outputs().last().unwrap().1.key(), SECOND);
}
