use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bibby::prelude::*;
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn mock_client() -> (MockServer, Bibby) {
    let server = MockServer::start().await;
    let client = Bibby::builder()
        .api_token("bb_live_test_token")
        .base_url(server.uri())
        .build()
        .expect("build mock client");
    (server, client)
}

#[test]
fn debug_redacts_api_token() {
    let client = Bibby::new("bb_live_super_secret_key").unwrap();
    let rendered = format!("{client:?}");
    assert!(!rendered.contains("bb_live_super_secret_key"));
    assert!(rendered.contains("***"));
}

#[test]
fn builder_rejects_invalid_base_url() {
    let err = Bibby::builder()
        .api_token("bb_live_test")
        .base_url("ftp://example.com")
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::InvalidConfig(_)));
}

#[test]
fn macros_build_expected_requests() {
    let mail = email! {
        to: ["ada@example.com", "grace@example.com"],
        cc: "team@example.com",
        bcc: ["audit@example.com"],
        subject: "Quarterly Report",
        html: "<p>Ready</p>",
        text: "Ready",
        reply_to: "ops@example.com",
    };
    assert_eq!(mail.to, vec!["ada@example.com", "grace@example.com"]);
    assert_eq!(mail.cc.as_deref(), Some(&["team@example.com".into()][..]));
    assert_eq!(mail.subject, "Quarterly Report");

    let ops = image_ops![
        resize(width: 800, height: 600, fit: Cover),
        crop(x: 10, y: 20, width: 300, height: 300),
        rotate(90),
        flip(Horizontal),
        grayscale,
        invert,
        blur(2.0),
        sharpen(sigma: 1.2, threshold: 4),
        brightness(10),
        contrast(5.5),
        hue(-30),
        trim(12),
        pad(top: 8, bottom: 8, color: "#ffffff"),
        background("#000000"),
        pixelate(block: 16, x: 0, y: 0, width: 100, height: 100),
    ];
    assert_eq!(ops.len(), 15);

    let pdf_req = pdf! {
        html: "<h1>{{ title }}</h1>",
        data: { "title": "Invoice #7" },
        page_size: Letter,
        landscape: true,
        margin_mm: 12.5,
        file_name: "invoice.pdf",
    };
    assert_eq!(pdf_req.page_size, Some(bibby::pdf::PageSize::Letter));
    assert_eq!(pdf_req.landscape, Some(true));
    assert_eq!(pdf_req.data, Some(json!({ "title": "Invoice #7" })));

    let ev = webhook_event!(
        "order.created",
        { "order_id": 99 },
        idempotency_key: "ord-99"
    );
    assert_eq!(ev.event_type, "order.created");
    assert_eq!(ev.payload, json!({ "order_id": 99 }));
    assert_eq!(ev.idempotency_key.as_deref(), Some("ord-99"));

    let hdrs = headers! {
        "Authorization" => vault_ref!("app", "production", "TOKEN"),
    };
    assert_eq!(
        hdrs.get("Authorization").map(String::as_str),
        Some("{{vault:app/production/TOKEN}}")
    );
}

#[test]
fn webhook_signature_verification_works() {
    let secret = "whsec_9f8a7b6c5d4e3f2a1b0c";
    let body = br#"{"event":"order.created","id":42}"#;
    let ts = 1_700_000_000;

    let sig = bibby::webhooks::sign_payload(secret, ts, body);
    assert!(bibby::webhooks::verify_signature_at(secret, &sig, body, ts + 10, 300).is_ok());

    // Tampered body fails.
    assert!(bibby::webhooks::verify_signature_at(secret, &sig, b"{}", ts + 10, 300).is_err());

    // Wrong secret fails.
    assert!(bibby::webhooks::verify_signature_at("whsec_wrong", &sig, body, ts + 10, 300).is_err());

    // Expired timestamp fails.
    assert!(bibby::webhooks::verify_signature_at(secret, &sig, body, ts + 400, 300).is_err());
}

#[tokio::test]
async fn parses_structured_api_errors() {
    let (server, client) = mock_client().await;

    Mock::given(method("GET"))
        .and(path("/geo/v1/ips/127.0.0.1"))
        .and(header("authorization", "Bearer bb_live_test_token"))
        .respond_with(
            ResponseTemplate::new(404).set_body_json(json!({ "error": "No location for IP." })),
        )
        .mount(&server)
        .await;

    let err = client.geo().lookup("127.0.0.1").await.unwrap_err();
    assert!(err.is_not_found());
    assert_eq!(err.status(), Some(404));
    assert!(err.to_string().contains("No location for IP."));
}

#[tokio::test]
async fn geo_lookup_and_random() {
    let (server, client) = mock_client().await;

    let sample = json!({
        "ip": "8.8.8.8",
        "country": { "code": "US", "name": "United States" },
        "country_flag_url": "https://bytebury.com/assets/images/flags/us.svg",
        "region": { "code": "US-CA", "name": "California" },
        "possible_regions": [],
        "city": "Mountain View",
        "city_estimated": false,
        "postal_code": "94035",
        "latitude": 37.386,
        "longitude": -122.0838,
        "connection": "hosting",
        "timezone": "America/Los_Angeles",
        "network": { "asn": 15169, "organisation": "Google LLC" },
        "risk": { "level": "low", "reasons": ["hosting"] },
        "source": "geofeed",
        "confidence": "confirmed",
        "confidence_score": 0.99,
        "map": null
    });

    Mock::given(method("GET"))
        .and(path("/geo/v1/ips/8.8.8.8"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&sample))
        .mount(&server)
        .await;

    let loc = client.geo().lookup("8.8.8.8").await.unwrap();
    assert_eq!(loc.country.code, "US");
    assert_eq!(loc.network.as_ref().unwrap().asn, 15169);
}

#[tokio::test]
async fn images_transform_and_qr() {
    let (server, client) = mock_client().await;
    let b64 = STANDARD.encode(b"fake-webp-bytes");

    Mock::given(method("POST"))
        .and(path("/images/v1/images/transform"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "format": "webp",
            "mime_type": "image/webp",
            "width": 256,
            "height": 256,
            "size_bytes": 15,
            "data": b64,
        })))
        .mount(&server)
        .await;

    let req = bibby::images::TransformRequest::new(bibby::images::ImageSource::from_bytes(b"in"))
        .operations(image_ops![resize(width: 256, height: 256, fit: Cover)])
        .format(bibby::images::ImageFormat::Webp);

    let out = client.images().transform(&req).await.unwrap();
    assert_eq!(out.width, 256);
    assert_eq!(out.decode_bytes().unwrap(), b"fake-webp-bytes");
}

#[tokio::test]
async fn pdf_render() {
    let (server, client) = mock_client().await;
    let b64 = STANDARD.encode(b"%PDF-1.7");

    Mock::given(method("POST"))
        .and(path("/pdf/v1/pdfs/render"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "mime_type": "application/pdf",
            "file_name": "invoice.pdf",
            "size_bytes": 8,
            "data": b64,
            "warnings": [],
            "uploader_file": null,
            "uploader_error": null
        })))
        .mount(&server)
        .await;

    let rendered = client
        .pdf()
        .render(&pdf! { html: "<h1>Hi</h1>", file_name: "invoice.pdf" })
        .await
        .unwrap();
    assert_eq!(rendered.file_name, "invoice.pdf");
    assert_eq!(rendered.decode_bytes().unwrap(), b"%PDF-1.7");
}

#[tokio::test]
async fn mailer_send_idempotent_and_validate() {
    let (server, client) = mock_client().await;

    Mock::given(method("POST"))
        .and(path("/mailer/v1/emails"))
        .and(header("idempotency-key", "welcome-user-1"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "to": ["ada@example.com"],
            "cc": [],
            "bcc": [],
            "subject": "Welcome",
            "attachments": [],
            "sent_at": "2026-12-04T00:00:00Z"
        })))
        .mount(&server)
        .await;

    let sent = client
        .mailer()
        .send_idempotent(
            &email! { to: "ada@example.com", subject: "Welcome", text: "Hi!" },
            "welcome-user-1",
        )
        .await
        .unwrap();
    assert_eq!(sent.subject, "Welcome");

    Mock::given(method("POST"))
        .and(path("/mailer/v1/emails/validate"))
        .and(body_json(json!({ "email": "ada@example.com" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "email": "ada@example.com",
            "normalized": "ada@example.com",
            "domain": "example.com",
            "valid": true,
            "syntax": true,
            "has_mail_server": true,
            "mx_hosts": ["mail.example.com"],
            "disposable": false,
            "role": false,
            "free_provider": false,
            "risk": { "level": "low", "reasons": [] }
        })))
        .mount(&server)
        .await;

    let check = client.mailer().validate("ada@example.com").await.unwrap();
    assert!(check.valid);
    assert_eq!(check.mx_hosts, vec!["mail.example.com"]);
}

#[tokio::test]
async fn uploader_upload_and_storage() {
    let (server, client) = mock_client().await;

    Mock::given(method("POST"))
        .and(path("/uploader/v1/files"))
        .and(query_param("name", "hello.txt"))
        .and(query_param("public", "true"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": 7,
            "name": "hello.txt",
            "content_type": "text/plain",
            "size_bytes": 5,
            "public_url": "https://api.bytebury.com/uploader/public/abc",
            "expires_at": null,
            "created_at": "2026-12-04T00:00:00Z",
            "updated_at": "2026-12-04T00:00:00Z",
            "has_thumbnail": false,
            "url": "https://bucket.example/signed",
            "url_expires_at": "2026-12-04T01:00:00Z"
        })))
        .mount(&server)
        .await;

    let uploaded = client
        .uploader()
        .upload(
            b"hello".to_vec(),
            &bibby::uploader::UploadOptions::new("hello.txt")
                .content_type("text/plain")
                .public(true),
        )
        .await
        .unwrap();
    assert_eq!(uploaded.file.id, 7);
    assert_eq!(uploaded.url, "https://bucket.example/signed");
}

#[tokio::test]
async fn cron_forms_webhooks_monitors_vault_smoke() {
    let (server, client) = mock_client().await;

    // Cron preview
    Mock::given(method("GET"))
        .and(path("/cron/v1/schedules/preview"))
        .and(query_param("schedule", "@daily"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "schedule": "0 0 * * *",
            "description": "Every day at 00:00 UTC",
            "next_runs": ["2026-12-05T00:00:00Z"]
        })))
        .mount(&server)
        .await;

    let preview = client
        .cron()
        .preview_schedule("@daily", None)
        .await
        .unwrap();
    assert_eq!(preview.next_runs.len(), 1);

    // Forms export CSV
    Mock::given(method("GET"))
        .and(path("/forms/v1/forms/3/submissions/export"))
        .respond_with(ResponseTemplate::new(200).set_body_string("id,email\n1,ada@example.com\n"))
        .mount(&server)
        .await;

    let csv = client.forms().export_submissions_csv(3).await.unwrap();
    assert!(csv.contains("ada@example.com"));

    // Webhooks publish event
    Mock::given(method("POST"))
        .and(path("/webhooks/v1/events"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({
            "event_id": "evt_123",
            "deliveries_queued": 2
        })))
        .mount(&server)
        .await;

    let published = client
        .webhooks()
        .publish_event(&webhook_event!("user.created", { "id": 1 }))
        .await
        .unwrap();
    assert_eq!(published.event_id, "evt_123");
    assert_eq!(published.deliveries_queued, 2);

    // Monitors status
    Mock::given(method("GET"))
        .and(path("/monitors/v1/status"))
        .and(query_param("days", "7"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "overall": "operational",
            "checked_at": "2026-12-04T00:00:00Z",
            "monitors": [],
            "incidents": []
        })))
        .mount(&server)
        .await;

    let status = client.monitors().status(Some(7)).await.unwrap();
    assert_eq!(status.overall, bibby::monitors::OverallStatus::Operational);

    // Vault export .env
    Mock::given(method("GET"))
        .and(path("/vault/v1/projects/5/export"))
        .and(query_param("environment", "production"))
        .and(query_param("format", "dotenv"))
        .respond_with(ResponseTemplate::new(200).set_body_string("API_KEY=secret\n"))
        .mount(&server)
        .await;

    let dotenv = client
        .vault()
        .export_dotenv(5, Some("production"))
        .await
        .unwrap();
    assert_eq!(dotenv, "API_KEY=secret\n");
}

#[tokio::test]
async fn geo_privacy_and_webhooks_archive_redaction_and_export() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/geo/v1/ips/2.16.10.1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "ip": "2.16.10.1",
            "country": { "code": "DE", "name": "Germany" },
            "country_flag_url": "https://bytebury.com/flags/de.svg",
            "region": null,
            "possible_regions": [],
            "city": "Frankfurt",
            "city_estimated": false,
            "postal_code": null,
            "latitude": 50.1109,
            "longitude": 8.6821,
            "connection": null,
            "timezone": "Europe/Berlin",
            "network": null,
            "risk": { "level": "low", "reasons": [] },
            "privacy": {
                "eu": true,
                "eea": true,
                "uk": false,
                "gdpr": true,
                "consent_model": "opt_in",
                "laws": ["gdpr"]
            },
            "source": "db_ip",
            "confidence": "likely",
            "confidence_score": 0.85,
            "map": null
        })))
        .mount(&server)
        .await;

    Mock::given(method("POST"))
        .and(path("/webhooks/v1/endpoints"))
        .and(body_json(json!({
            "name": "WORM Archive",
            "destination_type": "archive",
            "event_types": ["*"],
            "redact_pii": true,
            "redact_fields": ["custom_secret"]
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({
            "id": 7,
            "name": "WORM Archive",
            "destination_type": "archive",
            "url": "bytebury://worm-archive",
            "event_types": ["*"],
            "headers": {},
            "redact_fields": ["email", "custom_secret"],
            "secret": "whsec_test",
            "enabled": true,
            "created_at": "2026-12-10T00:00:00Z",
            "updated_at": "2026-12-10T00:00:00Z"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/webhooks/v1/events/export"))
        .and(query_param("event_type", "funbanking.*"))
        .and(query_param("format", "csv"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string("event_id,event_type\nevt_1,funbanking.auth.signed_in\n"),
        )
        .mount(&server)
        .await;

    let client = Bibby::builder()
        .api_token("bb_live_test")
        .base_url(server.uri())
        .build()
        .unwrap();

    let loc = client.geo().lookup("2.16.10.1").await.unwrap();
    let privacy = loc.privacy.expect("privacy field");
    assert!(privacy.eu && privacy.gdpr);
    assert_eq!(privacy.consent_model, bibby::geo::ConsentModel::OptIn);
    assert_eq!(privacy.laws, vec!["gdpr"]);

    let ep = client
        .webhooks()
        .create_endpoint(
            &bibby::webhooks::CreateEndpointRequest::archive("WORM Archive")
                .event_types(vec!["*".into()])
                .redact_pii(true)
                .redact_fields(vec!["custom_secret".into()]),
        )
        .await
        .unwrap();
    assert_eq!(
        ep.destination_type,
        bibby::webhooks::DestinationType::Archive
    );
    assert_eq!(ep.redact_fields, vec!["email", "custom_secret"]);

    let csv = client
        .webhooks()
        .export_events(&bibby::webhooks::ExportEventsParams {
            event_type: Some("funbanking.*".into()),
            format: Some(bibby::webhooks::ExportFormat::Csv),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(csv.contains("funbanking.auth.signed_in"));
}
