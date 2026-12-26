const LONGEST_EMAIL: usize = 254;

pub fn is_possible_email(email: &str) -> bool {
    email.contains('@') && email.len() <= LONGEST_EMAIL
}
