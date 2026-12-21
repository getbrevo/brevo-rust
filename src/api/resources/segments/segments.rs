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

    /// Returns the segments in your account, newest first by default. This endpoint returns metadata only: ID, name, folder, creation date, and last update date. To get a segment’s contact count and definition, use [Get segment details](https://developers.brevo.com/reference/get-segment).
    ///
    /// # Arguments
    ///
    /// * `segment_folder_id` - One folder id (24 hexadecimal characters). Returns only that folder's segments, and `count` is the filtered total. The default folder also returns segments without a folder or whose folder was deleted, as they are shown in it. An id that matches no folder returns 200 with an empty list; an empty or malformed value returns 400 invalid_parameter.
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .list_segments(
    ///             &ListSegmentsQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_segments(
        &self,
        request: &ListSegmentsQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SegmentList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "segments",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .int("offset", request.offset.clone())
                    .serialize("sort", request.sort.clone())
                    .string("segmentFolderId", request.segment_folder_id.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Create a segment from a definition, the rules that decide which contacts belong to it. The response returns the `id` of the new segment.
    ///
    /// Brevo counts the contacts in the background, so the response does not include the contact count or `countStatus`. To follow the count, use the new `id` with [Get segment details](https://developers.brevo.com/reference/get-segment). `countStatus` is `inProgress` right after creation, then `computed` once the count is ready.
    ///
    /// After a `504`, the segment may already exist, and a second create with the same name returns `duplicate_parameter`. Check [Get all segments](https://developers.brevo.com/reference/list-segments) before you try again.
    ///
    /// The request body has these fields:
    ///
    /// | Field | Required | Description |
    /// |---|---|---|
    /// | `name` | Yes | Length: 1 to 50 characters. Must be unique in the account, ignoring case. |
    /// | `segmentFolderId` | No | The folder to create the segment in, from [Get all segment folders](https://developers.brevo.com/reference/list-segment-folders). Defaults to the default folder. |
    /// | `definition` | Yes | The rules that decide which contacts are in the segment: a list of groups (`matchAny`), each with a list of conditions (`matchAll`). |
    ///
    /// To learn about the conditions, filters, and timeframes that a definition supports, with examples, see [Manage segments with the API](https://developers.brevo.com/docs/manage-segments-with-the-api).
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
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .create_segment(
    ///             &SegmentCreate {
    ///                 name: SegmentName("First name starts with Jo or Ja".to_string()),
    ///                 definition: SegmentDefinition {
    ///                     match_any: vec![MatchAllGroup {
    ///                         match_all: vec![Condition::ContactAttribute {
    ///                             data: ContactAttributeCondition {
    ///                                 attribute: "FIRSTNAME".to_string(),
    ///                                 filter: Filter::Text {
    ///                                     data: FilterText {
    ///                                         operator: TextValueOperator::Equals,
    ///                                         values: None,
    ///                                     },
    ///                                 },
    ///                             },
    ///                         }],
    ///                         ..Default::default()
    ///                     }],
    ///                     ..Default::default()
    ///                 },
    ///                 segment_folder_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn create_segment(
        &self,
        request: &SegmentCreate,
        options: Option<RequestOptions>,
    ) -> Result<SegmentCreated, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "segments",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get the folders of your account, with the number of segments in each. Use a folder `id` as `segmentFolderId` to create a segment in it, move a segment to it, or list its segments.
    ///
    /// If the account has no default folder yet, this request creates it, named `My Segments`, as the Brevo app does. Folders cannot be created, renamed, or deleted through the API yet.
    ///
    /// # Arguments
    ///
    /// * `limit` - Number of folders per page
    /// * `offset` - Index of the first folder of the page
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// JSON response from the API
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .list_segment_folders(
    ///             &ListSegmentFoldersQueryRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn list_segment_folders(
        &self,
        request: &ListSegmentFoldersQueryRequest,
        options: Option<RequestOptions>,
    ) -> Result<SegmentFolderList, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                "segments/folders",
                None,
                QueryBuilder::new()
                    .int("limit", request.limit.clone())
                    .int("offset", request.offset.clone())
                    .serialize("sort", request.sort.clone())
                    .build(),
                options,
            )
            .await
    }

    /// Get the details of one segment: its name, folder, contact count, and rules. If the segment uses a condition built only in the Brevo app, the response does not include `definition`.
    ///
    /// `countStatus` is `computed`, `inProgress`, or `unavailable`. Brevo refreshes a missing or outdated count (older than 6 hours) in the background, so `inProgress` can appear together with the last known `contactCount`.
    ///
    /// To list the contacts of the segment, use [Get all the contacts](https://developers.brevo.com/reference/get-contacts) with the `segmentId` parameter.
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
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client.segments.get_segment(1000000, None).await;
    /// }
    /// ```
    pub async fn get_segment(
        &self,
        segment_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<SegmentDetail, ApiError> {
        self.http_client
            .execute_request(
                Method::GET,
                &format!("segments/{}", segment_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Replace the name and the whole definition of a segment. `name` and `definition` are required. Conditions that cannot be expressed with this API, for example ones built only in the Brevo app, are discarded.
    ///
    /// The segment stays in its folder unless you send `segmentFolderId`. Brevo recalculates the contact count.
    ///
    /// To change only the name or the folder, use [Update segment name or folder](https://developers.brevo.com/reference/update-segment-metadata).
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .replace_segment(
    ///             1000000,
    ///             &SegmentReplace {
    ///                 name: SegmentName("First name starts with Jo or Ja".to_string()),
    ///                 definition: SegmentDefinition {
    ///                     match_any: vec![MatchAllGroup {
    ///                         match_all: vec![Condition::ContactAttribute {
    ///                             data: ContactAttributeCondition {
    ///                                 attribute: "FIRSTNAME".to_string(),
    ///                                 filter: Filter::Text {
    ///                                     data: FilterText {
    ///                                         operator: TextValueOperator::Equals,
    ///                                         values: None,
    ///                                     },
    ///                                 },
    ///                             },
    ///                         }],
    ///                         ..Default::default()
    ///                     }],
    ///                     ..Default::default()
    ///                 },
    ///                 segment_folder_id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn replace_segment(
        &self,
        segment_id: i64,
        request: &SegmentReplace,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                &format!("segments/{}", segment_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Delete a segment permanently. This cannot be undone. Only the segment is deleted: its contacts are not deleted and stay in your account.
    ///
    /// Brevo does not check whether other segments, campaigns, or automations use the segment, and does not change them. A segment that is in use is still deleted, so review where it is used before you delete it.
    ///
    /// A delete is never refused because the segment is in use. It fails only for an invalid `segmentId` (`400`), a missing or invalid API key (`401`), a segment that does not exist (`404`), the rate limit (`429`), or a server error or timeout (`500`, `504`).
    ///
    /// After a `504`, the segment may already be deleted. If you try again and get `404`, the first request succeeded.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client.segments.delete_segment(1000000, None).await;
    /// }
    /// ```
    pub async fn delete_segment(
        &self,
        segment_id: i64,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::DELETE,
                &format!("segments/{}", segment_id),
                None,
                None,
                options,
            )
            .await
    }

    /// Rename a segment, move it to another folder, or do both. Both `name` and `segmentFolderId` are optional, but at least one is required. This endpoint never changes the definition. To change the definition, use [Replace a segment](https://developers.brevo.com/reference/replace-segment).
    ///
    /// A request that changes nothing returns `204` and saves nothing.
    ///
    /// # Arguments
    ///
    /// * `options` - Additional request options such as headers, timeout, etc.
    ///
    /// # Returns
    ///
    /// Empty response
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use brevo_rust::prelude::*;
    ///
    /// #[tokio::main]
    /// async fn main() {
    ///     let config = ClientConfig {
    ///         api_key: Some("<value>".to_string()),
    ///         ..Default::default()
    ///     };
    ///     let client = BrevoClient::new(config).expect("Failed to build client");
    ///     client
    ///         .segments
    ///         .update_segment_metadata(
    ///             1000000,
    ///             &SegmentPatch {
    ///                 name: Some(SegmentName("Buyers (October)".to_string())),
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_segment_metadata(
        &self,
        segment_id: i64,
        request: &SegmentPatch,
        options: Option<RequestOptions>,
    ) -> Result<(), ApiError> {
        self.http_client
            .execute_request(
                Method::PATCH,
                &format!("segments/{}", segment_id),
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
