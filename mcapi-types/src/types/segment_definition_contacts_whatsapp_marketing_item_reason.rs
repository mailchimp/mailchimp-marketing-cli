pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Selects the contacts that Mailchimp removed because of delivery problems (cleaned contacts). Use it only on email, and only when `sendable` is false. Do not use it with `consent`. If a request breaks one of these rules, the API returns a 400 error.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SegmentDefinitionContactsWhatsappMarketingItemReason {
    #[serde(rename = "deliverability")]
    Deliverability,
}
impl fmt::Display for SegmentDefinitionContactsWhatsappMarketingItemReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Deliverability => "deliverability",
        };
        write!(f, "{}", s)
    }
}
