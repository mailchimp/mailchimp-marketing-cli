pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsSmsTransactionalItem {
    /// If true, the segment includes the contacts that can receive only transactional email. The API accepts false, but false selects no contacts.
    #[serde(default)]
    pub sendable: bool,
}

impl SegmentDefinitionContactsSmsTransactionalItem {
    pub fn builder() -> SegmentDefinitionContactsSmsTransactionalItemBuilder {
        <SegmentDefinitionContactsSmsTransactionalItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsSmsTransactionalItemBuilder {
    sendable: Option<bool>,
}

impl SegmentDefinitionContactsSmsTransactionalItemBuilder {
    pub fn sendable(mut self, value: bool) -> Self {
        self.sendable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsSmsTransactionalItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sendable`](SegmentDefinitionContactsSmsTransactionalItemBuilder::sendable)
    pub fn build(self) -> Result<SegmentDefinitionContactsSmsTransactionalItem, BuildError> {
        Ok(SegmentDefinitionContactsSmsTransactionalItem {
            sendable: self.sendable.ok_or_else(|| BuildError::missing_field("sendable"))?,
        })
    }
}
