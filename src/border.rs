pub trait Border: Eq {}

impl<T: Eq> Border for T {}
