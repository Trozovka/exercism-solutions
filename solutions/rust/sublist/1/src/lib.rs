#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}

pub fn sublist(first_list: &[i32], second_list: &[i32]) -> Comparison {
    if first_list == second_list {
        Comparison::Equal
    } else if contains(second_list, first_list) {
        Comparison::Sublist
    } else if contains(first_list, second_list) {
        Comparison::Superlist
    } else {
        Comparison::Unequal
    }
}

fn contains(big: &[i32], small: &[i32]) -> bool {
    small.is_empty() || big.windows(small.len()).any(|w| w == small)
}
