pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A list of the members in a segment snapshot.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSegmentSnapshotContactIdListResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<GetSegmentSnapshotContactIdListResponseLinksItem>>,
    /// A list of the members in a segment snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub members: Option<Vec<GetSegmentSnapshotContactIdListResponseMembersItem>>,
    /// A cursor pointing to the last item on this page of the collection. Paginate through a collection of records by setting the `cursor` parameter on a subsequent request to this value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// The total number of members in the snapshot. It is the same on each page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl GetSegmentSnapshotContactIdListResponse {
    pub fn builder() -> GetSegmentSnapshotContactIdListResponseBuilder {
        <GetSegmentSnapshotContactIdListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSegmentSnapshotContactIdListResponseBuilder {
    links: Option<Vec<GetSegmentSnapshotContactIdListResponseLinksItem>>,
    members: Option<Vec<GetSegmentSnapshotContactIdListResponseMembersItem>>,
    next_cursor: Option<String>,
    total_items: Option<i64>,
}

impl GetSegmentSnapshotContactIdListResponseBuilder {
    pub fn links(mut self, value: Vec<GetSegmentSnapshotContactIdListResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn members(mut self, value: Vec<GetSegmentSnapshotContactIdListResponseMembersItem>) -> Self {
        self.members = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetSegmentSnapshotContactIdListResponse`].
    pub fn build(self) -> Result<GetSegmentSnapshotContactIdListResponse, BuildError> {
        Ok(GetSegmentSnapshotContactIdListResponse {
            links: self.links,
            members: self.members,
            next_cursor: self.next_cursor,
            total_items: self.total_items,
        })
    }
}
