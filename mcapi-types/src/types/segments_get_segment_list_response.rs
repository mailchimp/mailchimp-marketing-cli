pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A list of segments. Each segment contains only its metadata.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSegmentListResponse {
    /// A list of link types and descriptions for the API schema documents.
    #[serde(rename = "_links")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub links: Option<Vec<GetSegmentListResponseLinksItem>>,
    /// A cursor pointing to the last item on this page of the collection. Paginate through a collection of records by setting the `cursor` parameter on a subsequent request to this value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    /// The segments of the list. The `read_only` property of each segment shows if you can update it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<Vec<GetSegmentListResponseSegmentsItem>>,
    /// The total number of segments that match the request. It does not change with `count` or `cursor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_items: Option<i64>,
}

impl GetSegmentListResponse {
    pub fn builder() -> GetSegmentListResponseBuilder {
        <GetSegmentListResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSegmentListResponseBuilder {
    links: Option<Vec<GetSegmentListResponseLinksItem>>,
    next_cursor: Option<String>,
    segments: Option<Vec<GetSegmentListResponseSegmentsItem>>,
    total_items: Option<i64>,
}

impl GetSegmentListResponseBuilder {
    pub fn links(mut self, value: Vec<GetSegmentListResponseLinksItem>) -> Self {
        self.links = Some(value);
        self
    }

    pub fn next_cursor(mut self, value: impl Into<String>) -> Self {
        self.next_cursor = Some(value.into());
        self
    }

    pub fn segments(mut self, value: Vec<GetSegmentListResponseSegmentsItem>) -> Self {
        self.segments = Some(value);
        self
    }

    pub fn total_items(mut self, value: i64) -> Self {
        self.total_items = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetSegmentListResponse`].
    pub fn build(self) -> Result<GetSegmentListResponse, BuildError> {
        Ok(GetSegmentListResponse {
            links: self.links,
            next_cursor: self.next_cursor,
            segments: self.segments,
            total_items: self.total_items,
        })
    }
}
