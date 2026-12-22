use crate::db::DbPool;
use crate::email::SmtpEmailSender;

#[derive(Clone)]
pub struct AppState {
    pub db: DbPool,
    pub jwt_secret: String,
    pub email_sender: Option<SmtpEmailSender>,
}

impl AppState {
    pub fn new(db: DbPool, jwt_secret: String, email_sender: Option<SmtpEmailSender>) -> Self {
        Self {
            db,
            jwt_secret,
            email_sender,
        }
    }
}
