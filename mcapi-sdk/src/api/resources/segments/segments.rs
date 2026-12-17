use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, QueryBuilder, RequestOptions};
use reqwest::Method;

pub struct SegmentsClient {
    pub http_client: HttpClient,
}

impl SegmentsClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Get the segments of a list. The response contains only metadata. It includes advanced segments and read-only segments that other Mailchimp tools made, for example Google Analytics segments and segments from the AI segment builder. The `read_only` property of each segment shows if you can update it.
    ///
    /// # Arguments
    ///
    /// * `fields` - A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation.
    /// * `exclude_fields` - A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation.
    /// * `count` - The number of segments to return. The default is 10. Use a whole number from 1 to 1000. If you use a different value, the API returns a 400 error. The API does not change the value.
    /// * `cursor` - To get the next page of segments, set `cursor` to the `next_cursor` value from the previous response. Do not make or change a cursor value. If you do, pagination can stop without notice. To get the first page, do not include `cursor`. If a response does not contain `next_cursor`, there are no more pages. If segments are created or deleted while you get the pages, the response can skip or repeat a segment.
    /// * `list_id` - The unique ID of the list to get segments from.
    /// * `sort_field` - The field to sort the segments by.
    /// * `sort_dir` - The sort direction. The default is DESC. Use ASC or DESC. The value is not case-sensitive. If you use a different value, the API returns a 400 error.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .get_segment_list(
    ///             &GetSegmentListQueryRequest {
    ///                 list_id: "list_id".to_string(),
    ///                 fields: vec![],
    ///                 exclude_fields: vec![],
    ///                 count: None,
    ///                 cursor: None,
    ///                 sort_field: None,
    ///                 sort_dir: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_segment_list(
        &self,
        request: &GetSegmentListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetSegmentListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "3.0/segments",
                None,
                QueryBuilder::new()
                    .string("fields", {
                        let joined = request
                            .fields
                            .iter()
                            .flatten()
                            .map(|value| value.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        if joined.is_empty() {
                            None
                        } else {
                            Some(joined)
                        }
                    })
                    .string("exclude_fields", {
                        let joined = request
                            .exclude_fields
                            .iter()
                            .flatten()
                            .map(|value| value.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        if joined.is_empty() {
                            None
                        } else {
                            Some(joined)
                        }
                    })
                    .int("count", request.count.clone())
                    .string("cursor", request.cursor.clone())
                    .string("list_id", request.list_id.clone())
                    .serialize("sort_field", request.sort_field.clone())
                    .serialize("sort_dir", request.sort_dir.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create an advanced segment from a segment definition. The account's plan must include advanced segmentation. If it does not, the API returns a 403 error.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .create_segment(
    ///             &CreateSegmentRequest {
    ///                 definition: SegmentDefinition {
    ///                     conditions: vec![HashMap::from([
    ///                         ("field".to_string(), serde_json::json!("merge0")),
    ///                         ("op".to_string(), serde_json::json!("contains")),
    ///                         ("value".to_string(), serde_json::json!(["yahoo.com"])),
    ///                     ])],
    ///                     contacts: Some(SegmentDefinitionContacts {
    ///                         email: Some(SegmentDefinitionContactsEmail {
    ///                             marketing: Some(vec![SegmentDefinitionContactsEmailMarketingItem {
    ///                                 sendable: true,
    ///                                 ..Default::default()
    ///                             }]),
    ///                             ..Default::default()
    ///                         }),
    ///                         ..Default::default()
    ///                     }),
    ///                     extra: None,
    ///                     field: None,
    ///                     filters: None,
    ///                     location: None,
    ///                     r#match: SegmentDefinitionMatch::All,
    ///                     op: None,
    ///                     schema_version: Some(2),
    ///                     value: None,
    ///                     value_op: None,
    ///                 },
    ///                 list_id: "a1b2c3d4e5".to_string(),
    ///                 name: "Example Segment".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_segment(
        &self,
        request: &CreateSegmentRequest,
        options: Option<RequestOptions>,
    ) -> Result<CreateSegmentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "3.0/segments",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get the metadata of a segment. If the segment is not read-only, the response also contains its definition. Read-only segments do not have a definition.
    ///
    /// # Arguments
    ///
    /// * `segment_id` - The unique id for the segment.
    /// * `fields` - A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation.
    /// * `exclude_fields` - A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .get_segment(
    ///             &"segment_id".to_string(),
    ///             &SegmentsGetSegmentQueryRequest {
    ///                 fields: vec![],
    ///                 exclude_fields: vec![],
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_segment(
        &self,
        segment_id: &str,
        request: &SegmentsGetSegmentQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetSegmentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("3.0/segments/{}", segment_id),
                None,
                QueryBuilder::new()
                    .string("fields", {
                        let joined = request
                            .fields
                            .iter()
                            .flatten()
                            .map(|value| value.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        if joined.is_empty() {
                            None
                        } else {
                            Some(joined)
                        }
                    })
                    .string("exclude_fields", {
                        let joined = request
                            .exclude_fields
                            .iter()
                            .flatten()
                            .map(|value| value.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        if joined.is_empty() {
                            None
                        } else {
                            Some(joined)
                        }
                    })
                    .build(),
                options,
            )
            .await
    }

    /// Delete an advanced segment. You cannot delete a read-only segment.
    ///
    /// # Arguments
    ///
    /// * `segment_id` - The unique id for the segment.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .delete_segment(&"segment_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn delete_segment(
        &self,
        segment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("3.0/segments/{}", segment_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Update the name, the definition, or both of an advanced segment. You cannot update a read-only segment. The account's plan must include advanced segmentation. If it does not, the API returns a 403 error. You cannot change `list_id` or `read_only`. If a request includes one of them, the API returns a 400 error.
    ///
    /// # Arguments
    ///
    /// * `segment_id` - The unique id for the segment.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .update_segment(
    ///             &"segment_id".to_string(),
    ///             &UpdateSegmentRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_segment(
        &self,
        segment_id: &str,
        request: &UpdateSegmentRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateSegmentResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("3.0/segments/{}", segment_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Start a snapshot of the members of a segment. The API makes the snapshot in the background. Use Get Segment Snapshot to see its status. To snapshot an advanced segment, the account's plan must include advanced segmentation. If it does not, the API returns a 403 error. Other types of segment do not need advanced segmentation.
    ///
    /// # Arguments
    ///
    /// * `segment_id` - The unique id for the segment.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .create_segment_snapshot(&"segment_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn create_segment_snapshot(
        &self,
        segment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<CreateSegmentSnapshotResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                &format!("3.0/segments/{}/snapshots", segment_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Get the status of a segment snapshot.
    ///
    /// # Arguments
    ///
    /// * `segment_id` - The unique id for the segment.
    /// * `snapshot_id` - The unique id for the snapshot.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .get_segment_snapshot(&"segment_id".to_string(), &"snapshot_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_segment_snapshot(
        &self,
        segment_id: &str,
        snapshot_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetSegmentSnapshotResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("3.0/segments/{}/snapshots/{}", segment_id, snapshot_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Get the contact IDs of the members in a segment snapshot, one page at a time.
    ///
    /// # Arguments
    ///
    /// * `segment_id` - The unique id for the segment.
    /// * `snapshot_id` - The unique id for the snapshot.
    /// * `fields` - A comma-separated list of fields to return. Reference parameters of sub-objects with dot notation.
    /// * `exclude_fields` - A comma-separated list of fields to exclude. Reference parameters of sub-objects with dot notation.
    /// * `count` - The number of records to return. Default value is 10. Maximum value is 1000
    /// * `limit` - The number of members to return in one page. The default is 1000. The maximum is 100000.
    /// * `cursor` - Paginate through a collection of records by setting the `cursor` parameter to a `next_cursor` attribute returned by a previous request. Default value fetches the first "page" of results.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .get_segment_snapshot_contact_id_list(
    ///             &"segment_id".to_string(),
    ///             &"snapshot_id".to_string(),
    ///             &GetSegmentSnapshotContactIdListQueryRequest {
    ///                 fields: vec![],
    ///                 exclude_fields: vec![],
    ///                 count: None,
    ///                 limit: None,
    ///                 cursor: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn get_segment_snapshot_contact_id_list(
        &self,
        segment_id: &str,
        snapshot_id: &str,
        request: &GetSegmentSnapshotContactIdListQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<GetSegmentSnapshotContactIdListResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!(
                    "3.0/segments/{}/snapshots/{}/members",
                    segment_id, snapshot_id
                ),
                None,
                QueryBuilder::new()
                    .string("fields", {
                        let joined = request
                            .fields
                            .iter()
                            .flatten()
                            .map(|value| value.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        if joined.is_empty() {
                            None
                        } else {
                            Some(joined)
                        }
                    })
                    .string("exclude_fields", {
                        let joined = request
                            .exclude_fields
                            .iter()
                            .flatten()
                            .map(|value| value.to_string())
                            .collect::<Vec<_>>()
                            .join(",");
                        if joined.is_empty() {
                            None
                        } else {
                            Some(joined)
                        }
                    })
                    .int("count", request.count.clone())
                    .int("limit", request.limit.clone())
                    .string("cursor", request.cursor.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Get the current number of members in a segment. If there is no recent count, the API calculates a new count. The request waits until the count is complete.
    ///
    /// # Arguments
    ///
    /// * `segment_id` - The unique id for the segment.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use mcapi_sdk::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         token: Some("<token>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = McapiClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .get_segment_count(&"segment_id".to_string(), None)
    ///         .await;
    /// }
    /// ```
    pub async fn get_segment_count(
        &self,
        segment_id: &str,
        options: Option<RequestOptions>,
    ) -> Result<GetSegmentCountResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("3.0/segments/{}/count", segment_id),
                None,
                None,
                options,
            )
            .await
    }
}
