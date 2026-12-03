use phisemantics::{Atom, Kind};

fn main() {
    let raw = Atom::raw(0x41);
    println!("Raw: {:08b}; kind: {:?}", raw.payload(), raw.kind());
    let text = raw.reinterpret(Kind::Ascii).unwrap().after();
    let number = raw.reinterpret(Kind::Unsigned).unwrap().after();
    let pixel = raw.reinterpret(Kind::Gray8).unwrap().after();
    println!("ASCII: {}", text.as_ascii().unwrap());
    println!("Unsigned: {}", number.as_unsigned().unwrap());
    println!("Gray8 RGB: {:?}", pixel.as_gray8().unwrap());
    println!("Raw as number: {:?}", raw.as_unsigned());
    println!("Text wire: {:02x?}", text.encode());
}
