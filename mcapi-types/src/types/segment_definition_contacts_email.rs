pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsEmail {
    /// The marketing subscription statuses that the segment includes on this channel. Each entry selects one or more statuses. The segment includes the contacts of all entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing: Option<Vec<SegmentDefinitionContactsEmailMarketingItem>>,
    /// The transactional email statuses that the segment includes. This is an array, the same as `marketing`. Only one entry has an effect.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactional: Option<Vec<SegmentDefinitionContactsEmailTransactionalItem>>,
}

impl SegmentDefinitionContactsEmail {
    pub fn builder() -> SegmentDefinitionContactsEmailBuilder {
        <SegmentDefinitionContactsEmailBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsEmailBuilder {
    marketing: Option<Vec<SegmentDefinitionContactsEmailMarketingItem>>,
    transactional: Option<Vec<SegmentDefinitionContactsEmailTransactionalItem>>,
}

impl SegmentDefinitionContactsEmailBuilder {
    pub fn marketing(mut self, value: Vec<SegmentDefinitionContactsEmailMarketingItem>) -> Self {
        self.marketing = Some(value);
        self
    }

    pub fn transactional(mut self, value: Vec<SegmentDefinitionContactsEmailTransactionalItem>) -> Self {
        self.transactional = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsEmail`].
    pub fn build(self) -> Result<SegmentDefinitionContactsEmail, BuildError> {
        Ok(SegmentDefinitionContactsEmail {
            marketing: self.marketing,
            transactional: self.transactional,
        })
    }
}
