pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsWhatsapp {
    /// The marketing subscription statuses that the segment includes on this channel. Each entry selects one or more statuses. The segment includes the contacts of all entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing: Option<Vec<SegmentDefinitionContactsWhatsappMarketingItem>>,
    /// Reserved. Do not use this property. If a request includes it, the API returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactional: Option<Vec<SegmentDefinitionContactsWhatsappTransactionalItem>>,
}

impl SegmentDefinitionContactsWhatsapp {
    pub fn builder() -> SegmentDefinitionContactsWhatsappBuilder {
        <SegmentDefinitionContactsWhatsappBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsWhatsappBuilder {
    marketing: Option<Vec<SegmentDefinitionContactsWhatsappMarketingItem>>,
    transactional: Option<Vec<SegmentDefinitionContactsWhatsappTransactionalItem>>,
}

impl SegmentDefinitionContactsWhatsappBuilder {
    pub fn marketing(mut self, value: Vec<SegmentDefinitionContactsWhatsappMarketingItem>) -> Self {
        self.marketing = Some(value);
        self
    }

    pub fn transactional(mut self, value: Vec<SegmentDefinitionContactsWhatsappTransactionalItem>) -> Self {
        self.transactional = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsWhatsapp`].
    pub fn build(self) -> Result<SegmentDefinitionContactsWhatsapp, BuildError> {
        Ok(SegmentDefinitionContactsWhatsapp {
            marketing: self.marketing,
            transactional: self.transactional,
        })
    }
}
