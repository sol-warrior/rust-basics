## 10 Important Concepts of Rust

### 1. 🦀 Ownership (Rust Core Rules)

1. Every value in Rust has exactly one owner (variable) at a time.
2. Data can live either on the Stack or the Heap.
3. Heap-allocated data moves ownership, stack data that implements `Copy` is copied.
4. Stack (i32,bool, char). Heap (Strings , Vec , Hashmap)
5. When the owner goes out of scope, Rust automatically frees the value.

### 2. Borrowing and References

1. Borrowing means using a value without taking ownership.
2. A reference (& or &mut) is how borrowing is done, so `“borrowing” and “reference”` are closely related, but borrowing is the concept, and reference is the syntax.
3. If you borrow a variable, you are creating a reference to the original owner, allowing access without transferring ownership.

### 3. Mutable & Immutable

1. A mutable variable can be modified after it’s created.
2. By default, variables are immutable, meaning they cannot be changed.

### 4. Struct

1. A struct defines the structure or layout of related data fields.

### 5. Enum

1. An enum defines multiple possible variants, allowing you to choose between different types or states.

### 6. Traits & Impl

1. A trait defines shared behavior (what something can do).
2. The impl block provides the actual implementation logic of that behavior for a specific type.

   ```rust
     struct Account {
      balance: u32,
    }

    trait Deposit {
        fn deposit(&mut self, amount: u32);
    }

    trait Withdraw {
        fn withdraw(&mut self, amount: u32);
    }

    impl Deposit for Account {
        fn deposit(&mut self, amount: u32) {
            self.balance += amount;
        }
    }

    impl Withdraw for Account {
        fn withdraw(&mut self, amount: u32) {
            self.balance -= amount;
        }
    }

    fn main() {
        let mut acc = Account { balance: 0 };

        acc.deposit(100);
        acc.withdraw(50);

        println!("Balance at account : {:?}", acc.balance);
    }

   ```

### 7. Modules and Visibility

1. We use modules to organize code across multiple files.
2. By default, all items are private. Use `pub` to make them accessible outside the module.

   ```rust
      mod utils {
          pub fn greet() {
              println!("Hello Warrior!")
          }
      }

      fn main() {
          utils::greet();
      }

   ```

### 8. Error Handling

1. For error handling, we can use `?` with `Result` and `Option`. it’s not always necessary to write a `match` pattern.
2. We can also use the `match` pattern for error handling when we want more control.

   ```rust

   fn divide(a: f32, b: f32) -> Result<f32, String> {
       if b == 0.0 {
           return Err(String::from("Divide is not possible"));
       };

       Ok(a / b)
   }

   fn main() -> Result<(), String> {
       let val = divide(4.0, 6.0)?;

       println!("Val : {:?}", val);
       Ok(())
   }
   ```

### 9. Serialization & Deserialization

1. We store data on-chain using serialization, and we read data using deserialization.
2. We use the Borsh library to perform serialization and deserialization.

   ```rust

   use borsh::{BorshDeserialize, BorshSerialize, from_slice, to_vec};

   #[derive(BorshDeserialize, BorshSerialize, Debug)]
   struct Youtube {
       name: String,
       age: u32,
   }

   fn main() {
       let yn = Youtube {
           age: 1,
           name: "solwarrior".to_string(),
       };
       //serialize
       let encoded_a = to_vec(&yn).unwrap();
       println!("Serialized: {:?}", encoded_a);

       let decode_yn: Youtube = from_slice(&encoded_a).unwrap();

       println!("Deserialize : {:?}", decode_yn);
   }
   ```

### 10. Attributes & Derives

1. `#[derive(...)]` automatically implements common traits like Debug or Clone.
2. Debug allows printing the struct using {:?}.

   ```bash

     #[derive(Debug)]
      struct User {
          name: String,
      }
      fn main() {
          let user = User {
              name: "Solwarrior".to_string(),

          println!("User : {:?}", user);
      }

   ```
