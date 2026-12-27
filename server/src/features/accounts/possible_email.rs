const LONGEST_EMAIL: usize = 254;

pub fn is_possible_email(email: &str) -> bool {
    let Some((name, domain)) = email.split_once('@') else {
        return false;
    };

    email.len() <= LONGEST_EMAIL
        && !email.contains(char::is_whitespace)
        && !name.is_empty()
        && is_possible_domain(domain)
}

fn is_possible_domain(domain: &str) -> bool {
    domain.contains('.') && !domain.contains('@') && domain.split('.').all(|part| !part.is_empty())
}
