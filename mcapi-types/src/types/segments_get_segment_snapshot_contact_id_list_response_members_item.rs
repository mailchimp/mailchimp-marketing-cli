pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A member of a segment snapshot. The contact ID identifies the member.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSegmentSnapshotContactIdListResponseMembersItem {
    /// The contact ID of the segment member.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contact_id: Option<String>,
}

impl GetSegmentSnapshotContactIdListResponseMembersItem {
    pub fn builder() -> GetSegmentSnapshotContactIdListResponseMembersItemBuilder {
        <GetSegmentSnapshotContactIdListResponseMembersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSegmentSnapshotContactIdListResponseMembersItemBuilder {
    contact_id: Option<String>,
}

impl GetSegmentSnapshotContactIdListResponseMembersItemBuilder {
    pub fn contact_id(mut self, value: impl Into<String>) -> Self {
        self.contact_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetSegmentSnapshotContactIdListResponseMembersItem`].
    pub fn build(self) -> Result<GetSegmentSnapshotContactIdListResponseMembersItem, BuildError> {
        Ok(GetSegmentSnapshotContactIdListResponseMembersItem {
            contact_id: self.contact_id,
        })
    }
}
