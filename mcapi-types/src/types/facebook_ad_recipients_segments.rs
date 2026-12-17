pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The segments the campaign is sent to or excludes.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FacebookAdRecipientsSegments {
    /// Segments whose contacts are excluded from the campaign's recipients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excluded: Option<Vec<FacebookAdRecipientsSegmentsExcludedItem>>,
    /// Segments the campaign is sent to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<FacebookAdRecipientsSegmentsTargetsItem>>,
}

impl FacebookAdRecipientsSegments {
    pub fn builder() -> FacebookAdRecipientsSegmentsBuilder {
        <FacebookAdRecipientsSegmentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FacebookAdRecipientsSegmentsBuilder {
    excluded: Option<Vec<FacebookAdRecipientsSegmentsExcludedItem>>,
    targets: Option<Vec<FacebookAdRecipientsSegmentsTargetsItem>>,
}

impl FacebookAdRecipientsSegmentsBuilder {
    pub fn excluded(mut self, value: Vec<FacebookAdRecipientsSegmentsExcludedItem>) -> Self {
        self.excluded = Some(value);
        self
    }

    pub fn targets(mut self, value: Vec<FacebookAdRecipientsSegmentsTargetsItem>) -> Self {
        self.targets = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FacebookAdRecipientsSegments`].
    pub fn build(self) -> Result<FacebookAdRecipientsSegments, BuildError> {
        Ok(FacebookAdRecipientsSegments {
            excluded: self.excluded,
            targets: self.targets,
        })
    }
}
