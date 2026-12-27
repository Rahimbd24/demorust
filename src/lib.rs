use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    if name.trim().is_empty() {
        "আসসালামু আলাইকুম! Rust থেকে শুভেচ্ছা 🦀".to_string()
    } else {
        format!("আসসালামু আলাইকুম, {}! Rust থেকে শুভেচ্ছা 🦀", name.trim())
    }
}

#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[wasm_bindgen]
pub fn fibonacci(n: u32) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        let t = a + b;
        a = b;
        b = t;
    }
    a
}
