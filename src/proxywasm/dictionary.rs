//! FastEdge dictionary storage (ProxyWasm API).
//!
//! This module provides dictionary access through the ProxyWasm FFI interface.
//! Dictionaries provide fast, read-only key-value lookups for configuration data.
//!
//! # Examples
//!
//! ```no_run
//! use fastedge::proxywasm::dictionary;
//!
//! // Get a configuration value
//! match dictionary::get("api_endpoint") {
//!     Ok(Some(endpoint)) => println!("API endpoint: {}", endpoint),
//!     Ok(None) => println!("api_endpoint is not set"),
//!     Err(status) => println!("dictionary error: status {}", status),
//! }
//! ```

use std::ptr::null_mut;

/// Retrieves a string value from the dictionary by key.
///
/// # Arguments
///
/// * `key` - The key to look up in the dictionary
///
/// # Returns
///
/// Returns `Ok(Some(value))` if the key exists and the value is valid UTF-8,
/// `Ok(None)` if the key doesn't exist or the value is not valid UTF-8,
/// or `Err(status)` with the host status code on any other failure.
///
/// # Examples
///
/// ```no_run
/// use fastedge::proxywasm::dictionary;
///
/// if let Ok(Some(timeout)) = dictionary::get("timeout_ms") {
///     println!("Timeout: {} ms", timeout);
/// }
/// ```
pub fn get(key: &str) -> Result<Option<String>, u32> {
    let mut return_data: *mut u8 = null_mut();
    let mut return_size: usize = 0;
    unsafe {
        match super::proxy_dictionary_get(key.as_ptr(), key.len(), &mut return_data, &mut return_size) {
            0 => {
                if !return_data.is_null() {
                    let data = Vec::from_raw_parts(
                        return_data,
                        return_size,
                        return_size,
                    );
                    Ok(String::from_utf8(data).ok())
                } else {
                    Ok(None)
                }
            }
            1 => Ok(None),
            status => Err(status),
        }
    }
}
