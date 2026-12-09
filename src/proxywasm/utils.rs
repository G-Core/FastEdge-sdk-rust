//! FastEdge utility functions (ProxyWasm API).
//!
//! This module provides diagnostic and monitoring utilities through the ProxyWasm FFI interface.
//!
//! # Examples
//!
//! ```no_run
//! use fastedge::proxywasm::utils;
//!
//! // Log diagnostic information
//! if let Err(status) = utils::set_user_diag("Processing started for user 12345") {
//!     println!("set_user_diag failed: status {}", status);
//! }
//! ```

/// Sets a diagnostic message for debugging and monitoring.
///
/// This function allows you to log custom diagnostic messages that can be viewed
/// in the FastEdge platform logs. Use it for debugging, monitoring, and tracking
/// application behavior.
///
/// # Arguments
///
/// * `value` - The diagnostic message to log
///
/// # Returns
///
/// `Ok(())` on success, or `Err(status)` with the non-zero host status code.
///
/// # Examples
///
/// ```no_run
/// use fastedge::proxywasm::utils;
///
/// utils::set_user_diag("Request processing completed successfully").ok();
///
/// let item_count = 42;
/// if let Err(status) = utils::set_user_diag(&format!("Processed {} items", item_count)) {
///     println!("set_user_diag failed: status {}", status);
/// }
/// ```
///
/// # Note
///
/// Diagnostic messages should be used judiciously as they may impact performance.
/// Avoid logging sensitive information such as passwords or API keys.
pub fn set_user_diag(value: &str) -> Result<(), u32> {
    let status = unsafe { super::stats_set_user_diag(value.as_ptr(), value.len()) };
    match status {
        0 => Ok(()),
        status => Err(status),
    }
}
