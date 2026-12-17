pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// A node in a segment definition. A node is a group or a condition. A group contains the `match` property and combines the nodes in its `conditions` array. A condition contains the `field` property and tests one contact attribute. A node cannot contain both `match` and `field`. The root node of a definition is always a group. In a request, the root group must contain `match` and `conditions`. This schema shows the properties of both node types together. Limits: A definition can contain a maximum of 100 conditions, including the conditions in `filters`. A definition can contain a maximum of 2 levels of groups. The root group is level 1. The Mailchimp segment builder uses the same group limit. If a definition is more than a limit, the API returns a 400 error. In this API version, Mailchimp does not change or remove existing fields, but Mailchimp can add new fields. Make sure that your client ignores fields that it does not know.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SegmentDefinition {
    /// Only for groups. The nodes in the group. Each item is a condition or a group, and one array can contain both. Each item has the same properties as this node. A definition can contain a maximum of 100 conditions, including the conditions in `filters`. A definition can contain a maximum of 2 levels of groups. The root group is level 1.
    #[serde(default)]
    pub conditions: Vec<HashMap<String, serde_json::Value>>,
    /// The contacts that the segment can include, by channel and subscription status. Use this object only in the root group. If you do not include it, the segment can include all contacts on all channels: email, SMS, and WhatsApp. In a request, one entry can select more than one subscription status. For example, `{"sendable": false}` selects all statuses that cannot receive marketing on that channel. In a response, each entry selects exactly one subscription status. If you send a response object in a request, it selects the same contacts.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub contacts: Option<SegmentDefinitionContacts>,
    /// Only for conditions. More data for some conditions (a string or an array). Its meaning changes with the field.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra: Option<serde_json::Value>,
    /// Only for conditions. The contact attribute that the condition tests. The `field` property identifies a node as a condition. Each field has its own operators, values, and filters. Contact data: `merge0` (email address), `merge<N>` (merge field by `merge_id`; its operators change with its type), `language`, `gmonkey` (VIP), `rating` (1-5), `timestamp_opt` (subscription date), `info_changed`, `metadata_created` (date the contact was added), `original_signup_source`, `static_segment` (tags, by tag ID), `interests-<N>` (groups; beta), `list_email_status`, `marketing_preference` (beta), `age_gating`, `ipgeo` (predicted location; uses `location`). Messages: `email_campaign_activity` (sent, opened, clicked, bounced; filter by campaign `web_id` and time period), `email_marketing_engagement`, `sms_campaign_activity`, `sms_bounce_reason`, `sms_contact_status`, `sms_timestamp_opt`, `sms_country_code`, `whatsapp_campaign_interaction`, `whatsapp_contact_status`, `whatsapp_timestamp_opt`. E-commerce (connected store): `ecomm` (purchases; filter by date, campaign, store, product, variant, vendor, collection, total, and count), `total_spent`, `spent_avg`, `orders_count`, `ecomm_page_viewed`, `ecomm_product_viewed`, `ecomm_collection_viewed`, `ecomm_search_submitted`, `ecomm_product_added_to_cart`, `ecomm_checkout_started`, `ecomm_review_submitted`, `ecomm_back_in_stock_request`. Predictions and integrations: `predicted_clv`, `likelihood_to_purchase` (0-1000), `time_to_next_purchase`, `ecomm_churn_risk`, `clv_lifetime_value` and `clv_lifecycle` (earlier customer lifetime value fields), `age_range`, `gender`, `lead_ad`, `booking_activity`, `qbo_invoice_activity`, `qbo_sales_receipt_activity`. Events: `contact_event` (events from the Events API; filter by name, time period, and property), `custom_event_<namespace>_<event>` (with `namespace`, `event_name`, and typed `custom_event_property_*` filters). To count how many times an event occurred, use the `number_events` filter.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
    /// Only for conditions. Filters that limit what the condition selects, for example the campaign and time period filters of `email_campaign_activity`. A filter can contain more filters. A filter cannot contain a group. Each filter has the same properties as a condition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filters: Option<Vec<HashMap<String, serde_json::Value>>>,
    /// The geographic limits of a predicted location (`ipgeo`) condition.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<SegmentDefinitionLocation>,
    /// Only for groups. How the group combines its nodes. `all` selects contacts that agree with all nodes. `any` selects contacts that agree with one or more nodes. The `match` property identifies a node as a group.
    pub r#match: SegmentDefinitionMatch,
    /// Only for conditions. The comparison that the condition uses. Each condition and each filter must have an operator. Each field has its own operators, for example `is`, `contains`, `greater`, or `date_within`. On some fields, the operator `any` applies no limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op: Option<String>,
    /// Reserved for later versions of this format. Use it only in the root group. The API accepts all values. Responses always show the current version, 2.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<i64>,
    /// Only for conditions. The value that the condition compares with. Its type (string, number, boolean, or array) changes with the field and the operator. For a campaign, use its `web_id` from `/campaigns`. For a tag, use its integer tag ID. Interest groups, marketing permissions, and e-commerce stores use Mailchimp's own ID values (beta). To get one of these IDs, make a segment in Mailchimp. Then read the segment through this API and copy the ID.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<serde_json::Value>,
    /// Only for conditions. How the condition combines the items in `value`, for merge field conditions that accept more than one value. `or` selects contacts that agree with one or more items. `and` selects contacts that agree with all items.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_op: Option<SegmentDefinitionValueOp>,
}

impl SegmentDefinition {
    pub fn builder() -> SegmentDefinitionBuilder {
        <SegmentDefinitionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SegmentDefinitionBuilder {
    conditions: Option<Vec<HashMap<String, serde_json::Value>>>,
    contacts: Option<SegmentDefinitionContacts>,
    extra: Option<serde_json::Value>,
    field: Option<String>,
    filters: Option<Vec<HashMap<String, serde_json::Value>>>,
    location: Option<SegmentDefinitionLocation>,
    r#match: Option<SegmentDefinitionMatch>,
    op: Option<String>,
    schema_version: Option<i64>,
    value: Option<serde_json::Value>,
    value_op: Option<SegmentDefinitionValueOp>,
}

impl SegmentDefinitionBuilder {
    pub fn conditions(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.conditions = Some(value);
        self
    }

    pub fn contacts(mut self, value: SegmentDefinitionContacts) -> Self {
        self.contacts = Some(value);
        self
    }

    pub fn extra(mut self, value: serde_json::Value) -> Self {
        self.extra = Some(value);
        self
    }

    pub fn field(mut self, value: impl Into<String>) -> Self {
        self.field = Some(value.into());
        self
    }

    pub fn filters(mut self, value: Vec<HashMap<String, serde_json::Value>>) -> Self {
        self.filters = Some(value);
        self
    }

    pub fn location(mut self, value: SegmentDefinitionLocation) -> Self {
        self.location = Some(value);
        self
    }

    pub fn r#match(mut self, value: SegmentDefinitionMatch) -> Self {
        self.r#match = Some(value);
        self
    }

    pub fn op(mut self, value: impl Into<String>) -> Self {
        self.op = Some(value.into());
        self
    }

    pub fn schema_version(mut self, value: i64) -> Self {
        self.schema_version = Some(value);
        self
    }

    pub fn value(mut self, value: serde_json::Value) -> Self {
        self.value = Some(value);
        self
    }

    pub fn value_op(mut self, value: SegmentDefinitionValueOp) -> Self {
        self.value_op = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SegmentDefinition`].
    /// This method will fail if any of the following fields are not set:
    /// - [`conditions`](SegmentDefinitionBuilder::conditions)
    /// - [`r#match`](SegmentDefinitionBuilder::r#match)
    pub fn build(self) -> Result<SegmentDefinition, BuildError> {
        Ok(SegmentDefinition {
            conditions: self.conditions.ok_or_else(|| BuildError::missing_field("conditions"))?,
            contacts: self.contacts,
            extra: self.extra,
            field: self.field,
            filters: self.filters,
            location: self.location,
            r#match: self.r#match.ok_or_else(|| BuildError::missing_field("r#match"))?,
            op: self.op,
            schema_version: self.schema_version,
            value: self.value,
            value_op: self.value_op,
        })
    }
}
