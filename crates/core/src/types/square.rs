use crate::{Bitboard, Colour, File, Rank};

#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Debug)]
#[rustfmt::skip]
pub enum Square {
    A1, B1, C1, D1, E1, F1, G1, H1,
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8,
}

impl Square {
    pub const N: usize = 64;

    #[rustfmt::skip]
    pub const ALL: [Self; 64] = {
        use Square::*;
        [
            A1, B1, C1, D1, E1, F1, G1, H1,
            A2, B2, C2, D2, E2, F2, G2, H2,
            A3, B3, C3, D3, E3, F3, G3, H3,
            A4, B4, C4, D4, E4, F4, G4, H4,
            A5, B5, C5, D5, E5, F5, G5, H5,
            A6, B6, C6, D6, E6, F6, G6, H6,
            A7, B7, C7, D7, E7, F7, G7, H7,
            A8, B8, C8, D8, E8, F8, G8, H8,
        ]
    };
    #[inline(always)]
    pub const fn from_u8(idx: u8) -> Self {
        Self::ALL[(idx & 63) as usize]
    }

    #[inline(always)]
    pub const fn idx(self) -> usize {
        self as usize
    }

    #[inline(always)]
    pub const fn from_fr(file: File, rank: Rank) -> Self {
        Self::from_u8(((rank as u8) << 3) | (file as u8))
    }

    #[inline(always)]
    pub const fn file(self) -> File {
        File::from_u8((self as u8) & 7)
    }

    #[inline(always)]
    pub const fn rank(self) -> Rank {
        Rank::from_u8((self as u8) >> 3)
    }

    #[inline(always)]
    pub const fn with_file(self, file: File) -> Self {
        Self::from_fr(file, self.rank())
    }

    #[inline(always)]
    pub const fn with_rank(self, rank: Rank) -> Self {
        Self::from_fr(self.file(), rank)
    }

    #[inline(always)]
    pub const fn flip_vertical(self) -> Self {
        Self::from_u8((self as u8) ^ 0b111000)
    }

    #[inline(always)]
    pub const fn flip_horizontal(self) -> Self {
        Self::from_u8((self as u8) ^ 0b000111)
    }

    #[inline(always)]
    pub const fn relative_to(self, colour: Colour) -> Self {
        match colour {
            Colour::White => self,
            Colour::Black => self.flip_vertical(),
        }
    }

    #[inline(always)]
    pub const fn bb(self) -> Bitboard {
        Bitboard(1u64 << (self as u8))
    }

    pub const fn from_ascii(file: u8, rank: u8) -> Option<Self> {
        let file = file.wrapping_sub(b'a');
        let rank = rank.wrapping_sub(b'1');
        if file < 8 && rank < 8 {
            Some(Self::from_fr(File::from_u8(file), Rank::from_u8(rank)))
        } else {
            None
        }
    }
}

impl std::str::FromStr for Square {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.as_bytes() {
            [file, rank] => Self::from_ascii(*file, *rank).ok_or("invalid square"),
            _ => Err("square must be 2 characters"),
        }
    }
}

impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}", self.file(), self.rank())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_coordinates_and_flips() {
        for sq in Square::ALL {
            assert_eq!(Square::from_fr(sq.file(), sq.rank()), sq);
            assert_eq!(sq.flip_vertical().flip_vertical(), sq);
            assert_eq!(sq.flip_horizontal().flip_horizontal(), sq);

            let s = sq.to_string();
            let b = s.as_bytes();
            assert_eq!(Square::from_ascii(b[0], b[1]), Some(sq));
        }
        assert_eq!(Square::from_ascii(b'i', b'1'), None);
        assert_eq!(Square::from_ascii(b'a', b'9'), None);
    }

    #[test]
    fn sq_bb() {
        for sq in Square::ALL {
            assert_eq!(sq.bb().count(), 1);
            assert!(sq.bb().only_one());
            assert!(sq.bb().contains(sq));
            assert_eq!(sq.bb().pop_lsb(), sq);
        }
    }
}
