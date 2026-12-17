pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FacebookAdRecipientsSegmentsExcludedItem {
    /// The id of the excluded segment. Advanced segments use their UUID, which can be sent back in a request; saved and static segments use their integer id as a string. Segments the API can only keep, such as `custom` conditions, have no id; send them back as listed to keep them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// The name of the excluded segment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The kind of segment, such as `saved`, `static`, `saved_pro`, `prebuilt` or `external`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
}

impl FacebookAdRecipientsSegmentsExcludedItem {
    pub fn builder() -> FacebookAdRecipientsSegmentsExcludedItemBuilder {
        <FacebookAdRecipientsSegmentsExcludedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FacebookAdRecipientsSegmentsExcludedItemBuilder {
    id: Option<String>,
    name: Option<String>,
    r#type: Option<String>,
}

impl FacebookAdRecipientsSegmentsExcludedItemBuilder {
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

    /// Consumes the builder and constructs a [`FacebookAdRecipientsSegmentsExcludedItem`].
    pub fn build(self) -> Result<FacebookAdRecipientsSegmentsExcludedItem, BuildError> {
        Ok(FacebookAdRecipientsSegmentsExcludedItem {
            id: self.id,
            name: self.name,
            r#type: self.r#type,
        })
    }
}
