use phisemantics::registry::*;
use phisemantics::relations::*;

fn main() {
    let mut g = Graph::new(369).unwrap();
    for (id, key, value) in [(1, METRE, 1), (2, CENTIMETRE, 100), (3, MILLIMETRE, 1000)] {
        g.insert(Object { id, quantity: Quantity::declare(key, value).unwrap() }).unwrap();
    }
    for (id, from, to, kind) in [
        (1, 1, 2, RelationKind::ExactConversion),
        (2, 2, 3, RelationKind::ExactConversion),
        (3, 1, 2, RelationKind::ClaimsEquivalent),
        (4, 1, 2, RelationKind::ClaimsDifferent),
    ] {
        g.link(Relation { id, from, to, kind, evidence: id + 100 }).unwrap();
    }
    let assessment = g.assess(1, 2).unwrap();
    println!("Computed equivalent: {}", assessment.computed_equivalent);
    println!("Conflicting assertions: {}", assessment.has_conflicting_claims());
    println!("Refuted assertion: {}", assessment.has_refuted_claim());
    let path = g.compose(&[1, 2]).unwrap();
    println!("Scope {}: {} -> {}, edges {:?}", path.scope(), path.from().id, path.to().id, path.edges());
}
