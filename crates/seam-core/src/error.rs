//! seam-core error codes (2025-09).
//!
//! The 2023 TS seamError surface (Code table) was
//! defined from the Rust side's throw shape; this
//! is the Rust side of that contract: a Code enum
//! with the same numbers, so both sides can be
//! regenerated from one place.
//!
//! Numbers are frozen: a consumer may match on
//! them, and the TS table is generated from this
//! file by seam-gen.
#[repr(i32)]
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
    pub fn as_i32(self) -> i32 {
        self as i32
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        for v in 0..7 {
            let c = Code::from_i32(v).unwrap();
            assert_eq!(c.as_i32(), v);
        }
        assert_eq!(Code::from_i32(7), None);
    }
}
