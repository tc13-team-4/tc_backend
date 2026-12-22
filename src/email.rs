use std::env;

use lettre::{
    message::Mailbox, transport::smtp::authentication::Credentials, AsyncSmtpTransport,
    AsyncTransport, Message, Tokio1Executor,
};
#[derive(Clone)]
pub struct SmtpEmailSender {
    from: Mailbox,
    transport: AsyncSmtpTransport<Tokio1Executor>,
}

#[derive(sqlx::FromRow)]
pub struct HiredCandidateEmail {
    pub recipient_email: String,
    pub candidate_name: String,
    pub job_title: String,
}

fn optional_env(name: &str) -> Result<Option<String>, String> {
    match env::var(name) {
        Ok(value) if value.trim().is_empty() => Ok(None),
        Ok(value) => Ok(Some(value)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => Err(format!("{name} must be valid UTF-8")),
    }
}

impl SmtpEmailSender {
    pub fn from_env() -> Result<Option<Self>, String> {
        let host = optional_env("SMTP_HOST")?;
        let port = optional_env("SMTP_PORT")?;
        let username = optional_env("SMTP_USERNAME")?;
        let password = optional_env("SMTP_PASSWORD")?;
        let from = optional_env("SMTP_FROM")?;

        let configured = [
            host.is_some(),
            port.is_some(),
            username.is_some(),
            password.is_some(),
            from.is_some(),
        ];
        if configured.iter().all(|is_set| !is_set) {
            return Ok(None);
        }
        if configured.iter().any(|is_set| !is_set) {
            return Err(
                "SMTP_HOST, SMTP_PORT, SMTP_USERNAME, SMTP_PASSWORD, and SMTP_FROM must all be set"
                    .into(),
            );
        }

        let host = host.expect("SMTP host presence was validated");
        let port = port
            .expect("SMTP port presence was validated")
            .parse::<u16>()
            .map_err(|_| "SMTP_PORT must be a valid port number")?;
        if port == 0 {
            return Err("SMTP_PORT must be greater than zero".into());
        }
        let username = username.expect("SMTP username presence was validated");
        let password = password.expect("SMTP password presence was validated");
        let from = from
            .expect("SMTP from address presence was validated")
            .parse::<Mailbox>()
            .map_err(|_| "SMTP_FROM must be a valid email address")?;
        let transport = AsyncSmtpTransport::<Tokio1Executor>::relay(host.trim())
            .map_err(|_| "SMTP_HOST must be a valid SMTP relay host")?
            .port(port)
            .credentials(Credentials::new(username, password))
            .build();

        Ok(Some(Self { from, transport }))
    }

    pub async fn send_hire_congratulations(
        &self,
        email: &HiredCandidateEmail,
    ) -> Result<(), String> {
        let recipient = email
            .recipient_email
            .parse::<Mailbox>()
            .map_err(|_| "candidate account has an invalid email address".to_string())?;
        let body = format!(
            "Hello {},\n\nCongratulations! Your application for {} has been approved . We are pleased to let you know that you have been selected. Our team will contact you with the next steps.\n\nBest regards,\nTeam 4\n",
            email.candidate_name, email.job_title
        );
        let message = Message::builder()
            .from(self.from.clone())
            .to(recipient)
            .subject("Congratulations on your application")
            .body(body)
            .map_err(|error| format!("failed to build hire congratulations email: {error}"))?;

        self.transport
            .send(message)
            .await
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}
