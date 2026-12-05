//! Convenient re-exports for common Bytebury SDK types and macros.
//!
//! ```no_run
//! use bibby::prelude::*;
//!
//! # async fn example() -> Result<()> {
//! let client = Bibby::init()?;
//! let loc = client.geo().lookup("8.8.8.8").await?;
//! println!("{}", loc.country.name);
//! # Ok(())
//! # }
//! ```

pub use crate::client::{Bibby, BibbyBuilder};
pub use crate::error::{Error, Result};
pub use crate::pagination::{Page, PageParams};
pub use crate::{email, headers, image_ops, pdf, vault_ref, webhook_event};
