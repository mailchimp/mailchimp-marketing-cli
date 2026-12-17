# Mailchimp API CLI Reference

Full command reference for `mcapi`.

## Commands

- [`mcapi account-exports`](#mcapi-account-exports)
- [`mcapi activity-feed`](#mcapi-activity-feed)
- [`mcapi audiences`](#mcapi-audiences)
- [`mcapi auth`](#mcapi-auth)
- [`mcapi authorized-apps`](#mcapi-authorized-apps)
- [`mcapi automations`](#mcapi-automations)
- [`mcapi batch-webhooks`](#mcapi-batch-webhooks)
- [`mcapi batches`](#mcapi-batches)
- [`mcapi campaign-folders`](#mcapi-campaign-folders)
- [`mcapi campaigns`](#mcapi-campaigns)
- [`mcapi completion`](#mcapi-completion)
- [`mcapi connected-sites`](#mcapi-connected-sites)
- [`mcapi conversations`](#mcapi-conversations)
- [`mcapi customer-journeys`](#mcapi-customer-journeys)
- [`mcapi ecommerce`](#mcapi-ecommerce)
- [`mcapi facebook-ads`](#mcapi-facebook-ads)
- [`mcapi file-manager`](#mcapi-file-manager)
- [`mcapi landing-pages`](#mcapi-landing-pages)
- [`mcapi lists`](#mcapi-lists)
- [`mcapi man`](#mcapi-man)
- [`mcapi ping`](#mcapi-ping)
- [`mcapi reporting`](#mcapi-reporting)
- [`mcapi reports`](#mcapi-reports)
- [`mcapi root`](#mcapi-root)
- [`mcapi search-campaigns`](#mcapi-search-campaigns)
- [`mcapi search-members`](#mcapi-search-members)
- [`mcapi segments`](#mcapi-segments)
- [`mcapi sms-campaigns`](#mcapi-sms-campaigns)
- [`mcapi surveys`](#mcapi-surveys)
- [`mcapi template-folders`](#mcapi-template-folders)
- [`mcapi templates`](#mcapi-templates)
- [`mcapi verified-domains`](#mcapi-verified-domains)

---

### `mcapi account-exports`

#### `mcapi account-exports create`

Create a new account export in your Mailchimp account.

`POST /3.0/account-exports`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--include-stages` | `audiences | campaigns | events | gallery_files | reports | templates[]` | Yes | The stages of an account export to include. |
| `--since-timestamp` | `string (date-time)` | No | An ISO 8601 date that will limit the export to only records created after a given time. For instance, the reports stage will contain any campaign sent after the given timestamp. Audiences, however, are excluded from this limit. |

#### `mcapi account-exports get`

Get account export info

`GET /3.0/account-exports/{export_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--export-id` | `string` | Yes | The unique id for the account export. |

#### `mcapi account-exports list`

List account exports

`GET /3.0/account-exports`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

---

### `mcapi activity-feed`

#### `mcapi activity-feed list`

List activity feed resources

`GET /3.0/activity-feed`

#### `mcapi activity-feed list-chimp-chatter`

Return the Chimp Chatter for this account ordered by most recent.

`GET /3.0/activity-feed/chimp-chatter`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

---

### `mcapi audiences`

#### `mcapi audiences create-audience-contact`

Add Contact

`POST /3.0/audiences/{audience_id}/contacts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--audience-id` | `string` | Yes | The unique ID for the audience. |
| `--merge-field-validation-mode` | `ignore_required_checks | strict` | No | Defines how merge field validation is handled. When set to `ignore_required_checks`, the API does not raise an error if required merge fields are missing from the request. When set to `strict`, the API enforces validation and returns an error if any required merge field is not provided. If this setting is omitted, `strict` is applied by default. |
| `--data-mode` | `historical | live` | No | Indicates the data processing mode. In `historical` mode, contact data changes do not trigger automations, webhooks or single opt-in or double opt-in workflows. In `live` mode, such changes do trigger them. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-channel` | `object` | No |  |
| `--email-channel.email` | `string` | No | Email address |
| `--email-channel.marketing-consent` | `object` | No | A contact's current consent status for email marketing communications. See the [Audiences (BETA) documentation](https://mailchimp.com/developer/marketing/docs/audiences-introduction) to learn about supported values. |
| `--email-channel.marketing-consent.status` | `confirmed | consented | denied | unknown` | No | Status of a contacts Marketing Consent |
| `--language` | `string` | No | The contact's detected language. |
| `--merge-fields` | `object` | No | A dictionary of merge fields where the keys are the merge tags. See the [Merge Fields documentation](https://mailchimp.com/developer/marketing/docs/merge-fields/#structure) for more about the structure. |
| `--sms-channel` | `object` | No |  |
| `--sms-channel.marketing-consent` | `object` | No | A contact's current consent status for SMS marketing communications. See the [Audiences (BETA) documentation](https://mailchimp.com/developer/marketing/docs/audiences-introduction) to learn about supported values. |
| `--sms-channel.marketing-consent.captured-at` | `string (date-time)` | No | The timestamp when SMS marketing consent was captured (ISO 8601). Only accepted and returned when status is `confirmed`. The timestamp of the consent state change being recorded. Defaults to the current time if not provided. If the contact already has a consent timestamp on record that is equal to or newer than the supplied value, the supplied value is ignored (staleness guard); to update the consent timestamp supply a value strictly newer than the stored one. |
| `--sms-channel.marketing-consent.source` | `object` | No | The source from which the parent's entity was created. |
| `--sms-channel.marketing-consent.status` | `consented | confirmed | unknown` | No | The contact's SMS marketing consent status. Use `confirmed` for double opt-in audiences, `consented` for single opt-in audiences. |
| `--sms-channel.sms-phone` | `string` | No | SMS Phone Number |
| `--tags` | `string[]` | No | An array of tags to add to the contact. Accepts tag name strings or objects with name and status. This operation is append-only; existing tags will be preserved, and only new tags from this array will be added. |
| `--update-existing` | `boolean` | No | If a contact already exists, update them instead of returning a conflict error. When `true` and a matching contact is found (by email or phone), the existing contact is updated with the provided channel data. Defaults to `false`. |

#### `mcapi audiences delete-audience-contact`

Deletes a contact from the specified audience. This action is permanent and cannot be undone. Before calling this endpoint, you are responsible for exporting any contact or audience data you may need to retain. A successful request returns 204 No Content with an empty body. This endpoint removes the contact from the audience but is not designed to address data subject erasure requests, and the contact can be added or imported again later. If you need to permanently delete a contact's personal data and prevent the contact from being re-imported, use Delete list member (POST /3.0/lists/{list_id}/members/{subscriber_hash}/actions/delete-permanent).

`DELETE /3.0/audiences/{audience_id}/contacts/{contact_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--audience-id` | `string` | Yes | The unique ID for the audience. |
| `--contact-id` | `string` | Yes | A unique identifier for the contact, which can be a Mailchimp contact ID or a channel hash. A channel hash must follow the format email:[md5_hash] (where the hash is the MD5 of the lowercased email address) or sms:[sha256_hash] (where the hash is the SHA256 of the E.164-formatted phone number). |

#### `mcapi audiences get-audience-contact`

Get a contact record

`GET /3.0/audiences/{audience_id}/contacts/{contact_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--audience-id` | `string` | Yes | The unique ID for the audience. |
| `--contact-id` | `string` | Yes | A unique identifier for the contact, which can be a Mailchimp contact ID or a channel hash. A channel hash must follow the format email:[md5_hash] (where the hash is the MD5 of the lowercased email address) or sms:[sha256_hash] (where the hash is the SHA256 of the E.164-formatted phone number). |

#### `mcapi audiences get-audience-contact-list`

A collection of Audience Contacts

`GET /3.0/audiences/{audience_id}/contacts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--cursor` | `string` | No | Paginate through a collection of records by setting the `cursor` parameter to a `next_cursor` attribute returned by a previous request. Default value fetches the first "page" of results. |
| `--created-before` | `string (date-time)` | No | Restricts the response to contacts created at or before the specified time (inclusive). Uses ISO 8601 format: 2025-04-23T15:41:36+00:00. |
| `--created-since` | `string (date-time)` | No | Restricts the response to contacts created after the specified time (exclusive). Uses ISO 8601 format: 2025-04-23T15:41:36+00:00. |
| `--updated-before` | `string (date-time)` | No | Restricts the response to contacts updated at or before the specified time (inclusive). Uses ISO 8601 format: 2025-04-23T15:41:36+00:00. |
| `--updated-since` | `string (date-time)` | No | Restricts the response to contacts updated after the specified time (exclusive). Uses ISO 8601 format: 2025-04-23T15:41:36+00:00. |
| `--audience-id` | `string` | Yes | The unique ID for the audience. |
| `--sort-field` | `created_at | updated_at` | No | Specifies the field to sort the returned contacts by. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |

#### `mcapi audiences patch-audience-contact`

Update Contact

`PATCH /3.0/audiences/{audience_id}/contacts/{contact_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--audience-id` | `string` | Yes | The unique ID for the audience. |
| `--contact-id` | `string` | Yes | The unique id for the contact. |
| `--merge-field-validation-mode` | `ignore_required_checks | strict` | No | Defines how merge field validation is handled. When set to `ignore_required_checks`, the API does not raise an error if required merge fields are missing from the request. When set to `strict`, the API enforces validation and returns an error if any required merge field is not provided. If this setting is omitted, `strict` is applied by default. |
| `--data-mode` | `historical | live` | No | Indicates the data processing mode. In `historical` mode, contact data changes do not trigger automations, webhooks or single opt-in or double opt-in workflows. In `live` mode, such changes do trigger them. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-channel` | `object` | No |  |
| `--email-channel.email` | `string` | No | Email address |
| `--email-channel.marketing-consent` | `object` | No | A contact's current consent status for email marketing communications. See the [Audiences (BETA) documentation](https://mailchimp.com/developer/marketing/docs/audiences-introduction) to learn about supported values. |
| `--email-channel.marketing-consent.captured-at` | `string (date-time)` | No | The ISO 8601 timestamp when the email marketing consent state was recorded; accepted and returned only when status is `confirmed` or `consented`; defaults to the current time if omitted; ignored if older than an existing stored timestamp (staleness guard). |
| `--email-channel.marketing-consent.source` | `object` | No | The source from which the parent's entity was created. |
| `--email-channel.marketing-consent.status` | `consented | denied | confirmed | unknown` | No |  |
| `--language` | `string` | No | The contact's detected language. |
| `--merge-fields` | `object` | No | A dictionary of merge fields where the keys are the merge tags. See the [Merge Fields documentation](https://mailchimp.com/developer/marketing/docs/merge-fields/#structure) for more about the structure. |
| `--sms-channel` | `object` | No |  |
| `--sms-channel.marketing-consent` | `object` | No | A contact's current consent status for SMS marketing communications. See the [Audiences (BETA) documentation](https://mailchimp.com/developer/marketing/docs/audiences-introduction) to learn about supported values. |
| `--sms-channel.marketing-consent.captured-at` | `string (date-time)` | No | The timestamp when SMS marketing consent was captured (ISO 8601). Only accepted and returned when status is `confirmed`. The timestamp of the consent state change being recorded. Defaults to the current time if not provided. If the contact already has a consent timestamp on record that is equal to or newer than the supplied value, the supplied value is ignored (staleness guard); to update the consent timestamp supply a value strictly newer than the stored one. |
| `--sms-channel.marketing-consent.source` | `object` | No | The source from which the parent's entity was created. |
| `--sms-channel.marketing-consent.status` | `consented | confirmed | denied | unknown` | No | The contact's SMS marketing consent status. Use `confirmed` for double opt-in audiences, `consented` for single opt-in audiences. `denied` is accepted on PATCH/PUT only (not POST) and drives an API-initiated unsubscribe; it cannot be used when creating a new contact. |
| `--sms-channel.sms-phone` | `string` | No | SMS Phone Number |
| `--tags` | `string[]` | No | An array of tags to add to the contact. Accepts tag name strings or objects with name and status. This operation is append-only; existing tags will be preserved, and only new tags from this array will be added. |

#### `mcapi audiences post-audiences-contacts-actions-archive`

Archive Contact

`POST /3.0/audiences/{audience_id}/contacts/{contact_id}/actions/archive`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--audience-id` | `string` | Yes | The unique ID for the audience. |
| `--contact-id` | `string` | Yes | The unique id for the contact. |

#### `mcapi audiences post-audiences-contacts-actions-forget`

Forget Contact

`POST /3.0/audiences/{audience_id}/contacts/{contact_id}/actions/forget`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--audience-id` | `string` | Yes | The unique ID for the audience. |
| `--contact-id` | `string` | Yes | The unique id for the contact. |

<!-- fern:cli:start -->
---

### `mcapi auth`

#### `mcapi auth login`

Authenticate this CLI (runs the declared OAuth flow, or pastes a token)

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--from-env` | `bool` | No | Capture the credential from this CLI's own environment variables into the active profile's keyring slot, instead of reading it from stdin |
| `--with-token` | `bool` | No | Bypass any declared OAuth flow; read a token from stdin into the keyring |
| `--scheme` | `scheme` | No | Auth scheme name (required when multiple are declared) |
| `--no-browser` | `bool` | No | Don't auto-open a browser (PKCE / device-code flows) |

#### `mcapi auth logout`

Remove stored credentials from the keyring

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--scheme` | `scheme` | No | Auth scheme name (required when multiple are declared) |

#### `mcapi auth status`

Show every credential source for each declared scheme

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `bool` | No | Emit machine-readable JSON (for agents) |

<!-- fern:cli:end -->

---

### `mcapi authorized-apps`

#### `mcapi authorized-apps get`

Get authorized app info

`GET /3.0/authorized-apps/{app_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--app-id` | `string` | Yes | The unique id for the connected authorized application. |

#### `mcapi authorized-apps list`

Get a list of an account's registered, connected applications.

`GET /3.0/authorized-apps`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

---

### `mcapi automations`

#### `mcapi automations create`

Create a new classic automation in your Mailchimp account.

`POST /3.0/automations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--recipients` | `object` | Yes | List settings for the Automation. |
| `--recipients.list-id` | `string` | No | The id of the List. |
| `--recipients.store-id` | `string` | No | The id of the store. |
| `--settings` | `object` | No | The settings for the Automation workflow. |
| `--settings.from-name` | `string` | No | The 'from' name for the Automation (not an email address). |
| `--settings.reply-to` | `string` | No | The reply-to email address for the Automation. |
| `--trigger-settings` | `object` | No | Trigger settings for the Automation. |
| `--trigger-settings.workflow-type` | `abandonedBrowse | abandonedCart | emailFollowup | singleWelcome` | Yes | The type of Automation workflow. |

#### `mcapi automations create-action-archive`

Archiving will permanently end your automation and keep the report data. You’ll be able to replicate your archived automation, but you can’t restart it.

`POST /3.0/automations/{workflow_id}/actions/archive`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |

#### `mcapi automations create-action-pause-all-email`

Pause automation emails

`POST /3.0/automations/{workflow_id}/actions/pause-all-emails`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |

#### `mcapi automations create-action-start-all-email`

Start automation emails

`POST /3.0/automations/{workflow_id}/actions/start-all-emails`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |

#### `mcapi automations create-email-action-pause`

Pause automated email

`POST /3.0/automations/{workflow_id}/emails/{workflow_email_id}/actions/pause`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--workflow-email-id` | `string` | Yes | The unique id for the Automation workflow email. |

#### `mcapi automations create-email-action-start`

Start automated email

`POST /3.0/automations/{workflow_id}/emails/{workflow_email_id}/actions/start`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--workflow-email-id` | `string` | Yes | The unique id for the Automation workflow email. |

#### `mcapi automations create-email-queue`

Manually add a subscriber to a workflow, bypassing the default trigger settings. You can also use this endpoint to trigger a series of automated emails in an API 3.0 workflow type.

`POST /3.0/automations/{workflow_id}/emails/{workflow_email_id}/queue`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--workflow-email-id` | `string` | Yes | The unique id for the Automation workflow email. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-address` | `string` | Yes | The list member's email address. |

#### `mcapi automations create-removed-subscriber`

Remove a subscriber from a specific classic automation workflow. You can remove a subscriber at any point in an automation workflow, regardless of how many emails they've been sent from that workflow. Once they're removed, they can never be added back to the same workflow.

`POST /3.0/automations/{workflow_id}/removed-subscribers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-address` | `string` | Yes | The list member's email address. |

#### `mcapi automations delete-email`

Removes an individual classic automation workflow email. Emails from certain workflow types, including the Abandoned Cart Email (abandonedCart) and Product Retargeting Email (abandonedBrowse) Workflows, cannot be deleted.

`DELETE /3.0/automations/{workflow_id}/emails/{workflow_email_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--workflow-email-id` | `string` | Yes | The unique id for the Automation workflow email. |

#### `mcapi automations get`

Get a summary of an individual classic automation workflow's settings and content. The `trigger_settings` object returns information for the first email in the workflow.

`GET /3.0/automations/{workflow_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |

#### `mcapi automations get-email`

Get information about an individual classic automation workflow email.

`GET /3.0/automations/{workflow_id}/emails/{workflow_email_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--workflow-email-id` | `string` | Yes | The unique id for the Automation workflow email. |

#### `mcapi automations get-email-queue`

Get information about a specific subscriber in a classic automation email queue.

`GET /3.0/automations/{workflow_id}/emails/{workflow_email_id}/queue/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--workflow-email-id` | `string` | Yes | The unique id for the Automation workflow email. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |

#### `mcapi automations get-removed-subscriber`

Get information about a specific subscriber who was removed from a classic automation workflow.

`GET /3.0/automations/{workflow_id}/removed-subscribers/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |

#### `mcapi automations list`

List automations

`GET /3.0/automations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--before-create-time` | `string (date-time)` | No | Restrict the response to automations created before this time. Uses the ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-create-time` | `string (date-time)` | No | Restrict the response to automations created after this time. Uses the ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--before-start-time` | `string (date-time)` | No | Restrict the response to automations started before this time. Uses the ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-start-time` | `string (date-time)` | No | Restrict the response to automations started after this time. Uses the ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--status` | `save | paused | sending` | No | Restrict the results to automations with the specified status. |

#### `mcapi automations list-email-queue`

List automated email subscribers

`GET /3.0/automations/{workflow_id}/emails/{workflow_email_id}/queue`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--workflow-email-id` | `string` | Yes | The unique id for the Automation workflow email. |

#### `mcapi automations list-emails`

Get a summary of the emails in a classic automation workflow.

`GET /3.0/automations/{workflow_id}/emails`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |

#### `mcapi automations list-removed-subscribers`

Get information about subscribers who were removed from a classic automation workflow.

`GET /3.0/automations/{workflow_id}/removed-subscribers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |

#### `mcapi automations update-email`

Update settings for a classic automation workflow email.  Only works with workflows of type: abandonedBrowse, abandonedCart, emailFollowup, or singleWelcome.

`PATCH /3.0/automations/{workflow_id}/emails/{workflow_email_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--workflow-id` | `string` | Yes | The unique id for the Automation workflow. |
| `--workflow-email-id` | `string` | Yes | The unique id for the Automation workflow email. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--delay` | `object` | No | The delay settings for an automation email. |
| `--delay.action` | `signup | ecomm_abandoned_browse | ecomm_abandoned_cart` | No | The action that triggers the delay of an automation emails. |
| `--delay.amount` | `integer` | No | The delay amount for an automation email. |
| `--delay.direction` | `after` | No | Whether the delay settings describe before or after the delay action of an automation email. |
| `--delay.type` | `now | day | hour | week` | No | The type of delay for an automation email. |
| `--settings` | `object` | No | Settings for the campaign including the email subject, from name, and from email address. |
| `--settings.from-name` | `string` | No | The 'from' name for the Automation (not an email address). |
| `--settings.preview-text` | `string` | No | The preview text for the campaign. |
| `--settings.reply-to` | `string` | No | The reply-to email address for the Automation. |
| `--settings.subject-line` | `string` | No | The subject line for the campaign. |
| `--settings.title` | `string` | No | The title of the Automation. |

---

### `mcapi batch-webhooks`

#### `mcapi batch-webhooks create`

Configure a webhook that will fire whenever any batch request completes processing.  You may only have a maximum of 20 batch webhooks.

`POST /3.0/batch-webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--enabled` | `boolean` | No | Whether the webhook receives requests or not. |
| `--url` | `string` | Yes | A valid URL for the Webhook. |

#### `mcapi batch-webhooks delete`

Remove a batch webhook. Webhooks will no longer be sent to the given URL.

`DELETE /3.0/batch-webhooks/{batch_webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--batch-webhook-id` | `string` | Yes | The unique id for the batch webhook. |

#### `mcapi batch-webhooks get`

Get batch webhook info

`GET /3.0/batch-webhooks/{batch_webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--batch-webhook-id` | `string` | Yes | The unique id for the batch webhook. |

#### `mcapi batch-webhooks list`

List batch webhooks

`GET /3.0/batch-webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi batch-webhooks update`

Update a webhook that will fire whenever any batch request completes processing.

`PATCH /3.0/batch-webhooks/{batch_webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--batch-webhook-id` | `string` | Yes | The unique id for the batch webhook. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--enabled` | `boolean` | No | Whether the webhook receives requests or not. |
| `--url` | `string` | No | A valid URL for the Webhook. |

---

### `mcapi batches`

#### `mcapi batches create`

Start batch operation

`POST /3.0/batches`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--operations` | `object[]` | Yes | An array of objects that describes operations to perform. |

#### `mcapi batches delete`

Stops a batch request from running. Since only one batch request is run at a time, this can be used to cancel a long running request. The results of any completed operations will not be available after this call.

`DELETE /3.0/batches/{batch_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--batch-id` | `string` | Yes | The unique id for the batch operation. |

#### `mcapi batches get`

Get batch operation status

`GET /3.0/batches/{batch_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--batch-id` | `string` | Yes | The unique id for the batch operation. |

#### `mcapi batches list`

List batch requests

`GET /3.0/batches`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

---

### `mcapi campaign-folders`

#### `mcapi campaign-folders create`

Add campaign folder

`POST /3.0/campaign-folders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | Yes | Name to associate with the folder. |

#### `mcapi campaign-folders delete`

Delete a specific campaign folder, and mark all the campaigns in the folder as 'unfiled'.

`DELETE /3.0/campaign-folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--folder-id` | `string` | Yes | The unique id for the campaign folder. |

#### `mcapi campaign-folders get`

Get information about a specific folder used to organize campaigns.

`GET /3.0/campaign-folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--folder-id` | `string` | Yes | The unique id for the campaign folder. |

#### `mcapi campaign-folders list`

List campaign folders

`GET /3.0/campaign-folders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi campaign-folders update`

Update campaign folder

`PATCH /3.0/campaign-folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--folder-id` | `string` | Yes | The unique id for the campaign folder. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | Yes | Name to associate with the folder. |

---

### `mcapi campaigns`

#### `mcapi campaigns create`

Add campaign

`POST /3.0/campaigns`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--content-type` | `template | multichannel` | No | How the campaign's content is put together. The old drag and drop editor uses 'template' while the new editor uses 'multichannel'. Defaults to template. |
| `--recipients` | `object` | No | List settings for the campaign. |
| `--recipients.list-id` | `string` | No | The unique list id. |
| `--recipients.segment-opts` | `object` | No | An object representing all segmentation options. This object should contain a `saved_segment_id` to use an existing segment, or you can create a new segment by including both `match` and `conditions` options. |
| `--recipients.segment-opts.conditions` | `string[]` | No | Segment match conditions. There are multiple possible types, see the [condition types documentation](https://mailchimp.com/developer/marketing/docs/alternative-schemas/#segment-condition-schemas). |
| `--recipients.segment-opts.match` | `any | all` | No | Segment match type. |
| `--recipients.segment-opts.saved-segment-id` | `integer` | No | The id for an existing saved segment. |
| `--recipients.segments` | `object` | No | The target and excluded segments for the new campaign. If `segment_opts` is sent too, as when another campaign's GET recipients are copied, it must describe the target these segments give the campaign, or the request returns an error. Up to 10 segments in each list. |
| `--recipients.segments.excluded` | `string[]` | No | Segments whose contacts are excluded. At most 10. |
| `--recipients.segments.targets` | `string[]` | No | Segments to send to. At most 10. |
| `--rss-opts` | `object` | No | [RSS](https://mailchimp.com/help/share-your-blog-posts-with-mailchimp/) options, specific to an RSS campaign. |
| `--rss-opts.constrain-rss-img` | `boolean` | No | Whether to add CSS to images in the RSS feed to constrain their width in campaigns. |
| `--rss-opts.feed-url` | `string (uri)` | No | The URL for the RSS feed. |
| `--rss-opts.frequency` | `daily | weekly | monthly` | No | The frequency of the RSS Campaign. |
| `--rss-opts.schedule` | `object` | No | The schedule for sending the RSS Campaign. |
| `--rss-opts.schedule.daily-send` | `object` | No | The days of the week to send a daily RSS Campaign. |
| `--rss-opts.schedule.hour` | `integer` | No | The hour to send the campaign in local time. Acceptable hours are 0-23. For example, '4' would be 4am in [your account's default time zone](https://mailchimp.com/help/set-account-details/). |
| `--rss-opts.schedule.monthly-send-date` | `number` | No | The day of the month to send a monthly RSS Campaign. Acceptable days are 0-31, where '0' is always the last day of a month. Months with fewer than the selected number of days will not have an RSS campaign sent out that day. For example, RSS Campaigns set to send on the 30th will not go out in February. |
| `--rss-opts.schedule.weekly-send-day` | `sunday | monday | tuesday | wednesday | thursday | friday | saturday` | No | The day of the week to send a weekly RSS Campaign. |
| `--settings` | `object` | No | The settings for your campaign, including subject, from name, reply-to address, and more. |
| `--settings.authenticate` | `boolean` | No | Whether Mailchimp [authenticated](https://mailchimp.com/help/about-email-authentication/) the campaign. Defaults to `true`. |
| `--settings.auto-fb-post` | `string[]` | No | An array of [Facebook](https://mailchimp.com/help/connect-or-disconnect-the-facebook-integration/) page ids to auto-post to. |
| `--settings.auto-footer` | `boolean` | No | Automatically append Mailchimp's [default footer](https://mailchimp.com/help/about-campaign-footers/) to the campaign. |
| `--settings.auto-tweet` | `boolean` | No | Automatically tweet a link to the [campaign archive](https://mailchimp.com/help/about-email-campaign-archives-and-pages/) page when the campaign is sent. |
| `--settings.fb-comments` | `boolean` | No | Allows Facebook comments on the campaign (also force-enables the Campaign Archive toolbar). Defaults to `true`. |
| `--settings.folder-id` | `string` | No | If the campaign is listed in a folder, the id for that folder. |
| `--settings.from-name` | `string` | No | The 'from' name on the campaign (not an email address). |
| `--settings.inline-css` | `boolean` | No | Automatically inline the CSS included with the campaign content. |
| `--settings.preview-text` | `string` | No | The preview text for the campaign. |
| `--settings.reply-to` | `string` | No | The reply-to email address for the campaign. Note: while this field is not required for campaign creation, it is required for sending. |
| `--settings.subject-line` | `string` | No | The subject line for the campaign. |
| `--settings.template-id` | `integer` | No | The id of the template to use. |
| `--settings.title` | `string` | No | The title of the campaign. |
| `--settings.to-name` | `string` | No | The campaign's custom 'To' name. Typically the first name [audience field](https://mailchimp.com/help/getting-started-with-merge-tags/). |
| `--settings.use-conversation` | `boolean` | No | Use Mailchimp Conversation feature to manage out-of-office replies. |
| `--social-card` | `object` | No | The preview for the campaign, rendered by social networks like Facebook and Twitter. [Learn more](https://mailchimp.com/help/enable-and-customize-social-cards/). |
| `--social-card.description` | `string` | No | A short summary of the campaign to display. |
| `--social-card.image-url` | `string` | No | The url for the header image for the card. |
| `--social-card.title` | `string` | No | The title for the card. Typically the subject line of the campaign. |
| `--tracking` | `object` | No | The tracking options for a campaign. |
| `--tracking.capsule` | `object` | No | Deprecated |
| `--tracking.capsule.notes` | `boolean` | No | Update contact notes for a campaign based on subscriber email addresses. |
| `--tracking.clicktale` | `string` | No | The custom slug for [ClickTale](https://mailchimp.com/help/additional-tracking-options-for-campaigns/) tracking (max of 50 bytes). |
| `--tracking.ecomm360` | `boolean` | No | Whether to enable e-commerce tracking. |
| `--tracking.goal-tracking` | `boolean` | No | Deprecated |
| `--tracking.google-analytics` | `string` | No | The custom slug for [Google Analytics](https://mailchimp.com/help/integrate-google-analytics-with-mailchimp/) tracking (max of 50 bytes). |
| `--tracking.html-clicks` | `boolean` | No | Whether to [track clicks](https://mailchimp.com/help/enable-and-view-click-tracking/) in the HTML version of the campaign. Defaults to `true`. Cannot be set to false for variate campaigns. |
| `--tracking.opens` | `boolean` | No | Whether to [track opens](https://mailchimp.com/help/about-open-tracking/). Defaults to `true`. Cannot be set to false for variate campaigns. |
| `--tracking.salesforce` | `object` | No | Deprecated |
| `--tracking.salesforce.campaign` | `boolean` | No | Create a campaign in a connected Salesforce account. |
| `--tracking.salesforce.notes` | `boolean` | No | Update contact notes for a campaign based on subscriber email addresses. |
| `--tracking.text-clicks` | `boolean` | No | Whether to [track clicks](https://mailchimp.com/help/enable-and-view-click-tracking/) in the plain-text version of the campaign. Defaults to `true`. Cannot be set to false for variate campaigns. |
| `--type` | `regular | plaintext | absplit | rss | variate` | Yes | There are four types of [campaigns](https://mailchimp.com/help/getting-started-with-campaigns/) you can create in Mailchimp. A/B Split campaigns have been deprecated and variate campaigns should be used instead. |
| `--variate-settings` | `object` | No | The settings specific to A/B test campaigns. |
| `--variate-settings.from-names` | `string[]` | No | The possible from names. The number of from_names provided must match the number of reply_to_addresses. If no from_names are provided, settings.from_name will be used. |
| `--variate-settings.reply-to-addresses` | `string[]` | No | The possible reply-to addresses. The number of reply_to_addresses provided must match the number of from_names. If no reply_to_addresses are provided, settings.reply_to will be used. |
| `--variate-settings.send-times` | `string[]` | No | The possible send times to test. The times provided should be in the format YYYY-MM-DD HH:MM:SS or ISO 8601 date-time format. If send_times are provided to test, the test_size will be set to 100% and winner_criteria will be ignored. |
| `--variate-settings.subject-lines` | `string[]` | No | The possible subject lines to test. If no subject lines are provided, settings.subject_line will be used. |
| `--variate-settings.test-size` | `integer` | No | The percentage of recipients to send the test combinations to, must be a value between 10 and 100. |
| `--variate-settings.wait-time` | `integer` | No | The number of minutes to wait before choosing the winning campaign. The value of wait_time must be greater than 0 and in whole hours, specified in minutes. |
| `--variate-settings.winner-criteria` | `opens | clicks | manual | total_revenue` | No | The combination that performs the best. This may be determined automatically by click rate, open rate, or total revenue -- or you may choose manually based on the reporting data you find the most valuable. For Multivariate Campaigns testing send_time, winner_criteria is ignored. For Multivariate Campaigns with 'manual' as the winner_criteria, the winner must be chosen in the Mailchimp web application. |

#### `mcapi campaigns create-action-cancel-send`

Cancel a Regular or Plain-Text Campaign after you send, before all of your recipients receive it. This feature is included with Mailchimp Pro.

`POST /3.0/campaigns/{campaign_id}/actions/cancel-send`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns create-action-create-resend`

Remove the guesswork for resending a campaign to certain segments. You can use this endpoint as a shortcut to replicate a campaign and resend it to common segments, such as those who didn't open the campaign, or any new subscribers since it was sent.

`POST /3.0/campaigns/{campaign_id}/actions/create-resend`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--shortcut-type` | `to_non_openers | to_new_subscribers | to_non_clickers | to_non_purchasers` | No | Which campaign resend shortcut to use. Default is `to_non_openers`. |

#### `mcapi campaigns create-action-pause`

Pause rss campaign

`POST /3.0/campaigns/{campaign_id}/actions/pause`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns create-action-replicate`

Replicate campaign

`POST /3.0/campaigns/{campaign_id}/actions/replicate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns create-action-resume`

Resume rss campaign

`POST /3.0/campaigns/{campaign_id}/actions/resume`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns create-action-schedule`

Schedule a campaign for delivery. If you're using Multivariate Campaigns to test send times or sending RSS Campaigns, use the send action instead.

`POST /3.0/campaigns/{campaign_id}/actions/schedule`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--batch-delivery` | `object` | No | Choose whether the campaign should use [Batch Delivery](https://mailchimp.com/help/schedule-batch-delivery/). Cannot be set to `true` for campaigns using [Timewarp](https://mailchimp.com/help/use-timewarp/). |
| `--batch-delivery.batch-count` | `integer` | No | The number of batches for the campaign send. |
| `--batch-delivery.batch-delay` | `integer` | No | The delay, in minutes, between batches. |
| `--schedule-time` | `string (date-time)` | Yes | The UTC date and time to schedule the campaign for delivery in ISO 8601 format. Campaigns may only be scheduled to send on the quarter-hour (:00, :15, :30, :45). |
| `--timewarp` | `boolean` | No | Choose whether the campaign should use [Timewarp](https://mailchimp.com/help/use-timewarp/) when sending. Campaigns scheduled with Timewarp are localized based on the recipients' time zones. For example, a Timewarp campaign with a `schedule_time` of 13:00 will be sent to each recipient at 1:00pm in their local time. Cannot be set to `true` for campaigns using [Batch Delivery](https://mailchimp.com/help/schedule-batch-delivery/). |

#### `mcapi campaigns create-action-send`

Send a Mailchimp campaign. For RSS Campaigns, the campaign will send according to its schedule. All other campaigns will send immediately.

`POST /3.0/campaigns/{campaign_id}/actions/send`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns create-action-test`

Send test email

`POST /3.0/campaigns/{campaign_id}/actions/test`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--send-type` | `html | plaintext` | Yes | Choose the type of test email to send. |
| `--test-emails` | `string[]` | Yes | An array of email addresses to send the test email to. |

#### `mcapi campaigns create-action-unschedule`

Unschedule a scheduled campaign that hasn't started sending.

`POST /3.0/campaigns/{campaign_id}/actions/unschedule`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns create-feedback`

Add campaign feedback

`POST /3.0/campaigns/{campaign_id}/feedback`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--block-id` | `integer` | No | The block id for the editable block that the feedback addresses. |
| `--is-complete` | `boolean` | No | The status of feedback. |
| `--message` | `string` | Yes | The content of the feedback. |

#### `mcapi campaigns delete`

Delete campaign

`DELETE /3.0/campaigns/{campaign_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns delete-feedback`

Delete campaign feedback message

`DELETE /3.0/campaigns/{campaign_id}/feedback/{feedback_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--feedback-id` | `string` | Yes | The unique id for the feedback message. |

#### `mcapi campaigns get`

Get campaign info

`GET /3.0/campaigns/{campaign_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--include-resend-shortcut-eligibility` | `boolean` | No | Return the `resend_shortcut_eligibility` field in the response, which tells you if the campaign is eligible for the various Campaign Resend Shortcuts offered. |
| `--include-resend-shortcut-usage` | `boolean` | No | Return the `resend_shortcut_usage` field in the response.  This includes information about campaigns related by a shortcut. |

#### `mcapi campaigns get-content`

Get campaign content

`GET /3.0/campaigns/{campaign_id}/content`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns get-feedback`

Get campaign feedback message

`GET /3.0/campaigns/{campaign_id}/feedback/{feedback_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--feedback-id` | `string` | Yes | The unique id for the feedback message. |

#### `mcapi campaigns list`

List campaigns

`GET /3.0/campaigns`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--type` | `regular | plaintext | absplit | rss | variate` | No | The campaign type. |
| `--status` | `save | paused | schedule | sending | sent` | No | The status of the campaign. |
| `--before-send-time` | `string (date-time)` | No | Restrict the response to campaigns sent before the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-send-time` | `string (date-time)` | No | Restrict the response to campaigns sent after the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--before-create-time` | `string (date-time)` | No | Restrict the response to campaigns created before the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-create-time` | `string (date-time)` | No | Restrict the response to campaigns created after the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--list-id` | `string` | No | The unique id for the list. |
| `--folder-id` | `string` | No | The unique folder id. |
| `--member-id` | `string` | No | Retrieve campaigns sent to a particular list member. Member ID is The MD5 hash of the lowercase version of the list member’s email address. |
| `--sort-field` | `create_time | send_time` | No | Returns files sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |
| `--include-resend-shortcut-eligibility` | `boolean` | No | Return the `resend_shortcut_eligibility` field in the response, which tells you if the campaign is eligible for the various Campaign Resend Shortcuts offered. |
| `--include-resend-shortcut-usage` | `boolean` | No | Return the `resend_shortcut_usage` field in the response.  This includes information about campaigns related by a shortcut. |

#### `mcapi campaigns list-feedback`

Get team feedback while you're working together on a Mailchimp campaign.

`GET /3.0/campaigns/{campaign_id}/feedback`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns list-send-checklist`

Review the send checklist for a campaign, and resolve any issues before sending.

`GET /3.0/campaigns/{campaign_id}/send-checklist`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi campaigns update`

Update campaign settings

`PATCH /3.0/campaigns/{campaign_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--recipients` | `object` | No | List settings for the campaign. |
| `--recipients.list-id` | `string` | No | The unique list id. |
| `--recipients.segment-opts` | `object` | No | An object representing all segmentation options. This object should contain a `saved_segment_id` to use an existing segment, or you can create a new segment by including both `match` and `conditions` options. |
| `--recipients.segment-opts.conditions` | `string[]` | No | Segment match conditions. There are multiple possible types, see the [condition types documentation](https://mailchimp.com/developer/marketing/docs/alternative-schemas/#segment-condition-schemas). |
| `--recipients.segment-opts.match` | `any | all` | No | Segment match type. |
| `--recipients.segment-opts.prebuilt-segment-id` | `string` | No | The prebuilt segment id, if a prebuilt segment has been designated for this campaign. |
| `--recipients.segment-opts.saved-segment-id` | `string` | No | The id for an existing saved segment. |
| `--recipients.segments` | `object` | No | The target and excluded segments for the campaign. A list you leave out keeps its current segments, unless `list_id` changes in the same request, which clears both. A GET response can be sent back with either `segments` or `segment_opts` edited: the one sent back unchanged is not written. Changing both in one request returns an error. A `segment_opts` change describes one target, so it replaces every current target and keeps the exclusions, except an exclusion of the new target, which is removed. Up to 10 segments in each list. |
| `--recipients.segments.excluded` | `string[]` | No | Segments whose contacts are excluded. At most 10. |
| `--recipients.segments.targets` | `string[]` | No | Segments to send to. At most 10. |
| `--rss-opts` | `object` | No | [RSS](https://mailchimp.com/help/share-your-blog-posts-with-mailchimp/) options for a campaign. |
| `--rss-opts.constrain-rss-img` | `boolean` | No | Whether to add CSS to images in the RSS feed to constrain their width in campaigns. |
| `--rss-opts.feed-url` | `string (uri)` | No | The URL for the RSS feed. |
| `--rss-opts.frequency` | `daily | weekly | monthly` | No | The frequency of the RSS Campaign. |
| `--rss-opts.schedule` | `object` | No | The schedule for sending the RSS Campaign. |
| `--rss-opts.schedule.daily-send` | `object` | No | The days of the week to send a daily RSS Campaign. |
| `--rss-opts.schedule.hour` | `integer` | No | The hour to send the campaign in local time. Acceptable hours are 0-23. For example, '4' would be 4am in [your account's default time zone](https://mailchimp.com/help/set-account-details/). |
| `--rss-opts.schedule.monthly-send-date` | `number` | No | The day of the month to send a monthly RSS Campaign. Acceptable days are 0-31, where '0' is always the last day of a month. Months with fewer than the selected number of days will not have an RSS campaign sent out that day. For example, RSS Campaigns set to send on the 30th will not go out in February. |
| `--rss-opts.schedule.weekly-send-day` | `sunday | monday | tuesday | wednesday | thursday | friday | saturday` | No | The day of the week to send a weekly RSS Campaign. |
| `--settings` | `object` | No | The settings for your campaign, including subject, from name, reply-to address, and more. |
| `--settings.authenticate` | `boolean` | No | Whether Mailchimp [authenticated](https://mailchimp.com/help/about-email-authentication/) the campaign. Defaults to `true`. |
| `--settings.auto-fb-post` | `string[]` | No | An array of [Facebook](https://mailchimp.com/help/connect-or-disconnect-the-facebook-integration/) page ids to auto-post to. |
| `--settings.auto-footer` | `boolean` | No | Automatically append Mailchimp's [default footer](https://mailchimp.com/help/about-campaign-footers/) to the campaign. |
| `--settings.auto-tweet` | `boolean` | No | Automatically tweet a link to the [campaign archive](https://mailchimp.com/help/about-email-campaign-archives-and-pages/) page when the campaign is sent. |
| `--settings.fb-comments` | `boolean` | No | Allows Facebook comments on the campaign (also force-enables the Campaign Archive toolbar). Defaults to `true`. |
| `--settings.folder-id` | `string` | No | If the campaign is listed in a folder, the id for that folder. |
| `--settings.from-name` | `string` | No | The 'from' name on the campaign (not an email address). |
| `--settings.inline-css` | `boolean` | No | Automatically inline the CSS included with the campaign content. |
| `--settings.preview-text` | `string` | No | The preview text for the campaign. |
| `--settings.reply-to` | `string` | No | The reply-to email address for the campaign. |
| `--settings.subject-line` | `string` | No | The subject line for the campaign. |
| `--settings.template-id` | `integer` | No | The id of the template to use. |
| `--settings.title` | `string` | No | The title of the campaign. |
| `--settings.to-name` | `string` | No | The campaign's custom 'To' name. Typically the first name [audience field](https://mailchimp.com/help/getting-started-with-merge-tags/). |
| `--settings.use-conversation` | `boolean` | No | Use Mailchimp Conversation feature to manage out-of-office replies. |
| `--social-card` | `object` | No | The preview for the campaign, rendered by social networks like Facebook and Twitter. [Learn more](https://mailchimp.com/help/enable-and-customize-social-cards/). |
| `--social-card.description` | `string` | No | A short summary of the campaign to display. |
| `--social-card.image-url` | `string` | No | The url for the header image for the card. |
| `--social-card.title` | `string` | No | The title for the card. Typically the subject line of the campaign. |
| `--tracking` | `object` | No | The tracking options for a campaign. |
| `--tracking.capsule` | `object` | No | Deprecated |
| `--tracking.capsule.notes` | `boolean` | No | Update contact notes for a campaign based on subscriber email addresses. |
| `--tracking.clicktale` | `string` | No | The custom slug for [ClickTale](https://mailchimp.com/help/additional-tracking-options-for-campaigns/) tracking (max of 50 bytes). |
| `--tracking.ecomm360` | `boolean` | No | Whether to enable e-commerce tracking. |
| `--tracking.goal-tracking` | `boolean` | No | Deprecated |
| `--tracking.google-analytics` | `string` | No | The custom slug for [Google Analytics](https://mailchimp.com/help/integrate-google-analytics-with-mailchimp/) tracking (max of 50 bytes). |
| `--tracking.html-clicks` | `boolean` | No | Whether to [track clicks](https://mailchimp.com/help/enable-and-view-click-tracking/) in the HTML version of the campaign. Defaults to `true`. Cannot be set to false for variate campaigns. |
| `--tracking.opens` | `boolean` | No | Whether to [track opens](https://mailchimp.com/help/about-open-tracking/). Defaults to `true`. Cannot be set to false for variate campaigns. |
| `--tracking.salesforce` | `object` | No | Deprecated |
| `--tracking.salesforce.campaign` | `boolean` | No | Create a campaign in a connected Salesforce account. |
| `--tracking.salesforce.notes` | `boolean` | No | Update contact notes for a campaign based on subscriber email addresses. |
| `--tracking.text-clicks` | `boolean` | No | Whether to [track clicks](https://mailchimp.com/help/enable-and-view-click-tracking/) in the plain-text version of the campaign. Defaults to `true`. Cannot be set to false for variate campaigns. |
| `--variate-settings` | `object` | No | The settings specific to A/B test campaigns. |
| `--variate-settings.from-names` | `string[]` | No | The possible from names. The number of from_names provided must match the number of reply_to_addresses. If no from_names are provided, settings.from_name will be used. |
| `--variate-settings.reply-to-addresses` | `string[]` | No | The possible reply-to addresses. The number of reply_to_addresses provided must match the number of from_names. If no reply_to_addresses are provided, settings.reply_to will be used. |
| `--variate-settings.send-times` | `string[]` | No | The possible send times to test. The times provided should be in the format YYYY-MM-DD HH:MM:SS or ISO 8601 date-time format. If send_times are provided to test, the test_size will be set to 100% and winner_criteria will be ignored. |
| `--variate-settings.subject-lines` | `string[]` | No | The possible subject lines to test. If no subject lines are provided, settings.subject_line will be used. |
| `--variate-settings.test-size` | `integer` | No | The percentage of recipients to send the test combinations to, must be a value between 10 and 100. |
| `--variate-settings.wait-time` | `integer` | No | The number of minutes to wait before choosing the winning campaign. The value of wait_time must be greater than 0 and in whole hours, specified in minutes. |
| `--variate-settings.winner-criteria` | `opens | clicks | manual | total_revenue` | No | The combination that performs the best. This may be determined automatically by click rate, open rate, or total revenue -- or you may choose manually based on the reporting data you find the most valuable. For Multivariate Campaigns testing send_time, winner_criteria is ignored. For Multivariate Campaigns with 'manual' as the winner_criteria, the winner must be chosen in the Mailchimp web application. |

#### `mcapi campaigns update-feedback`

Update campaign feedback message

`PATCH /3.0/campaigns/{campaign_id}/feedback/{feedback_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--feedback-id` | `string` | Yes | The unique id for the feedback message. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--block-id` | `integer` | No | The block id for the editable block that the feedback addresses. |
| `--is-complete` | `boolean` | No | The status of feedback. |
| `--message` | `string` | No | The content of the feedback. |

#### `mcapi campaigns upsert-content`

Set campaign content

`PUT /3.0/campaigns/{campaign_id}/content`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--archive-html` | `string` | No | The Archive HTML for the campaign. |
| `--html` | `string` | No | The raw HTML for the campaign. |
| `--plain-text` | `string` | No | The plain-text portion of the campaign. If left unspecified, we'll generate this automatically. |
| `--variate-contents` | `object[]` | No | Content options for multivariate campaigns. |

<!-- fern:cli:start -->
---

### `mcapi completion`

Set up tab completion

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `<shell>` | `shell` | No | Print the script for this shell (bash, zsh, fish, powershell, elvish). Omit to enable completion for the shell you're using |

<!-- fern:cli:end -->

---

### `mcapi connected-sites`

#### `mcapi connected-sites create`

Add connected site

`POST /3.0/connected-sites`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--domain` | `string` | Yes | The connected site domain. |
| `--foreign-id` | `string` | Yes | The unique identifier for the site. |
| `--list-id` | `string` | No | The unique identifier for the list associated with the connected site. Optional on create. Required before enabling the Mailchimp tracking pixel. |

#### `mcapi connected-sites create-action-verify-script-installation`

Verify that the connected sites script has been installed, either via the script URL or fragment.

`POST /3.0/connected-sites/{connected_site_id}/actions/verify-script-installation`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--connected-site-id` | `string` | Yes | The unique identifier for the site. |

#### `mcapi connected-sites delete`

Delete connected site

`DELETE /3.0/connected-sites/{connected_site_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--connected-site-id` | `string` | Yes | The unique identifier for the site. |

#### `mcapi connected-sites get`

Get connected site

`GET /3.0/connected-sites/{connected_site_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--connected-site-id` | `string` | Yes | The unique identifier for the site. |

#### `mcapi connected-sites list`

List connected sites

`GET /3.0/connected-sites`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi connected-sites patch-connected-sites-id`

Update a connected site. Only `list_id` can be updated. If the Mailchimp tracking pixel is enabled, its settings are refreshed to use the new list. If that refresh fails, the `list_id` change is kept and an error is returned; retrying the request is safe.

`PATCH /3.0/connected-sites/{connected_site_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--connected-site-id` | `string` | Yes | The unique identifier for the site. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--list-id` | `string` | Yes | The unique identifier for the list associated with the connected site. Required before enabling the Mailchimp tracking pixel. Can only be set for connected sites that aren't linked to an e-commerce store. |

#### `mcapi connected-sites post-connected-sites-id-actions-disable-pixel`

Disable pixel for connected site

`POST /3.0/connected-sites/{connected_site_id}/actions/disable-pixel`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--connected-site-id` | `string` | Yes | The unique identifier for the site. |

#### `mcapi connected-sites post-connected-sites-id-actions-enable-pixel`

Enable the Mailchimp tracking pixel for a connected site. The connected site should have an associated list (`list_id`, set when creating or updating the connected site); enabling may fail with a 400 error if no list is associated.

`POST /3.0/connected-sites/{connected_site_id}/actions/enable-pixel`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--connected-site-id` | `string` | Yes | The unique identifier for the site. |

---

### `mcapi conversations`

#### `mcapi conversations get`

Get details about an individual conversation. Conversations has been deprecated in favor of Inbox and these endpoints don't include Inbox data. Past Conversations are still available via this endpoint, but new campaign replies and other Inbox messages aren’t available using this endpoint.

`GET /3.0/conversations/{conversation_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--conversation-id` | `string` | Yes | The unique id for the conversation. |

#### `mcapi conversations get-message`

Get an individual message in a conversation. Conversations has been deprecated in favor of Inbox and these endpoints don't include Inbox data. Past Conversations are still available via this endpoint, but new campaign replies and other Inbox messages aren’t available using this endpoint.

`GET /3.0/conversations/{conversation_id}/messages/{message_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--conversation-id` | `string` | Yes | The unique id for the conversation. |
| `--message-id` | `string` | Yes | The unique id for the conversation message. |

#### `mcapi conversations list`

Get a list of conversations for the account. Conversations has been deprecated in favor of Inbox and these endpoints don't include Inbox data. Past Conversations are still available via this endpoint, but new campaign replies and other Inbox messages aren’t available using this endpoint.

`GET /3.0/conversations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--has-unread-messages` | `true | false` | No | Whether the conversation has any unread messages. |
| `--list-id` | `string` | No | The unique id for the list. |
| `--campaign-id` | `string` | No | The unique id for the campaign. |

#### `mcapi conversations list-messages`

Get messages from a specific conversation. Conversations has been deprecated in favor of Inbox and these endpoints don't include Inbox data. Past Conversations are still available via this endpoint, but new campaign replies and other Inbox messages aren’t available using this endpoint.

`GET /3.0/conversations/{conversation_id}/messages`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--conversation-id` | `string` | Yes | The unique id for the conversation. |
| `--is-read` | `true | false` | No | Whether a conversation message has been marked as read. |
| `--before-timestamp` | `string (date-time)` | No | Restrict the response to messages created before the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-timestamp` | `string (date-time)` | No | Restrict the response to messages created after the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |

---

### `mcapi customer-journeys`

#### `mcapi customer-journeys create-journey-step-action-trigger`

A step trigger in an Automation flow. To use it, create a starting point or step from the Automation flow builder in the app using the Customer Journeys API condition. We’ll provide a url during the process that includes the {journey_id} and {step_id}. You’ll then be able to use this endpoint to trigger the condition for the posted contact.

`POST /3.0/customer-journeys/journeys/{journey_id}/steps/{step_id}/actions/trigger`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--journey-id` | `integer` | Yes | The id for the flow. |
| `--step-id` | `integer` | Yes | The id for the Step. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-address` | `string` | Yes | The list member's email address. |

---

### `mcapi ecommerce`

#### `mcapi ecommerce create-store`

Add store

`POST /3.0/ecommerce/stores`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--address` | `object` | No | The store address. |
| `--address.address1` | `string` | No | The store's mailing address. |
| `--address.address2` | `string` | No | An additional field for the store's mailing address. |
| `--address.city` | `string` | No | The city the store is located in. |
| `--address.country` | `string` | No | The store's country. |
| `--address.country-code` | `string` | No | The two-letter code for to the store's country. |
| `--address.latitude` | `string` | No | The latitude of the store location. |
| `--address.longitude` | `string` | No | The longitude of the store location. |
| `--address.postal-code` | `string` | No | The store's postal or zip code. |
| `--address.province` | `string` | No | The store's state name or normalized province. |
| `--address.province-code` | `string` | No | The two-letter code for the store's province or state. |
| `--currency-code` | `string` | Yes | The three-letter ISO 4217 code for the currency that the store accepts. |
| `--domain` | `string` | No | The store domain. This parameter is required for Connected Sites and Google Ads. |
| `--email-address` | `string` | No | The email address for the store. |
| `--id` | `string` | Yes | The unique identifier for the store. |
| `--is-syncing` | `boolean` | No | Whether to disable automations because the store is currently [syncing](https://mailchimp.com/developer/marketing/docs/e-commerce/#pausing-store-automations). |
| `--list-id` | `string` | Yes | The unique identifier for the list associated with the store. The `list_id` for a specific store cannot change. |
| `--money-format` | `string` | No | The currency format for the store. For example: `$`, `£`, etc. |
| `--name` | `string` | Yes | The name of the store. |
| `--phone` | `string` | No | The store phone number. |
| `--platform` | `string` | No | The e-commerce platform of the store. |
| `--primary-locale` | `string` | No | The primary locale for the store. For example: `en`, `de`, etc. |
| `--timezone` | `string` | No | The timezone for the store. |

#### `mcapi ecommerce create-store-cart`

Add cart

`POST /3.0/ecommerce/stores/{store_id}/carts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--campaign-id` | `string` | No | A string that uniquely identifies the campaign for a cart. |
| `--checkout-url` | `string` | No | The URL for the cart. This parameter is required for [Abandoned Cart](https://mailchimp.com/help/create-a-classic-abandoned-cart-email/) automations. |
| `--currency-code` | `string` | Yes | The three-letter ISO 4217 code for the currency that the cart uses. |
| `--customer` | `object` | No | Information about a specific customer. For existing customers include only the `id` parameter in the `customer` object body. |
| `--customer.address` | `object` | No | The customer's address. |
| `--customer.address.address1` | `string` | No | The mailing address of the customer. |
| `--customer.address.address2` | `string` | No | An additional field for the customer's mailing address. |
| `--customer.address.city` | `string` | No | The city the customer is located in. |
| `--customer.address.country` | `string` | No | The customer's country. |
| `--customer.address.country-code` | `string` | No | The two-letter code for the customer's country. |
| `--customer.address.postal-code` | `string` | No | The customer's postal or zip code. |
| `--customer.address.province` | `string` | No | The customer's state name or normalized province. |
| `--customer.address.province-code` | `string` | No | The two-letter code for the customer's province or state. |
| `--customer.company` | `string` | No | The customer's company. |
| `--customer.email-address` | `string` | No | The customer's email address. |
| `--customer.first-name` | `string` | No | The customer's first name. |
| `--customer.id` | `string` | Yes | A unique identifier for the customer. Limited to 50 characters. |
| `--customer.last-name` | `string` | No | The customer's last name. |
| `--customer.opt-in-status` | `boolean` | No | The customer's opt-in status. This value will never overwrite the opt-in status of a pre-existing Mailchimp list member, but will apply to list members that are added through the e-commerce API endpoints. Customers who don't opt in to your Mailchimp list [will be added as `Transactional` members](https://mailchimp.com/developer/marketing/docs/e-commerce/#customers). |
| `--id` | `string` | Yes | A unique identifier for the cart. |
| `--lines` | `object[]` | Yes | An array of the cart's line items. |
| `--order-total` | `string` | Yes |  |
| `--tax-total` | `string` | No |  |

#### `mcapi ecommerce create-store-cart-line`

Add cart line item

`POST /3.0/ecommerce/stores/{store_id}/carts/{cart_id}/lines`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--cart-id` | `string` | Yes | The id for the cart. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--id` | `string` | Yes | A unique identifier for the cart line item. |
| `--price` | `string` | Yes |  |
| `--product-id` | `string` | Yes | A unique identifier for the product associated with the cart line item. |
| `--product-variant-id` | `string` | Yes | A unique identifier for the product variant associated with the cart line item. |
| `--quantity` | `integer` | Yes | The quantity of a cart line item. |

#### `mcapi ecommerce create-store-customer`

Add customer

`POST /3.0/ecommerce/stores/{store_id}/customers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--address` | `object` | No | The customer's address. |
| `--address.address1` | `string` | No | The mailing address of the customer. |
| `--address.address2` | `string` | No | An additional field for the customer's mailing address. |
| `--address.city` | `string` | No | The city the customer is located in. |
| `--address.country` | `string` | No | The customer's country. |
| `--address.country-code` | `string` | No | The two-letter code for the customer's country. |
| `--address.postal-code` | `string` | No | The customer's postal or zip code. |
| `--address.province` | `string` | No | The customer's state name or normalized province. |
| `--address.province-code` | `string` | No | The two-letter code for the customer's province or state. |
| `--company` | `string` | No | The customer's company. |
| `--email-address` | `string` | No | The customer's email address. |
| `--first-name` | `string` | No | The customer's first name. |
| `--id` | `string` | Yes | A unique identifier for the customer. Limited to 50 characters. |
| `--last-name` | `string` | No | The customer's last name. |
| `--opt-in-status` | `boolean` | Yes | The customer's opt-in status. This value will never overwrite the opt-in status of a pre-existing Mailchimp list member, but will apply to list members that are added through the e-commerce API endpoints. Customers who don't opt in to your Mailchimp list [will be added as `Transactional` members](https://mailchimp.com/developer/marketing/docs/e-commerce/#customers). |
| `--sms-phone-number` | `string` | No | A US phone number for SMS contact. |
| `--total-spent` | `string` | No |  |

#### `mcapi ecommerce create-store-order`

Add order

`POST /3.0/ecommerce/stores/{store_id}/orders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--billing-address` | `object` | No | The billing address for the order. |
| `--billing-address.address1` | `string` | No | The billing address for the order. |
| `--billing-address.address2` | `string` | No | An additional field for the billing address. |
| `--billing-address.city` | `string` | No | The city in the billing address. |
| `--billing-address.company` | `string` | No | The company associated with the billing address. |
| `--billing-address.country` | `string` | No | The country in the billing address. |
| `--billing-address.country-code` | `string` | No | The two-letter code for the country in the billing address. |
| `--billing-address.latitude` | `string` | No | The latitude for the billing address location. |
| `--billing-address.longitude` | `string` | No | The longitude for the billing address location. |
| `--billing-address.name` | `string` | No | The name associated with the billing address. |
| `--billing-address.phone` | `string` | No | The phone number for the billing address |
| `--billing-address.postal-code` | `string` | No | The postal or zip code in the billing address. |
| `--billing-address.province` | `string` | No | The state or normalized province in the billing address. |
| `--billing-address.province-code` | `string` | No | The two-letter code for the province in the billing address. |
| `--campaign-id` | `string` | No | A string that uniquely identifies the campaign for an order. |
| `--cancelled-at-foreign` | `string` | No | The date and time the order was cancelled in ISO 8601 format. Note: passing a value for this parameter will cancel the order being created. |
| `--cart-id` | `string` | No | A cart id that the order was placed for. |
| `--currency-code` | `string` | Yes | The three-letter ISO 4217 code for the currency that the store accepts. |
| `--customer` | `object` | No | Information about a specific customer. For existing customers include only the `id` parameter in the `customer` object body. |
| `--customer.address` | `object` | No | The customer's address. |
| `--customer.address.address1` | `string` | No | The mailing address of the customer. |
| `--customer.address.address2` | `string` | No | An additional field for the customer's mailing address. |
| `--customer.address.city` | `string` | No | The city the customer is located in. |
| `--customer.address.country` | `string` | No | The customer's country. |
| `--customer.address.country-code` | `string` | No | The two-letter code for the customer's country. |
| `--customer.address.postal-code` | `string` | No | The customer's postal or zip code. |
| `--customer.address.province` | `string` | No | The customer's state name or normalized province. |
| `--customer.address.province-code` | `string` | No | The two-letter code for the customer's province or state. |
| `--customer.company` | `string` | No | The customer's company. |
| `--customer.email-address` | `string` | No | The customer's email address. |
| `--customer.first-name` | `string` | No | The customer's first name. |
| `--customer.id` | `string` | Yes | A unique identifier for the customer. Limited to 50 characters. |
| `--customer.last-name` | `string` | No | The customer's last name. |
| `--customer.opt-in-status` | `boolean` | No | The customer's opt-in status. This value will never overwrite the opt-in status of a pre-existing Mailchimp list member, but will apply to list members that are added through the e-commerce API endpoints. Customers who don't opt in to your Mailchimp list [will be added as `Transactional` members](https://mailchimp.com/developer/marketing/docs/e-commerce/#customers). |
| `--discount-total` | `string` | No |  |
| `--financial-status` | `string` | No | The order status. Use this parameter to trigger [Order Notifications](https://mailchimp.com/developer/marketing/docs/e-commerce/#order-notifications). |
| `--fulfillment-status` | `string` | No | The fulfillment status for the order. Use this parameter to trigger [Order Notifications](https://mailchimp.com/developer/marketing/docs/e-commerce/#order-notifications). |
| `--id` | `string` | Yes | A unique identifier for the order. |
| `--landing-site` | `string` | No | The URL for the page where the buyer landed when entering the shop. |
| `--lines` | `object[]` | Yes | An array of the order's line items. |
| `--order-total` | `string` | Yes |  |
| `--order-url` | `string` | No | The URL for the order. |
| `--outreach` | `object` | No | The outreach associated with this order. For example, an email campaign or Facebook ad. |
| `--outreach.id` | `string` | No | A unique identifier for the outreach. Can be an email campaign ID. |
| `--processed-at-foreign` | `string` | No | The date and time the order was processed in ISO 8601 format. |
| `--promos` | `object[]` | No | The promo codes applied on the order |
| `--shipping-address` | `object` | No | The shipping address for the order. |
| `--shipping-address.address1` | `string` | No | The shipping address for the order. |
| `--shipping-address.address2` | `string` | No | An additional field for the shipping address. |
| `--shipping-address.city` | `string` | No | The city in the order's shipping address. |
| `--shipping-address.company` | `string` | No | The company associated with the shipping address. |
| `--shipping-address.country` | `string` | No | The country in the shipping address. |
| `--shipping-address.country-code` | `string` | No | The two-letter code for the country in the shipping address. |
| `--shipping-address.latitude` | `string` | No | The latitude for the shipping address location. |
| `--shipping-address.longitude` | `string` | No | The longitude for the shipping address location. |
| `--shipping-address.name` | `string` | No | The name associated with an order's shipping address. |
| `--shipping-address.phone` | `string` | No | The phone number for the order's shipping address. |
| `--shipping-address.postal-code` | `string` | No | The postal or zip code in the shipping address. |
| `--shipping-address.province` | `string` | No | The state or normalized province in the order's shipping address. |
| `--shipping-address.province-code` | `string` | No | The two-letter code for the province or state in the shipping address. |
| `--shipping-total` | `string` | No |  |
| `--tax-total` | `string` | No |  |
| `--tracking-carrier` | `string` | No | The tracking carrier associated with the order. |
| `--tracking-code` | `prec` | No | The Mailchimp tracking code for the order. Uses the 'mc_tc' parameter in E-Commerce tracking URLs. |
| `--tracking-number` | `string` | No | The tracking number associated with the order. |
| `--tracking-url` | `string` | No | The tracking URL associated with the order. |
| `--updated-at-foreign` | `string` | No | The date and time the order was updated in ISO 8601 format. |

#### `mcapi ecommerce create-store-order-line`

Add order line item

`POST /3.0/ecommerce/stores/{store_id}/orders/{order_id}/lines`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--order-id` | `string` | Yes | The id for the order in a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--discount` | `string` | No |  |
| `--id` | `string` | Yes | A unique identifier for the order line item. |
| `--price` | `string` | Yes |  |
| `--product` | `object` | No | Information about a specific product. |
| `--product.description` | `string` | No | The description of a product. |
| `--product.handle` | `string` | No | The handle of a product. |
| `--product.id` | `string` | No | A unique identifier for the product. |
| `--product.image-url` | `string` | No | The image URL for a product. |
| `--product.images` | `object[]` | No | An array of the product's images. |
| `--product.published-at-foreign` | `string` | No | The date and time the product was published. |
| `--product.title` | `string` | No | The title of a product. |
| `--product.type` | `string` | No | The type of product. |
| `--product.url` | `string` | No | The URL for a product. |
| `--product.variants` | `object[]` | No | An array of the product's variants. At least one variant is required for each product. A variant can use the same `id` and `title` as the parent product. |
| `--product.vendor` | `string` | No | The vendor for a product. |
| `--product-id` | `string` | Yes | A unique identifier for the product associated with the order line item. |
| `--product-variant-id` | `string` | Yes | A unique identifier for the product variant associated with the order line item. |
| `--quantity` | `integer` | Yes | The quantity of an order line item. |

#### `mcapi ecommerce create-store-product`

Add product

`POST /3.0/ecommerce/stores/{store_id}/products`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--description` | `string` | No | The description of a product. |
| `--handle` | `string` | No | The handle of a product. |
| `--id` | `string` | Yes | A unique identifier for the product. |
| `--image-url` | `string` | No | The image URL for a product. |
| `--images` | `object[]` | No | An array of the product's images. |
| `--published-at-foreign` | `string` | No | The date and time the product was published. |
| `--title` | `string` | Yes | The title of a product. |
| `--type` | `string` | No | The type of product. |
| `--url` | `string` | No | The URL for a product. |
| `--variants` | `object[]` | Yes | An array of the product's variants. At least one variant is required for each product. A variant can use the same `id` and `title` as the parent product. |
| `--vendor` | `string` | No | The vendor for a product. |

#### `mcapi ecommerce create-store-product-image`

Add product image

`POST /3.0/ecommerce/stores/{store_id}/products/{product_id}/images`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--id` | `string` | Yes | A unique identifier for the product image. |
| `--url` | `string` | Yes | The URL for a product image. |
| `--variant-ids` | `string[]` | No | The list of product variants using the image. |

#### `mcapi ecommerce create-store-product-variant`

Add product variant

`POST /3.0/ecommerce/stores/{store_id}/products/{product_id}/variants`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--backorders` | `string` | No | The backorders of a product variant. |
| `--id` | `string` | Yes | A unique identifier for the product variant. |
| `--image-url` | `string` | No | The image URL for a product variant. |
| `--inventory-quantity` | `integer` | No | The inventory quantity of a product variant. |
| `--price` | `string` | No |  |
| `--sku` | `string` | No | The stock keeping unit (SKU) of a product variant. |
| `--title` | `string` | Yes | The title of a product variant. |
| `--url` | `string` | No | The URL for a product variant. |
| `--visibility` | `string` | No | The visibility of a product variant. |

#### `mcapi ecommerce create-store-promo-rule`

Add promo rule

`POST /3.0/ecommerce/stores/{store_id}/promo-rules`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--amount` | `string` | Yes |  |
| `--created-at-foreign` | `string` | No | The date and time the promotion was created in ISO 8601 format. |
| `--description` | `string` | Yes | The description of a promotion restricted to UTF-8 characters with max length 255. |
| `--enabled` | `boolean` | No | Whether the promo rule is currently enabled. |
| `--ends-at` | `string` | No |  |
| `--id` | `string` | Yes | A unique identifier for the promo rule. If Ecommerce platform does not support promo rule, use promo code id as promo rule id. Restricted to UTF-8 characters with max length 50. |
| `--starts-at` | `string` | No |  |
| `--target` | `per_item | total | shipping` | Yes | The target that the discount applies to. |
| `--title` | `string` | No | The title that will show up in promotion campaign. Restricted to UTF-8 characters with max length of 100 bytes. |
| `--type` | `fixed | percentage` | Yes | Type of discount. For free shipping set type to fixed. |
| `--updated-at-foreign` | `string` | No | The date and time the promotion was updated in ISO 8601 format. |

#### `mcapi ecommerce create-store-promo-rule-promo-code`

Add promo code

`POST /3.0/ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--promo-rule-id` | `string` | Yes | The id for the promo rule of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--code` | `string` | Yes | The discount code. Restricted to UTF-8 characters with max length 50. |
| `--created-at-foreign` | `string` | No | The date and time the promotion was created in ISO 8601 format. |
| `--enabled` | `boolean` | No | Whether the promo code is currently enabled. |
| `--id` | `string` | Yes | A unique identifier for the promo code. Restricted to UTF-8 characters with max length 50. |
| `--redemption-url` | `string` | Yes | The url that should be used in the promotion campaign restricted to UTF-8 characters with max length 2000. |
| `--updated-at-foreign` | `string` | No | The date and time the promotion was updated in ISO 8601 format. |
| `--usage-count` | `integer` | No | Number of times promo code has been used. |

#### `mcapi ecommerce delete-store`

Delete a store. Deleting a store will also delete any associated subresources, including Customers, Orders, Products, and Carts.

`DELETE /3.0/ecommerce/stores/{store_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |

#### `mcapi ecommerce delete-store-cart`

Delete cart

`DELETE /3.0/ecommerce/stores/{store_id}/carts/{cart_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--cart-id` | `string` | Yes | The id for the cart. |

#### `mcapi ecommerce delete-store-cart-line`

Delete cart line item

`DELETE /3.0/ecommerce/stores/{store_id}/carts/{cart_id}/lines/{line_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--cart-id` | `string` | Yes | The id for the cart. |
| `--line-id` | `string` | Yes | The id for the line item of a cart. |

#### `mcapi ecommerce delete-store-customer`

Delete customer

`DELETE /3.0/ecommerce/stores/{store_id}/customers/{customer_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--customer-id` | `string` | Yes | The id for the customer of a store. |

#### `mcapi ecommerce delete-store-order`

Delete order

`DELETE /3.0/ecommerce/stores/{store_id}/orders/{order_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--order-id` | `string` | Yes | The id for the order in a store. |

#### `mcapi ecommerce delete-store-order-line`

Delete order line item

`DELETE /3.0/ecommerce/stores/{store_id}/orders/{order_id}/lines/{line_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--order-id` | `string` | Yes | The id for the order in a store. |
| `--line-id` | `string` | Yes | The id for the line item of an order. |

#### `mcapi ecommerce delete-store-product`

Delete product

`DELETE /3.0/ecommerce/stores/{store_id}/products/{product_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |

#### `mcapi ecommerce delete-store-product-image`

Delete product image

`DELETE /3.0/ecommerce/stores/{store_id}/products/{product_id}/images/{image_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--image-id` | `string` | Yes | The id for the product image. |

#### `mcapi ecommerce delete-store-product-variant`

Delete product variant

`DELETE /3.0/ecommerce/stores/{store_id}/products/{product_id}/variants/{variant_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--variant-id` | `string` | Yes | The id for the product variant. |

#### `mcapi ecommerce delete-store-promo-rule`

Delete promo rule

`DELETE /3.0/ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--promo-rule-id` | `string` | Yes | The id for the promo rule of a store. |

#### `mcapi ecommerce delete-store-promo-rule-promo-code`

Delete promo code

`DELETE /3.0/ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes/{promo_code_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--promo-rule-id` | `string` | Yes | The id for the promo rule of a store. |
| `--promo-code-id` | `string` | Yes | The id for the promo code of a store. |

#### `mcapi ecommerce get-store`

Get store info

`GET /3.0/ecommerce/stores/{store_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |

#### `mcapi ecommerce get-store-cart`

Get cart info

`GET /3.0/ecommerce/stores/{store_id}/carts/{cart_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--cart-id` | `string` | Yes | The id for the cart. |

#### `mcapi ecommerce get-store-cart-line`

Get cart line item

`GET /3.0/ecommerce/stores/{store_id}/carts/{cart_id}/lines/{line_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--cart-id` | `string` | Yes | The id for the cart. |
| `--line-id` | `string` | Yes | The id for the line item of a cart. |

#### `mcapi ecommerce get-store-customer`

Get customer info

`GET /3.0/ecommerce/stores/{store_id}/customers/{customer_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--customer-id` | `string` | Yes | The id for the customer of a store. |

#### `mcapi ecommerce get-store-order`

Get order info

`GET /3.0/ecommerce/stores/{store_id}/orders/{order_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--order-id` | `string` | Yes | The id for the order in a store. |

#### `mcapi ecommerce get-store-order-line`

Get order line item

`GET /3.0/ecommerce/stores/{store_id}/orders/{order_id}/lines/{line_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--order-id` | `string` | Yes | The id for the order in a store. |
| `--line-id` | `string` | Yes | The id for the line item of an order. |

#### `mcapi ecommerce get-store-product`

Get product info

`GET /3.0/ecommerce/stores/{store_id}/products/{product_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |

#### `mcapi ecommerce get-store-product-image`

Get product image info

`GET /3.0/ecommerce/stores/{store_id}/products/{product_id}/images/{image_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--image-id` | `string` | Yes | The id for the product image. |

#### `mcapi ecommerce get-store-product-variant`

Get product variant info

`GET /3.0/ecommerce/stores/{store_id}/products/{product_id}/variants/{variant_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--variant-id` | `string` | Yes | The id for the product variant. |

#### `mcapi ecommerce get-store-promo-rule`

Get promo rule

`GET /3.0/ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--promo-rule-id` | `string` | Yes | The id for the promo rule of a store. |

#### `mcapi ecommerce get-store-promo-rule-promo-code`

Get promo code

`GET /3.0/ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes/{promo_code_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--store-id` | `string` | Yes | The store id. |
| `--promo-rule-id` | `string` | Yes | The id for the promo rule of a store. |
| `--promo-code-id` | `string` | Yes | The id for the promo code of a store. |

#### `mcapi ecommerce list`

List e-commerce api resources

`GET /3.0/ecommerce`

#### `mcapi ecommerce list-orders`

List account orders

`GET /3.0/ecommerce/orders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--campaign-id` | `string` | No | Restrict results to orders with a specific `campaign_id` value. |
| `--outreach-id` | `string` | No | Restrict results to orders with a specific `outreach_id` value. |
| `--customer-id` | `string` | No | Restrict results to orders made by a specific customer. |
| `--has-outreach` | `boolean` | No | Restrict results to orders that have an outreach attached. For example, an email campaign or Facebook ad. |

#### `mcapi ecommerce list-store-cart-lines`

List cart line items

`GET /3.0/ecommerce/stores/{store_id}/carts/{cart_id}/lines`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |
| `--cart-id` | `string` | Yes | The id for the cart. |

#### `mcapi ecommerce list-store-carts`

List carts

`GET /3.0/ecommerce/stores/{store_id}/carts`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |

#### `mcapi ecommerce list-store-customers`

List customers

`GET /3.0/ecommerce/stores/{store_id}/customers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |
| `--email-address` | `string` | No | Restrict the response to customers with the email address. |

#### `mcapi ecommerce list-store-order-lines`

List order line items

`GET /3.0/ecommerce/stores/{store_id}/orders/{order_id}/lines`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |
| `--order-id` | `string` | Yes | The id for the order in a store. |

#### `mcapi ecommerce list-store-orders`

List orders

`GET /3.0/ecommerce/stores/{store_id}/orders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |
| `--customer-id` | `string` | No | Restrict results to orders made by a specific customer. |
| `--has-outreach` | `boolean` | No | Restrict results to orders that have an outreach attached. For example, an email campaign or Facebook ad. |
| `--campaign-id` | `string` | No | Restrict results to orders with a specific `campaign_id` value. |
| `--outreach-id` | `string` | No | Restrict results to orders with a specific `outreach_id` value. |

#### `mcapi ecommerce list-store-product-images`

List product images

`GET /3.0/ecommerce/stores/{store_id}/products/{product_id}/images`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |

#### `mcapi ecommerce list-store-product-variants`

List product variants

`GET /3.0/ecommerce/stores/{store_id}/products/{product_id}/variants`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |

#### `mcapi ecommerce list-store-products`

List product

`GET /3.0/ecommerce/stores/{store_id}/products`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |

#### `mcapi ecommerce list-store-promo-rule-promo-codes`

List promo codes

`GET /3.0/ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--promo-rule-id` | `string` | Yes | The id for the promo rule of a store. |
| `--store-id` | `string` | Yes | The store id. |

#### `mcapi ecommerce list-store-promo-rules`

List promo rules

`GET /3.0/ecommerce/stores/{store_id}/promo-rules`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--store-id` | `string` | Yes | The store id. |

#### `mcapi ecommerce list-stores`

List stores

`GET /3.0/ecommerce/stores`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi ecommerce update-store`

Update store

`PATCH /3.0/ecommerce/stores/{store_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--address` | `object` | No | The store address. |
| `--address.address1` | `string` | No | The store's mailing address. |
| `--address.address2` | `string` | No | An additional field for the store's mailing address. |
| `--address.city` | `string` | No | The city the store is located in. |
| `--address.country` | `string` | No | The store's country. |
| `--address.country-code` | `string` | No | The two-letter code for to the store's country. |
| `--address.latitude` | `string` | No | The latitude of the store location. |
| `--address.longitude` | `string` | No | The longitude of the store location. |
| `--address.postal-code` | `string` | No | The store's postal or zip code. |
| `--address.province` | `string` | No | The store's state name or normalized province. |
| `--address.province-code` | `string` | No | The two-letter code for the store's province or state. |
| `--currency-code` | `string` | No | The three-letter ISO 4217 code for the currency that the store accepts. |
| `--domain` | `string` | No | The store domain. |
| `--email-address` | `string` | No | The email address for the store. |
| `--is-syncing` | `boolean` | No | Whether to disable automations because the store is currently [syncing](https://mailchimp.com/developer/marketing/docs/e-commerce/#pausing-store-automations). |
| `--money-format` | `string` | No | The currency format for the store. For example: `$`, `£`, etc. |
| `--name` | `string` | No | The name of the store. |
| `--phone` | `string` | No | The store phone number. |
| `--platform` | `string` | No | The e-commerce platform of the store. |
| `--primary-locale` | `string` | No | The primary locale for the store. For example: `en`, `de`, etc. |
| `--timezone` | `string` | No | The timezone for the store. |

#### `mcapi ecommerce update-store-cart`

Update cart

`PATCH /3.0/ecommerce/stores/{store_id}/carts/{cart_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--cart-id` | `string` | Yes | The id for the cart. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--campaign-id` | `string` | No | A string that uniquely identifies the campaign associated with a cart. |
| `--checkout-url` | `string` | No | The URL for the cart. This parameter is required for [Abandoned Cart](https://mailchimp.com/help/create-a-classic-abandoned-cart-email/) automations. |
| `--currency-code` | `string` | No | The three-letter ISO 4217 code for the currency that the cart uses. |
| `--customer` | `object` | No | Information about a specific customer. Orders for existing customers should include only the `id` parameter in the `customer` object body. |
| `--customer.address` | `object` | No | The customer's address. |
| `--customer.address.address1` | `string` | No | The mailing address of the customer. |
| `--customer.address.address2` | `string` | No | An additional field for the customer's mailing address. |
| `--customer.address.city` | `string` | No | The city the customer is located in. |
| `--customer.address.country` | `string` | No | The customer's country. |
| `--customer.address.country-code` | `string` | No | The two-letter code for the customer's country. |
| `--customer.address.postal-code` | `string` | No | The customer's postal or zip code. |
| `--customer.address.province` | `string` | No | The customer's state name or normalized province. |
| `--customer.address.province-code` | `string` | No | The two-letter code for the customer's province or state. |
| `--customer.company` | `string` | No | The customer's company. |
| `--customer.first-name` | `string` | No | The customer's first name. |
| `--customer.id` | `string` | No | A unique identifier for the customer. Limited to 50 characters. |
| `--customer.last-name` | `string` | No | The customer's last name. |
| `--customer.opt-in-status` | `boolean` | No | The customer's opt-in status. This value will never overwrite the opt-in status of a pre-existing Mailchimp list member, but will apply to list members that are added through the e-commerce API endpoints. Customers who don't opt in to your Mailchimp list [will be added as `Transactional` members](https://mailchimp.com/developer/marketing/docs/e-commerce/#customers). |
| `--customer.total-spent` | `string` | No |  |
| `--id` | `string` | No | A unique identifier for the cart. |
| `--lines` | `object[]` | No | An array of the cart's line items. |
| `--order-total` | `string` | No |  |
| `--tax-total` | `string` | No |  |

#### `mcapi ecommerce update-store-cart-line`

Update cart line item

`PATCH /3.0/ecommerce/stores/{store_id}/carts/{cart_id}/lines/{line_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--cart-id` | `string` | Yes | The id for the cart. |
| `--line-id` | `string` | Yes | The id for the line item of a cart. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--price` | `string` | No |  |
| `--product-id` | `string` | No | A unique identifier for the product associated with the cart line item. |
| `--product-variant-id` | `string` | No | A unique identifier for the product variant associated with the cart line item. |
| `--quantity` | `integer` | No | The quantity of a cart line item. |

#### `mcapi ecommerce update-store-customer`

Update customer

`PATCH /3.0/ecommerce/stores/{store_id}/customers/{customer_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--customer-id` | `string` | Yes | The id for the customer of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--address` | `object` | No | The customer's address. |
| `--address.address1` | `string` | No | The mailing address of the customer. |
| `--address.address2` | `string` | No | An additional field for the customer's mailing address. |
| `--address.city` | `string` | No | The city the customer is located in. |
| `--address.country` | `string` | No | The customer's country. |
| `--address.country-code` | `string` | No | The two-letter code for the customer's country. |
| `--address.postal-code` | `string` | No | The customer's postal or zip code. |
| `--address.province` | `string` | No | The customer's state name or normalized province. |
| `--address.province-code` | `string` | No | The two-letter code for the customer's province or state. |
| `--company` | `string` | No | The customer's company. |
| `--first-name` | `string` | No | The customer's first name. |
| `--id` | `string` | No | A unique identifier for the customer. Limited to 50 characters. |
| `--last-name` | `string` | No | The customer's last name. |
| `--opt-in-status` | `boolean` | No | The customer's opt-in status. This value will never overwrite the opt-in status of a pre-existing Mailchimp list member, but will apply to list members that are added through the e-commerce API endpoints. Customers who don't opt in to your Mailchimp list [will be added as `Transactional` members](https://mailchimp.com/developer/marketing/docs/e-commerce/#customers). |
| `--total-spent` | `string` | No |  |

#### `mcapi ecommerce update-store-order`

Update order

`PATCH /3.0/ecommerce/stores/{store_id}/orders/{order_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--order-id` | `string` | Yes | The id for the order in a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--billing-address` | `object` | No | The billing address for the order. |
| `--billing-address.address1` | `string` | No | The billing address for the order. |
| `--billing-address.address2` | `string` | No | An additional field for the billing address. |
| `--billing-address.city` | `string` | No | The city in the billing address. |
| `--billing-address.company` | `string` | No | The company associated with the billing address. |
| `--billing-address.country` | `string` | No | The country in the billing address. |
| `--billing-address.country-code` | `string` | No | The two-letter code for the country in the billing address. |
| `--billing-address.latitude` | `string` | No | The latitude for the billing address location. |
| `--billing-address.longitude` | `string` | No | The longitude for the billing address location. |
| `--billing-address.name` | `string` | No | The name associated with an order's billing address. |
| `--billing-address.phone` | `string` | No | The phone number for the billing address. |
| `--billing-address.postal-code` | `string` | No | The postal or zip code in the billing address. |
| `--billing-address.province` | `string` | No | The state or normalized province in the billing address. |
| `--billing-address.province-code` | `string` | No | The two-letter code for the province or state in the billing address. |
| `--campaign-id` | `string` | No | A string that uniquely identifies the campaign associated with an order. |
| `--cancelled-at-foreign` | `string` | No | The date and time the order was cancelled in ISO 8601 format. Note: passing a value for this parameter will cancel the order being edited. |
| `--cart-id` | `string` | No | A cart id that the order was placed for. |
| `--currency-code` | `string` | No | The three-letter ISO 4217 code for the currency that the store accepts. |
| `--customer` | `object` | No | Information about a specific customer. Orders for existing customers should include only the `id` parameter in the `customer` object body. |
| `--customer.address` | `object` | No | The customer's address. |
| `--customer.address.address1` | `string` | No | The mailing address of the customer. |
| `--customer.address.address2` | `string` | No | An additional field for the customer's mailing address. |
| `--customer.address.city` | `string` | No | The city the customer is located in. |
| `--customer.address.country` | `string` | No | The customer's country. |
| `--customer.address.country-code` | `string` | No | The two-letter code for the customer's country. |
| `--customer.address.postal-code` | `string` | No | The customer's postal or zip code. |
| `--customer.address.province` | `string` | No | The customer's state name or normalized province. |
| `--customer.address.province-code` | `string` | No | The two-letter code for the customer's province or state. |
| `--customer.company` | `string` | No | The customer's company. |
| `--customer.first-name` | `string` | No | The customer's first name. |
| `--customer.id` | `string` | No | A unique identifier for the customer. Limited to 50 characters. |
| `--customer.last-name` | `string` | No | The customer's last name. |
| `--customer.opt-in-status` | `boolean` | No | The customer's opt-in status. This value will never overwrite the opt-in status of a pre-existing Mailchimp list member, but will apply to list members that are added through the e-commerce API endpoints. Customers who don't opt in to your Mailchimp list [will be added as `Transactional` members](https://mailchimp.com/developer/marketing/docs/e-commerce/#customers). |
| `--customer.total-spent` | `string` | No |  |
| `--discount-total` | `string` | No |  |
| `--financial-status` | `string` | No | The order status. Use this parameter to trigger [Order Notifications](https://mailchimp.com/developer/marketing/docs/e-commerce/#order-notifications). |
| `--fulfillment-status` | `string` | No | The fulfillment status for the order. Use this parameter to trigger [Order Notifications](https://mailchimp.com/developer/marketing/docs/e-commerce/#order-notifications). |
| `--id` | `string` | No | A unique identifier for the order. |
| `--landing-site` | `string` | No | The URL for the page where the buyer landed when entering the shop. |
| `--lines` | `object[]` | No | An array of the order's line items. |
| `--order-total` | `string` | No |  |
| `--order-url` | `string` | No | The URL for the order. |
| `--outreach` | `object` | No | The outreach associated with this order. For example, an email campaign or Facebook ad. |
| `--outreach.id` | `string` | No | A unique identifier for the outreach. Can be an email campaign ID. |
| `--processed-at-foreign` | `string` | No | The date and time the order was processed in ISO 8601 format. |
| `--promos` | `object[]` | No | The promo codes applied on the order. Note: Patch will completely replace the value of promos with the new one provided. |
| `--shipping-address` | `object` | No | The shipping address for the order. |
| `--shipping-address.address1` | `string` | No | The shipping address for the order. |
| `--shipping-address.address2` | `string` | No | An additional field for the shipping address. |
| `--shipping-address.city` | `string` | No | The city in the order's shipping address. |
| `--shipping-address.company` | `string` | No | The company associated with an order's shipping address. |
| `--shipping-address.country` | `string` | No | The country in the order's shipping address. |
| `--shipping-address.country-code` | `string` | No | The two-letter code for the country in the shipping address. |
| `--shipping-address.latitude` | `string` | No | The latitude for the shipping address location. |
| `--shipping-address.longitude` | `string` | No | The longitude for the shipping address location. |
| `--shipping-address.name` | `string` | No | The name associated with an order's shipping address. |
| `--shipping-address.phone` | `string` | No | The phone number for the order's shipping address |
| `--shipping-address.postal-code` | `string` | No | The postal or zip code in the order's shipping address. |
| `--shipping-address.province` | `string` | No | The state or normalized province in the order's shipping address. |
| `--shipping-address.province-code` | `string` | No | The two-letter code for the province or state the order's shipping address is located in. |
| `--shipping-total` | `string` | No |  |
| `--tax-total` | `string` | No |  |
| `--tracking-carrier` | `string` | No | The tracking carrier associated with the order. |
| `--tracking-code` | `prec` | No | The Mailchimp tracking code for the order. Uses the 'mc_tc' parameter in E-Commerce tracking URLs. |
| `--tracking-number` | `string` | No | The tracking number associated with the order. |
| `--tracking-url` | `string` | No | The tracking URL associated with the order. |
| `--updated-at-foreign` | `string` | No | The date and time the order was updated in ISO 8601 format. |

#### `mcapi ecommerce update-store-order-line`

Update order line item

`PATCH /3.0/ecommerce/stores/{store_id}/orders/{order_id}/lines/{line_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--order-id` | `string` | Yes | The id for the order in a store. |
| `--line-id` | `string` | Yes | The id for the line item of an order. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--discount` | `string` | No |  |
| `--id` | `string` | No | A unique identifier for the order line item. |
| `--price` | `string` | No |  |
| `--product-id` | `string` | No | A unique identifier for the product associated with the order line item. |
| `--product-variant-id` | `string` | No | A unique identifier for the product variant associated with the order line item. |
| `--quantity` | `integer` | No | The quantity of an order line item. |

#### `mcapi ecommerce update-store-product`

Update product

`PATCH /3.0/ecommerce/stores/{store_id}/products/{product_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--description` | `string` | No | The description of a product. |
| `--handle` | `string` | No | The handle of a product. |
| `--id` | `string` | No | A unique identifier for the product. |
| `--image-url` | `string` | No | The image URL for a product. |
| `--images` | `object[]` | No | An array of the product's images. |
| `--published-at-foreign` | `string` | No | The date and time the product was published in ISO 8601 format. |
| `--title` | `string` | No | The title of a product. |
| `--type` | `string` | No | The type of product. |
| `--url` | `string` | No | The URL for a product. |
| `--variants` | `object[]` | No | An array of the product's variants. At least one variant is required for each product. A variant can use the same `id` and `title` as the parent product. |
| `--vendor` | `string` | No | The vendor for a product. |

#### `mcapi ecommerce update-store-product-image`

Update product image

`PATCH /3.0/ecommerce/stores/{store_id}/products/{product_id}/images/{image_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--image-id` | `string` | Yes | The id for the product image. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--id` | `string` | No | A unique identifier for the product image. |
| `--url` | `string` | No | The URL for a product image. |
| `--variant-ids` | `string[]` | No | The list of product variants using the image. |

#### `mcapi ecommerce update-store-product-variant`

Update product variant

`PATCH /3.0/ecommerce/stores/{store_id}/products/{product_id}/variants/{variant_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--variant-id` | `string` | Yes | The id for the product variant. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--backorders` | `string` | No | The backorders of a product variant. |
| `--image-url` | `string` | No | The image URL for a product variant. |
| `--inventory-quantity` | `integer` | No | The inventory quantity of a product variant. |
| `--price` | `string` | No |  |
| `--sku` | `string` | No | The stock keeping unit (SKU) of a product variant. |
| `--title` | `string` | No | The title of a product variant. |
| `--url` | `string` | No | The URL for a product variant. |
| `--visibility` | `string` | No | The visibility of a product variant. |

#### `mcapi ecommerce update-store-promo-rule`

Update promo rule

`PATCH /3.0/ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--promo-rule-id` | `string` | Yes | The id for the promo rule of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--amount` | `string` | No |  |
| `--created-at-foreign` | `string` | No | The date and time the promotion was created in ISO 8601 format. |
| `--description` | `string` | No | The description of a promotion restricted to UTF-8 characters with max length 255. |
| `--enabled` | `boolean` | No | Whether the promo rule is currently enabled. |
| `--ends-at` | `string` | No |  |
| `--id` | `string` | No | A unique identifier for the promo rule. If Ecommerce platform does not support promo rule, use promo code id as promo rule id. Restricted to UTF-8 characters with max length 50. |
| `--starts-at` | `string` | No |  |
| `--target` | `per_item | total | shipping` | No | The target that the discount applies to. |
| `--title` | `string` | No | The title that will show up in promotion campaign. Restricted to UTF-8 characters with max length of 100 bytes. |
| `--type` | `fixed | percentage` | No | Type of discount. For free shipping set type to fixed. |
| `--updated-at-foreign` | `string` | No | The date and time the promotion was updated in ISO 8601 format. |

#### `mcapi ecommerce update-store-promo-rule-promo-code`

Update promo code

`PATCH /3.0/ecommerce/stores/{store_id}/promo-rules/{promo_rule_id}/promo-codes/{promo_code_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--promo-rule-id` | `string` | Yes | The id for the promo rule of a store. |
| `--promo-code-id` | `string` | Yes | The id for the promo code of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--code` | `string` | No | The discount code. Restricted to UTF-8 characters with max length 50. |
| `--created-at-foreign` | `string` | No | The date and time the promotion was created in ISO 8601 format. |
| `--enabled` | `boolean` | No | Whether the promo code is currently enabled. |
| `--id` | `string` | No | A unique identifier for the promo code. Restricted to UTF-8 characters with max length 50. |
| `--redemption-url` | `string` | No | The url that should be used in the promotion campaign restricted to UTF-8 characters with max length 2000. |
| `--updated-at-foreign` | `string` | No | The date and time the promotion was updated in ISO 8601 format. |
| `--usage-count` | `integer` | No | Number of times promo code has been used. |

#### `mcapi ecommerce upsert-store-customer`

Add or update customer

`PUT /3.0/ecommerce/stores/{store_id}/customers/{customer_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--customer-id` | `string` | Yes | The id for the customer of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--address` | `object` | No | The customer's address. |
| `--address.address1` | `string` | No | The mailing address of the customer. |
| `--address.address2` | `string` | No | An additional field for the customer's mailing address. |
| `--address.city` | `string` | No | The city the customer is located in. |
| `--address.country` | `string` | No | The customer's country. |
| `--address.country-code` | `string` | No | The two-letter code for the customer's country. |
| `--address.postal-code` | `string` | No | The customer's postal or zip code. |
| `--address.province` | `string` | No | The customer's state name or normalized province. |
| `--address.province-code` | `string` | No | The two-letter code for the customer's province or state. |
| `--company` | `string` | No | The customer's company. |
| `--email-address` | `string` | No | The customer's email address. |
| `--first-name` | `string` | No | The customer's first name. |
| `--id` | `string` | No | A unique identifier for the customer. Limited to 50 characters. |
| `--last-name` | `string` | No | The customer's last name. |
| `--opt-in-status` | `boolean` | No | The customer's opt-in status. This value will never overwrite the opt-in status of a pre-existing Mailchimp list member, but will apply to list members that are added through the e-commerce API endpoints. Customers who don't opt in to your Mailchimp list [will be added as `Transactional` members](https://mailchimp.com/developer/marketing/docs/e-commerce/#customers). |
| `--sms-phone-number` | `string` | No | A US phone number for SMS contact. |
| `--total-spent` | `string` | No |  |

#### `mcapi ecommerce upsert-store-product`

Create or update product

`PUT /3.0/ecommerce/stores/{store_id}/products/{product_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--description` | `string` | No | The description of a product. |
| `--handle` | `string` | No | The handle of a product. |
| `--id` | `string` | Yes | A unique identifier for the product. |
| `--image-url` | `string` | No | The image URL for a product. |
| `--images` | `object[]` | No | An array of the product's images. |
| `--published-at-foreign` | `string` | No | The date and time the product was published. |
| `--title` | `string` | No | The title of a product. |
| `--type` | `string` | No | The type of product. |
| `--url` | `string` | No | The URL for a product. |
| `--variants` | `object[]` | No | An array of the product's variants. At least one variant is required for each product. A variant can use the same `id` and `title` as the parent product. |
| `--vendor` | `string` | No | The vendor for a product. |

#### `mcapi ecommerce upsert-store-product-variant`

Add or update product variant

`PUT /3.0/ecommerce/stores/{store_id}/products/{product_id}/variants/{variant_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--store-id` | `string` | Yes | The store id. |
| `--product-id` | `string` | Yes | The id for the product of a store. |
| `--variant-id` | `string` | Yes | The id for the product variant. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--backorders` | `string` | No | The backorders of a product variant. |
| `--id` | `string` | No | A unique identifier for the product variant. |
| `--image-url` | `string` | No | The image URL for a product variant. |
| `--inventory-quantity` | `integer` | No | The inventory quantity of a product variant. |
| `--price` | `string` | No |  |
| `--sku` | `string` | No | The stock keeping unit (SKU) of a product variant. |
| `--title` | `string` | No | The title of a product variant. |
| `--url` | `string` | No | The URL for a product variant. |
| `--visibility` | `string` | No | The visibility of a product variant. |

---

### `mcapi facebook-ads`

#### `mcapi facebook-ads get`

Get facebook ad info

`GET /3.0/facebook-ads/{outreach_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--outreach-id` | `string` | Yes | The outreach id. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi facebook-ads list`

List facebook ads

`GET /3.0/facebook-ads`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--sort-field` | `created_at | updated_at | end_time` | No | Returns files sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |

---

### `mcapi file-manager`

#### `mcapi file-manager create-file`

Add file

`POST /3.0/file-manager/files`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--file-data` | `string` | Yes | The base64-encoded contents of the file. |
| `--folder-id` | `integer` | No | The id of the folder. |
| `--name` | `string` | Yes | The name of the file. |

#### `mcapi file-manager create-folder`

Add folder

`POST /3.0/file-manager/folders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | Yes | The name of the folder. |

#### `mcapi file-manager delete-file`

Delete file

`DELETE /3.0/file-manager/files/{file_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--file-id` | `string` | Yes | The unique id for the File Manager file. |

#### `mcapi file-manager delete-folder`

Delete folder

`DELETE /3.0/file-manager/folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--folder-id` | `string` | Yes | The unique id for the File Manager folder. |

#### `mcapi file-manager get-file`

Get information about a specific file in the File Manager.

`GET /3.0/file-manager/files/{file_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--file-id` | `string` | Yes | The unique id for the File Manager file. |

#### `mcapi file-manager get-folder`

Get information about a specific folder in the File Manager.

`GET /3.0/file-manager/folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--folder-id` | `string` | Yes | The unique id for the File Manager folder. |

#### `mcapi file-manager list`

List file manager resources

`GET /3.0/file-manager`

#### `mcapi file-manager list-files`

Get a list of available images and files stored in the File Manager for the account.

`GET /3.0/file-manager/files`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--type` | `string` | No | The file type for the File Manager file. |
| `--created-by` | `string` | No | The Mailchimp account user who created the File Manager file. |
| `--before-created-at` | `string` | No | Restrict the response to files created before the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-created-at` | `string` | No | Restrict the response to files created after the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--sort-field` | `added_date | name | size` | No | Returns files sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |

#### `mcapi file-manager list-folder-files`

Get a list of available images and files stored in this folder.

`GET /3.0/file-manager/folders/{folder_id}/files`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--folder-id` | `string` | Yes | The unique id for the File Manager folder. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--type` | `string` | No | The file type for the File Manager file. |
| `--created-by` | `string` | No | The Mailchimp account user who created the File Manager file. |
| `--before-created-at` | `string` | No | Restrict the response to files created before the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-created-at` | `string` | No | Restrict the response to files created after the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--sort-field` | `added_date | name | size` | No | Returns files sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |

#### `mcapi file-manager list-folders`

List folders

`GET /3.0/file-manager/folders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--created-by` | `string` | No | The Mailchimp account user who created the File Manager file. |
| `--before-created-at` | `string` | No | Restrict the response to files created before the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-created-at` | `string` | No | Restrict the response to files created after the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |

#### `mcapi file-manager update-file`

Update file

`PATCH /3.0/file-manager/files/{file_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--file-id` | `string` | Yes | The unique id for the File Manager file. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--folder-id` | `integer` | No | The id of the folder. Setting `folder_id` to `0` will remove a file from its current folder. |
| `--name` | `string` | No | The name of the file. |

#### `mcapi file-manager update-folder`

Update folder

`PATCH /3.0/file-manager/folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--folder-id` | `string` | Yes | The unique id for the File Manager folder. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | Yes | The name of the folder. |

---

### `mcapi landing-pages`

#### `mcapi landing-pages create`

Create an unpublished and contentless Mailchimp landing page.

`POST /3.0/landing-pages`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--use-default-list` | `boolean` | No | Will create the Landing Page using the account's Default List instead of requiring a list_id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--description` | `string` | No | The description of this landing page. |
| `--list-id` | `string` | No | The list's ID associated with this landing page. |
| `--name` | `string` | No | The name of this landing page. |
| `--store-id` | `string` | No | The ID of the store associated with this landing page. |
| `--template-id` | `integer` | No | The template_id of this landing page. |
| `--title` | `string` | No | The title of this landing page seen in the browser's title bar. |
| `--tracking` | `object` | No | The tracking settings applied to this landing page. |
| `--tracking.enable-restricted-data-processing` | `boolean` | No | Google offers restricted data processing in connection with the California Consumer Privacy Act (CCPA) to restrict how Google uses certain identifiers and other data processed in the provision of its services. You can learn more about Google's restricted data processing within Google Ads [here](https://privacy.google.com/businesses/rdp/). |
| `--tracking.track-with-mailchimp` | `boolean` | No | Use cookies to track unique visitors and calculate overall conversion rate. Learn more [here](https://mailchimp.com/help/use-track-mailchimp/). |
| `--type` | `signup | product` | No | The type of template the landing page has. |

#### `mcapi landing-pages create-action-publish`

Publish a landing page that is in draft, unpublished, or has been previously published and edited.

`POST /3.0/landing-pages/{page_id}/actions/publish`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--page-id` | `string` | Yes | The unique id for the page. |

#### `mcapi landing-pages create-action-unpublish`

Unpublish a landing page that is in draft or has been published.

`POST /3.0/landing-pages/{page_id}/actions/unpublish`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--page-id` | `string` | Yes | The unique id for the page. |

#### `mcapi landing-pages delete`

Delete landing page

`DELETE /3.0/landing-pages/{page_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--page-id` | `string` | Yes | The unique id for the page. |

#### `mcapi landing-pages get`

Get landing page info

`GET /3.0/landing-pages/{page_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--page-id` | `string` | Yes | The unique id for the page. |

#### `mcapi landing-pages list`

List landing pages

`GET /3.0/landing-pages`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |
| `--sort-field` | `created_at | updated_at` | No | Returns files sorted by the specified field. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |

#### `mcapi landing-pages list-content`

Get landing page content

`GET /3.0/landing-pages/{page_id}/content`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--page-id` | `string` | Yes | The unique id for the page. |

#### `mcapi landing-pages update`

Update landing page

`PATCH /3.0/landing-pages/{page_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--page-id` | `string` | Yes | The unique id for the page. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--description` | `string` | No | The description of this landing page. |
| `--list-id` | `string` | No | The list's ID associated with this landing page. |
| `--name` | `string` | No | The name of this landing page. |
| `--store-id` | `string` | No | The ID of the store associated with this landing page. |
| `--title` | `string` | No | The title of this landing page seen in the browser's title bar. |
| `--tracking` | `object` | No | The tracking settings applied to this landing page. |
| `--tracking.enable-restricted-data-processing` | `boolean` | No | Google offers restricted data processing in connection with the California Consumer Privacy Act (CCPA) to restrict how Google uses certain identifiers and other data processed in the provision of its services. You can learn more about Google's restricted data processing within Google Ads [here](https://privacy.google.com/businesses/rdp/). |
| `--tracking.track-with-mailchimp` | `boolean` | No | Use cookies to track unique visitors and calculate overall conversion rate. Learn more [here](https://mailchimp.com/help/use-track-mailchimp/). |

---

### `mcapi lists`

#### `mcapi lists batch-add-or-remove-members`

Batch add or remove members

`POST /3.0/lists/{list_id}/segments/{segment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--members-to-add` | `string[]` | No | An array of emails to be used for a static segment. Any emails provided that are not present on the list will be ignored. A maximum of 500 members can be sent. |
| `--members-to-remove` | `string[]` | No | An array of emails to be used for a static segment. Any emails provided that are not present on the list will be ignored. A maximum of 500 members can be sent. |

#### `mcapi lists batch-subscribe-or-unsubscribe`

Batch subscribe or unsubscribe

`POST /3.0/lists/{list_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--skip-merge-validation` | `boolean` | No | If skip_merge_validation is true, member data will be accepted without merge field values, even if the merge field is usually required. This defaults to false. |
| `--skip-duplicate-check` | `boolean` | No | If skip_duplicate_check is true, we will ignore duplicates sent in the request when using the batch sub/unsub on the lists endpoint. The status of the first appearance in the request will be saved. This defaults to false. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--members` | `object[]` | Yes | An array of objects, each representing an email address and the subscription status for a specific list. Up to 500 members may be added or updated with each API call. |
| `--sync-tags` | `boolean` | No | Whether this batch operation will replace all existing tags with tags in request. |
| `--update-existing` | `boolean` | No | Whether this batch operation will change existing members' subscription status. |

#### `mcapi lists create`

Add list

`POST /3.0/lists`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--campaign-defaults` | `object` | No | [Default values for campaigns](https://mailchimp.com/help/edit-your-emails-subject-preview-text-from-name-or-from-email-address/) created for this list. |
| `--campaign-defaults.from-email` | `string` | Yes | The default from email for campaigns sent to this list. |
| `--campaign-defaults.from-name` | `string` | Yes | The default from name for campaigns sent to this list. |
| `--campaign-defaults.language` | `string` | Yes | The default language for this lists's forms. |
| `--campaign-defaults.subject` | `string` | Yes | The default subject line for campaigns sent to this list. |
| `--contact` | `object` | No | [Contact information displayed in campaign footers](https://mailchimp.com/help/about-campaign-footers/) to comply with international spam laws. |
| `--contact.address1` | `string` | Yes | The street address for the list contact. |
| `--contact.address2` | `string` | No | The street address for the list contact. |
| `--contact.city` | `string` | Yes | The city for the list contact. |
| `--contact.company` | `string` | Yes | The company name for the list. |
| `--contact.country` | `string` | Yes | A two-character ISO3166 country code. Defaults to US if invalid. |
| `--contact.phone` | `string` | No | The phone number for the list contact. |
| `--contact.state` | `string` | No | The state for the list contact. |
| `--contact.zip` | `string` | No | The postal or zip code for the list contact. |
| `--double-optin` | `boolean` | No | Whether or not to require the subscriber to confirm subscription via email. |
| `--email-type-option` | `boolean` | Yes | Whether the list supports [multiple formats for emails](https://mailchimp.com/help/audience-settings-and-defaults/). When set to `true`, subscribers can choose whether they want to receive HTML or plain-text emails. When set to `false`, subscribers will receive HTML emails, with a plain-text alternative backup. |
| `--marketing-permissions` | `boolean` | No | Whether or not the list has marketing permissions (eg. GDPR) enabled. |
| `--name` | `string` | Yes | The name of the list. |
| `--notify-on-subscribe` | `string` | No | The email address to send [subscribe notifications](https://mailchimp.com/help/change-subscribe-and-unsubscribe-notifications/) to. |
| `--notify-on-unsubscribe` | `string` | No | The email address to send [unsubscribe notifications](https://mailchimp.com/help/change-subscribe-and-unsubscribe-notifications/) to. |
| `--permission-reminder` | `string` | Yes | The [permission reminder](https://mailchimp.com/help/edit-the-permission-reminder/) for the list. |
| `--use-archive-bar` | `boolean` | No | Whether campaigns for this list use the [Archive Bar](https://mailchimp.com/help/about-email-campaign-archives-and-pages/) in archives by default. |

#### `mcapi lists create-interest-category`

Add interest category

`POST /3.0/lists/{list_id}/interest-categories`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--display-order` | `integer` | No | The order that the categories are displayed in the list. Lower numbers display first. |
| `--title` | `string` | Yes | The text description of this category. This field appears on signup forms and is often phrased as a question. |
| `--type` | `checkboxes | dropdown | radio | hidden` | Yes | Determines how this category’s interests appear on signup forms. |

#### `mcapi lists create-interest-category-interest`

Add interest in category

`POST /3.0/lists/{list_id}/interest-categories/{interest_category_id}/interests`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--interest-category-id` | `string` | Yes | The unique ID for the interest category. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--display-order` | `integer` | No | The display order for interests. |
| `--name` | `string` | Yes | The name of the interest. This can be shown publicly on a subscription form. |

#### `mcapi lists create-list-survey-action-replicate`

Replicate survey

`POST /3.0/lists/{list_id}/surveys/{survey_id}/actions/replicate`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--survey-id` | `string` | Yes | The ID of the survey. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--title` | `string` | No | The title for the replicated survey. |

#### `mcapi lists create-member`

Add member to list

`POST /3.0/lists/{list_id}/members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--skip-merge-validation` | `boolean` | No | If skip_merge_validation is true, member data will be accepted without merge field values, even if the merge field is usually required. This defaults to false. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-address` | `string` | Yes | Email address for a subscriber. |
| `--email-type` | `string` | No | Type of email this member asked to get ('html' or 'text'). |
| `--interests` | `object` | No | The key of this object's properties is the ID of the interest in question. |
| `--ip-opt` | `string` | No | The IP address the subscriber used to confirm their opt-in status. |
| `--ip-signup` | `string` | No | IP address the subscriber signed up from. |
| `--language` | `string` | No | If set/detected, the [subscriber's language](https://mailchimp.com/help/view-and-edit-contact-languages/). |
| `--location` | `object` | No | Subscriber location information. |
| `--location.latitude` | `string` | No |  |
| `--location.longitude` | `string` | No |  |
| `--marketing-permissions` | `object[]` | No | The marketing permissions for the subscriber. |
| `--merge-fields` | `object` | No | A dictionary of merge fields where the keys are the merge tags. See the [Merge Fields documentation](https://mailchimp.com/developer/marketing/docs/merge-fields/#structure) for more about the structure. |
| `--status` | `subscribed | unsubscribed | cleaned | pending | transactional` | Yes | Subscriber's current status. |
| `--tags` | `string[]` | No | The tags that are associated with a member. |
| `--timestamp-opt` | `string` | No |  |
| `--timestamp-signup` | `string` | No |  |
| `--vip` | `boolean` | No | [VIP status](https://mailchimp.com/help/designate-and-send-to-vip-contacts/) for subscriber. |

#### `mcapi lists create-member-action-delete-permanent`

Delete all personally identifiable information related to a list member, and remove them from a list. This will make it impossible to re-import the list member.

`POST /3.0/lists/{list_id}/members/{subscriber_hash}/actions/delete-permanent`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |

#### `mcapi lists create-member-event`

Add event

`POST /3.0/lists/{list_id}/members/{subscriber_hash}/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--is-syncing` | `boolean` | No | Events created with the is_syncing value set to `true` will not trigger automations. |
| `--name` | `string` | Yes | The name for this type of event ('purchased', 'visited', etc). Must be 2-30 characters in length |
| `--occurred-at` | `string (date-time)` | No | The date and time the event occurred in ISO 8601 format. |
| `--properties` | `object` | No | An optional list of properties |

#### `mcapi lists create-member-note`

Add member note

`POST /3.0/lists/{list_id}/members/{subscriber_hash}/notes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--note` | `string` | Yes | The content of the note. Note length is limited to 1,000 characters. |

#### `mcapi lists create-member-tag`

Add or remove tags from a list member. If a tag that does not exist is passed in and set as 'active', a new tag will be created.

`POST /3.0/lists/{list_id}/members/{subscriber_hash}/tags`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--is-syncing` | `boolean` | No | When is_syncing is true, automations based on the tags in the request will not fire |
| `--tags` | `object[]` | Yes | A list of tags assigned to the list member. |

#### `mcapi lists create-merge-field`

Add merge field

`POST /3.0/lists/{list_id}/merge-fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--default-value` | `string` | No | The default value for the merge field if `null`. |
| `--display-order` | `integer` | No | The order that the merge field displays on the list signup form. |
| `--help-text` | `string` | No | Extra text to help the subscriber fill out the form. |
| `--name` | `string` | Yes | The name of the merge field (audience field). |
| `--options` | `object` | No | Extra options for some merge field types. |
| `--options.choices` | `string[]` | No | In a radio or dropdown non-group field, the available options for contacts to pick from. |
| `--options.date-format` | `string` | No | In a date or birthday field, the format of the date. |
| `--options.default-country` | `integer` | No | In an address field, the default country code if none supplied. |
| `--options.phone-format` | `string` | No | In a phone field, the phone number type: US or International. |
| `--options.size` | `integer` | No | In a text field, the default length of the text field. |
| `--public` | `boolean` | No | Whether the merge field is displayed on the signup form. |
| `--required` | `boolean` | No | Whether the merge field is required to import a contact. |
| `--tag` | `string` | No | The merge tag used for Mailchimp campaigns and [adding contact information](https://mailchimp.com/developer/marketing/docs/merge-fields/#add-merge-data-to-contacts). |
| `--type` | `text | number | address | phone | date | url | imageurl | radio | dropdown | birthday | zip` | Yes | The [type](https://mailchimp.com/developer/marketing/docs/merge-fields/#structure) for the merge field. |

#### `mcapi lists create-segment`

Add segment

`POST /3.0/lists/{list_id}/segments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | Yes | The name of the segment. |
| `--options` | `object` | No | The [conditions of the segment](https://mailchimp.com/help/save-and-manage-segments/). Static and fuzzy segments don't have conditions. |
| `--options.conditions` | `string[]` | No | Segment match conditions. There are multiple possible types, see the [condition types documentation](https://mailchimp.com/developer/marketing/docs/alternative-schemas/#segment-condition-schemas). |
| `--options.match` | `any | all` | No | Match type. |
| `--static-segment` | `string[]` | No | An array of emails to be used for a static segment. Any emails provided that are not present on the list will be ignored. Passing an empty array will create a static segment without any subscribers. This field cannot be provided with the options field. |

#### `mcapi lists create-segment-member`

Add member to segment

`POST /3.0/lists/{list_id}/segments/{segment_id}/members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-address` | `string (email)` | Yes | Email address for a subscriber. |

#### `mcapi lists create-signup-form`

Customize signup form

`POST /3.0/lists/{list_id}/signup-forms`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--contents` | `object[]` | No | The signup form body content. |
| `--header` | `object` | No | Options for customizing your signup form header. |
| `--header.image-align` | `none | left | center | right` | No | Image alignment. |
| `--header.image-alt` | `string` | No | Alt text for the image. |
| `--header.image-border-color` | `string` | No | Image border color. |
| `--header.image-border-style` | `none | solid | dotted | dashed | double | groove | outset | inset | ridge` | No | Image border style. |
| `--header.image-border-width` | `string` | No | Image border width. |
| `--header.image-height` | `string` | No | Image height, in pixels. |
| `--header.image-link` | `string` | No | The URL that the header image will link to. |
| `--header.image-target` | `_blank | null` | No | Image link target. |
| `--header.image-url` | `string` | No | Header image URL. |
| `--header.image-width` | `string` | No | Image width, in pixels. |
| `--header.text` | `string` | No | Header text. |
| `--styles` | `object[]` | No | An array of objects, each representing an element style for the signup form. |

#### `mcapi lists create-survey`

Create survey

`POST /3.0/lists/{list_id}/surveys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--sections` | `object[]` | No | Initial survey sections. |
| `--title` | `string` | No | The title of the survey. |

#### `mcapi lists create-webhook`

Add webhook

`POST /3.0/lists/{list_id}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--events` | `object` | No | The events that can trigger the webhook and whether they are enabled. |
| `--events.campaign` | `boolean` | No | Whether the webhook is triggered when a campaign is sent or cancelled. |
| `--events.cleaned` | `boolean` | No | Whether the webhook is triggered when a subscriber's email address is cleaned from the list. |
| `--events.profile` | `boolean` | No | Whether the webhook is triggered when a contact's profile is updated. This includes email subscribers and SMS-only contacts [BETA]. |
| `--events.sms-campaign` | `boolean` | No | [BETA] Whether the webhook is triggered when an SMS campaign is sent. |
| `--events.sms-subscribe` | `boolean` | No | [BETA] Whether the webhook is triggered when a contact subscribes to SMS. |
| `--events.sms-unsubscribe` | `boolean` | No | [BETA] Whether the webhook is triggered when a contact unsubscribes from SMS. |
| `--events.subscribe` | `boolean` | No | Whether the webhook is triggered when a list subscriber is added. |
| `--events.unsubscribe` | `boolean` | No | Whether the webhook is triggered when a list member unsubscribes. |
| `--events.upemail` | `boolean` | No | Whether the webhook is triggered when a subscriber's email address is changed. |
| `--events.upsms` | `boolean` | No | [BETA] Whether the webhook is triggered when a contact's SMS phone number is updated. |
| `--sources` | `object` | No | The possible sources of any events that can trigger the webhook and whether they are enabled. |
| `--sources.admin` | `boolean` | No | Whether the webhook is triggered by admin-initiated actions in the web interface. |
| `--sources.api` | `boolean` | No | Whether the webhook is triggered by actions initiated via the API. |
| `--sources.user` | `boolean` | No | Whether the webhook is triggered by subscriber-initiated actions. |
| `--url` | `string` | No | A valid URL for the Webhook. |

#### `mcapi lists delete`

Delete a list from your Mailchimp account. If you delete a list, you'll lose the list history—including subscriber activity, unsubscribes, complaints, and bounces. You’ll also lose subscribers’ email addresses, unless you exported and backed up your list.

`DELETE /3.0/lists/{list_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |

#### `mcapi lists delete-interest-category`

Delete interest category

`DELETE /3.0/lists/{list_id}/interest-categories/{interest_category_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--interest-category-id` | `string` | Yes | The unique ID for the interest category. |

#### `mcapi lists delete-interest-category-interest`

Delete interest in category

`DELETE /3.0/lists/{list_id}/interest-categories/{interest_category_id}/interests/{interest_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--interest-category-id` | `string` | Yes | The unique ID for the interest category. |
| `--interest-id` | `string` | Yes | The specific interest or 'group name'. |

#### `mcapi lists delete-member`

Archive a list member. To permanently delete, use the delete-permanent action.

`DELETE /3.0/lists/{list_id}/members/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |

#### `mcapi lists delete-member-note`

Delete note

`DELETE /3.0/lists/{list_id}/members/{subscriber_hash}/notes/{note_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--note-id` | `string` | Yes | The id for the note. |

#### `mcapi lists delete-merge-field`

Delete merge field

`DELETE /3.0/lists/{list_id}/merge-fields/{merge_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--merge-id` | `string` | Yes | The id for the merge field. |

#### `mcapi lists delete-segment`

Delete segment

`DELETE /3.0/lists/{list_id}/segments/{segment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |

#### `mcapi lists delete-segment-member`

Remove list member from segment

`DELETE /3.0/lists/{list_id}/segments/{segment_id}/members/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |

#### `mcapi lists delete-survey`

Delete survey

`DELETE /3.0/lists/{list_id}/surveys/{survey_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--survey-id` | `string` | Yes | The ID of the survey. |

#### `mcapi lists delete-webhook`

Delete webhook

`DELETE /3.0/lists/{list_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--webhook-id` | `string` | Yes | The webhook's id. |

#### `mcapi lists get`

Get information about a specific list in your Mailchimp account. Results include list members who have signed up but haven't confirmed their subscription yet and unsubscribed or cleaned.

`GET /3.0/lists/{list_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--include-total-contacts` | `boolean` | No | Deprecated. Return the total_contacts field in the stats response, which contains an approximate count of subscribed, unsubscribed, and transactional contacts. For a complete audience contact count, use the /audiences endpoint instead. |

#### `mcapi lists get-abuse-report`

Get abuse report

`GET /3.0/lists/{list_id}/abuse-reports/{report_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--report-id` | `string` | Yes | The id for the abuse report. |

#### `mcapi lists get-growth-history`

Get a summary of a specific list's growth activity for a specific month and year.

`GET /3.0/lists/{list_id}/growth-history/{month}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--month` | `string` | Yes | A specific month of list growth history. |

#### `mcapi lists get-interest-category`

Get interest category info

`GET /3.0/lists/{list_id}/interest-categories/{interest_category_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--interest-category-id` | `string` | Yes | The unique ID for the interest category. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi lists get-interest-category-interest`

Get interest in category

`GET /3.0/lists/{list_id}/interest-categories/{interest_category_id}/interests/{interest_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--interest-category-id` | `string` | Yes | The unique ID for the interest category. |
| `--interest-id` | `string` | Yes | The specific interest or 'group name'. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi lists get-member`

Get information about a specific list member, including a currently subscribed, unsubscribed, or bounced member.

`GET /3.0/lists/{list_id}/members/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |

#### `mcapi lists get-member-note`

Get member note

`GET /3.0/lists/{list_id}/members/{subscriber_hash}/notes/{note_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--note-id` | `string` | Yes | The id for the note. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi lists get-merge-field`

Get merge field

`GET /3.0/lists/{list_id}/merge-fields/{merge_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--merge-id` | `string` | Yes | The id for the merge field. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |

#### `mcapi lists get-segment`

Get segment info

`GET /3.0/lists/{list_id}/segments/{segment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--include-cleaned` | `boolean` | No | Include cleaned members in response |
| `--include-transactional` | `boolean` | No | Include transactional members in response |
| `--include-unsubscribed` | `boolean` | No | Include unsubscribed members in response |

#### `mcapi lists get-survey`

Get survey

`GET /3.0/lists/{list_id}/surveys/{survey_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--survey-id` | `string` | Yes | The ID of the survey. |

#### `mcapi lists get-webhook`

Get webhook info

`GET /3.0/lists/{list_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--webhook-id` | `string` | Yes | The webhook's id. |

#### `mcapi lists list`

Get lists info

`GET /3.0/lists`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--before-date-created` | `string` | No | Restrict response to lists created before the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-date-created` | `string` | No | Restrict results to lists created after the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--before-campaign-last-sent` | `string` | No | Restrict results to lists created before the last campaign send date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-campaign-last-sent` | `string` | No | Restrict results to lists created after the last campaign send date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--email` | `string` | No | Restrict results to lists that include a specific subscriber's email address. |
| `--sort-field` | `date_created` | No | Returns files sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |
| `--has-ecommerce-store` | `boolean` | No | Restrict results to lists that contain an active, connected, undeleted ecommerce store. |
| `--include-total-contacts` | `boolean` | No | Deprecated. Return the total_contacts field in the stats response, which contains an approximate count of subscribed, unsubscribed, and transactional contacts. For a complete audience contact count, use the /audiences endpoint instead. |

#### `mcapi lists list-abuse-reports`

List abuse reports

`GET /3.0/lists/{list_id}/abuse-reports`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--list-id` | `string` | Yes | The unique ID for the list. |

#### `mcapi lists list-activity`

Get up to the previous 180 days of daily detailed aggregated activity stats for a list, not including Automation activity.

`GET /3.0/lists/{list_id}/activity`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--list-id` | `string` | Yes | The unique ID for the list. |

#### `mcapi lists list-clients`

Get a list of the top email clients based on user-agent strings.

`GET /3.0/lists/{list_id}/clients`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--list-id` | `string` | Yes | The unique ID for the list. |

#### `mcapi lists list-growth-history`

Get a month-by-month summary of a specific list's growth activity.

`GET /3.0/lists/{list_id}/growth-history`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--sort-field` | `month` | No | Returns files sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |

#### `mcapi lists list-interest-categories`

List interest categories

`GET /3.0/lists/{list_id}/interest-categories`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--type` | `string` | No | Restrict results a type of interest group |
| `--sort-field` | `name | display_order` | No | Returns interest categories sorted by the specified field. Defaults to display_order. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |

#### `mcapi lists list-interest-category-interests`

List interests in category

`GET /3.0/lists/{list_id}/interest-categories/{interest_category_id}/interests`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--interest-category-id` | `string` | Yes | The unique ID for the interest category. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi lists list-locations`

Get the locations (countries) that the list's subscribers have been tagged to based on geocoding their IP address.

`GET /3.0/lists/{list_id}/locations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--list-id` | `string` | Yes | The unique ID for the list. |

#### `mcapi lists list-member-activity`

Get the last 50 events of a member's activity on a specific list, including opens, clicks, and unsubscribes.

`GET /3.0/lists/{list_id}/members/{subscriber_hash}/activity`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--action` | `abuse | bounce | click | open | sent | unsub | ecomm[]` | No | A comma seperated list of actions to return. |

#### `mcapi lists list-member-activity-feed`

Get a member's activity on a specific list, including opens, clicks, and unsubscribes.

`GET /3.0/lists/{list_id}/members/{subscriber_hash}/activity-feed`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--activity-filters` | `bounce | click | conversation | ecommerce_signup | event | web_engagement | generic_signup | landing_page_signup | marketing_permission | note | open | order | postcard_sent | sent | signup | squatter_signup | unsub | website_signup | survey_response | sms_bulk_sent | inbox_thread | qbo_payment_link | video_call_transcripts | whatsapp_bulk_sent | whatsapp_delivered[]` | No | A comma-separated list of activity filters that correspond to a set of activity types, e.g "?activity_filters=open,bounce,click". |

#### `mcapi lists list-member-events`

List member events

`GET /3.0/lists/{list_id}/members/{subscriber_hash}/events`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi lists list-member-goals`

List member goal events

`GET /3.0/lists/{list_id}/members/{subscriber_hash}/goals`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi lists list-member-notes`

List recent member notes

`GET /3.0/lists/{list_id}/members/{subscriber_hash}/notes`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |
| `--sort-field` | `created_at | updated_at | note_id` | No | Returns notes sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi lists list-member-tags`

List member tags

`GET /3.0/lists/{list_id}/members/{subscriber_hash}/tags`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi lists list-members`

Get information about members in a specific Mailchimp list.

`GET /3.0/lists/{list_id}/members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--email-type` | `string` | No | The email type. |
| `--status` | `subscribed | unsubscribed | cleaned | pending | transactional | archived` | No | The subscriber's status. |
| `--since-timestamp-opt` | `string` | No | Restrict results to subscribers who opted-in after the set timeframe. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--before-timestamp-opt` | `string` | No | Restrict results to subscribers who opted-in before the set timeframe. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-last-changed` | `string` | No | Restrict results to subscribers whose information changed after the set timeframe. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--before-last-changed` | `string` | No | Restrict results to subscribers whose information changed before the set timeframe. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--unique-email-id` | `string` | No | A unique identifier for the email address across all Mailchimp lists. |
| `--vip-only` | `boolean` | No | A filter to return only the list's VIP members. Passing `true` will restrict results to VIP list members, passing `false` will return all list members. |
| `--interest-category-id` | `string` | No | The unique id for the interest category. |
| `--interest-ids` | `string` | No | Used to filter list members by interests. Must be accompanied by interest_category_id and interest_match. The value must be a comma separated list of interest ids present for any supplied interest categories. |
| `--interest-match` | `any | all | none` | No | Used to filter list members by interests. Must be accompanied by interest_category_id and interest_ids. "any" will match a member with any of the interest supplied, "all" will only match members with every interest supplied, and "none" will match members without any of the interest supplied. |
| `--sort-field` | `timestamp_opt | timestamp_signup | last_changed` | No | Returns files sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |
| `--since-last-campaign` | `boolean` | No | Filter subscribers by those subscribed/unsubscribed/pending/cleaned since last email campaign send. Member status is required to use this filter. |
| `--unsubscribed-since` | `string` | No | Filter subscribers by those unsubscribed since a specific date. Using any status other than unsubscribed with this filter will result in an error. |

#### `mcapi lists list-merge-fields`

List merge fields

`GET /3.0/lists/{list_id}/merge-fields`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--type` | `string` | No | The merge field type. |
| `--required` | `boolean` | No | Whether it's a required merge field. |

#### `mcapi lists list-segment-members`

List members in segment

`GET /3.0/lists/{list_id}/segments/{segment_id}/members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--include-cleaned` | `boolean` | No | Include cleaned members in response |
| `--include-transactional` | `boolean` | No | Include transactional members in response |
| `--include-unsubscribed` | `boolean` | No | Include unsubscribed members in response |

#### `mcapi lists list-segments`

Get information about all available segments for a specific list.

`GET /3.0/lists/{list_id}/segments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--type` | `string` | No | Limit results based on segment type. |
| `--since-created-at` | `string` | No | Restrict results to segments created after the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--before-created-at` | `string` | No | Restrict results to segments created before the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--include-cleaned` | `boolean` | No | Include cleaned members in response |
| `--include-transactional` | `boolean` | No | Include transactional members in response |
| `--include-unsubscribed` | `boolean` | No | Include unsubscribed members in response |
| `--since-updated-at` | `string` | No | Restrict results to segments update after the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--before-updated-at` | `string` | No | Restrict results to segments update before the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--exclude-type` | `saved | static | fuzzy` | No | Exclude results based on segment type. For example, use `exclude_type=static` to exclude tags from the response. |

#### `mcapi lists list-signup-forms`

List signup forms

`GET /3.0/lists/{list_id}/signup-forms`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |

#### `mcapi lists list-surveys`

Get information about all surveys for a list

`GET /3.0/lists/{list_id}/surveys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |

#### `mcapi lists list-tag-search`

Search for tags on a list by name. If no name is provided, will return all tags on the list.

`GET /3.0/lists/{list_id}/tag-search`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--name` | `string` | No | The search query used to filter tags.  The search query will be compared to each tag as a prefix, so all tags that have a name starting with this field will be returned. |

#### `mcapi lists list-webhooks`

Get information about all webhooks for a specific list.

`GET /3.0/lists/{list_id}/webhooks`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |

#### `mcapi lists update`

Update lists

`PATCH /3.0/lists/{list_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--campaign-defaults` | `object` | No | [Default values for campaigns](https://mailchimp.com/help/edit-your-emails-subject-preview-text-from-name-or-from-email-address/) created for this list. |
| `--campaign-defaults.from-email` | `string` | No | The default from email for campaigns sent to this list. |
| `--campaign-defaults.from-name` | `string` | No | The default from name for campaigns sent to this list. |
| `--campaign-defaults.language` | `string` | No | The default language for this lists's forms. |
| `--campaign-defaults.subject` | `string` | No | The default subject line for campaigns sent to this list. |
| `--contact` | `object` | No | [Contact information displayed in campaign footers](https://mailchimp.com/help/about-campaign-footers/) to comply with international spam laws. |
| `--contact.address1` | `string` | No | The street address for the list contact. |
| `--contact.address2` | `string` | No | The street address for the list contact. |
| `--contact.city` | `string` | No | The city for the list contact. |
| `--contact.company` | `string` | No | The company name for the list. |
| `--contact.country` | `string` | No | A two-character ISO3166 country code. Defaults to US if invalid. |
| `--contact.phone` | `string` | No | The phone number for the list contact. |
| `--contact.state` | `string` | No | The state for the list contact. |
| `--contact.zip` | `string` | No | The postal or zip code for the list contact. |
| `--double-optin` | `boolean` | No | Whether or not to require the subscriber to confirm subscription via email. |
| `--email-type-option` | `boolean` | No | Whether the list supports [multiple formats for emails](https://mailchimp.com/help/audience-settings-and-defaults/). When set to `true`, subscribers can choose whether they want to receive HTML or plain-text emails. When set to `false`, subscribers will receive HTML emails, with a plain-text alternative backup. |
| `--marketing-permissions` | `boolean` | No | Whether or not the list has marketing permissions (eg. GDPR) enabled. |
| `--name` | `string` | No | The name of the list. |
| `--notify-on-subscribe` | `string` | No | The email address to send [subscribe notifications](https://mailchimp.com/help/change-subscribe-and-unsubscribe-notifications/) to. |
| `--notify-on-unsubscribe` | `string` | No | The email address to send [unsubscribe notifications](https://mailchimp.com/help/change-subscribe-and-unsubscribe-notifications/) to. |
| `--permission-reminder` | `string` | No | The [permission reminder](https://mailchimp.com/help/edit-the-permission-reminder/) for the list. |
| `--use-archive-bar` | `boolean` | No | Whether campaigns for this list use the [Archive Bar](https://mailchimp.com/help/about-email-campaign-archives-and-pages/) in archives by default. |

#### `mcapi lists update-interest-category`

Update interest category

`PATCH /3.0/lists/{list_id}/interest-categories/{interest_category_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--interest-category-id` | `string` | Yes | The unique ID for the interest category. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--display-order` | `integer` | No | The order that the categories are displayed in the list. Lower numbers display first. |
| `--title` | `string` | No | The text description of this category. This field appears on signup forms and is often phrased as a question. |
| `--type` | `checkboxes | dropdown | radio | hidden` | No | Determines how this category’s interests appear on signup forms. |

#### `mcapi lists update-interest-category-interest`

Update interest in category

`PATCH /3.0/lists/{list_id}/interest-categories/{interest_category_id}/interests/{interest_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--interest-category-id` | `string` | Yes | The unique ID for the interest category. |
| `--interest-id` | `string` | Yes | The specific interest or 'group name'. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--display-order` | `integer` | No | The display order for interests. |
| `--name` | `string` | No | The name of the interest. This can be shown publicly on a subscription form. |

#### `mcapi lists update-member`

Update list member

`PATCH /3.0/lists/{list_id}/members/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--skip-merge-validation` | `boolean` | No | If skip_merge_validation is true, member data will be accepted without merge field values, even if the merge field is usually required. This defaults to false. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-address` | `string` | No | Email address for a subscriber. |
| `--email-type` | `string` | No | Type of email this member asked to get ('html' or 'text'). |
| `--interests` | `object` | No | The key of this object's properties is the ID of the interest in question. |
| `--ip-opt` | `string` | No | The IP address the subscriber used to confirm their opt-in status. |
| `--ip-signup` | `string` | No | IP address the subscriber signed up from. |
| `--language` | `string` | No | If set/detected, the [subscriber's language](https://mailchimp.com/help/view-and-edit-contact-languages/). |
| `--location` | `object` | No | Subscriber location information. |
| `--location.latitude` | `string` | No |  |
| `--location.longitude` | `string` | No |  |
| `--marketing-permissions` | `object[]` | No | The marketing permissions for the subscriber. |
| `--merge-fields` | `object` | No | A dictionary of merge fields where the keys are the merge tags. See the [Merge Fields documentation](https://mailchimp.com/developer/marketing/docs/merge-fields/#structure) for more about the structure. |
| `--status` | `subscribed | unsubscribed | cleaned | pending | transactional` | No | Subscriber's current status. |
| `--timestamp-opt` | `string` | No |  |
| `--timestamp-signup` | `string` | No |  |
| `--vip` | `boolean` | No | [VIP status](https://mailchimp.com/help/designate-and-send-to-vip-contacts/) for subscriber. |

#### `mcapi lists update-member-note`

Update note

`PATCH /3.0/lists/{list_id}/members/{subscriber_hash}/notes/{note_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--note-id` | `string` | Yes | The id for the note. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--note` | `string` | No | The content of the note. Note length is limited to 1,000 characters. |

#### `mcapi lists update-merge-field`

Update merge field

`PATCH /3.0/lists/{list_id}/merge-fields/{merge_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--merge-id` | `string` | Yes | The id for the merge field. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--default-value` | `string` | No | The default value for the merge field if `null`. |
| `--display-order` | `integer` | No | The order that the merge field displays on the list signup form. |
| `--help-text` | `string` | No | Extra text to help the subscriber fill out the form. |
| `--name` | `string` | No | The name of the merge field (audience field). |
| `--options` | `object` | No | Extra options for some merge field types. |
| `--options.choices` | `string[]` | No | In a radio or dropdown non-group field, the available options for members to pick from. |
| `--options.date-format` | `string` | No | In a date or birthday field, the format of the date. |
| `--options.default-country` | `integer` | No | In an address field, the default country code if none supplied. |
| `--options.phone-format` | `string` | No | In a phone field, the phone number type: US or International. |
| `--public` | `boolean` | No | Whether the merge field is displayed on the signup form. |
| `--required` | `boolean` | No | Whether the merge field is required to import a contact. |
| `--tag` | `string` | No | The merge tag used for Mailchimp campaigns and [adding contact information](https://mailchimp.com/developer/marketing/docs/merge-fields/#add-merge-data-to-contacts). |

#### `mcapi lists update-segment`

Update segment

`PATCH /3.0/lists/{list_id}/segments/{segment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | No | The name of the segment. |
| `--options` | `object` | No | The [conditions of the segment](https://mailchimp.com/help/save-and-manage-segments/). Static and fuzzy segments don't have conditions. |
| `--options.conditions` | `string[]` | No | Segment match conditions. There are multiple possible types, see the [condition types documentation](https://mailchimp.com/developer/marketing/docs/alternative-schemas/#segment-condition-schemas). |
| `--options.match` | `any | all` | No | Match type. |
| `--static-segment` | `string[]` | No | An array of emails to be used for a static segment. Any emails provided that are not present on the list will be ignored. Passing an empty array for an existing static segment will reset that segment and remove all members. This field cannot be provided with the `options` field. |

#### `mcapi lists update-survey`

Update a survey. When sections is provided, send the complete section list in display order. Any existing section not included is deleted.

`PATCH /3.0/lists/{list_id}/surveys/{survey_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--survey-id` | `string` | Yes | The ID of the survey. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--is-piped-to-inbox` | `boolean` | No | Whether responses are sent to Mailchimp Inbox. |
| `--sections` | `object[]` | No | The complete survey section list in display order. On update, sections omitted from this array are deleted. Include section id to update an existing section; omit section id to add a new section. |
| `--title` | `string` | No | The title of the survey. |

#### `mcapi lists update-webhook`

Update webhook

`PATCH /3.0/lists/{list_id}/webhooks/{webhook_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--webhook-id` | `string` | Yes | The webhook's id. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--events` | `object` | No | The events that can trigger the webhook and whether they are enabled. |
| `--events.campaign` | `boolean` | No | Whether the webhook is triggered when a campaign is sent or cancelled. |
| `--events.cleaned` | `boolean` | No | Whether the webhook is triggered when a subscriber's email address is cleaned from the list. |
| `--events.profile` | `boolean` | No | Whether the webhook is triggered when a contact's profile is updated. This includes email subscribers and SMS-only contacts [BETA]. |
| `--events.sms-campaign` | `boolean` | No | [BETA] Whether the webhook is triggered when an SMS campaign is sent. |
| `--events.sms-subscribe` | `boolean` | No | [BETA] Whether the webhook is triggered when a contact subscribes to SMS. |
| `--events.sms-unsubscribe` | `boolean` | No | [BETA] Whether the webhook is triggered when a contact unsubscribes from SMS. |
| `--events.subscribe` | `boolean` | No | Whether the webhook is triggered when a list subscriber is added. |
| `--events.unsubscribe` | `boolean` | No | Whether the webhook is triggered when a list member unsubscribes. |
| `--events.upemail` | `boolean` | No | Whether the webhook is triggered when a subscriber's email address is changed. |
| `--events.upsms` | `boolean` | No | [BETA] Whether the webhook is triggered when a contact's SMS phone number is updated. |
| `--sources` | `object` | No | The possible sources of any events that can trigger the webhook and whether they are enabled. |
| `--sources.admin` | `boolean` | No | Whether the webhook is triggered by admin-initiated actions in the web interface. |
| `--sources.api` | `boolean` | No | Whether the webhook is triggered by actions initiated via the API. |
| `--sources.user` | `boolean` | No | Whether the webhook is triggered by subscriber-initiated actions. |
| `--url` | `string` | No | A valid URL for the Webhook. |

#### `mcapi lists upsert-member`

Add or update list member

`PUT /3.0/lists/{list_id}/members/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. This endpoint also accepts a list member's email address or contact_id. |
| `--skip-merge-validation` | `boolean` | No | If skip_merge_validation is true, member data will be accepted without merge field values, even if the merge field is usually required. This defaults to false. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--email-address` | `string` | Yes | Email address for a subscriber. This value is required only if the email address is not already present on the list. |
| `--email-type` | `string` | No | Type of email this member asked to get ('html' or 'text'). |
| `--interests` | `object` | No | The key of this object's properties is the ID of the interest in question. |
| `--ip-opt` | `string` | No | The IP address the subscriber used to confirm their opt-in status. |
| `--ip-signup` | `string` | No | IP address the subscriber signed up from. |
| `--language` | `string` | No | If set/detected, the [subscriber's language](https://mailchimp.com/help/view-and-edit-contact-languages/). |
| `--location` | `object` | No | Subscriber location information. |
| `--location.latitude` | `string` | No |  |
| `--location.longitude` | `string` | No |  |
| `--marketing-permissions` | `object[]` | No | The marketing permissions for the subscriber. |
| `--merge-fields` | `object` | No | A dictionary of merge fields where the keys are the merge tags. See the [Merge Fields documentation](https://mailchimp.com/developer/marketing/docs/merge-fields/#structure) for more about the structure. |
| `--status` | `subscribed | unsubscribed | cleaned | pending | transactional` | No | Subscriber's current status. |
| `--status-if-new` | `subscribed | unsubscribed | cleaned | pending | transactional` | No | Subscriber's status. This value is required only if the email address is not already present on the list. |
| `--tags` | `string[]` | No | The tags that are associated with a member. |
| `--timestamp-opt` | `string` | No |  |
| `--timestamp-signup` | `string` | No |  |
| `--vip` | `boolean` | No | [VIP status](https://mailchimp.com/help/designate-and-send-to-vip-contacts/) for subscriber. |

<!-- fern:cli:start -->
---

### `mcapi man`

Generate a man page (roff format)

<!-- fern:cli:end -->

---

### `mcapi ping`

#### `mcapi ping list`

A health check for the API that won't return any account-specific information.

`GET /3.0/ping`

---

### `mcapi reporting`

#### `mcapi reporting get-facebook-ad`

Get facebook ad report

`GET /3.0/reporting/facebook-ads/{outreach_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--outreach-id` | `string` | Yes | The outreach id. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi reporting get-landing-page`

Get landing page report

`GET /3.0/reporting/landing-pages/{outreach_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--outreach-id` | `string` | Yes | The outreach id. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi reporting get-survey`

Get survey report

`GET /3.0/reporting/surveys/{survey_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--survey-id` | `string` | Yes | The ID of the survey. |

#### `mcapi reporting get-survey-question`

Get survey question report

`GET /3.0/reporting/surveys/{survey_id}/questions/{question_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--survey-id` | `string` | Yes | The ID of the survey. |
| `--question-id` | `string` | Yes | The ID of the survey question. |

#### `mcapi reporting get-survey-respons`

Get survey response

`GET /3.0/reporting/surveys/{survey_id}/responses/{response_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--survey-id` | `string` | Yes | The ID of the survey. |
| `--response-id` | `string` | Yes | The ID of the survey response. |

#### `mcapi reporting list`

List reporting resources

`GET /3.0/reporting`

#### `mcapi reporting list-facebook-ad-ecommerce-product-activity`

List facebook ecommerce report

`GET /3.0/reporting/facebook-ads/{outreach_id}/ecommerce-product-activity`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--outreach-id` | `string` | Yes | The outreach id. |
| `--sort-field` | `title | total_revenue | total_purchased` | No | Returns files sorted by the specified field. |

#### `mcapi reporting list-facebook-ads`

List facebook ads reports

`GET /3.0/reporting/facebook-ads`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--sort-field` | `created_at | updated_at | end_time` | No | Returns files sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |

#### `mcapi reporting list-landing-pages`

List landing pages reports

`GET /3.0/reporting/landing-pages`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi reporting list-survey-question-answers`

List answers for question

`GET /3.0/reporting/surveys/{survey_id}/questions/{question_id}/answers`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--survey-id` | `string` | Yes | The ID of the survey. |
| `--question-id` | `string` | Yes | The ID of the survey question. |
| `--respondent-familiarity-is` | `new | known | unknown` | No | Filter survey responses by familiarity of the respondents. |

#### `mcapi reporting list-survey-questions`

List survey question reports

`GET /3.0/reporting/surveys/{survey_id}/questions`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--survey-id` | `string` | Yes | The ID of the survey. |

#### `mcapi reporting list-survey-responses`

List survey responses

`GET /3.0/reporting/surveys/{survey_id}/responses`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--survey-id` | `string` | Yes | The ID of the survey. |
| `--answered-question` | `integer` | No | The ID of the question that was answered. |
| `--chose-answer` | `string` | No | The ID of the option chosen to filter responses on. |
| `--respondent-familiarity-is` | `new | known | unknown` | No | Filter survey responses by familiarity of the respondents. |

#### `mcapi reporting list-surveys`

List survey reports

`GET /3.0/reporting/surveys`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

---

### `mcapi reports`

#### `mcapi reports get`

Get campaign report

`GET /3.0/reports/{campaign_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi reports get-abuse-report`

Get information about a specific abuse report for a campaign.

`GET /3.0/reports/{campaign_id}/abuse-reports/{report_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--report-id` | `string` | Yes | The id for the abuse report. |

#### `mcapi reports get-click-detail`

Get campaign link details

`GET /3.0/reports/{campaign_id}/click-details/{link_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--link-id` | `string` | Yes | The id for the link. |
| `--filter-bots` | `boolean` | No | When true, exclude automated bot clicks so the returned click counts reflect human clicks only, matching the in-app Recipient Activity view. Filtering changes a link's counts, but never removes a link from the response. Defaults to false (all clicks). |

#### `mcapi reports get-click-detail-member`

Get information about a specific subscriber who clicked a link in a specific campaign.

`GET /3.0/reports/{campaign_id}/click-details/{link_id}/members/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--link-id` | `string` | Yes | The id for the link. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |

#### `mcapi reports get-email-activity`

Get a specific list member's activity in a campaign including opens, clicks, and bounces.

`GET /3.0/reports/{campaign_id}/email-activity/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |
| `--since` | `string` | No | Restrict results to email activity events that occur after a specific time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--filter-bots` | `boolean` | No | When true, exclude automated bot and Apple Mail Privacy Protection (MPP) proxy activity so the returned activity reflects human-only opens and clicks, matching the in-app Recipient Activity view. Filtering removes events from a member's activity, but never removes the member from the response. Defaults to false (all activity). |

#### `mcapi reports get-open-detail`

Get opened campaign subscriber

`GET /3.0/reports/{campaign_id}/open-details/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |
| `--filter-bots` | `boolean` | No | When true, exclude automated (proxy/bot) opens so the returned open counts reflect human opens only, matching the in-app Recipient Activity view. A member whose opens are all automated is excluded from the human-only view. Defaults to false (all opens). |

#### `mcapi reports get-sent-to`

Get campaign recipient info

`GET /3.0/reports/{campaign_id}/sent-to/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |

#### `mcapi reports get-unsubscribed`

Get information about a specific list member who unsubscribed from a campaign.

`GET /3.0/reports/{campaign_id}/unsubscribed/{subscriber_hash}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--subscriber-hash` | `string` | Yes | The MD5 hash of the lowercase version of the list member's email address. |

#### `mcapi reports list`

List campaign reports

`GET /3.0/reports`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--type` | `regular | plaintext | absplit | rss | variate` | No | The campaign type. |
| `--before-send-time` | `string (date-time)` | No | Restrict the response to campaigns sent before the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--since-send-time` | `string (date-time)` | No | Restrict the response to campaigns sent after the set time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |

#### `mcapi reports list-abuse-reports`

List abuse reports

`GET /3.0/reports/{campaign_id}/abuse-reports`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi reports list-advice`

Get feedback based on a campaign's statistics. Advice feedback is based on campaign stats like opens, clicks, unsubscribes, bounces, and more.

`GET /3.0/reports/{campaign_id}/advice`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi reports list-click-detail-members`

Get information about list members who clicked on a specific link in a campaign.

`GET /3.0/reports/{campaign_id}/click-details/{link_id}/members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--link-id` | `string` | Yes | The id for the link. |

#### `mcapi reports list-click-details`

Get information about clicks on specific links in your Mailchimp campaigns.

`GET /3.0/reports/{campaign_id}/click-details`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--sort-field` | `total_clicks | unique_clicks` | No | Returns click reports sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |
| `--filter-bots` | `boolean` | No | When true, exclude automated bot clicks so the returned click counts reflect human clicks only, matching the in-app Recipient Activity view. Filtering changes a link's counts, but never removes a link from the response. Defaults to false (all clicks). |

#### `mcapi reports list-domain-performance`

List domain performance stats

`GET /3.0/reports/{campaign_id}/domain-performance`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi reports list-ecommerce-product-activity`

List campaign product activity

`GET /3.0/reports/{campaign_id}/ecommerce-product-activity`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--sort-field` | `title | total_revenue | total_purchased` | No | Returns files sorted by the specified field. |

#### `mcapi reports list-eepurl`

Get a summary of social activity for the campaign, tracked by EepURL.

`GET /3.0/reports/{campaign_id}/eepurl`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi reports list-email-activity`

Get a list of member's subscriber activity in a specific campaign.

`GET /3.0/reports/{campaign_id}/email-activity`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--since` | `string` | No | Restrict results to email activity events that occur after a specific time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--filter-bots` | `boolean` | No | When true, exclude automated bot and Apple Mail Privacy Protection (MPP) proxy activity so the returned activity reflects human-only opens and clicks, matching the in-app Recipient Activity view. Filtering removes events from a member's activity, but never removes the member from the response. Defaults to false (all activity). |

#### `mcapi reports list-locations`

List top open activities

`GET /3.0/reports/{campaign_id}/locations`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi reports list-open-details`

Get detailed information about any campaign emails that were opened by a list member.

`GET /3.0/reports/{campaign_id}/open-details`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |
| `--since` | `string` | No | Restrict results to campaign open events that occur after a specific time. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--sort-field` | `opens_count` | No | Returns open reports sorted by the specified field. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |
| `--filter-bots` | `boolean` | No | When true, exclude automated (proxy/bot) opens so the returned open counts reflect human opens only, matching the in-app Recipient Activity view. A member whose opens are all automated is excluded from the human-only view. Defaults to false (all opens). |

#### `mcapi reports list-sent-to`

List campaign recipients

`GET /3.0/reports/{campaign_id}/sent-to`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi reports list-sub-reports`

Get a list of reports with child campaigns for a specific parent campaign.

`GET /3.0/reports/{campaign_id}/sub-reports`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

#### `mcapi reports list-unsubscribed`

Get information about members who have unsubscribed from a specific campaign.

`GET /3.0/reports/{campaign_id}/unsubscribed`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--campaign-id` | `string` | Yes | The unique id for the campaign. |

---

### `mcapi root`

#### `mcapi root list`

List API root resources

`GET /3.0/`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

---

### `mcapi search-campaigns`

#### `mcapi search-campaigns list`

Search campaigns

`GET /3.0/search-campaigns`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--query` | `string` | Yes | The search query used to filter results. |

---

### `mcapi search-members`

#### `mcapi search-members list`

Search for list members. This search can be restricted to a specific list, or can be used to search across all lists in an account.

`GET /3.0/search-members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--query` | `string` | Yes | The search query used to filter results. Query should be a valid email, or a string representing a contact's first or last name. |
| `--list-id` | `string` | No | The unique id for the list. |

---

### `mcapi segments`

#### `mcapi segments create-segment`

Create an advanced segment from a segment definition. The account's plan must include advanced segmentation. If it does not, the API returns a 403 error.

`POST /3.0/segments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--definition` | `object` | No | A node in a segment definition. A node is a group or a condition. A group contains the `match` property and combines the nodes in its `conditions` array. A condition contains the `field` property and tests one contact attribute. A node cannot contain both `match` and `field`. The root node of a definition is always a group. In a request, the root group must contain `match` and `conditions`. This schema shows the properties of both node types together. Limits: A definition can contain a maximum of 100 conditions, including the conditions in `filters`. A definition can contain a maximum of 2 levels of groups. The root group is level 1. The Mailchimp segment builder uses the same group limit. If a definition is more than a limit, the API returns a 400 error. In this API version, Mailchimp does not change or remove existing fields, but Mailchimp can add new fields. Make sure that your client ignores fields that it does not know. |
| `--definition.conditions` | `object[]` | Yes | Only for groups. The nodes in the group. Each item is a condition or a group, and one array can contain both. Each item has the same properties as this node. A definition can contain a maximum of 100 conditions, including the conditions in `filters`. A definition can contain a maximum of 2 levels of groups. The root group is level 1. |
| `--definition.contacts` | `object` | No | The contacts that the segment can include, by channel and subscription status. Use this object only in the root group. If you do not include it, the segment can include all contacts on all channels: email, SMS, and WhatsApp. In a request, one entry can select more than one subscription status. For example, `{"sendable": false}` selects all statuses that cannot receive marketing on that channel. In a response, each entry selects exactly one subscription status. If you send a response object in a request, it selects the same contacts. |
| `--definition.contacts.email` | `object` | No |  |
| `--definition.contacts.sms` | `object` | No |  |
| `--definition.contacts.whatsapp` | `object` | No |  |
| `--definition.extra` | `string` | No | Only for conditions. More data for some conditions (a string or an array). Its meaning changes with the field. |
| `--definition.field` | `string` | No | Only for conditions. The contact attribute that the condition tests. The `field` property identifies a node as a condition. Each field has its own operators, values, and filters. Contact data: `merge0` (email address), `merge<N>` (merge field by `merge_id`; its operators change with its type), `language`, `gmonkey` (VIP), `rating` (1-5), `timestamp_opt` (subscription date), `info_changed`, `metadata_created` (date the contact was added), `original_signup_source`, `static_segment` (tags, by tag ID), `interests-<N>` (groups; beta), `list_email_status`, `marketing_preference` (beta), `age_gating`, `ipgeo` (predicted location; uses `location`). Messages: `email_campaign_activity` (sent, opened, clicked, bounced; filter by campaign `web_id` and time period), `email_marketing_engagement`, `sms_campaign_activity`, `sms_bounce_reason`, `sms_contact_status`, `sms_timestamp_opt`, `sms_country_code`, `whatsapp_campaign_interaction`, `whatsapp_contact_status`, `whatsapp_timestamp_opt`. E-commerce (connected store): `ecomm` (purchases; filter by date, campaign, store, product, variant, vendor, collection, total, and count), `total_spent`, `spent_avg`, `orders_count`, `ecomm_page_viewed`, `ecomm_product_viewed`, `ecomm_collection_viewed`, `ecomm_search_submitted`, `ecomm_product_added_to_cart`, `ecomm_checkout_started`, `ecomm_review_submitted`, `ecomm_back_in_stock_request`. Predictions and integrations: `predicted_clv`, `likelihood_to_purchase` (0-1000), `time_to_next_purchase`, `ecomm_churn_risk`, `clv_lifetime_value` and `clv_lifecycle` (earlier customer lifetime value fields), `age_range`, `gender`, `lead_ad`, `booking_activity`, `qbo_invoice_activity`, `qbo_sales_receipt_activity`. Events: `contact_event` (events from the Events API; filter by name, time period, and property), `custom_event_<namespace>_<event>` (with `namespace`, `event_name`, and typed `custom_event_property_*` filters). To count how many times an event occurred, use the `number_events` filter. |
| `--definition.filters` | `object[]` | No | Only for conditions. Filters that limit what the condition selects, for example the campaign and time period filters of `email_campaign_activity`. A filter can contain more filters. A filter cannot contain a group. Each filter has the same properties as a condition. |
| `--definition.location` | `object` | No | The geographic limits of a predicted location (`ipgeo`) condition. |
| `--definition.location.city` | `string` | No |  |
| `--definition.location.country-code` | `string` | No | The two-letter country code. |
| `--definition.location.lat` | `number` | No |  |
| `--definition.location.lng` | `number` | No |  |
| `--definition.location.region` | `string` | No |  |
| `--definition.match` | `all | any` | Yes | Only for groups. How the group combines its nodes. `all` selects contacts that agree with all nodes. `any` selects contacts that agree with one or more nodes. The `match` property identifies a node as a group. |
| `--definition.op` | `string` | No | Only for conditions. The comparison that the condition uses. Each condition and each filter must have an operator. Each field has its own operators, for example `is`, `contains`, `greater`, or `date_within`. On some fields, the operator `any` applies no limit. |
| `--definition.schema-version` | `integer` | No | Reserved for later versions of this format. Use it only in the root group. The API accepts all values. Responses always show the current version, 2. |
| `--definition.value` | `string` | No | Only for conditions. The value that the condition compares with. Its type (string, number, boolean, or array) changes with the field and the operator. For a campaign, use its `web_id` from `/campaigns`. For a tag, use its integer tag ID. Interest groups, marketing permissions, and e-commerce stores use Mailchimp's own ID values (beta). To get one of these IDs, make a segment in Mailchimp. Then read the segment through this API and copy the ID. |
| `--definition.value-op` | `and | or` | No | Only for conditions. How the condition combines the items in `value`, for merge field conditions that accept more than one value. `or` selects contacts that agree with one or more items. `and` selects contacts that agree with all items. |
| `--list-id` | `string` | Yes | The unique ID of the list that contains the segment. |
| `--name` | `string` | Yes | The name of the segment. |

#### `mcapi segments create-segment-snapshot`

Start a snapshot of the members of a segment. The API makes the snapshot in the background. Use Get Segment Snapshot to see its status. To snapshot an advanced segment, the account's plan must include advanced segmentation. If it does not, the API returns a 403 error. Other types of segment do not need advanced segmentation.

`POST /3.0/segments/{segment_id}/snapshots`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--segment-id` | `string` | Yes | The unique id for the segment. |

#### `mcapi segments delete-segment`

Delete an advanced segment. You cannot delete a read-only segment.

`DELETE /3.0/segments/{segment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--segment-id` | `string` | Yes | The unique id for the segment. |

#### `mcapi segments get-segment`

Get the metadata of a segment. If the segment is not read-only, the response also contains its definition. Read-only segments do not have a definition.

`GET /3.0/segments/{segment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |

#### `mcapi segments get-segment-count`

Get the current number of members in a segment. If there is no recent count, the API calculates a new count. The request waits until the count is complete.

`GET /3.0/segments/{segment_id}/count`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--segment-id` | `string` | Yes | The unique id for the segment. |

#### `mcapi segments get-segment-list`

Get the segments of a list. The response contains only metadata. It includes advanced segments and read-only segments that other Mailchimp tools made, for example Google Analytics segments and segments from the AI segment builder. The `read_only` property of each segment shows if you can update it.

`GET /3.0/segments`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of segments to return. The default is 10. Use a whole number from 1 to 1000. If you use a different value, the API returns a 400 error. The API does not change the value. |
| `--cursor` | `string` | No | To get the next page of segments, set `cursor` to the `next_cursor` value from the previous response. Do not make or change a cursor value. If you do, pagination can stop without notice. To get the first page, do not include `cursor`. If a response does not contain `next_cursor`, there are no more pages. If segments are created or deleted while you get the pages, the response can skip or repeat a segment. |
| `--list-id` | `string` | Yes | The unique ID of the list to get segments from. |
| `--sort-field` | `created_at | name` | No | The field to sort the segments by. |
| `--sort-dir` | `ASC | DESC` | No | The sort direction. The default is DESC. Use ASC or DESC. The value is not case-sensitive. If you use a different value, the API returns a 400 error. |

#### `mcapi segments get-segment-snapshot`

Get Segment Snapshot

`GET /3.0/segments/{segment_id}/snapshots/{snapshot_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--snapshot-id` | `string` | Yes | The unique id for the snapshot. |

#### `mcapi segments get-segment-snapshot-contact-id-list`

Get the contact IDs of the members in a segment snapshot, one page at a time.

`GET /3.0/segments/{segment_id}/snapshots/{snapshot_id}/members`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--limit` | `integer` | No | The number of members to return in one page. The default is 1000. The maximum is 100000. |
| `--cursor` | `string` | No | Paginate through a collection of records by setting the `cursor` parameter to a `next_cursor` attribute returned by a previous request. Default value fetches the first "page" of results. |
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--snapshot-id` | `string` | Yes | The unique id for the snapshot. |

#### `mcapi segments update-segment`

Update the name, the definition, or both of an advanced segment. You cannot update a read-only segment. The account's plan must include advanced segmentation. If it does not, the API returns a 403 error. You cannot change `list_id` or `read_only`. If a request includes one of them, the API returns a 400 error.

`PATCH /3.0/segments/{segment_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--segment-id` | `string` | Yes | The unique id for the segment. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--definition` | `object` | No | A node in a segment definition. A node is a group or a condition. A group contains the `match` property and combines the nodes in its `conditions` array. A condition contains the `field` property and tests one contact attribute. A node cannot contain both `match` and `field`. The root node of a definition is always a group. In a request, the root group must contain `match` and `conditions`. This schema shows the properties of both node types together. Limits: A definition can contain a maximum of 100 conditions, including the conditions in `filters`. A definition can contain a maximum of 2 levels of groups. The root group is level 1. The Mailchimp segment builder uses the same group limit. If a definition is more than a limit, the API returns a 400 error. In this API version, Mailchimp does not change or remove existing fields, but Mailchimp can add new fields. Make sure that your client ignores fields that it does not know. |
| `--definition.conditions` | `object[]` | No | Only for groups. The nodes in the group. Each item is a condition or a group, and one array can contain both. Each item has the same properties as this node. A definition can contain a maximum of 100 conditions, including the conditions in `filters`. A definition can contain a maximum of 2 levels of groups. The root group is level 1. |
| `--definition.contacts` | `object` | No | The contacts that the segment can include, by channel and subscription status. Use this object only in the root group. If you do not include it, the segment can include all contacts on all channels: email, SMS, and WhatsApp. In a request, one entry can select more than one subscription status. For example, `{"sendable": false}` selects all statuses that cannot receive marketing on that channel. In a response, each entry selects exactly one subscription status. If you send a response object in a request, it selects the same contacts. |
| `--definition.contacts.email` | `object` | No |  |
| `--definition.contacts.sms` | `object` | No |  |
| `--definition.contacts.whatsapp` | `object` | No |  |
| `--definition.extra` | `string` | No | Only for conditions. More data for some conditions (a string or an array). Its meaning changes with the field. |
| `--definition.field` | `string` | No | Only for conditions. The contact attribute that the condition tests. The `field` property identifies a node as a condition. Each field has its own operators, values, and filters. Contact data: `merge0` (email address), `merge<N>` (merge field by `merge_id`; its operators change with its type), `language`, `gmonkey` (VIP), `rating` (1-5), `timestamp_opt` (subscription date), `info_changed`, `metadata_created` (date the contact was added), `original_signup_source`, `static_segment` (tags, by tag ID), `interests-<N>` (groups; beta), `list_email_status`, `marketing_preference` (beta), `age_gating`, `ipgeo` (predicted location; uses `location`). Messages: `email_campaign_activity` (sent, opened, clicked, bounced; filter by campaign `web_id` and time period), `email_marketing_engagement`, `sms_campaign_activity`, `sms_bounce_reason`, `sms_contact_status`, `sms_timestamp_opt`, `sms_country_code`, `whatsapp_campaign_interaction`, `whatsapp_contact_status`, `whatsapp_timestamp_opt`. E-commerce (connected store): `ecomm` (purchases; filter by date, campaign, store, product, variant, vendor, collection, total, and count), `total_spent`, `spent_avg`, `orders_count`, `ecomm_page_viewed`, `ecomm_product_viewed`, `ecomm_collection_viewed`, `ecomm_search_submitted`, `ecomm_product_added_to_cart`, `ecomm_checkout_started`, `ecomm_review_submitted`, `ecomm_back_in_stock_request`. Predictions and integrations: `predicted_clv`, `likelihood_to_purchase` (0-1000), `time_to_next_purchase`, `ecomm_churn_risk`, `clv_lifetime_value` and `clv_lifecycle` (earlier customer lifetime value fields), `age_range`, `gender`, `lead_ad`, `booking_activity`, `qbo_invoice_activity`, `qbo_sales_receipt_activity`. Events: `contact_event` (events from the Events API; filter by name, time period, and property), `custom_event_<namespace>_<event>` (with `namespace`, `event_name`, and typed `custom_event_property_*` filters). To count how many times an event occurred, use the `number_events` filter. |
| `--definition.filters` | `object[]` | No | Only for conditions. Filters that limit what the condition selects, for example the campaign and time period filters of `email_campaign_activity`. A filter can contain more filters. A filter cannot contain a group. Each filter has the same properties as a condition. |
| `--definition.location` | `object` | No | The geographic limits of a predicted location (`ipgeo`) condition. |
| `--definition.location.city` | `string` | No |  |
| `--definition.location.country-code` | `string` | No | The two-letter country code. |
| `--definition.location.lat` | `number` | No |  |
| `--definition.location.lng` | `number` | No |  |
| `--definition.location.region` | `string` | No |  |
| `--definition.match` | `all | any` | No | Only for groups. How the group combines its nodes. `all` selects contacts that agree with all nodes. `any` selects contacts that agree with one or more nodes. The `match` property identifies a node as a group. |
| `--definition.op` | `string` | No | Only for conditions. The comparison that the condition uses. Each condition and each filter must have an operator. Each field has its own operators, for example `is`, `contains`, `greater`, or `date_within`. On some fields, the operator `any` applies no limit. |
| `--definition.schema-version` | `integer` | No | Reserved for later versions of this format. Use it only in the root group. The API accepts all values. Responses always show the current version, 2. |
| `--definition.value` | `string` | No | Only for conditions. The value that the condition compares with. Its type (string, number, boolean, or array) changes with the field and the operator. For a campaign, use its `web_id` from `/campaigns`. For a tag, use its integer tag ID. Interest groups, marketing permissions, and e-commerce stores use Mailchimp's own ID values (beta). To get one of these IDs, make a segment in Mailchimp. Then read the segment through this API and copy the ID. |
| `--definition.value-op` | `and | or` | No | Only for conditions. How the condition combines the items in `value`, for merge field conditions that accept more than one value. `or` selects contacts that agree with one or more items. `and` selects contacts that agree with all items. |
| `--name` | `string` | No | The name of the segment. |

---

### `mcapi sms-campaigns`

#### `mcapi sms-campaigns create`

Add SMS campaign

`POST /3.0/sms-campaigns`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--excluded-segments` | `integer[]` | No | The segment IDs to exclude from this campaign. |
| `--folder-id` | `string` | No | The ID of the folder to place this campaign in. |
| `--list-id` | `integer` | Yes | The numeric ID of the list to send the campaign to. |
| `--name` | `string` | Yes | The name of the campaign. |
| `--segments` | `integer[]` | No | The segment IDs to target for this campaign. |

#### `mcapi sms-campaigns create-action-cancel-send`

Cancel SMS campaign send

`POST /3.0/sms-campaigns/{sms_campaign_id}/actions/cancel-send`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sms-campaign-id` | `string` | Yes | The unique id for the SMS campaign. |

#### `mcapi sms-campaigns create-action-schedule`

Schedule SMS campaign

`POST /3.0/sms-campaigns/{sms_campaign_id}/actions/schedule`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sms-campaign-id` | `string` | Yes | The unique id for the SMS campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--schedule-time` | `string (date-time)` | Yes | The UTC date and time to schedule the campaign. |

#### `mcapi sms-campaigns create-action-send`

Send SMS campaign

`POST /3.0/sms-campaigns/{sms_campaign_id}/actions/send`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sms-campaign-id` | `string` | Yes | The unique id for the SMS campaign. |

#### `mcapi sms-campaigns delete`

Delete SMS campaign

`DELETE /3.0/sms-campaigns/{sms_campaign_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sms-campaign-id` | `string` | Yes | The unique id for the SMS campaign. |

#### `mcapi sms-campaigns get`

Get SMS campaign info

`GET /3.0/sms-campaigns/{sms_campaign_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sms-campaign-id` | `string` | Yes | The unique id for the SMS campaign. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi sms-campaigns get-content`

Get SMS campaign content

`GET /3.0/sms-campaigns/{sms_campaign_id}/content`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sms-campaign-id` | `string` | Yes | The unique id for the SMS campaign. |
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |

#### `mcapi sms-campaigns list`

List SMS campaigns

`GET /3.0/sms-campaigns`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi sms-campaigns update`

Update an SMS campaign

`PATCH /3.0/sms-campaigns/{sms_campaign_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sms-campaign-id` | `string` | Yes | The unique id for the SMS campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--excluded-segments` | `integer[]` | No | The segment IDs to exclude from this campaign. |
| `--folder-id` | `string` | No | The ID of the folder to place this campaign in. |
| `--name` | `string` | No | The name of the campaign. |
| `--segments` | `integer[]` | No | The segment IDs to target for this campaign. |

#### `mcapi sms-campaigns upsert-content`

Set SMS campaign content

`PUT /3.0/sms-campaigns/{sms_campaign_id}/content`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--sms-campaign-id` | `string` | Yes | The unique id for the SMS campaign. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--media` | `object[]` | No | Attached images or files. Limited to one item. Omitting this field or sending an empty array removes any existing media; to keep the current media while updating other fields, re-send the media array. |
| `--message-body` | `string` | Yes | The SMS message body. |

---

### `mcapi surveys`

#### `mcapi surveys create-list-survey-action-create-email`

Utilize the List ID and Survey ID to generate a Campaign that links to your survey.

`POST /3.0/lists/{list_id}/surveys/{survey_id}/actions/create-email`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--survey-id` | `string` | Yes | The ID of the survey. |

#### `mcapi surveys create-list-survey-action-publish`

Publish a survey that is in draft, unpublished, or has been previously published and edited.

`POST /3.0/lists/{list_id}/surveys/{survey_id}/actions/publish`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--survey-id` | `string` | Yes | The ID of the survey. |

#### `mcapi surveys create-list-survey-action-unpublish`

Unpublish a Survey

`POST /3.0/lists/{list_id}/surveys/{survey_id}/actions/unpublish`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--list-id` | `string` | Yes | The unique ID for the list. |
| `--survey-id` | `string` | Yes | The ID of the survey. |

---

### `mcapi template-folders`

#### `mcapi template-folders create`

Add template folder

`POST /3.0/template-folders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | Yes | The name of the folder. |

#### `mcapi template-folders delete`

Delete a specific template folder, and mark all the templates in the folder as 'unfiled'.

`DELETE /3.0/template-folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--folder-id` | `string` | Yes | The unique id for the template folder. |

#### `mcapi template-folders get`

Get information about a specific folder used to organize templates.

`GET /3.0/template-folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--folder-id` | `string` | Yes | The unique id for the template folder. |

#### `mcapi template-folders list`

List template folders

`GET /3.0/template-folders`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |

#### `mcapi template-folders update`

Update template folder

`PATCH /3.0/template-folders/{folder_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--folder-id` | `string` | Yes | The unique id for the template folder. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--name` | `string` | Yes | The name of the folder. |

---

### `mcapi templates`

#### `mcapi templates create`

Create a new template for the account. Only Classic templates are supported.

`POST /3.0/templates`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--folder-id` | `string` | No | The id of the folder the template is currently in. |
| `--html` | `string` | Yes | The raw HTML for the template. We  support the Mailchimp [Template Language](https://mailchimp.com/help/getting-started-with-mailchimps-template-language/) in any HTML code passed via the API. |
| `--name` | `string` | Yes | The name of the template. |

#### `mcapi templates delete`

Delete template

`DELETE /3.0/templates/{template_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--template-id` | `string` | Yes | The unique id for the template. |

#### `mcapi templates get`

Get template info

`GET /3.0/templates/{template_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--template-id` | `string` | Yes | The unique id for the template. |

#### `mcapi templates list`

List templates

`GET /3.0/templates`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--count` | `integer` | No | The number of records to return. Default value is 10. Maximum value is 1000 |
| `--offset` | `integer` | No | Used for [pagination](https://mailchimp.com/developer/marketing/docs/methods-parameters/#pagination), this is the number of records from a collection to skip. Default value is 0. |
| `--created-by` | `string` | No | The Mailchimp account user who created the template. |
| `--since-date-created` | `string` | No | Restrict the response to templates created after the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--before-date-created` | `string` | No | Restrict the response to templates created before the set date. Uses ISO 8601 time format: 2015-10-21T15:41:36+00:00. |
| `--type` | `string` | No | Limit results based on template type. |
| `--category` | `string` | No | Limit results based on category. |
| `--folder-id` | `string` | No | The unique folder id. |
| `--sort-field` | `date_created | date_edited | name` | No | Returns user templates sorted by the specified field. |
| `--content-type` | `html | template | multichannel` | No | Limit results based on how the template's content is put together. Only templates of type `user` can be filtered by `content_type`. If you want to retrieve saved templates created with the legacy email editor, then filter `content_type` to `template`. If you'd rather pull your saved templates for the new editor, filter to `multichannel`. For code your own templates, filter to `html`. |
| `--sort-dir` | `ASC | DESC` | No | Determines the order direction for sorted results. |

#### `mcapi templates list-default-content`

Get the sections that you can edit in a template, including each section's default content.

`GET /3.0/templates/{template_id}/default-content`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--fields` | `string[]` | No | A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation. |
| `--exclude-fields` | `string[]` | No | A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation. |
| `--template-id` | `string` | Yes | The unique id for the template. |

#### `mcapi templates update`

Update the name, HTML, or `folder_id` of an existing template.

`PATCH /3.0/templates/{template_id}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--template-id` | `string` | Yes | The unique id for the template. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--folder-id` | `string` | No | The id of the folder the template is currently in. |
| `--html` | `string` | No | The raw HTML for the template. We  support the Mailchimp [Template Language](https://mailchimp.com/help/getting-started-with-mailchimps-template-language/) in any HTML code passed via the API. |
| `--name` | `string` | No | The name of the template. |

---

### `mcapi verified-domains`

#### `mcapi verified-domains create`

Add domain to account

`POST /3.0/verified-domains`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--verification-email` | `string` | Yes | The e-mail address at the domain you want to verify. This will receive a two-factor challenge to be used in the verify action. |

#### `mcapi verified-domains create-action-verify`

Verify domain

`POST /3.0/verified-domains/{domain_name}/actions/verify`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-name` | `string` | Yes | The domain name. |
| `--json` | `JSON|-` | No | Request body as JSON (or `-` to read from stdin) |
| `--code` | `string` | Yes | The code that was sent to the email address provided when adding a new domain to verify. |

#### `mcapi verified-domains delete`

Delete domain

`DELETE /3.0/verified-domains/{domain_name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-name` | `string` | Yes | The domain name. |

#### `mcapi verified-domains get`

Get domain info

`GET /3.0/verified-domains/{domain_name}`

| Flag | Type | Required | Description |
|------|------|----------|-------------|
| `--domain-name` | `string` | Yes | The domain name. |

#### `mcapi verified-domains list`

List sending domains

`GET /3.0/verified-domains`

---

## Global flags

These flags are available on every command:

| Flag | Description |
|------|-------------|
| `--dry-run` | Print the HTTP request without sending it |
| `--params <JSON>` | Merge extra parameters as JSON |
| `--format <json\|table\|yaml\|csv>` | Output format (default: `json`) |
| `--output <PATH>` | Write binary responses to a file |
| `--base-url <URL>` | Override the API base URL |
| `--no-extract` | Print the full response body instead of only the part the command returns by default |
| `--no-retry` | Disable automatic retries, including retries on network errors |
| `-q, --quiet` | Suppress stdout on success |
| `-h, --help` | Print help |
| `-V, --version` | Print version |

Paginated commands also accept:

| Flag | Description |
|------|-------------|
| `--page-all` | Auto-paginate and stream all results |
| `--page-limit <N>` | Max pages to fetch (default: `10`) |
| `--page-delay <MS>` | Delay between page fetches in milliseconds (default: `100`) |
| `--no-pager` | Disable the pager even on interactive terminals |

Streaming commands also accept:

| Flag | Description |
|------|-------------|
| `--no-stream` | Buffer the streaming response and print it as a single value once complete |
