pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct FacebookAdRecipientsSegmentsTargetsItem {
    /// For `custom_pro` targets, the advanced conditions written for this campaign, in the shape Add Segment (`POST /3.0/segments`) takes, so they can be sent back unchanged. Other segments have an `id` instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<HashMap<String, serde_json::Value>>,
    /// The id of the segment. Advanced segments use their UUID, which can be sent back in a request; saved and static segments use their integer id as a string. Segments the API can only keep, such as `custom` conditions, have no id; send them back as listed to keep them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The kind of segment, such as `saved`, `static`, `saved_pro`, `prebuilt`, `custom`, `custom_pro` or `external`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl FacebookAdRecipientsSegmentsTargetsItem {
    pub fn builder() -> FacebookAdRecipientsSegmentsTargetsItemBuilder {
        <FacebookAdRecipientsSegmentsTargetsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FacebookAdRecipientsSegmentsTargetsItemBuilder {
    definition: Option<HashMap<String, serde_json::Value>>,
    id: Option<String>,
    name: Option<String>,
    r#type: Option<String>,
}

impl FacebookAdRecipientsSegmentsTargetsItemBuilder {
    pub fn definition(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.definition = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FacebookAdRecipientsSegmentsTargetsItem`].
    pub fn build(self) -> Result<FacebookAdRecipientsSegmentsTargetsItem, BuildError> {
        Ok(FacebookAdRecipientsSegmentsTargetsItem {
            definition: self.definition,
            id: self.id,
            name: self.name,
            r#type: self.r#type,
        })
    }
}
