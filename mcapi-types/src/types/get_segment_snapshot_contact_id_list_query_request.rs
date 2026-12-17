pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Query parameters for getSegmentSnapshotContactIdList
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSegmentSnapshotContactIdListQueryRequest {
    /// A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation.
    #[serde(default)]
    pub fields: Vec<Option<String>>,
    /// A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation.
    #[serde(default)]
    pub exclude_fields: Vec<Option<String>>,
    /// The number of records to return. Default value is 10. Maximum value is 1000
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i64>,
    /// The number of members to return in one page. The default is 1000. The maximum is 100000.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<i64>,
    /// Paginate through a collection of records by setting the `cursor` parameter to a `next_cursor` attribute returned by a previous request. Default value fetches the first "page" of results.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl GetSegmentSnapshotContactIdListQueryRequest {
    pub fn builder() -> GetSegmentSnapshotContactIdListQueryRequestBuilder {
        <GetSegmentSnapshotContactIdListQueryRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSegmentSnapshotContactIdListQueryRequestBuilder {
    fields: Option<Vec<Option<String>>>,
    exclude_fields: Option<Vec<Option<String>>>,
    count: Option<i64>,
    limit: Option<i64>,
    cursor: Option<String>,
}

impl GetSegmentSnapshotContactIdListQueryRequestBuilder {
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

    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetSegmentSnapshotContactIdListQueryRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`fields`](GetSegmentSnapshotContactIdListQueryRequestBuilder::fields)
    /// - [`exclude_fields`](GetSegmentSnapshotContactIdListQueryRequestBuilder::exclude_fields)
    pub fn build(self) -> Result<GetSegmentSnapshotContactIdListQueryRequest, BuildError> {
        Ok(GetSegmentSnapshotContactIdListQueryRequest {
            fields: self.fields.ok_or_else(|| BuildError::missing_field("fields"))?,
            exclude_fields: self.exclude_fields.ok_or_else(|| BuildError::missing_field("exclude_fields"))?,
            count: self.count,
            limit: self.limit,
            cursor: self.cursor,
        })
    }
}

