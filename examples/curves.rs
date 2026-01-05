use std::io::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Border {
    Empty,
    Simple,
    Double,
}

#[derive(Debug, Clone, Copy)]
struct Tile {
    /// Top, Right, Bottom, Left
    borders: [Border; 4],
    symbol: char,
}

const TILES: &[Tile] = &[
    Tile {
        borders: [Border::Empty, Border::Empty, Border::Empty, Border::Empty],
        symbol: ' ',
    },
    Tile {
        borders: [Border::Empty, Border::Simple, Border::Empty, Border::Simple],
        symbol: '─',
    },
    Tile {
        borders: [Border::Empty, Border::Simple, Border::Simple, Border::Empty],
        symbol: '╭',
    },
    Tile {
        borders: [Border::Simple, Border::Empty, Border::Empty, Border::Simple],
        symbol: '╯',
    },
    Tile {
        borders: [Border::Empty, Border::Empty, Border::Simple, Border::Simple],
        symbol: '╮',
    },
    Tile {
        borders: [Border::Simple, Border::Simple, Border::Empty, Border::Empty],
        symbol: '╰',
    },
    Tile {
        borders: [Border::Simple, Border::Simple, Border::Empty, Border::Simple],
        symbol: '┴',
    },
    Tile {
        borders: [Border::Empty, Border::Simple, Border::Simple, Border::Simple],
        symbol: '┬',
    },
    Tile {
        borders: [Border::Simple, Border::Double, Border::Simple, Border::Double],
        symbol: '╪',
    },
    Tile {
        borders: [Border::Double, Border::Simple, Border::Double, Border::Simple],
        symbol: '╫',
    },
    Tile {
        borders: [Border::Empty, Border::Double, Border::Double, Border::Empty],
        symbol: '╔',
    },
    Tile {
        borders: [Border::Empty, Border::Empty, Border::Double, Border::Double],
        symbol: '╗',
    },
    Tile {
        borders: [Border::Double, Border::Empty, Border::Empty, Border::Double],
        symbol: '╝',
    },
    Tile {
        borders: [Border::Double, Border::Double, Border::Empty, Border::Empty],
        symbol: '╚',
    },
    Tile {
        borders: [Border::Empty, Border::Double, Border::Empty, Border::Double],
        symbol: '═',
    },
];

impl pistis::Tile for Tile {
    type Border = Border;
    fn border(&self, direction: pistis::Direction) -> &Self::Border {
        &self.borders[direction.as_index()]
    }
    fn all() -> impl Iterator<Item = Self> {
        TILES.iter().cloned()
    }
}

fn main() -> std::io::Result<()> {
    let width = std::num::NonZeroUsize::new(40).unwrap();
    let height = std::num::NonZeroUsize::new(20).unwrap();
    let grid = pistis::Grid::<Tile>::new(width, height);
    let collapsed = grid.collapse().unwrap();

    let mut output = std::io::stdout();
    let mut buffer = [0u8; 4];

    for row in collapsed.rows() {
        for tile in row.iter() {
            let symbol = tile.symbol.encode_utf8(&mut buffer);
            output.write(symbol.as_bytes())?;
        }
        let new_line = '\n'.encode_utf8(&mut buffer);
        output.write(new_line.as_bytes())?;
    }
    output.flush()?;

    Ok(())
}
