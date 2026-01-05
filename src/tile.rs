pub trait Tile {
    type Border: crate::Border;
    fn border(&self, direction: crate::Direction) -> &Self::Border;
    fn all() -> impl Iterator<Item = Self>;
}
