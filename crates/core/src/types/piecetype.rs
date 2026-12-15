use std::fmt::Write;

#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
#[rustfmt::skip]
pub enum PieceType {
    Pawn = 0, Knight = 1, Bishop = 2, Rook = 3, Queen = 4, King = 5,
}

impl PieceType {
    pub const N: usize = 6;
    pub const N_PROMO: usize = 4;

    #[rustfmt::skip]
    pub const ALL: [Self; Self::N] = [
        Self::Pawn, Self::Knight, Self::Bishop, Self::Rook, Self::Queen, Self::King
    ];

    #[rustfmt::skip]
    pub const PROMO: [Self; Self::N_PROMO] = [
        Self::Knight, Self::Bishop, Self::Rook, Self::Queen,
    ];

    #[inline(always)]
    pub const fn idx(self) -> usize {
        self as usize
    }

    const CHARS: &[u8; Self::N] = b"pnbrqk";

    pub fn to_char(self) -> char {
        Self::CHARS[self as usize] as char
    }

    pub fn from_uci_promo(c: char) -> Option<Self> {
        match c {
            'n' | 'N' => Some(Self::Knight),
            'b' | 'B' => Some(Self::Bishop),
            'r' | 'R' => Some(Self::Rook),
            'q' | 'Q' => Some(Self::Queen),
            _ => None,
        }
    }
}

impl std::fmt::Display for PieceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_char(self.to_char())
    }
}
