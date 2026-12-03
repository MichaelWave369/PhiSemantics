use phisemantics::registry::*;
use phisemantics::relations::*;

fn obj(id: u64, key: SchemaKey, value: i64) -> Object {
    Object { id, quantity: Quantity::declare(key, value).unwrap() }
}
fn edge(id: u64, from: u64, to: u64, kind: RelationKind, evidence: u64) -> Relation {
    Relation { id, from, to, kind, evidence }
}
fn graph() -> Graph {
    let mut g = Graph::new(369).unwrap();
    for o in [obj(1, METRE, 1), obj(2, CENTIMETRE, 100),
              obj(3, MILLIMETRE, 1000), obj(4, CENTIMETRE, 101),
              obj(5, MILLISECOND, 100)] {
        g.insert(o).unwrap();
    }
    g
}

#[test]
fn identity_is_not_equivalence() {
    let g = graph();
    let a = g.object(1).unwrap();
    let b = g.object(2).unwrap();
    assert_ne!(a.id, b.id);
    assert_ne!(a.quantity, b.quantity);
    assert!(g.assess(1, 2).unwrap().computed_equivalent);
    assert_eq!(g.assess(1, 2).unwrap().equivalent_claims, 0);
    assert_eq!(g.scope(), 369);
}

#[test]
fn identifiers_are_immutable_and_scoped() {
    assert_eq!(Graph::new(0), Err(GraphError::InvalidId));
    let mut g = graph();
    let before = g.clone();
    assert_eq!(g.insert(obj(0, METRE, 1)), Err(GraphError::InvalidId));
    assert_eq!(g.insert(obj(1, METRE, 2)), Err(GraphError::DuplicateObject));
    assert_eq!(g, before);
    let mut other = Graph::new(370).unwrap();
    other.insert(obj(1, METRE, 2)).unwrap();
    assert_ne!(g.scope(), other.scope());
    assert_ne!(g.object(1), other.object(1));
}

#[test]
fn explicit_claims_preserve_conflict_and_refutation() {
    let mut g = graph();
    g.link(edge(1, 2, 1, RelationKind::ClaimsEquivalent, 11)).unwrap();
    g.link(edge(2, 1, 2, RelationKind::ClaimsDifferent, 12)).unwrap();
    let a = g.assess(1, 2).unwrap();
    assert!(a.computed_equivalent && a.has_conflicting_claims() && a.has_refuted_claim());
    assert_eq!(a.equivalent_claims, 1);
    assert_eq!(a.different_claims, 1);
    assert_eq!(g.assess(2, 1), Ok(a));
    assert_eq!(g.relation(1).unwrap().evidence, 11);
    assert_eq!(g.relation(1).unwrap().from, 1);
    g.link(edge(3, 2, 4, RelationKind::ClaimsEquivalent, 13)).unwrap();
    let b = g.assess(2, 4).unwrap();
    assert!(!b.computed_equivalent && b.has_refuted_claim() && !b.has_conflicting_claims());
}

#[test]
fn evidence_counts_are_not_truth_or_votes() {
    let mut g = graph();
    for id in 1..=3 {
        g.link(edge(id, 1, 2, RelationKind::ClaimsDifferent, id)).unwrap();
    }
    let a = g.assess(1, 2).unwrap();
    assert_eq!(a.different_claims, 3);
    assert!(a.computed_equivalent && a.has_refuted_claim());
}

#[test]
fn checked_conversions_and_path_composition() {
    let mut g = graph();
    g.link(edge(10, 1, 2, RelationKind::ExactConversion, 41)).unwrap();
    g.link(edge(11, 2, 3, RelationKind::ExactConversion, 42)).unwrap();
    let p = g.compose(&[10, 11]).unwrap();
    assert_eq!(p.scope(), 369);
    assert_eq!(p.from(), g.object(1).unwrap());
    assert_eq!(p.to(), g.object(3).unwrap());
    assert_eq!(p.edges(), &[10, 11]);
    assert_eq!(p.from().quantity.convert(MILLIMETRE).unwrap().after(), p.to().quantity);
    assert_eq!(g.assess(1, 3).unwrap().conversions, 0);
    assert_eq!(g.assess(1, 2).unwrap().conversions, 1);
}

#[test]
fn invalid_conversions_and_claims_leave_state_unchanged() {
    let mut g = graph();
    let before = g.clone();
    assert_eq!(g.link(edge(1, 1, 4, RelationKind::ExactConversion, 1)), Err(GraphError::ConversionMismatch));
    assert_eq!(g.link(edge(1, 4, 1, RelationKind::ExactConversion, 1)), Err(GraphError::Registry(RegistryError::InexactConversion)));
    assert_eq!(g.link(edge(1, 2, 5, RelationKind::ClaimsEquivalent, 1)), Err(GraphError::Registry(RegistryError::IncompatibleDimension)));
    assert_eq!(g.assess(2, 5), Err(GraphError::Registry(RegistryError::IncompatibleDimension)));
    assert_eq!(g, before);
}

#[test]
fn reject_duplicate_dangling_and_zero_references() {
    let mut g = graph();
    g.link(edge(1, 1, 2, RelationKind::ClaimsEquivalent, 1)).unwrap();
    let before = g.clone();
    assert_eq!(g.link(edge(1, 2, 3, RelationKind::ClaimsDifferent, 2)), Err(GraphError::DuplicateRelation));
    assert_eq!(g.link(edge(2, 2, 1, RelationKind::ClaimsEquivalent, 1)), Err(GraphError::DuplicateAssertion));
    assert_eq!(g.link(edge(2, 1, 99, RelationKind::ClaimsEquivalent, 2)), Err(GraphError::MissingObject));
    assert_eq!(g.link(edge(2, 1, 2, RelationKind::ClaimsEquivalent, 0)), Err(GraphError::InvalidId));
    assert_eq!(g.link(edge(0, 1, 2, RelationKind::ClaimsEquivalent, 2)), Err(GraphError::InvalidId));
    assert_eq!(g.link(edge(2, 1, 1, RelationKind::ClaimsEquivalent, 2)), Err(GraphError::SelfRelation));
    assert_eq!(g, before);
}

#[test]
fn path_refuses_wrong_direction_claims_missing_and_unbounded() {
    let mut g = graph();
    g.link(edge(1, 1, 2, RelationKind::ExactConversion, 1)).unwrap();
    g.link(edge(2, 2, 3, RelationKind::ExactConversion, 2)).unwrap();
    g.link(edge(3, 1, 3, RelationKind::ClaimsEquivalent, 3)).unwrap();
    assert_eq!(g.compose(&[]), Err(GraphError::EmptyPath));
    assert_eq!(g.compose(&[1; MAX_PATH + 1]), Err(GraphError::PathTooLong));
    assert_eq!(g.compose(&[2, 1]), Err(GraphError::DisconnectedPath));
    assert_eq!(g.compose(&[3]), Err(GraphError::NonConversionEdge));
    assert_eq!(g.compose(&[1, 99]), Err(GraphError::MissingRelation));
}

#[test]
fn finite_capacity_is_atomic_and_cycles_are_bounded() {
    let mut g = Graph::new(1).unwrap();
    for i in 1..=MAX_OBJECTS {
        g.insert(obj(i as u64, METRE, 1)).unwrap();
    }
    let before = g.clone();
    assert_eq!(g.insert(obj(99, METRE, 1)), Err(GraphError::ObjectCapacity));
    assert_eq!(g, before);
    for i in 1..=MAX_RELATIONS {
        let (a, b) = if i % 2 == 1 { (1, 2) } else { (2, 1) };
        g.link(edge(i as u64, a, b, RelationKind::ExactConversion, i as u64)).unwrap();
    }
    let before = g.clone();
    assert_eq!(g.link(edge(99, 1, 2, RelationKind::ExactConversion, 99)), Err(GraphError::RelationCapacity));
    assert_eq!(g, before);
    let path = core::array::from_fn::<_, MAX_PATH, _>(|i| if i % 2 == 0 { 1 } else { 2 });
    let witness = g.compose(&path).unwrap();
    assert_eq!(witness.edges().len(), MAX_PATH);
    assert_eq!(witness.from(), witness.to());
}
