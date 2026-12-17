pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsWhatsappTransactionalItem {
    /// If true, the segment includes the contacts that can receive only transactional email. The API accepts false, but false selects no contacts.
    #[serde(default)]
    pub sendable: bool,
}

impl SegmentDefinitionContactsWhatsappTransactionalItem {
    pub fn builder() -> SegmentDefinitionContactsWhatsappTransactionalItemBuilder {
        <SegmentDefinitionContactsWhatsappTransactionalItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsWhatsappTransactionalItemBuilder {
    sendable: Option<bool>,
}

impl SegmentDefinitionContactsWhatsappTransactionalItemBuilder {
    pub fn sendable(mut self, value: bool) -> Self {
        self.sendable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsWhatsappTransactionalItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sendable`](SegmentDefinitionContactsWhatsappTransactionalItemBuilder::sendable)
    pub fn build(self) -> Result<SegmentDefinitionContactsWhatsappTransactionalItem, BuildError> {
        Ok(SegmentDefinitionContactsWhatsappTransactionalItem {
            sendable: self.sendable.ok_or_else(|| BuildError::missing_field("sendable"))?,
        })
    }
}
