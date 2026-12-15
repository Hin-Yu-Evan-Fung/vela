use crate::{Colour, PieceType};

#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
#[rustfmt::skip]
pub enum Piece {
    WP = 0,  BP = 1, WN = 2,  BN = 3, WB = 4,  BB = 5,
    WR = 6,  BR = 7, WQ = 8,  BQ = 9, WK = 10, BK = 11
}

impl Piece {
    pub const N: usize = 12;
    pub const N_WHITE: usize = 6;
    pub const N_BLACK: usize = 6;

    #[rustfmt::skip]
    pub const ALL: [Self; Self::N] = [
        Self::WP, Self::BP, Self::WN, Self::BN, Self::WB, Self::BB,
        Self::WR, Self::BR, Self::WQ, Self::BQ, Self::WK, Self::BK,
    ];

    #[rustfmt::skip]
    pub const WHITE: [Self; Self::N_WHITE] = [
        Self::WP, Self::WN, Self::WB, Self::WR, Self::WQ, Self::WK,
    ];

    #[rustfmt::skip]
    pub const BLACK: [Self; Self::N_BLACK] = [
        Self::BP, Self::BN, Self::BB, Self::BR, Self::BQ, Self::BK,
    ];

    #[inline(always)]
    pub const fn new(color: Colour, pt: PieceType) -> Piece {
        Self::ALL[((pt as usize) << 1) | (color as usize)]
    }

    #[inline(always)]
    pub const fn idx(self) -> usize {
        self as usize
    }

    #[inline(always)]
    pub const fn colour(self) -> Colour {
        Colour::from_u8(self as u8)
    }

    #[inline(always)]
    pub const fn piece_type(self) -> PieceType {
        PieceType::ALL[(self as usize) >> 1]
    }

    #[inline(always)]
    pub const fn opposite_colour(self) -> Piece {
        Self::ALL[(self as usize) ^ 1]
    }

    const CHARS: &[u8; Piece::N] = b"PpNnBbRrQqKk";

    pub fn from_char(c: char) -> Option<Piece> {
        u8::try_from(c)
            .ok()
            .and_then(|b| Self::CHARS.iter().position(|&ch| ch == b))
            .map(|idx| Self::ALL[idx])
    }

    pub fn to_char(self) -> char {
        Self::CHARS[self as usize] as char
    }
}

impl std::fmt::Display for Piece {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn piece_roundtrips() {
        for piece in Piece::ALL {
            assert_eq!(Piece::new(piece.colour(), piece.piece_type()), piece);
            assert_eq!(piece.opposite_colour().opposite_colour(), piece);
            assert_eq!(Piece::from_char(piece.to_char()), Some(piece));
        }
        assert_eq!(Piece::from_char('x'), None);
    }

    #[test]
    fn colour_and_piece_type() {
        assert_eq!(Colour::White.opposite(), Colour::Black);
        assert_eq!(Colour::Black.opposite(), Colour::White);

        assert_eq!(PieceType::from_uci_promo('q'), Some(PieceType::Queen));
        assert_eq!(PieceType::from_uci_promo('N'), Some(PieceType::Knight));
        assert_eq!(PieceType::from_uci_promo('k'), None);
        assert_eq!(PieceType::from_uci_promo('p'), None);
    }
}
