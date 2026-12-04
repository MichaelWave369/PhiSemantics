use phisemantics::living::*;
#[test]
fn known_relation() {
    let w=Witness::infer([(0,4),(1,7)]).unwrap();
    assert_eq!(w.relation().coefficients(),(3,4));
    assert_eq!(w.relation().apply(30),Ok(1));
}
#[test]
fn canonical_anchor_order() {
    assert_eq!(Witness::infer([(1,7),(0,4)]),Witness::infer([(0,4),(1,7)]));
}
#[test]
fn invalid_domain() {
    assert_eq!(Affine::new(0,1),Err(LivingError::ZeroSlope));
    assert_eq!(Affine::new(31,1),Err(LivingError::Domain));
    assert_eq!(Affine::new(1,31),Err(LivingError::Domain));
    assert_eq!(Affine::new(1,0).unwrap().apply(31),Err(LivingError::Domain));
    assert_eq!(Witness::infer([(31,0),(1,2)]),Err(LivingError::Domain));
}
#[test]
fn ambiguous_and_constant_anchors() {
    assert_eq!(Witness::infer([(1,2),(1,3)]),Err(LivingError::DuplicateAnchor));
    assert_eq!(Witness::infer([(1,2),(2,2)]),Err(LivingError::Inconsistent));
}
#[test]
fn wire_rejects_invalid_shape() {
    let w=Witness::infer([(0,4),(1,7)]).unwrap().encode();
    for len in 0..8 { assert_eq!(Witness::decode(&w[..len]),Err(LivingError::Wire)); }
    let mut b=w; b[0]=0; assert_eq!(Witness::decode(&b),Err(LivingError::Wire));
    let mut b=w; b[1]=2; assert_eq!(Witness::decode(&b),Err(LivingError::Version));
    let mut b=w; b[4]=1;b[5]=7;b[6]=0;b[7]=4;
    assert_eq!(Witness::decode(&b),Err(LivingError::Wire));
}
#[test]
fn altered_coefficients_rejected() {
    let mut b=Witness::infer([(0,4),(1,7)]).unwrap().encode();
    b[2]=4; assert_eq!(Witness::decode(&b),Err(LivingError::Inconsistent));
}
#[test]
fn all_maps_roundtrip_and_execute() {
    for a in 1..31 { for b in 0..31 {
        let f=Affine::new(a,b).unwrap();
        let w=Witness::infer([(7,f.apply(7).unwrap()),(19,f.apply(19).unwrap())]).unwrap();
        assert_eq!(w.relation(),f);
        let recovered=Witness::decode(&w.encode()).unwrap();
        for x in 0..31 { assert_eq!(recovered.relation().apply(x),f.apply(x)); }
    }}
}
#[test]
fn composition_matches_sequential_execution() {
    for a in 1..31 { for b in 0..31 {
        let f=Affine::new(a,b).unwrap();
        let g=Affine::new(7,9).unwrap();
        for x in 0..31 { assert_eq!(g.compose(f).apply(x),g.apply(f.apply(x).unwrap())); }
    }}
}
#[test]
fn consistent_relabeling_is_not_authentication() {
    let a=Witness::infer([(0,4),(1,7)]).unwrap();
    let b=Witness::infer([(0,5),(1,8)]).unwrap();
    assert_ne!(a,b);
    assert_eq!(Witness::decode(&b.encode()),Ok(b));
}
