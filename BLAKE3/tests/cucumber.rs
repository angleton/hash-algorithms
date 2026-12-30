use blake3_educational::{Output, chunk, compression, tree};
use cucumber::{World, given, then, when};

#[derive(Debug, Default, World)]
struct Blake3World {
    message: Vec<u8>,
    words: [u32; 16],
    output: Option<Output>,
    bytes: Vec<u8>,
}

#[given(expr = "the message {string}")]
fn given_message(world: &mut Blake3World, message: String) {
    world.message = message.into_bytes();
}

#[given(expr = "an input of {int} bytes repeating values 0 through 250")]
fn given_pattern(world: &mut Blake3World, length: usize) {
    world.message = (0..length).map(|index| (index % 251) as u8).collect();
}

#[when("I parse the BLAKE3 block")]
fn when_parse(world: &mut Blake3World) {
    world.words = chunk::block_words(&world.message);
}

#[then(expr = "the first little-endian word should equal {string}")]
fn then_first_word(world: &mut Blake3World, expected: String) {
    assert_eq!(
        world.words[0],
        u32::from_str_radix(&expected, 16).expect("valid hex word")
    );
}

#[then("the remaining words should be zero")]
fn then_remaining_words(world: &mut Blake3World) {
    assert!(world.words[1..].iter().all(|&word| word == 0));
}

#[when("I compress an empty root block")]
fn when_compress_empty(world: &mut Blake3World) {
    assert!(world.message.is_empty());
    let words = compression::compress(
        compression::IV,
        [0; 16],
        0,
        0,
        compression::CHUNK_START | compression::CHUNK_END | compression::ROOT,
    );
    world.bytes = words[..8]
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect();
}

#[when(expr = "I process the chunk with counter {int}")]
fn when_chunk(world: &mut Blake3World, counter: u64) {
    world.output = Some(chunk::chunk_output(&world.message, counter));
}

#[then(expr = "the final block length should be {int}")]
fn then_block_len(world: &mut Blake3World, expected: u32) {
    assert_eq!(
        world.output.expect("chunk has been processed").block_len,
        expected
    );
}

#[then(expr = "the chunk counter should be {int}")]
fn then_counter(world: &mut Blake3World, expected: u64) {
    assert_eq!(
        world.output.expect("chunk has been processed").counter,
        expected
    );
}

#[then(expr = "the final block flags should be {int}")]
fn then_flags(world: &mut Blake3World, expected: u32) {
    assert_eq!(
        world.output.expect("chunk has been processed").flags,
        expected
    );
}

#[when("I reduce the BLAKE3 tree")]
fn when_tree(world: &mut Blake3World) {
    world.output = Some(tree::root_output(&world.message));
}

#[then("the root should be a parent node")]
fn then_parent(world: &mut Blake3World) {
    let output = world.output.expect("tree has been reduced");
    assert_eq!(output.flags, compression::PARENT);
    assert_eq!(output.counter, 0);
    assert_eq!(output.block_len, 64);
}

#[when(expr = "I emit {int} root bytes")]
fn when_root_bytes(world: &mut Blake3World, length: usize) {
    world.bytes = world
        .output
        .expect("root inputs are available")
        .root_bytes(length);
}

#[when("I calculate the BLAKE3 hash")]
fn when_hash(world: &mut Blake3World) {
    world.bytes = blake3_educational::digest(&world.message).to_vec();
}

#[then(expr = "the resulting bytes should equal {string}")]
fn then_bytes(world: &mut Blake3World, expected: String) {
    assert_eq!(
        world.bytes,
        hex::decode(expected).expect("valid scenario hex")
    );
}

#[tokio::main]
async fn main() {
    Blake3World::cucumber()
        .with_default_cli()
        .fail_on_skipped()
        .run_and_exit("features")
        .await;
}
