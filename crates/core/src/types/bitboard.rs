use std::ops::Not;

use crate::{Direction, File, Rank, Square, utils::impl_op};

#[repr(transparent)]
#[derive(Copy, Clone, Eq, PartialEq, Default, Hash, Debug)]
pub struct Bitboard(pub u64);

impl Bitboard {
    pub const EMPTY: Self = Self(0);
    pub const FULL: Self = Self(!0);

    #[inline(always)]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline(always)]
    pub const fn count(self) -> u32 {
        self.0.count_ones()
    }

    #[inline(always)]
    pub const fn more_than_one(self) -> bool {
        (self.0 & (self.0.wrapping_sub(1))) != 0
    }

    #[inline(always)]
    pub const fn only_one(self) -> bool {
        !self.is_empty() && !self.more_than_one()
    }

    #[inline(always)]
    pub const fn contains(self, sq: Square) -> bool {
        (self.0 & (1u64 << (sq as u8))) != 0
    }

    #[inline(always)]
    pub fn set(&mut self, sq: Square) {
        self.0 |= 1u64 << (sq as u8);
    }

    #[inline(always)]
    pub fn clear(&mut self, sq: Square) {
        self.0 &= !(1u64 << (sq as u8));
    }

    #[inline(always)]
    pub fn toggle(&mut self, sq: Square) {
        self.0 ^= 1u64 << (sq as u8);
    }

    #[inline(always)]
    pub const fn lsb(self) -> Square {
        debug_assert!(self.0 != 0);
        Square::from_u8(self.0.trailing_zeros() as u8)
    }

    #[inline(always)]
    pub fn pop_lsb(&mut self) -> Square {
        let sq = self.lsb();
        self.0 &= self.0 - 1;
        sq
    }

    #[inline(always)]
    pub const fn shift(self, dir: Direction) -> Self {
        match dir {
            Direction::N => Self(self.0 << 8),
            Direction::S => Self(self.0 >> 8),
            Direction::E => Self((self.0 & !File::H.bb().0) << 1),
            Direction::W => Self((self.0 & !File::A.bb().0) >> 1),
            Direction::NE => Self((self.0 & !File::H.bb().0) << 9),
            Direction::NW => Self((self.0 & !File::A.bb().0) << 7),
            Direction::SE => Self((self.0 & !File::H.bb().0) >> 7),
            Direction::SW => Self((self.0 & !File::A.bb().0) >> 9),
        }
    }
}

impl Iterator for Bitboard {
    type Item = Square;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        (!self.is_empty()).then(|| self.pop_lsb())
    }
}

impl_op!(Bitboard, BitAnd::bitand | BitAndAssign::bitand_assign);
impl_op!(Bitboard, BitOr::bitor | BitOrAssign::bitor_assign);
impl_op!(Bitboard, BitXor::bitxor | BitXorAssign::bitxor_assign);
impl_op!(Bitboard, u8, Shl::shl | ShlAssign::shl_assign);
impl_op!(Bitboard, u8, Shr::shr | ShrAssign::shr_assign);

impl Not for Bitboard {
    type Output = Self;
    #[inline(always)]
    fn not(self) -> Self {
        Self(!self.0)
    }
}

impl std::fmt::Display for Bitboard {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "\n    +---+---+---+---+---+---+---+---+")?;

        for rank in Rank::ALL.into_iter().rev() {
            write!(f, "{}   |", rank)?;
            for file in File::ALL {
                let sq = Square::from_fr(file, rank);
                write!(f, " {} |", if self.contains(sq) { '1' } else { '.' })?;
            }
            writeln!(f, "\n    +---+---+---+---+---+---+---+---+")?;
        }

        writeln!(f, "\n       A   B   C   D   E   F   G   H\n")?;
        writeln!(f, "Bitboard: {:#X}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bitboard_set_clear_toggle() {
        let mut bb = Bitboard::EMPTY;
        bb.set(Square::E4);
        assert!(bb.contains(Square::E4));
        assert!(bb.only_one());
        assert!(!bb.more_than_one());

        bb.set(Square::D5);
        assert_eq!(bb.count(), 2);
        assert!(bb.more_than_one());

        bb.toggle(Square::E4);
        assert!(!bb.contains(Square::E4));
        assert_eq!(bb.lsb(), Square::D5);

        bb.clear(Square::D5);
        assert!(bb.is_empty());
    }

    #[test]
    fn bitboard_shifts_do_not_wrap_files() {
        // Shifting H-file east must drop off the board, not wrap to A-file
        assert_eq!(Square::H1.bb().shift(Direction::E), Bitboard::EMPTY);
        assert_eq!(Square::H1.bb().shift(Direction::NE), Bitboard::EMPTY);

        // Shifting A-file west must drop off the board, not wrap to H-file
        assert_eq!(Square::A8.bb().shift(Direction::W), Bitboard::EMPTY);
        assert_eq!(Square::A8.bb().shift(Direction::SW), Bitboard::EMPTY);
    }

    #[test]
    fn bitboard_iterator_yields_lsb_to_msb() {
        let bb = Square::H8.bb() | Square::A1.bb() | Square::E4.bb();
        let squares: Vec<Square> = bb.collect();
        assert_eq!(squares, vec![Square::A1, Square::E4, Square::H8]);
    }
}
