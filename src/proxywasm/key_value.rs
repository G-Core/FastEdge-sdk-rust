//! FastEdge key-value persistent storage
//!
//! This module provides an interface for key-value storage, which is implemented by the host.
//!
//! An example of using FastEdge Key-Value store looks like:
//!
//! ```no_run
//! # #![no_main]
//! use fastedge::proxywasm::key_value::Store;
//! use proxy_wasm::traits::*;
//! use proxy_wasm::types::*;
//!
//! proxy_wasm::main! {{
//!     proxy_wasm::set_log_level(LogLevel::Trace);
//!     proxy_wasm::set_root_context(|_| -> Box<dyn RootContext> { Box::new(HttpBodyRoot) });
//! }}
//!
//! struct HttpBodyRoot;
//!
//! impl Context for HttpBodyRoot {}
//!
//! impl RootContext for HttpBodyRoot {
//!     fn get_type(&self) -> Option<ContextType> {
//!         Some(ContextType::HttpContext)
//!     }
//!
//!     fn create_http_context(&self, _: u32) -> Option<Box<dyn HttpContext>> {
//!         Some(Box::new(HttpBody))
//!     }
//! }
//!
//! struct HttpBody;
//!
//! impl Context for HttpBody {}
//!
//! impl HttpContext for HttpBody {
//!     fn on_http_response_headers(&mut self, _: usize, _: bool) -> Action {
//!
//!         let Ok(store) = Store::open("default") else {
//!             return Action::Pause;
//!         };
//!
//!         let Ok(r) = store.get("key-3338664") else {
//!             return Action::Pause;
//!         };
//!
//!         Action::Continue
//!     }
//! }
//! ```
//!

use std::fmt::Display;
use crate::helper;
use std::ptr::null_mut;

/// The set of errors which may be raised by functions in this interface
#[derive(Debug, Clone)]
pub enum Error {
    /// The host does not recognize the store label requested.
    NoSuchStore,
    /// The requesting component does not have access to the specified store
    /// (which may or may not exist).
    AccessDenied,
    /// Some implementation-specific error has occurred (e.g. I/O)
    Other(String),
}

fn invalid_list() -> Error {
    Error::Other("invalid list returned by host".to_string())
}

/// Splits a sorted-set entry into its member and score: the member bytes
/// followed by the score as a little-endian `f64`. The member may be empty;
/// an entry shorter than the score is invalid.
fn split_score(entry: &[u8]) -> Option<(Vec<u8>, f64)> {
    let at = entry.len().checked_sub(size_of::<f64>())?;
    let (member, score) = entry.split_at(at);
    Some((member.to_vec(), f64::from_le_bytes(score.try_into().ok()?)))
}

pub struct Store {
    handle: u32,
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::NoSuchStore => write!(f, "no such store"),
            Error::AccessDenied => write!(f, "access denied"),
            Error::Other(msg) => write!(f, "other error: {}", msg),
        }
    }
}

impl Store {
    /// Open the default store.
    pub fn new() -> Result<Self, Error> {
        Self::open("default")
    }

    /// Open the store with the specified name.
    ///
    /// `error::no-such-store` will be raised if the `name` is not recognized.
    pub fn open(name: &str) -> Result<Self, Error> {
        let mut return_handler = 0;
        unsafe {
            match super::proxy_kv_store_open(name.as_ptr(), name.len(), &mut return_handler) {
                0 => Ok(Store {
                    handle: return_handler,
                }),
                1 => Err(Error::NoSuchStore),
                2 => Err(Error::AccessDenied),
                status => Err(Error::Other(format!("unexpected status: {}", status))),
            }
        }
    }

    /// Get the value associated with the specified `key`
    ///
    /// Returns `ok(none)` if the key does not exist.
    pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, Error> {
        let mut return_data: *mut u8 = null_mut();
        let mut return_size: usize = 0;

        unsafe {
            match super::proxy_kv_store_get(
                self.handle,
                key.as_ptr(),
                key.len(),
                &mut return_data,
                &mut return_size,
            ) {
                0 => {
                    if !return_data.is_null() {
                        Ok(Some(Vec::from_raw_parts(
                            return_data,
                            return_size,
                            return_size,
                        )))
                    } else {
                        Ok(None)
                    }
                }
                status => Err(Error::Other(format!("unexpected status: {}", status))),
            }
        }
    }

    /// Get all the elements with score from the sorted set at `key` with a f64 score between min and max
    /// (including elements with score equal to min or max). The elements are considered to be ordered from low to high
    /// scores.
    ///
    /// Returns empty `Vec` if the key does not exist or min and max are out of score.
    /// Members may be empty. A reply that is not a valid list of members and
    /// scores is returned as `Error::Other`.
    pub fn zrange_by_score(&self, key: &str, min: f64, max: f64) -> Result<Vec<(Vec<u8>, f64)>, Error> {
        let mut return_data: *mut u8 = null_mut();
        let mut return_size: usize = 0;

        unsafe {
            match super::proxy_kv_store_zrange_by_score(
                self.handle,
                key.as_ptr(),
                key.len(),
                min,
                max,
                &mut return_data,
                &mut return_size,
            ) {
                0 => {
                    if !return_data.is_null() {
                        let data = Vec::from_raw_parts(return_data, return_size, return_size);

                        let data: Vec<(Vec<u8>, f64)> = helper::deserialize_list(&data)
                            .ok_or_else(invalid_list)?
                            .into_iter()
                            .map(split_score)
                            .collect::<Option<_>>()
                            .ok_or_else(invalid_list)?;
                        Ok(data)
                    } else {
                        Ok(vec![])
                    }
                }
                status => Err(Error::Other(format!("unexpected status: {}", status))),
            }
        }
    }

    /// Interface to scan over keys in the store.
    /// It matches glob-style pattern filter on each element from the retrieved collection.
    ///
    /// Returns an array of elements as a list of keys.
    pub fn scan(&self, pattern: &str) -> Result<Vec<String>, Error> {
        let mut return_data: *mut u8 = null_mut();
        let mut return_size: usize = 0;

        unsafe {
            match super::proxy_kv_store_scan(
                self.handle,
                pattern.as_ptr(),
                pattern.len(),
                &mut return_data,
                &mut return_size,
            ) {
                0 => {
                    if !return_data.is_null() {
                        let data = Vec::from_raw_parts(return_data, return_size, return_size);

                        let data: Vec<String> = helper::deserialize_list(&data)
                            .ok_or_else(invalid_list)?
                            .into_iter()
                            .map(|v| String::from_utf8_lossy(v).to_string())
                            .collect();
                        Ok(data)
                    } else {
                        Ok(vec![])
                    }
                }
                status => Err(Error::Other(format!("unexpected status: {}", status))),
            }
        }
    }

    /// Get the values associated with the specified `key` stored in sorted set ordered by f64 score
    ///
    /// Returns empty `Vec` if the key does not exist or min and max are out of index.
    /// Members may be empty. A reply that is not a valid list of members and
    /// scores is returned as `Error::Other`.
    pub fn zscan(&self, key: &str, pattern: &str) -> Result<Vec<(Vec<u8>, f64)>, Error> {
        let mut return_data: *mut u8 = null_mut();
        let mut return_size: usize = 0;

        unsafe {
            match super::proxy_kv_store_zscan(
                self.handle,
                key.as_ptr(),
                key.len(),
                pattern.as_ptr(),
                pattern.len(),
                &mut return_data,
                &mut return_size,
            ) {
                0 => {
                    if !return_data.is_null() {
                        let data = Vec::from_raw_parts(return_data, return_size, return_size);

                        let data: Vec<(Vec<u8>, f64)> = helper::deserialize_list(&data)
                            .ok_or_else(invalid_list)?
                            .into_iter()
                            .map(split_score)
                            .collect::<Option<_>>()
                            .ok_or_else(invalid_list)?;
                        Ok(data)
                    } else {
                        Ok(vec![])
                    }
                }
                status => Err(Error::Other(format!("unexpected status: {}", status))),
            }
        }
    }

    /// Determines whether a given item was added to a Bloom filter.
    ///
    /// Returns one of these replies: 'true' means that, with high probability, item was already added to the filter,
    /// and 'false' means that key does not exist or that item had not been added to the filter.
    pub fn bf_exists(&self, key: &str, item: &str) -> Result<bool, Error> {
        let mut return_handler: u32 = 0;
        unsafe {
            match super::proxy_kv_store_bf_exists(
                self.handle,
                key.as_ptr(),
                key.len(),
                item.as_ptr(),
                item.len(),
                &mut return_handler,
            ) {
                0 => Ok(return_handler != 0),
                status => Err(Error::Other(format!("unexpected status: {}", status))),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_score_keeps_member_and_score() {
        let mut entry = b"member".to_vec();
        entry.extend_from_slice(&1.5f64.to_le_bytes());
        assert_eq!(split_score(&entry), Some((b"member".to_vec(), 1.5)));
    }

    #[test]
    fn split_score_keeps_score_of_empty_member() {
        assert_eq!(split_score(&(-2.0f64).to_le_bytes()), Some((vec![], -2.0)));
    }

    #[test]
    fn split_score_rejects_truncated_entry() {
        assert_eq!(split_score(b""), None);
        assert_eq!(split_score(&[0u8; 7]), None);
    }
}
