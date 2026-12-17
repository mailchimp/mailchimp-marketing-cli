pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for getSegmentList
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSegmentListQueryRequest {
    /// A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation.
    #[serde(default)]
    pub fields: Vec<Option<String>>,
    /// A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation.
    #[serde(default)]
    pub exclude_fields: Vec<Option<String>>,
    /// The number of segments to return. The default is 10. Use a whole number from 1 to 1000. If you use a different value, the API returns a 400 error. The API does not change the value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// To get the next page of segments, set `cursor` to the `next_cursor` value from the previous response. Do not make or change a cursor value. If you do, pagination can stop without notice. To get the first page, do not include `cursor`. If a response does not contain `next_cursor`, there are no more pages. If segments are created or deleted while you get the pages, the response can skip or repeat a segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    /// The unique ID of the list to get segments from.
    #[serde(default)]
    pub list_id: String,
    /// The field to sort the segments by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_field: Option<GetSegmentListRequestSortField>,
    /// The sort direction. The default is DESC. Use ASC or DESC. The value is not case-sensitive. If you use a different value, the API returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sort_dir: Option<GetSegmentListRequestSortDir>,
}

impl GetSegmentListQueryRequest {
    pub fn builder() -> GetSegmentListQueryRequestBuilder {
        <GetSegmentListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSegmentListQueryRequestBuilder {
    fields: Option<Vec<Option<String>>>,
    exclude_fields: Option<Vec<Option<String>>>,
    count: Option<i64>,
    cursor: Option<String>,
    list_id: Option<String>,
    sort_field: Option<GetSegmentListRequestSortField>,
    sort_dir: Option<GetSegmentListRequestSortDir>,
}

impl GetSegmentListQueryRequestBuilder {
    pub fn fields(mut self, value: Vec<Option<String>>) -> Self {
        self.fields = Some(value);
        self
    }

    pub fn exclude_fields(mut self, value: Vec<Option<String>>) -> Self {
        self.exclude_fields = Some(value);
        self
    }

    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn sort_field(mut self, value: GetSegmentListRequestSortField) -> Self {
        self.sort_field = Some(value);
        self
    }

    pub fn sort_dir(mut self, value: GetSegmentListRequestSortDir) -> Self {
        self.sort_dir = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GetSegmentListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fields`](GetSegmentListQueryRequestBuilder::fields)
    /// - [`exclude_fields`](GetSegmentListQueryRequestBuilder::exclude_fields)
    /// - [`list_id`](GetSegmentListQueryRequestBuilder::list_id)
    pub fn build(self) -> Result<GetSegmentListQueryRequest, BuildError> {
        Ok(GetSegmentListQueryRequest {
            fields: self.fields.ok_or_else(|| BuildError::missing_field("fields"))?,
            exclude_fields: self.exclude_fields.ok_or_else(|| BuildError::missing_field("exclude_fields"))?,
            count: self.count,
            cursor: self.cursor,
            list_id: self.list_id.ok_or_else(|| BuildError::missing_field("list_id"))?,
            sort_field: self.sort_field,
            sort_dir: self.sort_dir,
        })
    }
}

