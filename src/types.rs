use serde::Deserialize;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct MiscServiceReqIntoParser {
    pub customer_wallet_id: Uuid,
    pub recipient_wallet_id: Option<Uuid>,
    pub amount: i64,
    pub currency: String,
    pub transaction_type: String,
    pub idempotency_key: Uuid,
    pub fees: i64,
}
