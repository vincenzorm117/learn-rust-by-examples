// 057: A borrow ends at its last use
//
// A reference counts as in use only until the last line that mentions it, not
// until the end of its scope. This often makes code compile after simply
// reordering lines.
//
// Run: ./run 57

fn main() {
    let mut n = 1;

    let r = &n;
    println!("{r}"); // last use of r: the borrow ends here

    n += 1; // allowed, although r is still in scope
    println!("{n}");

    // println!("{n} {r}"); let m = &mut n; *m = 0; println!("{r}"); // ERROR E0506: r is used again later
}

// TRY IT: in the commented line, work out which use of `r` causes the trouble.
