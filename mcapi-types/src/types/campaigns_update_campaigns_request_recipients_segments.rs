pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The target and excluded segments for the campaign. A list you leave out keeps its current segments, unless `list_id` changes in the same request, which clears both. A GET response can be sent back with either `segments` or `segment_opts` edited: the one sent back unchanged is not written. Changing both in one request returns an error. A `segment_opts` change describes one target, so it replaces every current target and keeps the exclusions, except an exclusion of the new target, which is removed. Up to 10 segments in each list.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateCampaignsRequestRecipientsSegments {
    /// Segments whose contacts are excluded. At most 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<serde_json::Value>>,
    /// Segments to send to. At most 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<serde_json::Value>>,
}

impl UpdateCampaignsRequestRecipientsSegments {
    pub fn builder() -> UpdateCampaignsRequestRecipientsSegmentsBuilder {
        <UpdateCampaignsRequestRecipientsSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCampaignsRequestRecipientsSegmentsBuilder {
    excluded: Option<Vec<serde_json::Value>>,
    targets: Option<Vec<serde_json::Value>>,
}

impl UpdateCampaignsRequestRecipientsSegmentsBuilder {
    pub fn excluded(mut self, value: Vec<serde_json::Value>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<serde_json::Value>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateCampaignsRequestRecipientsSegments`].
    pub fn build(self) -> Result<UpdateCampaignsRequestRecipientsSegments, BuildError> {
        Ok(UpdateCampaignsRequestRecipientsSegments {
            excluded: self.excluded,
            targets: self.targets,
        })
    }
}
