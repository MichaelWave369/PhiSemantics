use phisemantics::{Atom, registry::*};

fn q(key: SchemaKey, value: i64) -> Quantity {
    Quantity::declare(key, value).unwrap()
}

#[test]
fn registry_keys_are_unique_and_exact() {
    for (i, s) in SCHEMAS.iter().enumerate() {
        assert_eq!(lookup(s.key), Ok(s));
        assert!(s.base_scale > 0);
        for other in &SCHEMAS[i + 1..] {
            assert_ne!(s.key.id, other.key.id);
        }
        assert_eq!(lookup(SchemaKey { revision: 2, ..s.key }), Err(RegistryError::UnsupportedRevision));
        assert_eq!(lookup(SchemaKey { revision: 0, ..s.key }), Err(RegistryError::UnsupportedRevision));
    }
    assert_eq!(lookup(SchemaKey { id: 999, revision: 1 }), Err(RegistryError::UnknownSchema));
}

#[test]
fn equal_quantity_different_representation() {
    let m = q(METRE, 1);
    let cm = q(CENTIMETRE, 100);
    assert_ne!(m, cm);
    assert_eq!(m.equivalent(cm), Ok(true));
    assert_eq!(m.equivalent(q(CENTIMETRE, 101)), Ok(false));
    let receipt = m.convert(CENTIMETRE).unwrap();
    assert_eq!(receipt.before(), m);
    assert_eq!(receipt.after(), cm);
    assert_eq!(cm.convert(METRE).unwrap().after(), m);
}

#[test]
fn identical_payload_different_dimensions() {
    let a = q(CENTIMETRE, 100);
    let b = q(MILLISECOND, 100);
    assert_eq!(a.value(), b.value());
    assert_eq!(a.equivalent(b), Err(RegistryError::IncompatibleDimension));
    assert_eq!(a.convert(b.key()), Err(RegistryError::IncompatibleDimension));
    assert_eq!(a.checked_add(b), Err(RegistryError::IncompatibleDimension));
    assert_eq!(q(METRE, 0).equivalent(q(SECOND, 0)), Err(RegistryError::IncompatibleDimension));
}

#[test]
fn addition_needs_explicit_conversion() {
    let a = q(METRE, 1);
    let b = q(CENTIMETRE, 50);
    assert_eq!(a.checked_add(b), Err(RegistryError::ExplicitConversionRequired));
    assert_eq!(a.convert(CENTIMETRE).unwrap().after().checked_add(b), Ok(q(CENTIMETRE, 150)));
}

#[test]
fn inexact_positive_and_negative_conversions_refused() {
    for value in [-101, -1, 1, 101] {
        assert_eq!(q(CENTIMETRE, value).convert(METRE), Err(RegistryError::InexactConversion));
    }
    assert_eq!(q(CENTIMETRE, -100).convert(METRE).unwrap().after(), q(METRE, -1));
}

#[test]
fn overflow_and_widened_equality() {
    for value in [i64::MIN, i64::MAX] {
        let a = q(METRE, value);
        assert_eq!(a.equivalent(a), Ok(true));
        assert_eq!(a.convert(MILLIMETRE), Err(RegistryError::Overflow));
        assert_eq!(a.convert(METRE).unwrap().after(), a);
    }
    assert_eq!(q(SECOND, i64::MAX).checked_add(q(SECOND, 1)), Err(RegistryError::Overflow));
    assert_eq!(q(SECOND, i64::MIN).checked_add(q(SECOND, -1)), Err(RegistryError::Overflow));
}

#[test]
fn canonical_signed_wire_and_atom_separation() {
    let a = q(CENTIMETRE, -1);
    assert_eq!(a.encode(), [0xDA,1,0,2,0,1,255,255,255,255,255,255,255,255]);
    assert_eq!(Quantity::decode(&a.encode()), Ok(a));
    assert!(Atom::decode(&a.encode()).is_err());
    assert_eq!(Quantity::decode(&Atom::raw(65).encode()), Err(RegistryError::InvalidWire));
    for s in SCHEMAS {
        for value in [i64::MIN, -100, -1, 0, 1, 100, i64::MAX] {
            let a = q(s.key, value);
            assert_eq!(Quantity::decode(&a.encode()), Ok(a));
        }
    }
}

#[test]
fn malformed_wire_and_unknown_keys_refused() {
    let wire = q(METRE, 1).encode();
    for len in 0..wire.len() {
        assert_eq!(Quantity::decode(&wire[..len]), Err(RegistryError::InvalidWire));
    }
    let mut extended = [0; 15];
    extended[..14].copy_from_slice(&wire);
    assert_eq!(Quantity::decode(&extended), Err(RegistryError::InvalidWire));
    let mut bad = wire;
    bad[0] = 0xD9;
    assert_eq!(Quantity::decode(&bad), Err(RegistryError::InvalidWire));
    bad = wire;
    bad[1] = 2;
    assert_eq!(Quantity::decode(&bad), Err(RegistryError::UnsupportedWireVersion));
    bad = wire;
    bad[3] = 99;
    assert_eq!(Quantity::decode(&bad), Err(RegistryError::UnknownSchema));
    bad = wire;
    bad[5] = 2;
    assert_eq!(Quantity::decode(&bad), Err(RegistryError::UnsupportedRevision));
}

#[test]
fn all_pairs_exact_conversion_or_explicit_failure() {
    for a in SCHEMAS {
        for b in SCHEMAS {
            for value in -1000..=1000 {
                let source = q(a.key, value);
                let result = source.convert(b.key);
                if a.dimension != b.dimension {
                    assert_eq!(result, Err(RegistryError::IncompatibleDimension));
                } else if value * a.base_scale % b.base_scale != 0 {
                    assert_eq!(result, Err(RegistryError::InexactConversion));
                } else {
                    let target = result.unwrap().after();
                    assert_eq!(target.value(), value * a.base_scale / b.base_scale);
                    assert_eq!(source.equivalent(target), Ok(true));
                    assert_eq!(target.convert(a.key).unwrap().after(), source);
                }
            }
        }
    }
}
