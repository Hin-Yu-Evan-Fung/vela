use std::fmt::Write;

use crate::{Bitboard, Colour};

#[rustfmt::skip]
#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
pub enum Rank {
    R1 = 0, R2 = 1, R3 = 2, R4 = 3, R5 = 4, R6 = 5, R7 = 6, R8 = 7,
}

impl Rank {
    pub const N: usize = 8;

    #[rustfmt::skip]
    pub const ALL: [Self; 8] = [
        Self::R1, Self::R2, Self::R3, Self::R4, Self::R5, Self::R6, Self::R7, Self::R8,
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
    pub const fn rel_to(self, colour: Colour) -> Self {
        match colour {
            Colour::White => self,
            Colour::Black => self.flip(),
        }
    }

    #[inline(always)]
    pub const fn bb(self) -> Bitboard {
        Bitboard(0xFFu64 << ((self as u8) * 8))
    }

    #[inline(always)]
    pub const fn abs_diff(self, other: Self) -> u8 {
        (self as u8).abs_diff(other as u8)
    }
}

impl std::fmt::Display for Rank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char((b'1' + *self as u8) as char)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Square;

    #[test]
    fn rank_basics() {
        for rank in Rank::ALL {
            assert_eq!(rank.flip().flip(), rank);
            assert_eq!(rank.rel_to(Colour::White), rank);
            assert_eq!(rank.rel_to(Colour::Black), rank.flip());
        }

        assert_eq!(Rank::R1.abs_diff(Rank::R8), 7);
    }

    #[test]
    fn rank_bb() {
        for rank in Rank::ALL {
            assert_eq!(rank.bb().count(), 8);
            let squares: Vec<Square> = rank.bb().collect();
            for sq in squares {
                assert_eq!(sq.rank(), rank);
            }
        }
    }
}
