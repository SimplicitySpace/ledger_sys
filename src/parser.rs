use serde_json::Error;
use uuid::Uuid;

use crate::{
    parser::Event::{Deposit, Transfer},
    types::MiscServiceReqIntoParser,
};

pub struct Parser;
pub enum Event {
    Deposit(DepositParams),
    Transfer(TransferParams),
}

pub struct DepositParams {
    pub wallet_id: Uuid,
    pub fees: i64,
    pub currency: String,
    pub amount: i64,
    pub idempotency_key: Uuid,
}

pub struct TransferParams {
    pub wallet_id: Uuid,
    pub recipient_wallet_id: Uuid,
    pub fees: i64,
    pub amount: i64,
    pub currency: String,
    pub idempotency_key: Uuid,
}

#[derive(Debug)]
pub enum ParseError {
    MalFormedCommand(Error),
    IrregularAccountType,
    UnknownTransactionType,
    UnableToCompleteReq(String),
    NonPositiveAmount,
    NegativeFee,
    FeeExceedsAmount,
    UnsupportedCurrency(String),
    UnexpectedField(String),
    SelfTransfer,
}

const SUPPORTED_CURRENCIES: [&str; 2] = ["NGN", "USD"];

impl Parser {
    fn validate_common(req: &MiscServiceReqIntoParser) -> Result<(), ParseError> {
        if req.amount <= 0 {
            return Err(ParseError::NonPositiveAmount);
        }
        if req.fees < 0 {
            return Err(ParseError::NegativeFee);
        }
        if req.fees > req.amount {
            return Err(ParseError::FeeExceedsAmount);
        }
        if !SUPPORTED_CURRENCIES.contains(&req.currency.as_str()) {
            return Err(ParseError::UnsupportedCurrency(req.currency.clone()));
        }
        Ok(())
    }

    pub fn parse_transaction_json(command: String) -> Result<Event, ParseError> {
        let structure: MiscServiceReqIntoParser = match serde_json::from_str(&command) {
            Ok(s) => s,
            Err(e) => return Err(ParseError::MalFormedCommand(e)),
        };
        Self::validate_common(&structure)?;

        match structure.transaction_type.as_str() {
            "Deposit" if structure.recipient_wallet_id.is_some() => Err(
                ParseError::UnexpectedField("recipient_wallet_id".to_string()),
            ),
            "Deposit" => Ok(Deposit(DepositParams {
                wallet_id: structure.customer_wallet_id,
                fees: structure.fees,
                currency: structure.currency,
                amount: structure.amount,
                idempotency_key: structure.idempotency_key,
            })),
            "Transfer" => {
                let recipeint_id = match structure.recipient_wallet_id {
                    Some(r) => r,
                    None => {
                        return Err(ParseError::UnableToCompleteReq(
                            "Empty recipient_wallet_id".to_string(),
                        ));
                    }
                };
                if recipeint_id == structure.customer_wallet_id {
                    return Err(ParseError::SelfTransfer);
                }
                Ok(Transfer(TransferParams {
                    wallet_id: structure.customer_wallet_id,
                    recipient_wallet_id: recipeint_id,
                    fees: structure.fees,
                    amount: structure.amount,
                    idempotency_key: structure.idempotency_key,
                    currency: structure.currency,
                }))
            }
            _ => {
                return Err(ParseError::UnknownTransactionType);
            }
        }
    }
}
