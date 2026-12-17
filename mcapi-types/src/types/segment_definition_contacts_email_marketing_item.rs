pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SegmentDefinitionContactsEmailMarketingItem {
    /// Selects a subset of the contacts that cannot receive marketing. `confirmed`, or no value, selects all of these contacts. `denied` selects only the contacts that unsubscribed. `unknown` selects only the contacts that never subscribed. On email, these are the contacts that can receive only transactional email. If `sendable` is true, the only permitted value is `confirmed`. Do not use `consent` with `reason`. If a request breaks one of these rules, the API returns a 400 error. On email, `denied` also selects the contacts that an account admin unsubscribed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consent: Option<SegmentDefinitionContactsEmailMarketingItemConsent>,
    /// Selects the contacts that Mailchimp removed because of delivery problems (cleaned contacts). Use it only on email, and only when `sendable` is false. Do not use it with `consent`. If a request breaks one of these rules, the API returns a 400 error.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<SegmentDefinitionContactsEmailMarketingItemReason>,
    /// Shows if the contacts can receive marketing on this channel now. Use it with `consent` and `reason` to select subscription statuses.
    #[serde(default)]
    pub sendable: bool,
}

impl SegmentDefinitionContactsEmailMarketingItem {
    pub fn builder() -> SegmentDefinitionContactsEmailMarketingItemBuilder {
        <SegmentDefinitionContactsEmailMarketingItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionContactsEmailMarketingItemBuilder {
    consent: Option<SegmentDefinitionContactsEmailMarketingItemConsent>,
    reason: Option<SegmentDefinitionContactsEmailMarketingItemReason>,
    sendable: Option<bool>,
}

impl SegmentDefinitionContactsEmailMarketingItemBuilder {
    pub fn consent(mut self, value: SegmentDefinitionContactsEmailMarketingItemConsent) -> Self {
        self.consent = Some(value);
        self
    }

    pub fn reason(mut self, value: SegmentDefinitionContactsEmailMarketingItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn sendable(mut self, value: bool) -> Self {
        self.sendable = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinitionContactsEmailMarketingItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sendable`](SegmentDefinitionContactsEmailMarketingItemBuilder::sendable)
    pub fn build(self) -> Result<SegmentDefinitionContactsEmailMarketingItem, BuildError> {
        Ok(SegmentDefinitionContactsEmailMarketingItem {
            consent: self.consent,
            reason: self.reason,
            sendable: self.sendable.ok_or_else(|| BuildError::missing_field("sendable"))?,
        })
    }
}
