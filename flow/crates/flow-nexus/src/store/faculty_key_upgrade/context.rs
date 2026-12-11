//! What a row of a 0.97 Matrix crosses with: the directory that says which
//! faculty an Address named, the refusals a crossing meets, and the one trait
//! every type that held an Address crosses by.
//!
//! A type that holds no Address crosses by its archive: the 0.97 bytes read
//! as the 0.98 type of the same declaration (`cross`), which the generator
//! checks the two declarations share. A type that holds an Address, or a
//! type that holds one, crosses field by field and variant by variant
//! (`Crosses`), the Address becoming the faculty the directory names.

use ::predecessor_flow_ethos as old_ethos;
use std::collections::HashMap;

/// Why a row of 0.97 does not become a row of 0.98.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// An Address no faculty of the directory held: the row that holds it
    /// is dropped, and logged.
    Unmapped(String),
    /// A flow whose faculty no row of the Matrix names.
    UnknownFlow(String),
    /// A field that does not cross by its archive.
    Unreadable(String),
}

impl Refusal {
    /// Whether the row that met this refusal is dropped, rather than the
    /// upgrade refused.
    pub(crate) fn drops_the_row(&self) -> bool {
        matches!(self, Self::Unmapped(_) | Self::UnknownFlow(_))
    }
}

impl From<rkyv::rancor::Error> for Refusal {
    fn from(error: rkyv::rancor::Error) -> Self {
        Self::Unreadable(error.to_string())
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unmapped(address) => write!(formatter, "no faculty held the address {address}"),
            Self::UnknownFlow(flow) => write!(formatter, "no row names the faculty of flow {flow}"),
            Self::Unreadable(reason) => write!(formatter, "a field does not cross: {reason}"),
        }
    }
}

/// The directory of the Matrix being upgraded, read before any row crosses:
/// which faculty each Address named, and which faculty each flow ran as.
#[derive(Debug, Default)]
pub(crate) struct Context {
    faculties: HashMap<old_ethos::Address, flow_ethos::Faculty>,
    /// Every faculty with the Aspect its Address had, in directory order.
    aspects: Vec<(old_ethos::Aspect, flow_ethos::Faculty)>,
    flows: HashMap<String, flow_ethos::Faculty>,
}

impl Context {
    /// The directory's entries: each Address with the faculty it named, in
    /// the order the directory lists them.
    pub(crate) fn from_directory(
        entries: impl IntoIterator<Item = (old_ethos::Address, flow_ethos::Faculty)>,
    ) -> Self {
        let mut context = Self::default();
        for (address, faculty) in entries {
            context
                .aspects
                .push((address.aspect.clone(), faculty.clone()));
            context.faculties.insert(address, faculty);
        }
        context
    }

    /// A flow that ran as `faculty`.
    pub(crate) fn remember_flow(&mut self, flow_id: &str, faculty: flow_ethos::Faculty) {
        self.flows.insert(flow_id.to_owned(), faculty);
    }

    pub(crate) fn faculty_of(
        &self,
        address: &old_ethos::Address,
    ) -> Result<flow_ethos::Faculty, Refusal> {
        self.faculties
            .get(address)
            .cloned()
            .ok_or_else(|| Refusal::Unmapped(format!("{address:?}")))
    }

    /// The faculty a flow ran as.
    pub(crate) fn faculty_of_flow(&self, flow_id: &str) -> Result<flow_ethos::Faculty, Refusal> {
        self.flows
            .get(flow_id)
            .cloned()
            .ok_or_else(|| Refusal::UnknownFlow(flow_id.to_owned()))
    }

    /// Every faculty whose Address had one of `aspects`, once, in directory
    /// order.
    pub(crate) fn faculties_of_aspects(
        &self,
        aspects: &[old_ethos::Aspect],
    ) -> Vec<flow_ethos::Faculty> {
        let mut faculties: Vec<flow_ethos::Faculty> = Vec::new();
        for (aspect, faculty) in &self.aspects {
            if aspects.contains(aspect) && !faculties.contains(faculty) {
                faculties.push(faculty.clone());
            }
        }
        faculties
    }
}

/// A 0.97 value that holds an Address, as the 0.98 value of its declaration.
pub(crate) trait Crosses {
    type Current;
    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal>;
}

impl<Value: Crosses> Crosses for Vec<Value> {
    type Current = Vec<Value::Current>;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        self.iter().map(|value| value.crosses(context)).collect()
    }
}

impl<Value: Crosses> Crosses for Option<Value> {
    type Current = Option<Value::Current>;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        self.as_ref()
            .map(|value| value.crosses(context))
            .transpose()
    }
}

impl<Value: Crosses> Crosses for Box<Value> {
    type Current = Box<Value::Current>;

    fn crosses(&self, context: &Context) -> Result<Self::Current, Refusal> {
        Ok(Box::new((**self).crosses(context)?))
    }
}

/// A value that holds no Address, read from its 0.97 archive as the 0.98 type
/// of the same declaration.
pub(crate) fn cross<Old, Current>(old: &Old) -> Result<Current, Refusal>
where
    Old: for<'serializer> rkyv::Serialize<
            rkyv::api::high::HighSerializer<
                rkyv::util::AlignedVec,
                rkyv::ser::allocator::ArenaHandle<'serializer>,
                rkyv::rancor::Error,
            >,
        >,
    Current: rkyv::Archive,
    Current::Archived: rkyv::Deserialize<Current, rkyv::api::high::HighDeserializer<rkyv::rancor::Error>>
        + for<'validator> rkyv::bytecheck::CheckBytes<
            rkyv::api::high::HighValidator<'validator, rkyv::rancor::Error>,
        >,
{
    let bytes = rkyv::to_bytes::<rkyv::rancor::Error>(old)?;
    Ok(rkyv::from_bytes::<Current, rkyv::rancor::Error>(&bytes)?)
}
