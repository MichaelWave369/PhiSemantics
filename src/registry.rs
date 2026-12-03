//! LOGOS R0.2: immutable, versioned built-in quantity schemas.
//! Schema IDs are local to this experimental registry, not global identities.
//! All values are signed integer counts in the declared unit.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SchemaKey {
    pub id: u16,
    pub revision: u16,
}

pub const METRE: SchemaKey = SchemaKey { id: 1, revision: 1 };
pub const CENTIMETRE: SchemaKey = SchemaKey { id: 2, revision: 1 };
pub const MILLIMETRE: SchemaKey = SchemaKey { id: 3, revision: 1 };
pub const SECOND: SchemaKey = SchemaKey { id: 4, revision: 1 };
pub const MILLISECOND: SchemaKey = SchemaKey { id: 5, revision: 1 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dimension {
    Length,
    Duration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Schema {
    pub key: SchemaKey,
    pub symbol: &'static str,
    pub dimension: Dimension,
    /// Integer multiplier to millimetres or milliseconds, respectively.
    pub base_scale: i64,
}

pub const SCHEMAS: [Schema; 5] = [
    Schema { key: METRE, symbol: "m", dimension: Dimension::Length, base_scale: 1000 },
    Schema { key: CENTIMETRE, symbol: "cm", dimension: Dimension::Length, base_scale: 10 },
    Schema { key: MILLIMETRE, symbol: "mm", dimension: Dimension::Length, base_scale: 1 },
    Schema { key: SECOND, symbol: "s", dimension: Dimension::Duration, base_scale: 1000 },
    Schema { key: MILLISECOND, symbol: "ms", dimension: Dimension::Duration, base_scale: 1 },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegistryError {
    UnknownSchema,
    UnsupportedRevision,
    IncompatibleDimension,
    ExplicitConversionRequired,
    InexactConversion,
    Overflow,
    InvalidWire,
    UnsupportedWireVersion,
}

/// Exact lookup only. No latest-version fallback or caller-supplied definitions.
pub fn lookup(key: SchemaKey) -> Result<&'static Schema, RegistryError> {
    let schema = SCHEMAS.iter().find(|s| s.key.id == key.id)
        .ok_or(RegistryError::UnknownSchema)?;
    if schema.key.revision != key.revision {
        return Err(RegistryError::UnsupportedRevision);
    }
    Ok(schema)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Quantity {
    key: SchemaKey,
    value: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conversion {
    before: Quantity,
    after: Quantity,
}

impl Conversion {
    pub const fn before(self) -> Quantity { self.before }
    pub const fn after(self) -> Quantity { self.after }
}

impl Quantity {
    pub const WIRE_LEN: usize = 14;
    pub const WIRE_VERSION: u8 = 1;

    pub fn declare(key: SchemaKey, value: i64) -> Result<Self, RegistryError> {
        lookup(key)?;
        Ok(Self { key, value })
    }

    pub const fn key(self) -> SchemaKey { self.key }
    pub const fn value(self) -> i64 { self.value }

    fn compatible(self, target: SchemaKey) -> Result<(&'static Schema, &'static Schema), RegistryError> {
        let a = lookup(self.key)?;
        let b = lookup(target)?;
        if a.dimension != b.dimension {
            return Err(RegistryError::IncompatibleDimension);
        }
        Ok((a, b))
    }

    /// Exact dimension-aware equality, without overflowing i64 intermediate values.
    pub fn equivalent(self, other: Self) -> Result<bool, RegistryError> {
        let (a, b) = self.compatible(other.key)?;
        Ok(i128::from(self.value) * i128::from(a.base_scale)
            == i128::from(other.value) * i128::from(b.base_scale))
    }

    /// Exact integer conversion. No implicit rounding or relabeling.
    pub fn convert(self, target: SchemaKey) -> Result<Conversion, RegistryError> {
        let (a, b) = self.compatible(target)?;
        let numerator = i128::from(self.value) * i128::from(a.base_scale);
        let denominator = i128::from(b.base_scale);
        if numerator % denominator != 0 {
            return Err(RegistryError::InexactConversion);
        }
        let value = i64::try_from(numerator / denominator).map_err(|_| RegistryError::Overflow)?;
        Ok(Conversion { before: self, after: Self::declare(target, value)? })
    }

    /// Addition requires the same exact schema. Convert explicitly first.
    pub fn checked_add(self, other: Self) -> Result<Self, RegistryError> {
        self.compatible(other.key)?;
        if self.key != other.key {
            return Err(RegistryError::ExplicitConversionRequired);
        }
        let value = self.value.checked_add(other.value).ok_or(RegistryError::Overflow)?;
        Self::declare(self.key, value)
    }

    /// Distinct wire from R0.1 atoms: DA, version, BE id, BE revision, BE i64.
    pub fn encode(self) -> [u8; Self::WIRE_LEN] {
        let mut bytes = [0; Self::WIRE_LEN];
        bytes[0] = 0xDA;
        bytes[1] = Self::WIRE_VERSION;
        bytes[2..4].copy_from_slice(&self.key.id.to_be_bytes());
        bytes[4..6].copy_from_slice(&self.key.revision.to_be_bytes());
        bytes[6..14].copy_from_slice(&self.value.to_be_bytes());
        bytes
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, RegistryError> {
        if bytes.len() != Self::WIRE_LEN || bytes[0] != 0xDA {
            return Err(RegistryError::InvalidWire);
        }
        if bytes[1] != Self::WIRE_VERSION {
            return Err(RegistryError::UnsupportedWireVersion);
        }
        let key = SchemaKey {
            id: u16::from_be_bytes([bytes[2], bytes[3]]),
            revision: u16::from_be_bytes([bytes[4], bytes[5]]),
        };
        let mut payload = [0; 8];
        payload.copy_from_slice(&bytes[6..14]);
        Self::declare(key, i64::from_be_bytes(payload))
    }
}
