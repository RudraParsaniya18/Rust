struct BankAccount {
    account_number: u32,
    holder_name: Stirng,
    balance: f64,
}

fn main(){
    let mut account = BankAccount{
        account_number: 102,
        holder_name: Stirng::from("Singh"),
        balance: 30000.0,
    }

    account.display(),
    account.deposite(10000.0);
    account.withdraw(29000.0);
    account.withdraw(3000.0);
    println!("current balance: {}", account.currentbalance());
}

impl BankAccount{
    fn display(&self){
        println!("----Account detail----");
        println!("Account number: {}", self.account_number);
        println!("Holder Name: {}", self.holder_name);
        println!("Balance: {}", self.balance);
    }

    fn deposite(&mut self, amount: f64 ){
        if amount > 0.0{
            self.balance += amount;
            println!("deposited: {}", amount);
        }
        else{
            println!("deposite amount must be greater than zero");
        }
    }

    fn withdraw(&mut self, amount: f64){
        if amount <= 0.0{
            println!("withdraw amount must be greater than the zero");
        }
        else if amount > self.balance{
            println!("insufficient balance");
        }
        else{
            self.balance -= amount;
            println!("Withdraw: {}", amount);
        }
    }

    fn check_balance(&self) ->  f64{
        self.balance
    }
}