pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PatchConnectedSitesIdRequest {
    /// The unique identifier for the list associated with the connected site. Required before enabling the Mailchimp tracking pixel. Can only be set for connected sites that aren't linked to an e-commerce store.
    #[serde(default)]
    pub list_id: String,
}

impl PatchConnectedSitesIdRequest {
    pub fn builder() -> PatchConnectedSitesIdRequestBuilder {
        <PatchConnectedSitesIdRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PatchConnectedSitesIdRequestBuilder {
    list_id: Option<String>,
}

impl PatchConnectedSitesIdRequestBuilder {
    pub fn list_id(mut self, value: impl Into<String>) -> Self {
        self.list_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PatchConnectedSitesIdRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`list_id`](PatchConnectedSitesIdRequestBuilder::list_id)
    pub fn build(self) -> Result<PatchConnectedSitesIdRequest, BuildError> {
        Ok(PatchConnectedSitesIdRequest {
            list_id: self.list_id.ok_or_else(|| BuildError::missing_field("list_id"))?,
        })
    }
}

