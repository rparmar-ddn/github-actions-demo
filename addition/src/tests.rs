#[cfg(test)]
mod tests{
    use crate::add;

    #[test]
    fn add_test() {
        assert_eq!(add(2, 2), 4);
    }
}