use phisemantics::{Atom, Error, Kind};

#[test]
fn one_payload_three_meanings() {
    let raw = Atom::raw(65);
    let text = raw.reinterpret(Kind::Ascii).unwrap().after();
    let number = raw.reinterpret(Kind::Unsigned).unwrap().after();
    let pixel = raw.reinterpret(Kind::Gray8).unwrap().after();
    assert_eq!(text.as_ascii(), Ok('A'));
    assert_eq!(number.as_unsigned(), Ok(65));
    assert_eq!(pixel.as_gray8(), Ok([65; 3]));
    assert_ne!(text, number);
    assert_ne!(number, pixel);
    assert_eq!(text.payload(), pixel.payload());
}

#[test]
fn unknown_rejects_semantic_operations() {
    let raw = Atom::raw(65);
    assert_eq!(raw.as_ascii(), Err(Error::WrongKind));
    assert_eq!(raw.as_unsigned(), Err(Error::WrongKind));
    assert_eq!(raw.as_gray8(), Err(Error::WrongKind));
}

#[test]
fn explicit_reinterpretation_preserves_payload_and_history() {
    let raw = Atom::raw(65);
    let witness = raw.reinterpret(Kind::Ascii).unwrap();
    assert_eq!(witness.before(), raw);
    assert_eq!(witness.after().payload(), raw.payload());
    assert_eq!(witness.after().kind(), Kind::Ascii);
    assert_eq!(raw.kind(), Kind::Unknown);
}

#[test]
fn invalid_ascii_and_wrong_kind_fail() {
    assert_eq!(Atom::declare(128, Kind::Ascii), Err(Error::InvalidAscii));
    assert_eq!(Atom::raw(255).reinterpret(Kind::Ascii), Err(Error::InvalidAscii));
    let ascii = Atom::declare(65, Kind::Ascii).unwrap();
    assert_eq!(ascii.as_unsigned(), Err(Error::WrongKind));
    assert_eq!(ascii.checked_add(ascii), Err(Error::WrongKind));
}

#[test]
fn checked_add_is_typed_and_bounded() {
    let a = Atom::declare(250, Kind::Unsigned).unwrap();
    let b = Atom::declare(5, Kind::Unsigned).unwrap();
    let c = Atom::declare(6, Kind::Unsigned).unwrap();
    assert_eq!(a.checked_add(b).unwrap().as_unsigned(), Ok(255));
    assert_eq!(a.checked_add(c), Err(Error::Overflow));
    assert_eq!(a.checked_add(Atom::raw(5)), Err(Error::WrongKind));
}

#[test]
fn exhaustive_validity_and_round_trip() {
    let mut count = 0;
    for kind in [Kind::Unknown, Kind::Unsigned, Kind::Ascii, Kind::Gray8] {
        for payload in 0..=u8::MAX {
            match Atom::declare(payload, kind) {
                Ok(atom) => {
                    assert!(kind != Kind::Ascii || payload <= 127);
                    assert_eq!(Atom::decode(&atom.encode()), Ok(atom));
                    count += 1;
                }
                Err(e) => {
                    assert_eq!(e, Error::InvalidAscii);
                    assert_eq!(kind, Kind::Ascii);
                    assert!(payload > 127);
                }
            }
        }
    }
    assert_eq!(count, 896);
}

#[test]
fn wire_rejects_malformed_unknown_and_noncanonical() {
    assert_eq!(Atom::decode(&[]), Err(Error::InvalidWire));
    assert_eq!(Atom::decode(&[0xD9, 1, 1]), Err(Error::InvalidWire));
    assert_eq!(Atom::decode(&[0xD9, 1, 1, 65, 0]), Err(Error::InvalidWire));
    assert_eq!(Atom::decode(&[0, 1, 1, 65]), Err(Error::InvalidWire));
    assert_eq!(Atom::decode(&[0xD9, 2, 1, 65]), Err(Error::UnsupportedVersion));
    for tag in 4..=u8::MAX {
        assert_eq!(Atom::decode(&[0xD9, 1, tag, 65]), Err(Error::UnknownKind));
    }
    assert_eq!(Atom::decode(&[0xD9, 1, 2, 255]), Err(Error::InvalidAscii));
    assert_eq!(Atom::raw(65).encode(), [0xD9, 1, 0, 65]);
}

#[test]
fn ascii_control_codes_are_not_rejected() {
    assert_eq!(Atom::declare(0, Kind::Ascii).unwrap().as_ascii(), Ok('\0'));
    assert_eq!(Atom::declare(127, Kind::Ascii).unwrap().as_ascii(), Ok('\u{7f}'));
}

#[test]
fn exhaustive_addition_matches_checked_u8() {
    for a in 0..=u8::MAX {
        for b in 0..=u8::MAX {
            let left = Atom::declare(a, Kind::Unsigned).unwrap();
            let right = Atom::declare(b, Kind::Unsigned).unwrap();
            let expected = a.checked_add(b).ok_or(Error::Overflow);
            assert_eq!(left.checked_add(right).and_then(Atom::as_unsigned), expected);
        }
    }
}
