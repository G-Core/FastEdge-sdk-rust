//! Internal helper functions for data serialization.

/// Deserializes a byte array into a list of byte slices.
///
/// This is an internal helper function used by the SDK to deserialize data
/// returned from the FastEdge runtime.
///
/// # Format
///
/// The serialized format consists of:
/// - 4 bytes: number of items (little-endian u32)
/// - For each item: 4 bytes for size (little-endian u32)
/// - Followed by the actual data for all items
///
/// # Arguments
///
/// * `bytes` - The serialized byte array
///
/// # Returns
///
/// A vector of byte slices, each representing one item from the serialized list,
/// or `None` if the buffer does not hold a complete list in this format (for
/// example a truncated reply or counts and sizes that point past its end).
/// An empty buffer is an empty list.
// Only the ProxyWasm KV wrappers decode host lists.
#[cfg(feature = "proxywasm")]
pub(crate) fn deserialize_list(bytes: &[u8]) -> Option<Vec<&[u8]>> {
    if bytes.is_empty() {
        return Some(Vec::new());
    }
    let read_u32 = |at: usize| -> Option<usize> {
        let field = bytes.get(at..at.checked_add(4)?)?;
        Some(u32::from_le_bytes(field.try_into().ok()?) as usize)
    };
    let count = read_u32(0)?;
    // Every item takes at least 5 bytes (its size and a terminator), so a count
    // larger than that allows is invalid; this also bounds the allocation.
    if count > bytes.len() / 5 {
        return None;
    }
    // Reserve fallibly: a huge malformed count must not abort the guest.
    let mut list = Vec::new();
    list.try_reserve_exact(count).ok()?;
    let mut p = 4 + count * 4;
    for n in 0..count {
        let size = read_u32(4 + n * 4)?;
        let end = p.checked_add(size)?;
        // Each value is followed by a one-byte terminator.
        if end >= bytes.len() {
            return None;
        }
        list.push(&bytes[p..end]);
        p = end + 1;
    }
    Some(list)
}

/// Converts an HTTP header value to the `string` the FastEdge WIT interface
/// requires.
///
/// A value that is valid UTF-8 is kept as is. Any other value (obs-text) is
/// mapped byte by byte to the character U+0000..=U+00FF with the same number
/// (the ISO-8859-1 / WHATWG "isomorphic decode" mapping). This is not a guess
/// that the value is Latin-1 (headers carry no charset): it is the only mapping
/// that accepts any bytes and keeps distinct values distinct, where `U+FFFD`
/// replacement would merge them. The host sends the resulting characters as
/// UTF-8, so such a value does not keep its exact bytes on the wire, and the
/// recipient cannot tell it apart from the same text sent as UTF-8.
pub(crate) fn header_value_to_string(value: &[u8]) -> String {
    match std::str::from_utf8(value) {
        Ok(value) => value.to_owned(),
        Err(_) => value.iter().map(|&b| char::from(b)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_header_value_to_string() {
        assert_eq!(header_value_to_string(b"text/plain"), "text/plain");
        assert_eq!(header_value_to_string("café".as_bytes()), "café");
        assert_eq!(header_value_to_string(b"caf\xe9"), "café");
        assert_eq!(header_value_to_string(b"caf\xe8"), "cafè");
        // invalid UTF-8 is decoded byte by byte, so it is not mixed with UTF-8
        assert_eq!(
            header_value_to_string(b"\xc3\xa9\xff"),
            "\u{c3}\u{a9}\u{ff}"
        );
        assert_eq!(header_value_to_string(b""), "");
    }

    #[cfg(feature = "proxywasm")]
    fn serialize_list(list: Vec<&[u8]>) -> Vec<u8> {
        let size = list.iter().fold(4, |size, v| size + v.len() + 5);

        let mut bytes = Vec::with_capacity(size);
        bytes.extend_from_slice(&(list.len() as i32).to_le_bytes());

        for value in &list {
            bytes.extend_from_slice(&(value.len() as i32).to_le_bytes());
        }

        for value in list {
            bytes.extend(value);
            bytes.push(0);
        }
        bytes
    }

    #[cfg(feature = "proxywasm")]
    #[test]
    fn test_serialize_list() {
        let list = vec![
            b"hello".to_vec(),
            b"world".to_vec(),
            b"8734258932949023402343242312382183912390213932134".to_vec(),
            b"X".to_vec(),
        ];
        let serialized = serialize_list(list.iter().map(|v| v.as_slice()).collect());
        let deserialized = deserialize_list(&serialized).unwrap();
        assert_eq!(4, deserialized.len());
        assert_eq!(list, deserialized);
    }

    #[cfg(feature = "proxywasm")]
    #[test]
    fn test_empty_lists() {
        assert_eq!(Some(vec![]), deserialize_list(&[]));
        assert_eq!(Some(vec![]), deserialize_list(&serialize_list(vec![])));
        let empty_item: &[u8] = b"";
        assert_eq!(
            Some(vec![empty_item]),
            deserialize_list(&serialize_list(vec![empty_item]))
        );
    }

    #[cfg(feature = "proxywasm")]
    #[test]
    fn test_invalid_lists() {
        let valid = serialize_list(vec![b"hello", b"world"]);
        // Every truncation of a valid list is rejected, never a panic.
        for len in 1..valid.len() {
            assert_eq!(None, deserialize_list(&valid[..len]), "len {len}");
        }
        // A count that does not fit the buffer.
        assert_eq!(None, deserialize_list(&u32::MAX.to_le_bytes()));
        let mut big_count = valid.clone();
        big_count[0..4].copy_from_slice(&3u32.to_le_bytes());
        assert_eq!(None, deserialize_list(&big_count));
        // An item size that points past the end.
        let mut big_size = valid.clone();
        big_size[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(None, deserialize_list(&big_size));
    }
}
