//! Compatibility re-export crate for `cosm_langp`.
//!
//! Existing callers depending on `thp_tcp_translator` continue to access
//! the COSM-LangP implementation without changing wire formats, tokens,
//! cryptographic contracts, or dictionary schemas.

pub use cosm_langp::*;
