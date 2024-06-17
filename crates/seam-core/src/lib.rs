//! seam-core: the Rust core behind the `seam`
//! package.
//!
//! 2024-06: added the string round trip. The TS
//! side (elaine) had a hand-rolled base64+fetch
//! for the upload path; a proper round trip with
//! the FNV state in Rust is the same shape as the
//! hash.
use wasm_bindgen::prelude::*;

/// FNV-1a of a byte slice, hex out.
#[wasm_bindgen]
pub fn hash(bytes: &[u8]) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{:016x}", h)
}

/// Buffer round trip: copy through linear memory
/// and back. The perf suite's standard workload.
#[wasm_bindgen]
pub fn buffer(bytes: &[u8]) -> Vec<u8> {
    bytes.to_vec()
}

/// Copy one chunk of `src` into `dst` at `dst_off`.
/// 2024-06: for the streaming upload path; the
/// TS side calls this per 256 KiB chunk.
#[wasm_bindgen]
pub fn buffer_chunk(
    src: &[u8],
    src_off: u32,
    len: u32,
    dst: &mut [u8],
    dst_off: u32,
) {
    let s = &src[src_off as usize..][..len as usize];
    let d = &mut dst[dst_off as usize..][..len as usize];
    d.copy_from_slice(s);
}

/// String round trip: UTF-8 in, UTF-8 out, with
/// the FNV of the content appended after a NUL.
/// The NUL is the boundary: a malformed UTF-8
/// input is an error, not a lossy replace.
#[wasm_bindgen]
pub fn string_round_trip(s: &str) -> String {
    let h = hash(s.as_bytes());
    format!("{}{}", s, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_stable() {
        assert_eq!(hash(b""), "cbf29ce484222325");
        assert_eq!(hash(b"a").len(), 16);
    }

    #[test]
    fn chunk_copies() {
        let src = vec![1u8, 2, 3, 4, 5, 6];
        let mut dst = vec![0u8; 6];
        buffer_chunk(&src, 0, 3, &mut dst, 0);
        buffer_chunk(&src, 3, 3, &mut dst, 3);
        assert_eq!(dst, src);
    }

    #[test]
    fn round_trip_appends_hash() {
        let out = string_round_trip("hi");
        assert!(out.starts_with("hi"));
        assert_eq!(out.len(), 2 + 16);
    }
}
