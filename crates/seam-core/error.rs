//! Error mapping at the FFI boundary.
//!
//! Rule (written 2022-03-18 after the "silent
//! panic in wasm" incident): a Rust panic must
//! never cross the boundary as an abort without a
//! logged reason. Codes are stable; the string
//! table is not shipped to JS, it is for logs.

/// Stable numeric codes. Do not renumber.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Ok = 0,
    NullPointer = 1,
    SizeOverflow = 2,
    Utf8 = 3,
    Io = 4,
    Panic = 5,
    Internal = 6,
}

impl Code {
    pub fn from_i32(v: i32) -> Option<Code> {
        match v {
            0 => Some(Code::Ok),
            1 => Some(Code::NullPointer),
            2 => Some(Code::SizeOverflow),
            3 => Some(Code::Utf8),
            4 => Some(Code::Io),
            5 => Some(Code::Panic),
            6 => Some(Code::Internal),
            _ => None,
        }
    }

    pub fn as_i32(self) -> i32 {
        self as i32
    }

    /// Log-side name. JS gets the number, not this.
    pub fn name(self) -> &'static str {
        match self {
            Code::Ok => "ok",
            Code::NullPointer => "null_pointer",
            Code::SizeOverflow => "size_overflow",
            Code::Utf8 => "utf8",
            Code::Io => "io",
            Code::Panic => "panic",
            Code::Internal => "internal",
        }
    }
}

/// The JS side throws with this shape:
//! `{ code: number, message: string }`.
pub fn js_message(code: Code, detail: &str) -> String {
    format!("seam error [{}]: {}", code.name(), detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        for v in 0..=6i32 {
            let c = Code::from_i32(v).unwrap();
            assert_eq!(c.as_i32(), v);
        }
        assert!(Code::from_i32(99).is_none());
    }
}
