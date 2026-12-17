pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The segments the campaign is sent to or excludes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CampaignsRecipientsSegments {
    /// Segments whose contacts are excluded from the campaign's recipients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<CampaignsRecipientsSegmentsExcludedItem>>,
    /// Segments the campaign is sent to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<CampaignsRecipientsSegmentsTargetsItem>>,
}

impl CampaignsRecipientsSegments {
    pub fn builder() -> CampaignsRecipientsSegmentsBuilder {
        <CampaignsRecipientsSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CampaignsRecipientsSegmentsBuilder {
    excluded: Option<Vec<CampaignsRecipientsSegmentsExcludedItem>>,
    targets: Option<Vec<CampaignsRecipientsSegmentsTargetsItem>>,
}

impl CampaignsRecipientsSegmentsBuilder {
    pub fn excluded(mut self, value: Vec<CampaignsRecipientsSegmentsExcludedItem>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<CampaignsRecipientsSegmentsTargetsItem>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CampaignsRecipientsSegments`].
    pub fn build(self) -> Result<CampaignsRecipientsSegments, BuildError> {
        Ok(CampaignsRecipientsSegments {
            excluded: self.excluded,
            targets: self.targets,
        })
    }
}
