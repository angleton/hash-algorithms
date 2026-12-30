fn main() {
    let message = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let message = if std::env::args().len() == 1 {
        "abc".to_owned()
    } else {
        message
    };
    println!(
        "{}",
        hex::encode(blake3_educational::digest(message.as_bytes()))
    );
}
