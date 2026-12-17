pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateMemberNoteListsRequest {
    /// The content of the note. Note length is limited to 1,000 characters.
    #[serde(default)]
    pub note: String,
}

impl CreateMemberNoteListsRequest {
    pub fn builder() -> CreateMemberNoteListsRequestBuilder {
        <CreateMemberNoteListsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateMemberNoteListsRequestBuilder {
    note: Option<String>,
}

impl CreateMemberNoteListsRequestBuilder {
    pub fn note(mut self, value: impl Into<String>) -> Self {
        self.note = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CreateMemberNoteListsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`note`](CreateMemberNoteListsRequestBuilder::note)
    pub fn build(self) -> Result<CreateMemberNoteListsRequest, BuildError> {
        Ok(CreateMemberNoteListsRequest {
            note: self.note.ok_or_else(|| BuildError::missing_field("note"))?,
        })
    }
}

