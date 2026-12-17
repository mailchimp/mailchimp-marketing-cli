pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The target and excluded segments for the new campaign. If `segment_opts` is sent too, as when another campaign's GET recipients are copied, it must describe the target these segments give the campaign, or the request returns an error. Up to 10 segments in each list.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateCampaignsRequestRecipientsSegments {
    /// Segments whose contacts are excluded. At most 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<serde_json::Value>>,
    /// Segments to send to. At most 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<serde_json::Value>>,
}

impl CreateCampaignsRequestRecipientsSegments {
    pub fn builder() -> CreateCampaignsRequestRecipientsSegmentsBuilder {
        <CreateCampaignsRequestRecipientsSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCampaignsRequestRecipientsSegmentsBuilder {
    excluded: Option<Vec<serde_json::Value>>,
    targets: Option<Vec<serde_json::Value>>,
}

impl CreateCampaignsRequestRecipientsSegmentsBuilder {
    pub fn excluded(mut self, value: Vec<serde_json::Value>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<serde_json::Value>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCampaignsRequestRecipientsSegments`].
    pub fn build(self) -> Result<CreateCampaignsRequestRecipientsSegments, BuildError> {
        Ok(CreateCampaignsRequestRecipientsSegments {
            excluded: self.excluded,
            targets: self.targets,
        })
    }
}
