use phisemantics::living::Witness;
fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let bytes=if args.is_empty() { Witness::infer([(0,4),(1,7)]).unwrap().encode().to_vec() }
    else {
        assert_eq!(args.len(),1);
        let s=args[0].as_bytes();
        assert_eq!(s.len(),16);
        assert!(s.iter().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b)));
        (0..8).map(|i| u8::from_str_radix(&args[0][2*i..2*i+2],16).unwrap()).collect()
    };
    let witness=Witness::decode(&bytes).expect("invalid relation witness");
    let values: Vec<_>=(0..31).map(|x| witness.relation().apply(x).unwrap().to_string()).collect();
    println!("{}",values.join(","));
}
