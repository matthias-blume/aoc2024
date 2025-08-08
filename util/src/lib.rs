pub mod iter {

    pub trait BoxingIterator : Iterator {
        fn boxed(self) -> Box<[Self::Item]>;
    }

    impl<I> BoxingIterator for I where I: Iterator {
        fn boxed(self) -> Box<[Self::Item]> {
            self.collect::<Box<_>>()
        }
    }
}
