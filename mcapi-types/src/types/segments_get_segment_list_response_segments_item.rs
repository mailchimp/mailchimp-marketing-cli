pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The metadata of a segment in the segment list. It does not include the `definition` or a member count. In this API version, Mailchimp does not change or remove existing fields, but Mailchimp can add new fields. Make sure that your client ignores fields that it does not know.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct GetSegmentListResponseSegmentsItem {
    /// The date and time when Mailchimp created the segment, in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// The unique ID of the segment. Do not parse or change this value. Use it exactly as you received it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The unique ID of the list that contains the segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list_id: Option<String>,
    /// If true, you can read, count, and snapshot the segment, but you cannot update or delete it. Segments that other Mailchimp tools made, for example Google Analytics segments, are read-only. A read-only segment does not have a definition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub read_only: Option<bool>,
    /// The name of the segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl GetSegmentListResponseSegmentsItem {
    pub fn builder() -> GetSegmentListResponseSegmentsItemBuilder {
        <GetSegmentListResponseSegmentsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GetSegmentListResponseSegmentsItemBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    id: Option<String>,
    list_id: Option<String>,
    read_only: Option<bool>,
    name: Option<String>,
}

impl GetSegmentListResponseSegmentsItemBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn read_only(mut self, value: bool) -> Self {
        self.read_only = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`GetSegmentListResponseSegmentsItem`].
    pub fn build(self) -> Result<GetSegmentListResponseSegmentsItem, BuildError> {
        Ok(GetSegmentListResponseSegmentsItem {
            created_at: self.created_at,
            id: self.id,
            list_id: self.list_id,
            read_only: self.read_only,
            name: self.name,
        })
    }
}
