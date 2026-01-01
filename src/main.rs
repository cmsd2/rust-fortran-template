pub mod hello;

fn main() {
    println!("Hello, world!");
    unsafe { hello::foo(); }
    let result = unsafe { hello::bar() };
    println!("Result from bar(): {}", result);
}
