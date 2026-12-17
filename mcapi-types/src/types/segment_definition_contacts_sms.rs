pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsSms {
    /// The marketing subscription statuses that the segment includes on this channel. Each entry selects one or more statuses. The segment includes the contacts of all entries.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marketing: Option<Vec<SegmentDefinitionContactsSmsMarketingItem>>,
    /// Reserved. Do not use this property. If a request includes it, the API returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transactional: Option<Vec<SegmentDefinitionContactsSmsTransactionalItem>>,
}

impl SegmentDefinitionContactsSms {
    pub fn builder() -> SegmentDefinitionContactsSmsBuilder {
        <SegmentDefinitionContactsSmsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsSmsBuilder {
    marketing: Option<Vec<SegmentDefinitionContactsSmsMarketingItem>>,
    transactional: Option<Vec<SegmentDefinitionContactsSmsTransactionalItem>>,
}

impl SegmentDefinitionContactsSmsBuilder {
    pub fn marketing(mut self, value: Vec<SegmentDefinitionContactsSmsMarketingItem>) -> Self {
        self.marketing = Some(value);
        self
    }

    pub fn transactional(mut self, value: Vec<SegmentDefinitionContactsSmsTransactionalItem>) -> Self {
        self.transactional = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsSms`].
    pub fn build(self) -> Result<SegmentDefinitionContactsSms, BuildError> {
        Ok(SegmentDefinitionContactsSms {
            marketing: self.marketing,
            transactional: self.transactional,
        })
    }
}
