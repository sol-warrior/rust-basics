#[derive(Debug)]
struct User {
    name: String,
}

fn main() {
    let user = User {
        name: "solwarrior".to_string(),
    };

    println!("\n\n Name : {:?}", user);
}

// use borsh::{BorshDeserialize, BorshSerialize, from_slice, to_vec};

// #[derive(BorshDeserialize, BorshSerialize, Debug)]
// struct User {
//     name: String,
//     age: u32,
// }

// fn main() {
//     println!("\n\n");

//     let user = User {
//         name: "solwarrior".to_string(),
//         age: 11,
//     };

//     println!("User : Name: {} , Age : {}", user.name, user.age);

//     let user_serialize = to_vec(&user).unwrap();
//     println!("User Serialize: {:?}", user_serialize);

//     let user_deserialize: User = from_slice(&user_serialize).unwrap();
//     println!("User Deserialize : {:?}", user_deserialize);

//     println!("\n\n");
// }

// fn divide(a: f32, b: f32) -> Result<f32, String> {
//     if b == 0.0 {
//         return Err("Divide is not possible".to_string());
//     }

//     Ok(a / b)
// }

// fn main() -> Result<(), String> {
//     println!("\n\n\n______Hello Warrior!______\n");

//     let val = divide(8.0, 0.0)?;

//     println!("Val : {:?}", val);

//     println!("\n\n\n____________\n");

//     Ok(())
// }
// fn main() {
//     println!("\n\n\n______Hello Warrior!______\n");

//     // let val = divide(8.0, 0.0);

//     match divide(2.0, 0.0) {
//         Ok(val) => println!("Value : {}", val),
//         Err(error) => println!("Error : {}", error),
//     }
//     // println!("Val : {:?}", val);

//     println!("\n\n\n____________\n");
// }

// mod instructions {

//     pub fn hello_warriror() {
//         println!("Hello Warrrior!");
//     }
// }

// fn main() {
//     // println!("\n\n\n______Hello Warrior!______\n");

//     println!("\n\n\n____________\n");
//     instructions::hello_warriror();
// }

// struct Account {
//     balance: u64,
// }

// trait Deposit {
//     fn deposit(&mut self, bal: u64);
// }

// trait Withdraw {
//     fn withdraw(&mut self, bal: u64);
// }

// impl Deposit for Account {
//     fn deposit(&mut self, bal: u64) {
//         self.balance += bal;
//     }
// }

// impl Withdraw for Account {
//     fn withdraw(&mut self, bal: u64) {
//         self.balance -= bal;
//     }
// }

// fn main() {
//     println!("\n\n\n______Hello Warrior!______\n");

//     let mut acc = Account { balance: 0 };
//     acc.deposit(108);
//     acc.withdraw(8);
//     acc.deposit(100);
//     println!("Account Balance : {}", acc.balance);
//     println!("\n\n\n");
// }

// enum Status {
//     PENDING,
//     PROGRESS,
//     COMPLETE,
// }

// fn main() {
//     println!("\n\n\n______Hello Warrior!______\n");

//     print_status(Status::COMPLETE);
//     println!("\n\n\n");
// }

// fn print_status(status: Status) {
//     match status {
//         Status::PENDING => println!("Pending ..."),
//         Status::PROGRESS => println!("Progress ...."),
//         Status::COMPLETE => println!("Complete..."),
//         _ => println!("None"),
//     }
// }
