use std::fs; // bring the file-system module into scope
use std::thread;
use std::time::Duration;

fn main() {
    println!("Hello from Rust!"); // println! is a macro (the ! says so)

    let name = "myRIO"; // variables are immutable by default
    let mut counter = 0; // `mut` makes a variable changeable

    while counter < 3 {
        counter += 1;
        println!("Tick {counter} on {name}"); // {} inserts a value
        thread::sleep(Duration::from_millis(500));
    }

    let celsius = 25.0; // the type (f64) is inferred
    println!("{celsius} C = {:.1} F", to_fahrenheit(celsius));

    // Functions that can fail return a Result: Ok(value) or Err(error).
    // `match` makes you handle both cases.
    match read_cpu_model() {
        Ok(model) => println!("CPU: {model}"),
        Err(e) => println!("Could not read CPU info: {e}"),
    }
}

// Parameter and return types are always written for functions.
fn to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0 // last expression without `;` is the return value
}

fn read_cpu_model() -> Result<String, std::io::Error> {
    // `?` returns the error to the caller early if reading fails
    let text = fs::read_to_string("/proc/cpuinfo")?;
    let line = text
        .lines()
        .find(|l| l.starts_with("model name") || l.starts_with("Hardware"))
        .unwrap_or("unknown");
    Ok(line.to_string())
}