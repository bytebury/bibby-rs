//! Client and types for **Bytebury Forms** (`https://api.bytebury.com/forms/v1`).
//!
//! Create and configure HTML form backends, list and inspect submissions, delete
//! entries, and export submissions to CSV.

use serde::{Deserialize, Serialize};

use crate::client::Bibby;
use crate::error::Result;
use crate::pagination::Page;
use crate::services::geo::RiskLevel;

const PRODUCT: &str = "forms";

/// Client for **Bytebury Forms**.
///
/// Obtained via [`Bibby::forms`].
#[derive(Debug, Clone, Copy)]
pub struct FormsClient<'a> {
    client: &'a Bibby,
}

impl<'a> FormsClient<'a> {
    pub(crate) fn new(client: &'a Bibby) -> Self {
        Self { client }
    }

    /// Lists forms in your account (newest first).
    ///
    /// Calls `GET /forms/v1/forms`.
    pub async fn list(&self, params: &ListFormsParams) -> Result<Page<Form>> {
        self.client.get_json_query(PRODUCT, "forms", params).await
    }

    /// Creates a new form endpoint.
    ///
    /// Calls `POST /forms/v1/forms`.
    pub async fn create(&self, request: &CreateFormRequest) -> Result<Form> {
        self.client.post_json(PRODUCT, "forms", request).await
    }

    /// Fetches a form by ID.
    ///
    /// Calls `GET /forms/v1/forms/{id}`.
    pub async fn get(&self, id: i64) -> Result<Form> {
        self.client.get_json(PRODUCT, &format!("forms/{id}")).await
    }

    /// Updates a form's settings.
    ///
    /// Calls `PATCH /forms/v1/forms/{id}`.
    pub async fn update(&self, id: i64, changes: &UpdateFormRequest) -> Result<Form> {
        self.client
            .patch_json(PRODUCT, &format!("forms/{id}"), changes)
            .await
    }

    /// Permanently deletes a form and its submissions.
    ///
    /// Calls `DELETE /forms/v1/forms/{id}`.
    pub async fn delete(&self, id: i64) -> Result<Form> {
        self.client
            .delete_json(PRODUCT, &format!("forms/{id}"))
            .await
    }

    /// Lists submissions for a form (newest first).
    ///
    /// Calls `GET /forms/v1/forms/{id}/submissions`.
    pub async fn list_submissions(
        &self,
        form_id: i64,
        params: &ListSubmissionsParams,
    ) -> Result<Page<Submission>> {
        self.client
            .get_json_query(PRODUCT, &format!("forms/{form_id}/submissions"), params)
            .await
    }

    /// Fetches a single submission by ID.
    ///
    /// Calls `GET /forms/v1/forms/{form_id}/submissions/{submission_id}`.
    pub async fn get_submission(&self, form_id: i64, submission_id: i64) -> Result<Submission> {
        self.client
            .get_json(
                PRODUCT,
                &format!("forms/{form_id}/submissions/{submission_id}"),
            )
            .await
    }

    /// Permanently deletes a submission.
    ///
    /// Calls `DELETE /forms/v1/forms/{form_id}/submissions/{submission_id}`.
    pub async fn delete_submission(&self, form_id: i64, submission_id: i64) -> Result<Submission> {
        self.client
            .delete_json(
                PRODUCT,
                &format!("forms/{form_id}/submissions/{submission_id}"),
            )
            .await
    }

    /// Exports up to the newest 10,000 submissions for a form as CSV text.
    ///
    /// Calls `GET /forms/v1/forms/{form_id}/submissions/export`.
    pub async fn export_submissions_csv(&self, form_id: i64) -> Result<String> {
        self.client
            .get_text(PRODUCT, &format!("forms/{form_id}/submissions/export"))
            .await
    }
}

/// Query parameters for [`FormsClient::list`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListFormsParams {
    /// Substring search query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// 1-based page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Items per page (`1..=100`, default `25`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Query parameters for [`FormsClient::list_submissions`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListSubmissionsParams {
    /// Substring search query across submission fields.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub q: Option<String>,
    /// 1-based page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<i64>,
    /// Items per page (`1..=100`, default `25`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

/// Request body for [`FormsClient::create`].
#[derive(Debug, Clone, Serialize)]
pub struct CreateFormRequest {
    /// Form name (max 100 chars).
    pub name: String,
    /// Allowed submission origins (max 20; empty allows any origin).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_origins: Option<Vec<String>>,
    /// URL to redirect browsers to after submission.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    /// Send email notifications on new submissions (default `true`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify: Option<bool>,
    /// Cloudflare Turnstile secret key (never returned in responses).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turnstile_secret: Option<String>,
    /// Reject submissions with high-risk email addresses (default `false`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_high_risk_emails: Option<bool>,
    /// Whether the form accepts submissions (default `true`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// ISO 3166-1 alpha-2 country codes blocked from submitting.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_countries: Option<Vec<String>>,
    /// Optional auto-reply email subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_reply_subject: Option<String>,
    /// Optional auto-reply email body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_reply_body: Option<String>,
}

impl CreateFormRequest {
    /// Creates a new form request with the given `name`.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            allowed_origins: None,
            redirect_url: None,
            notify: None,
            turnstile_secret: None,
            block_high_risk_emails: None,
            enabled: None,
            blocked_countries: None,
            auto_reply_subject: None,
            auto_reply_body: None,
        }
    }

    /// Sets allowed submission origins.
    pub fn allowed_origins(mut self, origins: Vec<String>) -> Self {
        self.allowed_origins = Some(origins);
        self
    }

    /// Sets the post-submission redirect URL.
    pub fn redirect_url(mut self, url: impl Into<String>) -> Self {
        self.redirect_url = Some(url.into());
        self
    }

    /// Enables or disables email notifications.
    pub fn notify(mut self, notify: bool) -> Self {
        self.notify = Some(notify);
        self
    }

    /// Enables or disables high-risk email blocking.
    pub fn block_high_risk_emails(mut self, block: bool) -> Self {
        self.block_high_risk_emails = Some(block);
        self
    }
}

/// Request body for [`FormsClient::update`]. Omitted fields remain unchanged.
#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateFormRequest {
    /// Updated form name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Replaces the allowed origins list.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_origins: Option<Vec<String>>,
    /// Updated redirect URL (`""` resets to Bytebury's thank-you page).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub redirect_url: Option<String>,
    /// Enable or disable notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify: Option<bool>,
    /// Updated Turnstile secret (`""` disables Turnstile).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub turnstile_secret: Option<String>,
    /// Enable or disable high-risk email blocking.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub block_high_risk_emails: Option<bool>,
    /// Enable or pause the form.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    /// Replaces blocked ISO country codes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_countries: Option<Vec<String>>,
    /// Updated auto-reply subject.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_reply_subject: Option<String>,
    /// Updated auto-reply body.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_reply_body: Option<String>,
}

/// A form endpoint in Bytebury Forms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Form {
    /// Internal form ID.
    pub id: i64,
    /// Public submission identifier (e.g. `"frm_8k2j4m9q7x1v3c5n6b0z"`).
    pub public_id: String,
    /// Display name.
    pub name: String,
    /// Allowed submission origins.
    #[serde(default)]
    pub allowed_origins: Vec<String>,
    /// Optional redirect URL after submission.
    pub redirect_url: Option<String>,
    /// Whether email notifications are enabled.
    pub notify: bool,
    /// Whether Cloudflare Turnstile verification is configured.
    pub turnstile: bool,
    /// Whether high-risk emails are blocked.
    pub block_high_risk_emails: bool,
    /// Whether the form is accepting submissions.
    pub enabled: bool,
    /// Total number of stored submissions.
    pub submission_count: i64,
    /// RFC 3339 timestamp of the latest submission, if any.
    pub last_submission_at: Option<String>,
    /// RFC 3339 creation timestamp.
    pub created_at: String,
    /// RFC 3339 last-update timestamp.
    pub updated_at: String,
    /// Blocked ISO 3166-1 alpha-2 country codes.
    #[serde(default)]
    pub blocked_countries: Vec<String>,
    /// Auto-reply email subject, if configured.
    #[serde(default)]
    pub auto_reply_subject: Option<String>,
    /// Auto-reply email body, if configured.
    #[serde(default)]
    pub auto_reply_body: Option<String>,
}

impl Form {
    /// Returns the public HTML form `action` URL (`https://api.bytebury.com/forms/f/{public_id}`).
    pub fn submit_url(&self) -> String {
        format!("https://api.bytebury.com/forms/f/{}", self.public_id)
    }
}

/// A single key/value field in a [`Submission`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormField {
    /// HTML input field name.
    pub name: String,
    /// Submitted value.
    pub value: String,
}

/// A file uploaded with a [`Submission`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmittedFile {
    /// HTML file input field name.
    pub field: String,
    /// Original filename.
    pub name: String,
    /// MIME content type.
    pub content_type: String,
    /// File size in bytes.
    pub size_bytes: i64,
    /// Corresponding Bytebury Uploader file ID.
    pub file_id: String,
}

/// A single form submission.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Submission {
    /// Submission ID.
    pub id: i64,
    /// Parent form ID.
    pub form_id: i64,
    /// Submitted form fields.
    #[serde(default)]
    pub fields: Vec<FormField>,
    /// Uploaded files attached to this submission.
    #[serde(default)]
    pub files: Vec<SubmittedFile>,
    /// Detected submitter email address, if present.
    pub email: Option<String>,
    /// Risk tier of the submitter's email, if evaluated.
    pub email_risk: Option<RiskLevel>,
    /// RFC 3339 submission timestamp.
    pub created_at: String,
    /// Submitter's ISO country code, if geolocated.
    #[serde(default)]
    pub country_code: Option<String>,
    /// Submitter's country name, if geolocated.
    #[serde(default)]
    pub country_name: Option<String>,
    /// Submitter's region name, if geolocated.
    #[serde(default)]
    pub region_name: Option<String>,
    /// Submitter's city name, if geolocated.
    #[serde(default)]
    pub city_name: Option<String>,
}
