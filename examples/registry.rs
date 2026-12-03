use phisemantics::registry::*;

fn main() {
    let m = Quantity::declare(METRE, 1).unwrap();
    let cm = Quantity::declare(CENTIMETRE, 100).unwrap();
    let ms = Quantity::declare(MILLISECOND, 100).unwrap();
    println!("1 m equals 100 cm: {:?}", m.equivalent(cm));
    println!("100 cm equals 100 ms: {:?}", cm.equivalent(ms));
    println!("1 m + 100 cm without conversion: {:?}", m.checked_add(cm));
    let converted = m.convert(CENTIMETRE).unwrap().after();
    println!("Explicit conversion and addition: {} cm", converted.checked_add(cm).unwrap().value());
    println!("100 cm wire: {:02x?}", cm.encode());
}
