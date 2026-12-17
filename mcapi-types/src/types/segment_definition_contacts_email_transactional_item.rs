pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsEmailTransactionalItem {
    /// If true, the segment includes the contacts that can receive only transactional email. The API accepts false, but false selects no contacts.
    #[serde(default)]
    pub sendable: bool,
}

impl SegmentDefinitionContactsEmailTransactionalItem {
    pub fn builder() -> SegmentDefinitionContactsEmailTransactionalItemBuilder {
        <SegmentDefinitionContactsEmailTransactionalItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsEmailTransactionalItemBuilder {
    sendable: Option<bool>,
}

impl SegmentDefinitionContactsEmailTransactionalItemBuilder {
    pub fn sendable(mut self, value: bool) -> Self {
        self.sendable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsEmailTransactionalItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sendable`](SegmentDefinitionContactsEmailTransactionalItemBuilder::sendable)
    pub fn build(self) -> Result<SegmentDefinitionContactsEmailTransactionalItem, BuildError> {
        Ok(SegmentDefinitionContactsEmailTransactionalItem {
            sendable: self.sendable.ok_or_else(|| BuildError::missing_field("sendable"))?,
        })
    }
}
