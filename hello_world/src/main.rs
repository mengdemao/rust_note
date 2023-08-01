

// 注释
fn main() {
    /* 注释 */
    let _xi32: i32 = 5;
    let _xu32: u32 = 5;
    let _xi64: i64 = 10;
    let _xu64: u64 = 10;
    let _xi128: i128 = 5;
    let _xu128: u128 = 5;
    let _xisize: isize = 10;
    let _xusize: usize = 10;
    function_noreturn();
    function_return();

    if _xi128 > 10 {
        print!("Ha");
    } else if _xu128 > 3 {
        print!("Hi");
    } else {
        println!("Fuck");
    }

    let mut number = 1;
    while number != 4 {
        println!("{}", number);
        number += 1;
    }
}


fn function_return() -> i32 {
    println!("Hello, World!");
    return 0;
}

fn function_noreturn() {
    println!("Hello, World!");
}

