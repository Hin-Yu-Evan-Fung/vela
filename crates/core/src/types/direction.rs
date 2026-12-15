use crate::Colour;

#[repr(u8)]
#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug)]
#[rustfmt::skip]
pub enum Direction {
    N, S, E, W,
    NE, NW, SE, SW,
}

impl Direction {
    #[rustfmt::skip]
    pub const ALL: [Direction; 8] = [
        Direction::N, Direction::S, Direction::E, Direction::W,
        Direction::NE, Direction::NW, Direction::SE, Direction::SW,
    ];
    pub const ORTHO: [Direction; 4] = [Direction::N, Direction::S, Direction::E, Direction::W];
    pub const DIAG: [Direction; 4] = [Direction::NE, Direction::NW, Direction::SE, Direction::SW];

    #[inline(always)]
    pub const fn opposite(self) -> Direction {
        match self {
            Direction::N => Direction::S,
            Direction::S => Direction::N,
            Direction::E => Direction::W,
            Direction::W => Direction::E,
            Direction::NE => Direction::SW,
            Direction::NW => Direction::SE,
            Direction::SE => Direction::NW,
            Direction::SW => Direction::NE,
        }
    }

    #[inline(always)]
    pub const fn forward(colour: Colour) -> Direction {
        match colour {
            Colour::White => Direction::N,
            Colour::Black => Direction::S,
        }
    }

    #[inline(always)]
    pub const fn forward_left(colour: Colour) -> Direction {
        match colour {
            Colour::White => Direction::NW,
            Colour::Black => Direction::SW,
        }
    }

    #[inline(always)]
    pub const fn forward_right(colour: Colour) -> Direction {
        match colour {
            Colour::White => Direction::NE,
            Colour::Black => Direction::SE,
        }
    }
}
