use uuid::Uuid;

#[derive(Eq, Hash, PartialEq, Clone, Copy)]
pub enum Accounts {
    Settlement, // Company's Account
    Wallet(WalletExtra),
    TransferProcessingFee,
    WalletDepositProcessingExpense,
    AccountRecievable,
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub struct WalletExtra {
    pub wallet_id: Uuid,
}
