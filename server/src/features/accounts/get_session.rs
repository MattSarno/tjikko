use super::current_user::CurrentUser;

pub async fn get_session(CurrentUser(user): CurrentUser) -> String {
    user.email
}
