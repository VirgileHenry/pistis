use std::num::NonZeroUsize;

pub fn neigbors(
    center: usize,
    grid_width: NonZeroUsize,
    grid_height: NonZeroUsize,
) -> impl Iterator<Item = (crate::Direction, usize)> {
    let x = center % grid_width.get();
    let y = center / grid_width.get();
    let neighbors = [
        /* Top, if the center is not on the top row */
        if y > 0 {
            Some((crate::Direction::Top, center - grid_width.get()))
        } else {
            None
        },
        /* Right, if the center is not on the right column  */
        if x < grid_width.get() - 1 {
            Some((crate::Direction::Right, center + 1))
        } else {
            None
        },
        /* Bottom, if the center is not on the last row */
        if y < grid_height.get() - 1 {
            Some((crate::Direction::Bottom, center + grid_width.get()))
        } else {
            None
        },
        /* Left, if the center is not on the left side */
        if x > 0 {
            Some((crate::Direction::Left, center - 1))
        } else {
            None
        },
    ];
    neighbors.into_iter().filter(Option::is_some).map(Option::unwrap)
}

pub fn double_index_mut<T>(slice: &mut [T], idx_a: usize, idx_b: usize) -> Option<(&mut T, &mut T)> {
    if idx_a < slice.len() && idx_b < slice.len() {
        if idx_a < idx_b {
            let (lower, upper) = slice.split_at_mut(idx_b);
            Some((&mut lower[idx_a], &mut upper[0]))
        } else if idx_a > idx_b {
            let (lower, upper) = slice.split_at_mut(idx_a);
            Some((&mut upper[0], &mut lower[idx_b]))
        } else {
            None
        }
    } else {
        None
    }
}
