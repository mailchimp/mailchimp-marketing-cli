pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// List settings for the campaign.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateCampaignsRequestRecipients {
    /// The unique list id.
    #[serde(default)]
    pub list_id: String,
    /// An object representing all segmentation options. This object should contain a `saved_segment_id` to use an existing segment, or you can create a new segment by including both `match` and `conditions` options.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segment_opts: Option<CreateCampaignsRequestRecipientsSegmentOpts>,
    /// The target and excluded segments for the new campaign. If `segment_opts` is sent too, as when another campaign's GET recipients are copied, it must describe the target these segments give the campaign, or the request returns an error. Up to 10 segments in each list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<CreateCampaignsRequestRecipientsSegments>,
}

impl CreateCampaignsRequestRecipients {
    pub fn builder() -> CreateCampaignsRequestRecipientsBuilder {
        <CreateCampaignsRequestRecipientsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateCampaignsRequestRecipientsBuilder {
    list_id: Option<String>,
    segment_opts: Option<CreateCampaignsRequestRecipientsSegmentOpts>,
    segments: Option<CreateCampaignsRequestRecipientsSegments>,
}

impl CreateCampaignsRequestRecipientsBuilder {
    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn segment_opts(mut self, value: CreateCampaignsRequestRecipientsSegmentOpts) -> Self {
        self.segment_opts = Some(value);
        self
    }

    pub fn segments(mut self, value: CreateCampaignsRequestRecipientsSegments) -> Self {
        self.segments = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateCampaignsRequestRecipients`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list_id`](CreateCampaignsRequestRecipientsBuilder::list_id)
    pub fn build(self) -> Result<CreateCampaignsRequestRecipients, BuildError> {
        Ok(CreateCampaignsRequestRecipients {
            list_id: self.list_id.ok_or_else(|| BuildError::missing_field("list_id"))?,
            segment_opts: self.segment_opts,
            segments: self.segments,
        })
    }
}
