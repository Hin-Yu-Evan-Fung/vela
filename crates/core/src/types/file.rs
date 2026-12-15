use std::fmt::Write;

use crate::Bitboard;

#[rustfmt::skip]
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub enum File {
    A = 0, B = 1, C = 2, D = 3, E = 4, F = 5, G = 6, H = 7,
}

impl File {
    pub const N: usize = 8;

    #[rustfmt::skip]
    pub const ALL: [Self; 8] = [
        Self::A, Self::B, Self::C, Self::D, Self::E, Self::F, Self::G, Self::H,
    ];

    #[inline(always)]
    pub const fn from_u8(idx: u8) -> Self {
        Self::ALL[(idx & 7) as usize]
    }

    #[inline(always)]
    pub const fn idx(self) -> usize {
        self as usize
    }

    #[inline(always)]
    pub const fn flip(self) -> Self {
        Self::from_u8((self as u8) ^ 7)
    }

    #[inline(always)]
    pub const fn bb(self) -> Bitboard {
        Bitboard(0x0101_0101_0101_0101u64 << (self as u8))
    }

    #[inline(always)]
    pub const fn abs_diff(self, other: Self) -> u8 {
        (self as u8).abs_diff(other as u8)
    }
}

impl std::fmt::Display for File {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char((b'a' + *self as u8) as char)
    }
}

#[cfg(test)]
mod tests {
    use crate::Square;

    use super::*;

    #[test]
    fn file_basics() {
        for file in File::ALL {
            assert_eq!(file.flip().flip(), file);
        }

        assert_eq!(File::A.abs_diff(File::H), 7);
    }

    #[test]
    fn file_bb() {
        for file in File::ALL {
            assert_eq!(file.bb().count(), 8);
            let squares: Vec<Square> = file.bb().collect();
            for sq in squares {
                assert_eq!(sq.file(), file);
            }
        }
    }
}
