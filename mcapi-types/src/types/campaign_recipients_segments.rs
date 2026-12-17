pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The segments the campaign is sent to or excludes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CampaignRecipientsSegments {
    /// Segments whose contacts are excluded from the campaign's recipients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<CampaignRecipientsSegmentsExcludedItem>>,
    /// Segments the campaign is sent to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<CampaignRecipientsSegmentsTargetsItem>>,
}

impl CampaignRecipientsSegments {
    pub fn builder() -> CampaignRecipientsSegmentsBuilder {
        <CampaignRecipientsSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignRecipientsSegmentsBuilder {
    excluded: Option<Vec<CampaignRecipientsSegmentsExcludedItem>>,
    targets: Option<Vec<CampaignRecipientsSegmentsTargetsItem>>,
}

impl CampaignRecipientsSegmentsBuilder {
    pub fn excluded(mut self, value: Vec<CampaignRecipientsSegmentsExcludedItem>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<CampaignRecipientsSegmentsTargetsItem>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignRecipientsSegments`].
    pub fn build(self) -> Result<CampaignRecipientsSegments, BuildError> {
        Ok(CampaignRecipientsSegments {
            excluded: self.excluded,
            targets: self.targets,
        })
    }
}
