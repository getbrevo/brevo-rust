use crate::api::*;
use crate::{ApiError, ClientConfig, HttpClient, RequestOptions};
use reqwest::Method;

pub struct BrandingClient {
    pub http_client: HttpClient,
}

impl BrandingClient {
    pub fn new(config: ClientConfig) -> Result<Self, ApiError> {
        Ok(Self {
            http_client: HttpClient::new(config.clone())?,
        })
    }

    /// Save the website the account's brand kit belongs to. This only stores the website on the brand kit; it does not change the organization's own website and does not look anything up. To get a brand kit suggestion from a website, use `POST /branding/brand-fetch`.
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
    ///         .branding
    ///         .update_brand_website(
    ///             &UpdateBrandWebsiteRequest {
    ///                 website: "acme.com".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_brand_website(
        &self,
        request: &UpdateBrandWebsiteRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateBrandWebsiteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::PUT,
                "branding/account/website",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Get the account's brand kit (logo, colors, fonts and social links) and its website. Read it before building an email so the email uses the account's real logo, colors and fonts, and before changing the kit with `POST /branding/brand`.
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
    ///     client.branding.get_brand(None).await;
    /// }
    /// ```
    pub async fn get_brand(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<GetBrandResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "branding/brand", None, None, options)
            .await
    }

    /// Save the account's brand kit. This overwrites what is stored and refreshes the thumbnails of branded templates. Read the current kit first with `GET /branding/brand`. To change one part (for example only the colors), send that part with `partialUpdateField`. Never send a partial kit without `partialUpdateField`: everything left out would be erased.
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
    ///         .branding
    ///         .update_brand(
    ///             &UpdateBrandRequest {
    ///                 ..Default::default()
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn update_brand(
        &self,
        request: &UpdateBrandRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpdateBrandResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "branding/brand",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// Look up a website and suggest a brand kit (logo, colors, fonts, social links). Nothing is saved: save the suggestion you want to keep with `POST /branding/brand`. Each new domain uses one of the account's limited lookups (about 5 per 7 days), so do not retry or try variants of the domain.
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
    ///         .branding
    ///         .fetch_brand_from_website(
    ///             &FetchBrandFromWebsiteRequest {
    ///                 website: "acme.com".to_string(),
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn fetch_brand_from_website(
        &self,
        request: &FetchBrandFromWebsiteRequest,
        options: Option<RequestOptions>,
    ) -> Result<FetchBrandFromWebsiteResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "branding/brand-fetch",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }

    /// List the account's custom social icons. Their `id` is what a `custom-icon` social link in the brand kit refers to.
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
    ///     client.branding.get_social_icons(None).await;
    /// }
    /// ```
    pub async fn get_social_icons(
        &self,
        options: Option<RequestOptions>,
    ) -> Result<GetSocialIconsResponse, ApiError> {
        self.http_client
            .execute_request(Method::GET, "branding/social-icons", None, None, options)
            .await
    }

    /// Add a custom social icon to the account, or update one when `id` is given. To show it in emails, add a `custom-icon` social link with its `id` through `POST /branding/brand`.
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
    ///         .branding
    ///         .upsert_social_icon(
    ///             &UpsertSocialIconRequest {
    ///                 title: "Community forum".to_string(),
    ///                 thumbnail_url: "https://img.mailinblue.com/1234/images/forum.png".to_string(),
    ///                 id: None,
    ///             },
    ///             None,
    ///         )
    ///         .await;
    /// }
    /// ```
    pub async fn upsert_social_icon(
        &self,
        request: &UpsertSocialIconRequest,
        options: Option<RequestOptions>,
    ) -> Result<UpsertSocialIconResponse, ApiError> {
        self.http_client
            .execute_request(
                Method::POST,
                "branding/social-icons",
                Some(serde_json::to_value(request).map_err(ApiError::Serialization)?),
                None,
                options,
            )
            .await
    }
}
