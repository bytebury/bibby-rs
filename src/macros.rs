//! Ergonomic declarative macros for building Bytebury SDK requests.

/// Builds a [`BTreeMap<String, String>`](std::collections::BTreeMap) of HTTP
/// headers for Cron jobs, Webhook endpoints, and Uptime monitors.
///
/// # Example
///
/// ```
/// let h = bibby::headers! {
///     "Authorization" => bibby::vault_ref!("my-app", "production", "API_KEY"),
///     "X-Source" => "bytebury-cron",
/// };
/// assert_eq!(h.get("X-Source").map(String::as_str), Some("bytebury-cron"));
/// assert_eq!(
///     h.get("Authorization").map(String::as_str),
///     Some("{{vault:my-app/production/API_KEY}}")
/// );
/// ```
#[macro_export]
macro_rules! headers {
    () => {
        ::std::collections::BTreeMap::<::std::string::String, ::std::string::String>::new()
    };
    ($($key:expr => $value:expr),+ $(,)?) => {{
        let mut map = ::std::collections::BTreeMap::<::std::string::String, ::std::string::String>::new();
        $(
            map.insert(::std::string::String::from($key), ::std::string::String::from($value));
        )+
        map
    }};
}

/// Formats a Bytebury Vault secret placeholder (`{{vault:project/environment/KEY}}`)
/// for use inside Cron, Webhook, and Monitor headers.
///
/// # Example
///
/// ```
/// let placeholder = bibby::vault_ref!("billing", "production", "STRIPE_KEY");
/// assert_eq!(placeholder, "{{vault:billing/production/STRIPE_KEY}}");
/// ```
#[macro_export]
macro_rules! vault_ref {
    ($project:expr, $environment:expr, $key:expr) => {
        ::std::format!("{{{{vault:{}/{}/{}}}}}", $project, $environment, $key)
    };
}

/// Builds a [`SendEmailRequest`](crate::mailer::SendEmailRequest) with concise syntax.
///
/// Supports `to`, `cc`, `bcc` (either a single address string or an array `[...]`),
/// `subject`, `text`, `html`, `reply_to`, and `attachments`.
///
/// # Example
///
/// ```
/// let req = bibby::email! {
///     to: ["ada@example.com", "grace@example.com"],
///     cc: "team@example.com",
///     subject: "Hello from Bibby",
///     html: "<h1>Welcome!</h1>",
///     text: "Welcome!",
///     reply_to: "support@example.com",
/// };
///
/// assert_eq!(req.to.len(), 2);
/// assert_eq!(req.subject, "Hello from Bibby");
/// ```
#[macro_export]
macro_rules! email {
    ($($field:ident : $value:tt),+ $(,)?) => {{
        let mut req = $crate::mailer::SendEmailRequest::default();
        $(
            $crate::__bibby_email_field!(req, $field : $value);
        )+
        req
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bibby_email_field {
    ($req:ident, to : [$($addr:expr),* $(,)?]) => {
        $req.to = ::std::vec![$(::std::string::String::from($addr)),*];
    };
    ($req:ident, to : $addr:expr) => {
        $req.to = ::std::vec![::std::string::String::from($addr)];
    };
    ($req:ident, cc : [$($addr:expr),* $(,)?]) => {
        $req.cc = ::std::option::Option::Some(::std::vec![$(::std::string::String::from($addr)),*]);
    };
    ($req:ident, cc : $addr:expr) => {
        $req.cc = ::std::option::Option::Some(::std::vec![::std::string::String::from($addr)]);
    };
    ($req:ident, bcc : [$($addr:expr),* $(,)?]) => {
        $req.bcc = ::std::option::Option::Some(::std::vec![$(::std::string::String::from($addr)),*]);
    };
    ($req:ident, bcc : $addr:expr) => {
        $req.bcc = ::std::option::Option::Some(::std::vec![::std::string::String::from($addr)]);
    };
    ($req:ident, subject : $val:expr) => {
        $req.subject = ::std::string::String::from($val);
    };
    ($req:ident, text : $val:expr) => {
        $req.text = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, html : $val:expr) => {
        $req.html = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, reply_to : $val:expr) => {
        $req.reply_to = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, attachments : [$($att:expr),* $(,)?]) => {
        $req.attachments = ::std::option::Option::Some(::std::vec![$($att),*]);
    };
    ($req:ident, attachments : $val:expr) => {
        $req.attachments = ::std::option::Option::Some($val);
    };
}

/// Builds a [`Vec<Operation>`](crate::images::Operation) pipeline for Bytebury Images.
///
/// # Supported operations
///
/// - `resize(width: 800, height: 600, fit: Cover)` (any subset of `width`, `height`, `fit`)
/// - `crop(x: 0, y: 0, width: 400, height: 400)`
/// - `rotate(90)` (`90`, `180`, `270`, or `-90`)
/// - `flip(Horizontal)` or `flip(Vertical)`
/// - `grayscale`
/// - `invert`
/// - `blur(2.5)`
/// - `sharpen` or `sharpen(sigma: 1.5, threshold: 4)`
/// - `brightness(15)`
/// - `contrast(10.0)`
/// - `hue(90)`
/// - `trim` or `trim(16)`
/// - `pad(top: 10, right: 10, bottom: 10, left: 10, color: "#ffffff")` (any subset)
/// - `background("#ffffff")`
/// - `pixelate(block: 12)` or `pixelate(block: 12, x: 10, y: 10, width: 100, height: 100)`
///
/// # Example
///
/// ```
/// let ops = bibby::image_ops![
///     resize(width: 800, height: 600, fit: Cover),
///     grayscale,
///     blur(1.5),
///     pad(top: 16, bottom: 16, color: "#ffffff"),
/// ];
/// assert_eq!(ops.len(), 4);
/// ```
#[macro_export]
macro_rules! image_ops {
    () => {
        ::std::vec::Vec::<$crate::images::Operation>::new()
    };
    ($($op:ident $(($($args:tt)*))?),+ $(,)?) => {{
        ::std::vec![
            $(
                $crate::__bibby_image_op!($op $(($($args)*))?)
            ),+
        ]
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bibby_image_op {
    (grayscale) => {
        $crate::images::Operation::Grayscale
    };
    (invert) => {
        $crate::images::Operation::Invert
    };
    (blur($sigma:expr)) => {
        $crate::images::Operation::Blur { sigma: $sigma }
    };
    (rotate($degrees:expr)) => {
        $crate::images::Operation::Rotate { degrees: $degrees }
    };
    (flip($dir:ident)) => {
        $crate::images::Operation::Flip {
            direction: $crate::images::FlipDirection::$dir,
        }
    };
    (brightness($amount:expr)) => {
        $crate::images::Operation::Brightness { amount: $amount }
    };
    (contrast($amount:expr)) => {
        $crate::images::Operation::Contrast { amount: $amount }
    };
    (hue($degrees:expr)) => {
        $crate::images::Operation::Hue { degrees: $degrees }
    };
    (trim) => {
        $crate::images::Operation::Trim {
            tolerance: ::std::option::Option::None,
        }
    };
    (trim($tolerance:expr)) => {
        $crate::images::Operation::Trim {
            tolerance: ::std::option::Option::Some($tolerance),
        }
    };
    (background($color:expr)) => {
        $crate::images::Operation::Background {
            color: ::std::string::String::from($color),
        }
    };
    (sharpen) => {
        $crate::images::Operation::Sharpen {
            sigma: ::std::option::Option::None,
            threshold: ::std::option::Option::None,
        }
    };
    (sharpen($($k:ident : $v:expr),+ $(,)?)) => {{
        let mut sigma = ::std::option::Option::None;
        let mut threshold = ::std::option::Option::None;
        $(
            $crate::__bibby_sharpen_arg!(sigma, threshold, $k : $v);
        )+
        $crate::images::Operation::Sharpen { sigma, threshold }
    }};
    (resize($($k:ident : $v:tt),+ $(,)?)) => {{
        let mut width = ::std::option::Option::None;
        let mut height = ::std::option::Option::None;
        let mut fit = ::std::option::Option::None;
        $(
            $crate::__bibby_resize_arg!(width, height, fit, $k : $v);
        )+
        $crate::images::Operation::Resize { width, height, fit }
    }};
    (crop(x: $x:expr, y: $y:expr, width: $width:expr, height: $height:expr $(,)?)) => {
        $crate::images::Operation::Crop {
            x: $x,
            y: $y,
            width: $width,
            height: $height,
        }
    };
    (pad($($k:ident : $v:expr),+ $(,)?)) => {{
        let mut top = ::std::option::Option::None;
        let mut right = ::std::option::Option::None;
        let mut bottom = ::std::option::Option::None;
        let mut left = ::std::option::Option::None;
        let mut color = ::std::option::Option::None;
        $(
            $crate::__bibby_pad_arg!(top, right, bottom, left, color, $k : $v);
        )+
        $crate::images::Operation::Pad {
            top,
            right,
            bottom,
            left,
            color,
        }
    }};
    (pixelate($($k:ident : $v:expr),+ $(,)?)) => {{
        let mut block: u32 = 8;
        let mut x = ::std::option::Option::None;
        let mut y = ::std::option::Option::None;
        let mut width = ::std::option::Option::None;
        let mut height = ::std::option::Option::None;
        $(
            $crate::__bibby_pixelate_arg!(block, x, y, width, height, $k : $v);
        )+
        $crate::images::Operation::Pixelate {
            block,
            x,
            y,
            width,
            height,
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bibby_sharpen_arg {
    ($sigma:ident, $threshold:ident, sigma : $v:expr) => {
        $sigma = ::std::option::Option::Some($v);
    };
    ($sigma:ident, $threshold:ident, threshold : $v:expr) => {
        $threshold = ::std::option::Option::Some($v);
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bibby_resize_arg {
    ($width:ident, $height:ident, $fit:ident, width : $v:expr) => {
        $width = ::std::option::Option::Some($v);
    };
    ($width:ident, $height:ident, $fit:ident, height : $v:expr) => {
        $height = ::std::option::Option::Some($v);
    };
    ($width:ident, $height:ident, $fit:ident, fit : $v:ident) => {
        $fit = ::std::option::Option::Some($crate::images::Fit::$v);
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bibby_pad_arg {
    ($top:ident, $right:ident, $bottom:ident, $left:ident, $color:ident, top : $v:expr) => {
        $top = ::std::option::Option::Some($v);
    };
    ($top:ident, $right:ident, $bottom:ident, $left:ident, $color:ident, right : $v:expr) => {
        $right = ::std::option::Option::Some($v);
    };
    ($top:ident, $right:ident, $bottom:ident, $left:ident, $color:ident, bottom : $v:expr) => {
        $bottom = ::std::option::Option::Some($v);
    };
    ($top:ident, $right:ident, $bottom:ident, $left:ident, $color:ident, left : $v:expr) => {
        $left = ::std::option::Option::Some($v);
    };
    ($top:ident, $right:ident, $bottom:ident, $left:ident, $color:ident, color : $v:expr) => {
        $color = ::std::option::Option::Some(::std::string::String::from($v));
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bibby_pixelate_arg {
    ($block:ident, $x:ident, $y:ident, $width:ident, $height:ident, block : $v:expr) => {
        $block = $v;
    };
    ($block:ident, $x:ident, $y:ident, $width:ident, $height:ident, x : $v:expr) => {
        $x = ::std::option::Option::Some($v);
    };
    ($block:ident, $x:ident, $y:ident, $width:ident, $height:ident, y : $v:expr) => {
        $y = ::std::option::Option::Some($v);
    };
    ($block:ident, $x:ident, $y:ident, $width:ident, $height:ident, width : $v:expr) => {
        $width = ::std::option::Option::Some($v);
    };
    ($block:ident, $x:ident, $y:ident, $width:ident, $height:ident, height : $v:expr) => {
        $height = ::std::option::Option::Some($v);
    };
}

/// Builds a [`RenderPdfRequest`](crate::pdf::RenderPdfRequest) with inline
/// template data and ergonomic options.
///
/// # Example
///
/// ```
/// let req = bibby::pdf! {
///     html: "<h1>Invoice #{{ number }}</h1>",
///     data: { "number": 42, "customer": "Ada" },
///     page_size: A4,
///     margin_mm: 15.0,
///     file_name: "invoice-42.pdf",
/// };
/// assert_eq!(req.file_name.as_deref(), Some("invoice-42.pdf"));
/// ```
#[macro_export]
macro_rules! pdf {
    ($($field:ident : $value:tt),+ $(,)?) => {{
        let mut req = $crate::pdf::RenderPdfRequest::default();
        $(
            $crate::__bibby_pdf_field!(req, $field : $value);
        )+
        req
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __bibby_pdf_field {
    ($req:ident, html : $val:expr) => {
        $req.html = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, url : $val:expr) => {
        $req.url = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, data : { $($json:tt)* }) => {
        $req.data = ::std::option::Option::Some($crate::__serde_json::json!({ $($json)* }));
    };
    ($req:ident, data : $val:expr) => {
        $req.data = ::std::option::Option::Some($val);
    };
    ($req:ident, css : $val:expr) => {
        $req.css = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, page_size : $variant:ident) => {
        $req.page_size = ::std::option::Option::Some($crate::pdf::PageSize::$variant);
    };
    ($req:ident, landscape : $val:expr) => {
        $req.landscape = ::std::option::Option::Some($val);
    };
    ($req:ident, margin_mm : $val:expr) => {
        $req.margin_mm = ::std::option::Option::Some($val);
    };
    ($req:ident, title : $val:expr) => {
        $req.title = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, author : $val:expr) => {
        $req.author = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, language : $val:expr) => {
        $req.language = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, bookmarks : $val:expr) => {
        $req.bookmarks = ::std::option::Option::Some($val);
    };
    ($req:ident, accessible : $val:expr) => {
        $req.accessible = ::std::option::Option::Some($val);
    };
    ($req:ident, file_name : $val:expr) => {
        $req.file_name = ::std::option::Option::Some(::std::string::String::from($val));
    };
    ($req:ident, uploader : $val:expr) => {
        $req.uploader = ::std::option::Option::Some($val);
    };
}

/// Builds a [`PublishEventRequest`](crate::webhooks::PublishEventRequest) with
/// an inline JSON payload.
///
/// # Example
///
/// ```
/// let event = bibby::webhook_event!("order.created", {
///     "order_id": 42,
///     "total_cents": 1999,
/// });
/// assert_eq!(event.event_type, "order.created");
///
/// let idempotent = bibby::webhook_event!(
///     "order.created",
///     { "order_id": 42 },
///     idempotency_key: "ord-42"
/// );
/// assert_eq!(idempotent.idempotency_key.as_deref(), Some("ord-42"));
/// ```
#[macro_export]
macro_rules! webhook_event {
    ($event_type:expr, { $($json:tt)* } $(,)?) => {
        $crate::webhooks::PublishEventRequest {
            event_type: ::std::string::String::from($event_type),
            payload: $crate::__serde_json::json!({ $($json)* }),
            idempotency_key: ::std::option::Option::None,
            project_id: ::std::option::Option::None,
        }
    };
    ($event_type:expr, { $($json:tt)* }, idempotency_key: $key:expr $(,)?) => {
        $crate::webhooks::PublishEventRequest {
            event_type: ::std::string::String::from($event_type),
            payload: $crate::__serde_json::json!({ $($json)* }),
            idempotency_key: ::std::option::Option::Some(::std::string::String::from($key)),
            project_id: ::std::option::Option::None,
        }
    };
}
