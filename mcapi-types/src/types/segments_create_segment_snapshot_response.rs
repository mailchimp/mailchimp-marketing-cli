pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A segment snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateSegmentSnapshotResponse {
    /// The unique ID of the snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The status of the snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<CreateSegmentSnapshotResponseStatus>,
}

impl CreateSegmentSnapshotResponse {
    pub fn builder() -> CreateSegmentSnapshotResponseBuilder {
        <CreateSegmentSnapshotResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSegmentSnapshotResponseBuilder {
    id: Option<String>,
    status: Option<CreateSegmentSnapshotResponseStatus>,
}

impl CreateSegmentSnapshotResponseBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn status(mut self, value: CreateSegmentSnapshotResponseStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateSegmentSnapshotResponse`].
    pub fn build(self) -> Result<CreateSegmentSnapshotResponse, BuildError> {
        Ok(CreateSegmentSnapshotResponse {
            id: self.id,
            status: self.status,
        })
    }
}
