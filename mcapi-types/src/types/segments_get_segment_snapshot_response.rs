pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A segment snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSegmentSnapshotResponse {
    /// The unique ID of the snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The status of the snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<GetSegmentSnapshotResponseStatus>,
}

impl GetSegmentSnapshotResponse {
    pub fn builder() -> GetSegmentSnapshotResponseBuilder {
        <GetSegmentSnapshotResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSegmentSnapshotResponseBuilder {
    id: Option<String>,
    status: Option<GetSegmentSnapshotResponseStatus>,
}

impl GetSegmentSnapshotResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn status(mut self, value: GetSegmentSnapshotResponseStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetSegmentSnapshotResponse`].
    pub fn build(self) -> Result<GetSegmentSnapshotResponse, BuildError> {
        Ok(GetSegmentSnapshotResponse {
            id: self.id,
            status: self.status,
        })
    }
}
