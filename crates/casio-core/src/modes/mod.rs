pub mod m01_calculate;
pub mod m02_complex;
pub mod m03_base_n;
pub mod m04_matrix;
pub mod m05_vector;
pub mod m06_statistics;
pub mod m07_distribution;
pub mod m08_table;
pub mod m09_equation_func;
pub mod m10_inequality;
pub mod m11_verify;
pub mod m12_ratio;

/// Stable sort for the short lists of a calculator: one small loop instead of a copy of the
/// `std` sort, 3 KB of WASM, for every element type.
pub(crate) fn sort_short<T>(items: &mut [T], before: impl Fn(&T, &T) -> bool) {
    for end in 1..items.len() {
        let mut i = end;
        while i > 0 && before(&items[i], &items[i - 1]) {
            items.swap(i, i - 1);
            i -= 1;
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sort_short_is_the_stable_sort_of_std() {
        let mut items: Vec<(u32, u32)> = (0..60).map(|i| (i * 37 % 11, i)).collect();
        let mut expected = items.clone();
        expected.sort_by_key(|a| a.0);
        super::sort_short(&mut items, |a, b| a.0 < b.0);
        assert_eq!(items, expected);
    }
}
