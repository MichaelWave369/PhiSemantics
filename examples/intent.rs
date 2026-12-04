use phisemantics::{intent::*, registry::*};

fn main() {
    let text = match std::env::args().nth(1) {
        Some(path) => std::fs::read_to_string(path).unwrap(),
        None => include_str!("../fixtures/bridge_identity.contract").to_owned(),
    };
    assert_eq!(text, include_str!("../fixtures/bridge_identity.contract"));
    let contract = Contract::parse(&text).unwrap();
    let bindings = [
        Binding { name: "distance", schema: CENTIMETRE, number: 369.0 },
        Binding { name: "elapsed", schema: MILLISECOND, number: -9.0 },
    ];
    let plan = lower(&contract, &bindings).unwrap();
    let result = execute(&contract, &bindings, plan.instructions(), 3).unwrap();
    let output: Vec<_> = result.outputs().collect();
    assert_eq!(output[0], ("elapsed", Quantity::declare(MILLISECOND, -9).unwrap()));
    assert_eq!(output[1], ("distance", Quantity::declare(CENTIMETRE, 369).unwrap()));
    for (name, q) in output { println!("{name}={} {}", q.value(), lookup(q.key()).unwrap().symbol); }
    println!("Instructions spent: {}", result.receipt.spent);
}
