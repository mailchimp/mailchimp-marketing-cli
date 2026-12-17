pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The current number of members in a segment.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSegmentCountResponse {
    /// The number of members that are in the segment now.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
}

impl GetSegmentCountResponse {
    pub fn builder() -> GetSegmentCountResponseBuilder {
        <GetSegmentCountResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSegmentCountResponseBuilder {
    count: Option<i64>,
}

impl GetSegmentCountResponseBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetSegmentCountResponse`].
    pub fn build(self) -> Result<GetSegmentCountResponse, BuildError> {
        Ok(GetSegmentCountResponse {
            count: self.count,
        })
    }
}
