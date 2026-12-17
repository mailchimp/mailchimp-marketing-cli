pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// List settings for the campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateCampaignsRequestRecipients {
    /// The unique list id.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    /// An object representing all segmentation options. This object should contain a `saved_segment_id` to use an existing segment, or you can create a new segment by including both `match` and `conditions` options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_opts: Option<UpdateCampaignsRequestRecipientsSegmentOpts>,
    /// The target and excluded segments for the campaign. A list you leave out keeps its current segments, unless `list_id` changes in the same request, which clears both. A GET response can be sent back with either `segments` or `segment_opts` edited: the one sent back unchanged is not written. Changing both in one request returns an error. A `segment_opts` change describes one target, so it replaces every current target and keeps the exclusions, except an exclusion of the new target, which is removed. Up to 10 segments in each list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<UpdateCampaignsRequestRecipientsSegments>,
}

impl UpdateCampaignsRequestRecipients {
    pub fn builder() -> UpdateCampaignsRequestRecipientsBuilder {
        <UpdateCampaignsRequestRecipientsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCampaignsRequestRecipientsBuilder {
    list_id: Option<String>,
    segment_opts: Option<UpdateCampaignsRequestRecipientsSegmentOpts>,
    segments: Option<UpdateCampaignsRequestRecipientsSegments>,
}

impl UpdateCampaignsRequestRecipientsBuilder {
    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn segment_opts(mut self, value: UpdateCampaignsRequestRecipientsSegmentOpts) -> Self {
        self.segment_opts = Some(value);
        self
    }

    pub fn segments(mut self, value: UpdateCampaignsRequestRecipientsSegments) -> Self {
        self.segments = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateCampaignsRequestRecipients`].
    pub fn build(self) -> Result<UpdateCampaignsRequestRecipients, BuildError> {
        Ok(UpdateCampaignsRequestRecipients {
            list_id: self.list_id,
            segment_opts: self.segment_opts,
            segments: self.segments,
        })
    }
}
