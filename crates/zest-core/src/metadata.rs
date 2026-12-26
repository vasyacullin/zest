//! Sibling order and semantic data held by each pending and retained node.
use crate::semantics::{SemanticProperties, SemanticValue};

/// Keep the sibling index and a simple value in two machine words. Move
/// the index into the same allocation as richer metadata when needed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Metadata {
    Inline { order: usize, value: InlineValue },
    Detailed(Box<Details>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Details {
    order: usize,
    properties: SemanticProperties,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum InlineValue {
    Empty,
    Checked(bool),
    Mixed,
    Selected(bool),
    Expanded(bool),
}

impl InlineValue {
    fn from_properties(properties: &SemanticProperties) -> Option<Self> {
        let SemanticProperties {
            name: None,
            description: None,
            test_id: None,
            value,
        } = properties
        else {
            return None;
        };
        Some(match value {
            None => Self::Empty,
            Some(SemanticValue::Checked(on)) => Self::Checked(*on),
            Some(SemanticValue::Mixed) => Self::Mixed,
            Some(SemanticValue::Selected(on)) => Self::Selected(*on),
            Some(SemanticValue::Expanded(on)) => Self::Expanded(*on),
            Some(_) => return None,
        })
    }

    fn properties(self) -> SemanticProperties {
        let value = match self {
            Self::Empty => return SemanticProperties::default(),
            Self::Checked(on) => SemanticValue::Checked(on),
            Self::Mixed => SemanticValue::Mixed,
            Self::Selected(on) => SemanticValue::Selected(on),
            Self::Expanded(on) => SemanticValue::Expanded(on),
        };
        SemanticProperties::default().value(value)
    }
}

impl Metadata {
    pub(super) fn new(order: usize) -> Self {
        Self::Inline {
            order,
            value: InlineValue::Empty,
        }
    }

    pub(super) fn order(&self) -> usize {
        match self {
            Self::Inline { order, .. } => *order,
            Self::Detailed(details) => details.order,
        }
    }

    pub(super) fn set_order(&mut self, next: usize) {
        match self {
            Self::Inline { order, .. } => *order = next,
            Self::Detailed(details) => details.order = next,
        }
    }

    pub(super) fn set_properties(&mut self, properties: SemanticProperties) {
        if let Some(value) = InlineValue::from_properties(&properties) {
            *self = Self::Inline {
                order: self.order(),
                value,
            };
        } else if let Self::Detailed(details) = self {
            details.properties = properties;
        } else {
            *self = Self::Detailed(Box::new(Details {
                order: self.order(),
                properties,
            }));
        }
    }

    pub(super) fn snapshot(&self) -> SemanticProperties {
        match self {
            Self::Inline { value, .. } => value.properties(),
            Self::Detailed(details) => details.properties.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_metadata_fits_in_two_words() {
        assert!(size_of::<Metadata>() <= 2 * size_of::<usize>());
    }

    #[test]
    fn switching_storage_preserves_the_full_index_and_reuses_details() {
        let mut metadata = Metadata::new(usize::MAX);
        let mixed = SemanticProperties::default().value(SemanticValue::Mixed);
        metadata.set_properties(mixed.clone());
        assert!(matches!(metadata, Metadata::Inline { .. }));
        assert_eq!(metadata.order(), usize::MAX);
        metadata.set_properties(mixed.clone().named("All"));
        assert_eq!(metadata.order(), usize::MAX);
        let address = |metadata: &Metadata| match metadata {
            Metadata::Detailed(details) => Some(std::ptr::from_ref(details.as_ref())),
            _ => None,
        };
        let first = address(&metadata);
        assert!(first.is_some());
        metadata.set_order(usize::MAX - 1);
        let described = mixed.clone().described("Some runners are selected");
        metadata.set_properties(described.clone());
        assert_eq!(address(&metadata), first);
        assert_eq!(metadata.snapshot(), described);
        metadata.set_properties(mixed.clone());
        assert_eq!(metadata.order(), usize::MAX - 1);
        assert_eq!(metadata.snapshot(), mixed);
        assert!(matches!(metadata, Metadata::Inline { .. }));
    }
}
