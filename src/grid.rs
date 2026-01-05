use rand::seq::SliceRandom;
use std::num::NonZeroUsize;

pub struct Grid<T: crate::Tile> {
    cells: Vec<Cell<T>>,
    width: NonZeroUsize,
    height: NonZeroUsize,
}

impl<T: crate::Tile> Grid<T> {
    pub fn new(width: NonZeroUsize, height: NonZeroUsize) -> Self {
        let mut cells = Vec::with_capacity(width.get() * height.get());
        for _ in 0..width.get() * height.get() {
            cells.push(Cell::Quantic(T::all().collect::<Vec<_>>()));
        }
        Self { cells, width, height }
    }

    pub fn collapse(self) -> Result<CollapsedGrid<T>, String> {
        let mut rng = rand::rng();
        self.collapse_with_rng(&mut rng)
    }

    pub fn collapse_with_rng(self, rng: &mut rand::prelude::ThreadRng) -> Result<CollapsedGrid<T>, String> {
        let Self {
            mut cells,
            width,
            height,
        } = self;

        loop {
            /* If all cells are collapsed, we can exit */
            if cells.iter().all(Cell::is_collapsed) {
                let collapsed = cells.into_iter().map(Cell::to_tile).collect::<Option<Vec<_>>>();
                let cells = collapsed.ok_or_else(|| format!("Failed to collapse cells, but are cells are in collapsed state"))?;
                return Ok(CollapsedGrid { cells, width, height });
            }

            /* Find lowest entropy cell */
            let mut collapse_candidates = Vec::new();
            let mut candidate_entropy = usize::MAX;
            for cell_index in 0..cells.len() {
                let cell = &mut cells[cell_index];
                let entropy = match cell {
                    Cell::Quantic(tiles) => tiles.len(),
                    Cell::Collapsed(_) => continue,
                };
                if entropy == candidate_entropy {
                    collapse_candidates.push(cell_index);
                } else if entropy < candidate_entropy {
                    collapse_candidates.clear();
                    collapse_candidates.push(cell_index);
                    candidate_entropy = entropy;
                }
            }

            /* Select random cell and collapse */
            use rand::seq::IndexedRandom;
            let cell_to_collapse = *collapse_candidates
                .choose(rng)
                .ok_or_else(|| format!("No candidates to collapse"))?;

            cells[cell_to_collapse].collapse(rng)?;

            /* Propagate constraints */
            let mut constraint_stack = Vec::new();
            /* Initial constraints from collapsing a cell */
            /* Contraint on top cell */
            for (direction, neighbor) in crate::utils::neigbors(cell_to_collapse, width, height) {
                constraint_stack.push(Contraint {
                    from: cell_to_collapse,
                    target: neighbor,
                    concerned_border: direction.reverse(),
                })
            }

            while let Some(constraint) = constraint_stack.pop() {
                let (to_constrain, constraints) =
                    match crate::utils::double_index_mut(&mut cells, constraint.target, constraint.from) {
                        Some(cells) => cells,
                        None => continue,
                    };
                let cell_updated = to_constrain.constrain(constraint.concerned_border, constraints.states());
                if cell_updated {
                    for (direction, neighbor) in crate::utils::neigbors(constraint.target, width, height) {
                        constraint_stack.push(Contraint {
                            from: constraint.target,
                            target: neighbor,
                            concerned_border: direction.reverse(),
                        })
                    }
                }
            }
        }
    }
}

enum Cell<T: crate::Tile> {
    Collapsed(T),
    Quantic(Vec<T>),
}

impl<T: crate::Tile> Cell<T> {
    fn is_collapsed(&self) -> bool {
        match self {
            Self::Collapsed(_) => true,
            Self::Quantic(_) => false,
        }
    }

    fn to_tile(self) -> Option<T> {
        match self {
            Self::Collapsed(tile) => Some(tile),
            Self::Quantic(_) => None,
        }
    }

    fn collapse(&mut self, rng: &mut rand::prelude::ThreadRng) -> Result<(), String> {
        match self {
            Self::Collapsed(_) => Err(format!("Cell already collapsed")),
            Self::Quantic(cells) => {
                cells.shuffle(rng);
                let selected = cells.pop().ok_or_else(|| format!("Unable to collapse: no possible state"))?;
                *self = Self::Collapsed(selected);
                Ok(())
            }
        }
    }

    fn states(&self) -> &[T] {
        match self {
            Self::Collapsed(tile) => std::slice::from_ref(tile),
            Self::Quantic(tiles) => tiles.as_slice(),
        }
    }

    fn constrain(&mut self, concerned_border: crate::Direction, states: &[T]) -> bool {
        match self {
            Self::Collapsed(_) => false,
            Self::Quantic(tiles) => {
                let mut constraints_updated = false;
                tiles.retain(|tile| {
                    let mut tile_allowed = false;
                    for neighbor in states.iter() {
                        if tile.border(concerned_border) == neighbor.border(concerned_border.reverse()) {
                            tile_allowed = true;
                            break;
                        }
                    }
                    if tile_allowed == false {
                        constraints_updated = true;
                    }
                    tile_allowed
                });
                constraints_updated
            }
        }
    }
}

pub struct CollapsedGrid<T> {
    cells: Vec<T>,
    width: NonZeroUsize,
    height: NonZeroUsize,
}

impl<T> CollapsedGrid<T> {
    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.cells.chunks(self.width.get())
    }

    pub fn size(&self) -> (usize, usize) {
        (self.width.get(), self.height.get())
    }
}

struct Contraint {
    from: usize,
    target: usize,
    concerned_border: crate::Direction,
}
