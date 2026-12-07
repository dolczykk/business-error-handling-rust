use crate::{account::Account, transaction::transfer};
use rust_decimal::Decimal;

mod account;
mod transaction;

fn main() {
    let mut maria = Account::new(1, "Maria".to_owned(), Decimal::new(1000, 0))
        .expect("example account must be valid");
    let mut adam = Account::new(2, "Adam".to_owned(), Decimal::new(2000, 0))
        .expect("example account must be valid");

    println!("Current balances: {}, {}", maria, adam);

    match transfer(&mut maria, &mut adam, Decimal::new(4000, 0)) {
        Ok(()) => println!("Transfer completed: {}, {}", maria, adam),
        Err(err) => println!("Issue with completing transfer: {err}"),
    }
}
