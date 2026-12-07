use garde::Validate;
use rust_decimal::Decimal;
use std::fmt;

#[derive(Debug, Validate)]
pub struct Account {
    #[garde(range(min = 1))]
    pub id: i32,
    #[garde(custom(validate_name))]
    pub name: String,
    #[garde(custom(validate_balance))]
    pub money: Decimal,
}

fn validate_name(name: &str, _: &()) -> garde::Result {
    if name.trim().is_empty() {
        return Err(garde::Error::new("account name must not be blank"));
    }

    Ok(())
}

fn validate_balance(money: &Decimal, _: &()) -> garde::Result {
    if *money < Decimal::ZERO {
        return Err(garde::Error::new("account balance must not be negative"));
    }

    Ok(())
}

impl Account {
    pub fn new(id: i32, name: String, money: Decimal) -> Result<Self, garde::Report> {
        let account = Self { id, name, money };
        account.validate()?;
        Ok(account)
    }
}

impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} -> {}", self.name, self.money)
    }
}
