//! Print the certificate for the pinned event and verify it.
//!
//! ```text
//! cargo run --example summary
//! ```

use recognition_cert::{issue, verify};

fn main() {
    let certificate = issue().expect("the pinned event issues");
    let report = verify(&certificate);
    print!("{}", report.summary());
    println!("verdict: {}", report.verdict().code());
    if !report.accepted() {
        println!("refused: {}", report.detail());
    }
}
