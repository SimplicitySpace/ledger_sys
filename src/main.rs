use std::io::ErrorKind;

use crate::{
    ledger::Ledger,
    parser::{Event, ParseError, Parser},
    transaction::Transaction,
};

mod accounts;
mod ledger;
mod parser;
mod transaction;
mod types;
fn main() -> Result<(), ParseError> {
    println!("Hello, world!");
    let json_data = r#"{
  "customer_wallet_id": "ac0b9a45-93ac-4047-a359-f3f43fa0e6ea",
  "amount": 40000,
  "currency": "NGN",
  "transaction_type": "Deposit",
  "fees": 20,
  "idempotency_key": "c3e1619c-d754-49a6-b183-c41d08c5a179"
}"#;

    let u_event = Parser::parse_transaction_json(json_data.to_string());

    let event = match u_event {
        Ok(e) => Ok(e),
        Err(error) => Err(error),
    };
    let mut ledger = Ledger::new();
    match event {
        Ok(e) => match e {
            Event::Deposit(d) => {
                let t = Transaction::from_deposit(d);
                ledger.commit(t);
            }
            Event::Transfer(t) => {
                let t = Transaction::from_transfer(t);
                ledger.commit(t);
            }
        },
        Err(_) => todo!(),
    }
    Ok(())
}
