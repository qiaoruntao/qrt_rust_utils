use getitdone::{Caller, Config, RequestError};
use mongodb::options::ClientOptions;

use crate::entity::tg_message::TgMessage;

pub mod entity;

pub struct NotificationManager {
    caller: Caller,
}

impl NotificationManager {
    pub async fn send_text_message(&self, text: String) -> Result<String, RequestError> {
        let tg_message = TgMessage::build_text(text);
        self.caller.dispatch(tg_message).await
    }

    pub async fn init(
        connection_str: impl AsRef<str>,
        collection_name: impl AsRef<str>,
    ) -> NotificationManager {
        let mongo_uri = connection_str.as_ref();
        let client_options = ClientOptions::parse(mongo_uri)
            .await
            .expect("failed to parse notification mongo uri");
        let database = client_options
            .default_database
            .clone()
            .expect("notification mongo uri missing default database");
        let config = Config::builder()
            .mongo_uri(mongo_uri)
            .database(database)
            .collection(collection_name.as_ref())
            .request_timeout(None)
            .build();
        let caller = Caller::connect(config)
            .await
            .expect("failed to init NotificationManager getitdone caller");
        NotificationManager { caller }
    }
}
