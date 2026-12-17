// 115: Your own error type
//
// An enum can list everything that may go wrong. Callers can then react to
// each case, which is hard to do with a plain text message.
//
// Run: ./run 115

#[derive(Debug, PartialEq)]
enum WithdrawError {
    AccountLocked,
    NotEnough { missing: u32 },
}

fn withdraw(balance: u32, amount: u32, locked: bool) -> Result<u32, WithdrawError> {
    if locked {
        return Err(WithdrawError::AccountLocked);
    }
    if amount > balance {
        return Err(WithdrawError::NotEnough { missing: amount - balance });
    }
    Ok(balance - amount)
}

fn main() {
    println!("{:?}", withdraw(100, 30, false));

    for result in [withdraw(100, 130, false), withdraw(100, 1, true)] {
        match result {
            Ok(left) => println!("{left} left"),
            Err(WithdrawError::NotEnough { missing }) => println!("short by {missing}"),
            Err(WithdrawError::AccountLocked) => println!("call the bank"),
        }
    }
}

// TRY IT: add a LimitExceeded error for amounts over 1000.
