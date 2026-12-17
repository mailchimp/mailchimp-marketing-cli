pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SmsCampaignCampaignSegmentsExclusionsItem {
    /// The segment ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    /// `regular` or `advanced`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl SmsCampaignCampaignSegmentsExclusionsItem {
    pub fn builder() -> SmsCampaignCampaignSegmentsExclusionsItemBuilder {
        <SmsCampaignCampaignSegmentsExclusionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmsCampaignCampaignSegmentsExclusionsItemBuilder {
    id: Option<i64>,
    r#type: Option<String>,
}

impl SmsCampaignCampaignSegmentsExclusionsItemBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SmsCampaignCampaignSegmentsExclusionsItem`].
    pub fn build(self) -> Result<SmsCampaignCampaignSegmentsExclusionsItem, BuildError> {
        Ok(SmsCampaignCampaignSegmentsExclusionsItem {
            id: self.id,
            r#type: self.r#type,
        })
    }
}
