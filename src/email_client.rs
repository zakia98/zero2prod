use crate::domain::SubscriberEmail;
use reqwest::Client;
#[derive(Clone)]
pub struct EmailClient {
    base_url: String,
    http_client: Client,
    sender: SubscriberEmail,
}

impl EmailClient {
    pub fn new(base_url: String, sender: SubscriberEmail) -> Self {
        Self {
            http_client: Client::new(),
            sender,
            base_url,
        }
    }
    pub fn send(
        &self,
        recipient: SubscriberEmail,
        subject: &str,
        html_content: &str,
        text_content: &str,
    ) -> Result<(), String> {
        todo!()
    }
}
