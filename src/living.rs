//! R0.6 finite affine relation witness, independent of the quantity VM.
//! Observations establish model consistency, not authenticity or general truth.
pub const MODULUS: u8 = 31;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivingError { Domain, ZeroSlope, DuplicateAnchor, Inconsistent, Wire, Version }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Affine { a: u8, b: u8 }

impl Affine {
    pub fn new(a: u8, b: u8) -> Result<Self, LivingError> {
        if a >= MODULUS || b >= MODULUS { return Err(LivingError::Domain); }
        if a == 0 { return Err(LivingError::ZeroSlope); }
        Ok(Self { a, b })
    }
    pub const fn coefficients(self) -> (u8, u8) { (self.a, self.b) }
    pub fn apply(self, x: u8) -> Result<u8, LivingError> {
        if x >= MODULUS { return Err(LivingError::Domain); }
        Ok(((u16::from(self.a)*u16::from(x)+u16::from(self.b)) % 31) as u8)
    }
    /// self after inner
    pub fn compose(self, inner: Self) -> Self {
        Self {
            a: ((u16::from(self.a)*u16::from(inner.a)) % 31) as u8,
            b: ((u16::from(self.a)*u16::from(inner.b)+u16::from(self.b)) % 31) as u8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Witness { relation: Affine, anchors: [(u8,u8);2] }

impl Witness {
    pub const WIRE_LEN: usize = 8;
    /// Reconstruct by exhaustive search over 930 allowed affine maps.
    /// Canonical anchor order is ascending x; distinct x required.
    pub fn infer(mut anchors: [(u8,u8);2]) -> Result<Self, LivingError> {
        if anchors.iter().any(|&(x,y)| x>=31 || y>=31) { return Err(LivingError::Domain); }
        if anchors[0].0 == anchors[1].0 { return Err(LivingError::DuplicateAnchor); }
        if anchors[0].0 > anchors[1].0 { anchors.swap(0,1); }
        for a in 1..31 {
            for b in 0..31 {
                let relation = Affine::new(a,b)?;
                if anchors.iter().all(|&(x,y)| relation.apply(x)==Ok(y)) {
                    return Ok(Self { relation, anchors });
                }
            }
        }
        Err(LivingError::Inconsistent)
    }
    pub const fn relation(self) -> Affine { self.relation }
    pub const fn anchors(self) -> [(u8,u8);2] { self.anchors }
    pub fn encode(self) -> [u8;8] {
        let (a,b)=self.relation.coefficients();
        [0xDB,1,a,b,self.anchors[0].0,self.anchors[0].1,self.anchors[1].0,self.anchors[1].1]
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, LivingError> {
        if bytes.len()!=8 || bytes[0]!=0xDB { return Err(LivingError::Wire); }
        if bytes[1]!=1 { return Err(LivingError::Version); }
        let supplied=Affine::new(bytes[2],bytes[3])?;
        let witness=Self::infer([(bytes[4],bytes[5]),(bytes[6],bytes[7])])?;
        if witness.relation!=supplied { return Err(LivingError::Inconsistent); }
        if witness.encode().as_slice()!=bytes { return Err(LivingError::Wire); }
        Ok(witness)
    }
}
