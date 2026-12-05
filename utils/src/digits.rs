pub struct DigitsBase10 {
    num: usize,
    mask: usize,
}

impl Iterator for DigitsBase10 {
    type Item = usize;

    fn next(&mut self) -> Option<Self::Item> {
        if self.mask == 0 {
            return None;
        }
        let digit = (self.num / self.mask) % 10;
        self.mask /= 10;
        Some(digit)
    }
}

pub trait Digits {
    /// Iterate over the digits of this number in base 10
    fn digits(self) -> DigitsBase10;
}

impl Digits for usize {
    fn digits(self) -> DigitsBase10 {
        // Largest power of 10 that is <= self (or 1 when self is 0, so 0 yields [0]).
        let mask = 10usize.pow(self.checked_ilog10().unwrap_or(0));
        DigitsBase10 { num: self, mask }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits() {
        assert_eq!(0.digits().collect::<Vec<_>>(), vec![0]);
        assert_eq!(7.digits().collect::<Vec<_>>(), vec![7]);
        assert_eq!(10.digits().collect::<Vec<_>>(), vec![1, 0]);
        assert_eq!(12345.digits().collect::<Vec<_>>(), vec![1, 2, 3, 4, 5]);
        assert_eq!(
            usize::MAX.digits().collect::<Vec<_>>().len(),
            usize::MAX.to_string().len()
        );
    }
}
