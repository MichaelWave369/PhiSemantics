use phisemantics::{registry::*, relations::Graph, vm::*};

fn main() {
    let mut machine = Machine::new(Graph::new(369).unwrap());
    let program = [
        Instruction::Literal { dst: 0, key: METRE, value: 1 },
        Instruction::Convert { dst: 0, src: 0, target: CENTIMETRE },
        Instruction::Literal { dst: 1, key: CENTIMETRE, value: 50 },
        Instruction::Add { dst: 2, left: 0, right: 1 },
        Instruction::Store { src: 2, id: 1 },
        Instruction::Halt,
    ];
    println!("Committed: {:?}", machine.execute(&program, 6).unwrap());
    println!("Output: {:?}", machine.read(2).unwrap());
    let before = machine.clone();
    let bad = [
        Instruction::Literal { dst: 1, key: SECOND, value: 1 },
        Instruction::Add { dst: 2, left: 0, right: 1 },
        Instruction::Halt,
    ];
    println!("Rejected: {:?}", machine.execute(&bad, 3));
    assert_eq!(machine, before);
}
