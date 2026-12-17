pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct UpdateSegmentRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<SegmentDefinition>,
    /// The name of the segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl UpdateSegmentRequest {
    pub fn builder() -> UpdateSegmentRequestBuilder {
        <UpdateSegmentRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateSegmentRequestBuilder {
    definition: Option<SegmentDefinition>,
    name: Option<String>,
}

impl UpdateSegmentRequestBuilder {
    pub fn definition(mut self, value: SegmentDefinition) -> Self {
        self.definition = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateSegmentRequest`].
    pub fn build(self) -> Result<UpdateSegmentRequest, BuildError> {
        Ok(UpdateSegmentRequest {
            definition: self.definition,
            name: self.name,
        })
    }
}

