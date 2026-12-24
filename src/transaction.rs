use crate::{
    accounts::{
        Accounts::{
            self, Settlement, TransferProcessingFee, Wallet, WalletDepositProcessingExpense,
        },
        WalletExtra,
    },
    parser::{DepositParams, TransferParams},
};
use uuid::Uuid;
#[derive(Clone, Copy)]

pub struct Posting {
    pub account: Accounts,
    pub amount: i64,
}

pub struct Transaction {
    pub debit: Vec<Posting>,
    pub credit: Vec<Posting>,
    pub currency: String,
    pub idempotency_key: Uuid,
    pub transaction_id: Uuid,
}

impl Transaction {
    pub fn from_deposit(d: DepositParams) -> Self {
        Self {
            debit: vec![
                Posting {
                    account: Settlement,
                    amount: d.amount - d.fees,
                },
                Posting {
                    account: WalletDepositProcessingExpense,
                    amount: d.fees,
                },
            ],
            credit: vec![Posting {
                account: Wallet(WalletExtra {
                    wallet_id: d.wallet_id,
                }),
                amount: d.amount,
            }],
            currency: d.currency,
            idempotency_key: d.idempotency_key,
            transaction_id: Uuid::now_v7(),
        }
    }

    pub fn from_transfer(t: TransferParams) -> Self {
        Self {
            debit: vec![Posting {
                account: Wallet(WalletExtra {
                    wallet_id: t.wallet_id,
                }),
                amount: t.amount + t.fees,
            }],
            credit: vec![
                Posting {
                    account: Wallet(WalletExtra {
                        wallet_id: t.recipient_wallet_id,
                    }),
                    amount: t.amount,
                },
                Posting {
                    account: TransferProcessingFee,
                    amount: t.fees,
                },
            ],
            currency: t.currency,
            idempotency_key: t.idempotency_key,
            transaction_id: Uuid::now_v7(),
        }
    }
}
