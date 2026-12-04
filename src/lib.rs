#![no_std]
#![forbid(unsafe_code)]

//! LOGOS R0.1: one-byte payloads with explicit, validated interpretations.
//! Tags are declarations, not authentication, truth or action authority.

pub mod registry;
pub mod relations;
pub mod vm;
pub mod intent;
pub mod living;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    Unknown = 0,
    Unsigned = 1,
    Ascii = 2,
    Gray8 = 3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidAscii,
    InvalidWire,
    UnsupportedVersion,
    UnknownKind,
    WrongKind,
    Overflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Atom {
    kind: Kind,
    payload: u8,
}

/// Structural witness of a deliberate reinterpretation; not a signed receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reinterpretation {
    before: Atom,
    after: Atom,
}

impl Reinterpretation {
    pub const fn before(self) -> Atom {
        self.before
    }

    pub const fn after(self) -> Atom {
        self.after
    }
}

impl Atom {
    pub const WIRE_VERSION: u8 = 1;
    pub const WIRE_LEN: usize = 4;

    pub const fn raw(payload: u8) -> Self {
        Self {
            kind: Kind::Unknown,
            payload,
        }
    }

    /// Explicit caller declaration; validates only representational constraints.
    pub const fn declare(payload: u8, kind: Kind) -> Result<Self, Error> {
        if matches!(kind, Kind::Ascii) && payload > 127 {
            return Err(Error::InvalidAscii);
        }
        Ok(Self { kind, payload })
    }

    pub const fn kind(self) -> Kind {
        self.kind
    }

    pub const fn payload(self) -> u8 {
        self.payload
    }

    pub fn as_unsigned(self) -> Result<u8, Error> {
        match self.kind {
            Kind::Unsigned => Ok(self.payload),
            _ => Err(Error::WrongKind),
        }
    }

    /// ASCII control codes are valid but are not necessarily printable.
    pub fn as_ascii(self) -> Result<char, Error> {
        match self.kind {
            Kind::Ascii => Ok(char::from(self.payload)),
            _ => Err(Error::WrongKind),
        }
    }

    pub fn as_gray8(self) -> Result<[u8; 3], Error> {
        match self.kind {
            Kind::Gray8 => Ok([self.payload; 3]),
            _ => Err(Error::WrongKind),
        }
    }

    pub fn reinterpret(self, target: Kind) -> Result<Reinterpretation, Error> {
        let after = Self::declare(self.payload, target)?;
        Ok(Reinterpretation {
            before: self,
            after,
        })
    }

    pub fn checked_add(self, other: Self) -> Result<Self, Error> {
        let value = self
            .as_unsigned()?
            .checked_add(other.as_unsigned()?)
            .ok_or(Error::Overflow)?;
        Self::declare(value, Kind::Unsigned)
    }

    /// Canonical wire form: magic 0xD9, version, kind, payload.
    pub const fn encode(self) -> [u8; Self::WIRE_LEN] {
        [0xD9, Self::WIRE_VERSION, self.kind as u8, self.payload]
    }

    /// Untrusted wire input remains an untrusted declaration after decoding.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let [magic, version, tag, payload] = bytes else {
            return Err(Error::InvalidWire);
        };
        if *magic != 0xD9 {
            return Err(Error::InvalidWire);
        }
        if *version != Self::WIRE_VERSION {
            return Err(Error::UnsupportedVersion);
        }
        let kind = match tag {
            0 => Kind::Unknown,
            1 => Kind::Unsigned,
            2 => Kind::Ascii,
            3 => Kind::Gray8,
            _ => return Err(Error::UnknownKind),
        };
        Self::declare(*payload, kind)
    }
}
