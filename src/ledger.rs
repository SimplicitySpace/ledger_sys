use std::collections::HashMap;

use crate::{accounts::Accounts, transaction::Transaction};

pub struct Ledger {
    journal: Vec<Transaction>,
    balances: HashMap<Accounts, i64>,
}
impl Ledger {
    pub fn new() -> Self {
        Self {
            journal: Vec::new(),
            balances: HashMap::new(),
        }
    }

    pub fn commit(&mut self, t: Transaction) {
        for i in t.credit.iter() {
            let account = self.balances.entry(i.account);
            account.and_modify(|a| *a -= i.amount).or_insert(-i.amount);
        }
        for i in t.debit.iter() {
            let account = self.balances.entry(i.account);
            account.and_modify(|a| *a += i.amount).or_insert(i.amount);
        }

        self.journal.push(t);
    }
}
