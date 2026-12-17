pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A segment. It is an advanced segment, or a read-only segment that a different Mailchimp tool made. In this API version, Mailchimp does not change or remove existing fields, but Mailchimp can add new fields. Make sure that your client ignores fields that it does not know.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CreateSegmentResponse {
    /// The date and time when Mailchimp created the segment, in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset::option")]
    pub created_at: Option<DateTime<FixedOffset>>,
    /// The segment definition. Read-only segments do not have a definition, so the response does not include this property for them. It contains the `match` and `conditions` that you sent, the current `schema_version`, and the `contacts` object. In the `contacts` object, each entry selects exactly one subscription status. The request body of Add Segment shows all properties of a definition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<HashMap<String, serde_json::Value>>,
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

impl CreateSegmentResponse {
    pub fn builder() -> CreateSegmentResponseBuilder {
        <CreateSegmentResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSegmentResponseBuilder {
    created_at: Option<DateTime<FixedOffset>>,
    definition: Option<HashMap<String, serde_json::Value>>,
    id: Option<String>,
    list_id: Option<String>,
    read_only: Option<bool>,
    name: Option<String>,
}

impl CreateSegmentResponseBuilder {
    pub fn created_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn definition(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.definition = Some(value);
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

    /// Consumes the builder and constructs a [`CreateSegmentResponse`].
    pub fn build(self) -> Result<CreateSegmentResponse, BuildError> {
        Ok(CreateSegmentResponse {
            created_at: self.created_at,
            definition: self.definition,
            id: self.id,
            list_id: self.list_id,
            read_only: self.read_only,
            name: self.name,
        })
    }
}
