//! LOGOS R0.3: bounded, append-only relationships between immutable quantities.
//! Identity and evidence references are caller-declared and graph-local.

use crate::registry::{Quantity, RegistryError};

pub const MAX_OBJECTS: usize = 32;
pub const MAX_RELATIONS: usize = 64;
pub const MAX_PATH: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Object {
    pub id: u64,
    pub quantity: Quantity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationKind {
    ClaimsEquivalent,
    ClaimsDifferent,
    ExactConversion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Relation {
    pub id: u64,
    pub from: u64,
    pub to: u64,
    pub kind: RelationKind,
    /// Opaque reference to caller-managed evidence; not a verified source.
    pub evidence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphError {
    InvalidId,
    DuplicateObject,
    DuplicateRelation,
    DuplicateAssertion,
    ObjectCapacity,
    RelationCapacity,
    MissingObject,
    MissingRelation,
    SelfRelation,
    Registry(RegistryError),
    ConversionMismatch,
    EmptyPath,
    PathTooLong,
    NonConversionEdge,
    DisconnectedPath,
}

impl From<RegistryError> for GraphError {
    fn from(error: RegistryError) -> Self { Self::Registry(error) }
}

/// Computation and assertions remain separate. Opposing claims are retained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Assessment {
    pub computed_equivalent: bool,
    pub equivalent_claims: usize,
    pub different_claims: usize,
    pub conversions: usize,
}

impl Assessment {
    pub fn has_conflicting_claims(self) -> bool {
        self.equivalent_claims > 0 && self.different_claims > 0
    }

    pub fn has_refuted_claim(self) -> bool {
        if self.computed_equivalent {
            self.different_claims > 0
        } else {
            self.equivalent_claims > 0
        }
    }
}

/// A structural path witness. Edge IDs retain the individual evidence links.
/// Not a signature, proof of real-world truth, or durable ledger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathWitness {
    scope: u64,
    from: Object,
    to: Object,
    edges: [u64; MAX_PATH],
    len: usize,
}

impl PathWitness {
    pub const fn scope(&self) -> u64 { self.scope }
    pub const fn from(&self) -> Object { self.from }
    pub const fn to(&self) -> Object { self.to }
    pub fn edges(&self) -> &[u64] { &self.edges[..self.len] }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Graph {
    scope: u64,
    objects: [Option<Object>; MAX_OBJECTS],
    relations: [Option<Relation>; MAX_RELATIONS],
    object_count: usize,
    relation_count: usize,
}

impl Graph {
    pub fn new(scope: u64) -> Result<Self, GraphError> {
        if scope == 0 { return Err(GraphError::InvalidId); }
        Ok(Self {
            scope,
            objects: [None; MAX_OBJECTS],
            relations: [None; MAX_RELATIONS],
            object_count: 0,
            relation_count: 0,
        })
    }

    pub const fn scope(&self) -> u64 { self.scope }
    pub const fn object_count(&self) -> usize { self.object_count }
    pub const fn relation_count(&self) -> usize { self.relation_count }

    pub fn object(&self, id: u64) -> Result<Object, GraphError> {
        self.objects[..self.object_count].iter().flatten()
            .find(|o| o.id == id).copied().ok_or(GraphError::MissingObject)
    }

    pub fn relation(&self, id: u64) -> Result<Relation, GraphError> {
        self.relations[..self.relation_count].iter().flatten()
            .find(|r| r.id == id).copied().ok_or(GraphError::MissingRelation)
    }

    /// No overwrites or removal; IDs remain bound for this graph lifetime.
    pub fn insert(&mut self, object: Object) -> Result<(), GraphError> {
        if object.id == 0 { return Err(GraphError::InvalidId); }
        if self.object(object.id).is_ok() { return Err(GraphError::DuplicateObject); }
        if self.object_count == MAX_OBJECTS { return Err(GraphError::ObjectCapacity); }
        self.objects[self.object_count] = Some(object);
        self.object_count += 1;
        Ok(())
    }

    /// Claims are admitted even when refuted by the model. Exact conversions
    /// must independently reproduce the target. All failures leave state unchanged.
    pub fn link(&mut self, mut relation: Relation) -> Result<(), GraphError> {
        if relation.id == 0 || relation.from == 0 || relation.to == 0 || relation.evidence == 0 {
            return Err(GraphError::InvalidId);
        }
        if relation.from == relation.to { return Err(GraphError::SelfRelation); }
        if self.relation(relation.id).is_ok() { return Err(GraphError::DuplicateRelation); }
        let a = self.object(relation.from)?;
        let b = self.object(relation.to)?;
        match relation.kind {
            RelationKind::ExactConversion => {
                if a.quantity.convert(b.quantity.key())?.after() != b.quantity {
                    return Err(GraphError::ConversionMismatch);
                }
            }
            _ => {
                // Reject incompatible dimensions, but retain false same-dimension claims.
                a.quantity.equivalent(b.quantity)?;
                if relation.from > relation.to {
                    core::mem::swap(&mut relation.from, &mut relation.to);
                }
            }
        }
        if self.relations[..self.relation_count].iter().flatten().any(|r| {
            r.from == relation.from && r.to == relation.to &&
            r.kind == relation.kind && r.evidence == relation.evidence
        }) {
            return Err(GraphError::DuplicateAssertion);
        }
        if self.relation_count == MAX_RELATIONS { return Err(GraphError::RelationCapacity); }
        self.relations[self.relation_count] = Some(relation);
        self.relation_count += 1;
        Ok(())
    }

    /// Pair-local direct claims only. No implicit graph inference or voting.
    pub fn assess(&self, left: u64, right: u64) -> Result<Assessment, GraphError> {
        let a = self.object(left)?;
        let b = self.object(right)?;
        let mut out = Assessment {
            computed_equivalent: a.quantity.equivalent(b.quantity)?,
            equivalent_claims: 0,
            different_claims: 0,
            conversions: 0,
        };
        for r in self.relations[..self.relation_count].iter().flatten() {
            if (r.from == left && r.to == right) || (r.from == right && r.to == left) {
                match r.kind {
                    RelationKind::ClaimsEquivalent => out.equivalent_claims += 1,
                    RelationKind::ClaimsDifferent => out.different_claims += 1,
                    RelationKind::ExactConversion => out.conversions += 1,
                }
            }
        }
        Ok(out)
    }

    /// Follow an explicit, directed path of previously checked conversions.
    /// Repeated edges are permitted within the finite bound. No search or execution.
    pub fn compose(&self, edge_ids: &[u64]) -> Result<PathWitness, GraphError> {
        if edge_ids.is_empty() { return Err(GraphError::EmptyPath); }
        if edge_ids.len() > MAX_PATH { return Err(GraphError::PathTooLong); }
        let first = self.relation(edge_ids[0])?;
        let from = self.object(first.from)?;
        let mut current = from;
        let mut edges = [0; MAX_PATH];
        for (i, id) in edge_ids.iter().enumerate() {
            let edge = self.relation(*id)?;
            if edge.kind != RelationKind::ExactConversion { return Err(GraphError::NonConversionEdge); }
            if edge.from != current.id { return Err(GraphError::DisconnectedPath); }
            let next = self.object(edge.to)?;
            if current.quantity.convert(next.quantity.key())?.after() != next.quantity {
                return Err(GraphError::ConversionMismatch);
            }
            current = next;
            edges[i] = *id;
        }
        // Independent end-to-end check against the original representation.
        if from.quantity.convert(current.quantity.key())?.after() != current.quantity {
            return Err(GraphError::ConversionMismatch);
        }
        Ok(PathWitness { scope: self.scope, from, to: current, edges, len: edge_ids.len() })
    }
}
