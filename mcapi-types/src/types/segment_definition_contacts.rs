pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The contacts that the segment can include, by channel and subscription status. Use this object only in the root group. If you do not include it, the segment can include all contacts on all channels: email, SMS, and WhatsApp. In a request, one entry can select more than one subscription status. For example, `{"sendable": false}` selects all statuses that cannot receive marketing on that channel. In a response, each entry selects exactly one subscription status. If you send a response object in a request, it selects the same contacts.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContacts {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<SegmentDefinitionContactsEmail>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sms: Option<SegmentDefinitionContactsSms>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whatsapp: Option<SegmentDefinitionContactsWhatsapp>,
}

impl SegmentDefinitionContacts {
    pub fn builder() -> SegmentDefinitionContactsBuilder {
        <SegmentDefinitionContactsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsBuilder {
    email: Option<SegmentDefinitionContactsEmail>,
    sms: Option<SegmentDefinitionContactsSms>,
    whatsapp: Option<SegmentDefinitionContactsWhatsapp>,
}

impl SegmentDefinitionContactsBuilder {
    pub fn email(mut self, value: SegmentDefinitionContactsEmail) -> Self {
        self.email = Some(value);
        self
    }

    pub fn sms(mut self, value: SegmentDefinitionContactsSms) -> Self {
        self.sms = Some(value);
        self
    }

    pub fn whatsapp(mut self, value: SegmentDefinitionContactsWhatsapp) -> Self {
        self.whatsapp = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContacts`].
    pub fn build(self) -> Result<SegmentDefinitionContacts, BuildError> {
        Ok(SegmentDefinitionContacts {
            email: self.email,
            sms: self.sms,
            whatsapp: self.whatsapp,
        })
    }
}
