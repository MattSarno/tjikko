pub enum CodeDelivery {
    Sent { code_length: usize },
    LimitReached,
    Unavailable,
}

pub enum CodeCheck {
    Right(VerifiedUser),
    Bad,
    Malformed,
    LimitReached,
    Unavailable,
}

pub struct VerifiedUser {
    pub auth_provider_id: String,
    pub email: String,
}
