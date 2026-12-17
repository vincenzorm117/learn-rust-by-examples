// 095: Moving only some fields out
//
// Taking one field out of a struct moves just that field. The other fields
// stay usable, but the struct as a whole does not. Matching on a reference
// avoids the move.
//
// Run: ./run 95

#[derive(Debug)]
struct User {
    name: String,
    email: String,
}

fn main() {
    let user = User { name: String::from("Ada"), email: String::from("ada@example.com") };

    // Matching on &user: both variables are references, nothing moves.
    let User { name, email } = &user;
    println!("{name} {email}");

    let name = user.name; // moves this field only
    println!("{name}");
    println!("{}", user.email); // still there
    // println!("{user:?}"); // ERROR E0382: borrow of partially moved value
}

// TRY IT: make the last line compile by cloning the name instead of moving it.
