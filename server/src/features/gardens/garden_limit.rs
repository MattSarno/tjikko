use super::garden::Garden;

const GARDENS_PER_ACCOUNT: usize = 1;

pub fn can_add_another_garden(saved_gardens: &[Garden]) -> bool {
    saved_gardens.len() < GARDENS_PER_ACCOUNT
}
