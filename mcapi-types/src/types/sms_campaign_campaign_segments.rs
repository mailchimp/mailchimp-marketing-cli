pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The campaign's targeting with each segment's type. `regular` covers tags and saved segments; `advanced` covers advanced segments. Segment IDs alone cannot distinguish the two. Returned when you get or update a single campaign. Omitted from list and create responses, for campaigns that send to the whole audience, and for older campaigns saved before segment types were recorded. Read-only: `PATCH` takes `segments` and `excluded_segments`, keeps the type of IDs already on the campaign, and adds new IDs (and IDs on older campaigns) as `regular`.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SmsCampaignCampaignSegments {
    /// The segments this campaign sends to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inclusions: Option<Vec<SmsCampaignCampaignSegmentsInclusionsItem>>,
    /// The segments excluded from this campaign.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclusions: Option<Vec<SmsCampaignCampaignSegmentsExclusionsItem>>,
}

impl SmsCampaignCampaignSegments {
    pub fn builder() -> SmsCampaignCampaignSegmentsBuilder {
        <SmsCampaignCampaignSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SmsCampaignCampaignSegmentsBuilder {
    inclusions: Option<Vec<SmsCampaignCampaignSegmentsInclusionsItem>>,
    exclusions: Option<Vec<SmsCampaignCampaignSegmentsExclusionsItem>>,
}

impl SmsCampaignCampaignSegmentsBuilder {
    pub fn inclusions(mut self, value: Vec<SmsCampaignCampaignSegmentsInclusionsItem>) -> Self {
        self.inclusions = Some(value);
        self
    }

    pub fn exclusions(mut self, value: Vec<SmsCampaignCampaignSegmentsExclusionsItem>) -> Self {
        self.exclusions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SmsCampaignCampaignSegments`].
    pub fn build(self) -> Result<SmsCampaignCampaignSegments, BuildError> {
        Ok(SmsCampaignCampaignSegments {
            inclusions: self.inclusions,
            exclusions: self.exclusions,
        })
    }
}
