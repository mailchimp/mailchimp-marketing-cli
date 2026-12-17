pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateSegmentRequest {
    pub definition: SegmentDefinition,
    /// The unique ID of the list that contains the segment.
    #[serde(default)]
    pub list_id: String,
    /// The name of the segment.
    #[serde(default)]
    pub name: String,
}

impl CreateSegmentRequest {
    pub fn builder() -> CreateSegmentRequestBuilder {
        <CreateSegmentRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateSegmentRequestBuilder {
    definition: Option<SegmentDefinition>,
    list_id: Option<String>,
    name: Option<String>,
}

impl CreateSegmentRequestBuilder {
    pub fn definition(mut self, value: SegmentDefinition) -> Self {
        self.definition = Some(value);
        self
    }

    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateSegmentRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`definition`](CreateSegmentRequestBuilder::definition)
    /// - [`list_id`](CreateSegmentRequestBuilder::list_id)
    /// - [`name`](CreateSegmentRequestBuilder::name)
    pub fn build(self) -> Result<CreateSegmentRequest, BuildError> {
        Ok(CreateSegmentRequest {
            definition: self.definition.ok_or_else(|| BuildError::missing_field("definition"))?,
            list_id: self.list_id.ok_or_else(|| BuildError::missing_field("list_id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}

