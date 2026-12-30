//! Stage-level and end-to-end Scrypt acceptance tests.

use cucumber::{World, given, then, when};
use scrypt_educational::{block_mix, pbkdf2, romix, salsa20};

#[derive(Debug, Default, World)]
pub struct ScryptWorld {
    password: Vec<u8>,
    salt: Vec<u8>,
    n: u32,
    r: u32,
    p: u32,
    output_len: usize,
    key: Vec<u8>,
    block: Vec<u8>,
    integer: u64,
    validation: Option<Result<(), &'static str>>,
}

#[given(expr = "the password {string} and salt {string}")]
fn given_password_and_salt(world: &mut ScryptWorld, password: String, salt: String) {
    world.password = password.into_bytes();
    world.salt = salt.into_bytes();
}

#[given(expr = "the Scrypt parameters N {int}, r {int}, p {int}, and output length {int}")]
fn given_parameters(world: &mut ScryptWorld, n: u32, r: u32, p: u32, output_len: usize) {
    world.n = n;
    world.r = r;
    world.p = p;
    world.output_len = output_len;
}

#[given(expr = "the binary block {string}")]
fn given_block(world: &mut ScryptWorld, block: String) {
    world.block = hex::decode(block).expect("scenario block must be valid hex");
}

#[given(expr = "the HMAC key {string} and message {string}")]
fn given_hmac(world: &mut ScryptWorld, key: String, message: String) {
    world.password = hex::decode(key).expect("scenario key must be valid hex");
    world.salt = message.into_bytes();
}

#[given(expr = "an HMAC key of {int} bytes each equal to {string} and message {string}")]
fn given_repeated_hmac(world: &mut ScryptWorld, length: usize, byte: String, message: String) {
    world.password = vec![u8::from_str_radix(&byte, 16).expect("valid hex byte"); length];
    world.salt = message.into_bytes();
}

#[given(expr = "a zeroed block with r {int} and last-block integer {string}")]
fn given_integer_block(world: &mut ScryptWorld, r: u32, integer: String) {
    world.r = r;
    let length = 128usize.checked_mul(r as usize).expect("block length fits");
    assert!(length >= 128, "scenario r must be positive");
    world.block = vec![0; length];
    let offset = length - 64;
    let integer = u64::from_str_radix(&integer, 16).expect("valid hex integer");
    world.block[offset..offset + 8].copy_from_slice(&integer.to_le_bytes());
}

#[when("I validate the Scrypt parameters")]
fn when_validate(world: &mut ScryptWorld) {
    world.validation = Some(scrypt_educational::validate_parameters(
        world.n, world.r, world.p,
    ));
}

#[then("the parameters should be accepted")]
fn then_valid(world: &mut ScryptWorld) {
    assert_eq!(world.validation, Some(Ok(())));
}

#[then(expr = "the parameter error should equal {string}")]
fn then_invalid(world: &mut ScryptWorld, expected: String) {
    assert_eq!(
        world
            .validation
            .expect("parameters were validated")
            .expect_err("invalid parameters"),
        expected
    );
}

#[when("I calculate HMAC-SHA256")]
fn when_hmac(world: &mut ScryptWorld) {
    world.key = pbkdf2::hmac_sha256(&world.password, &world.salt).to_vec();
}

#[when("I run single-iteration PBKDF2-HMAC-SHA256")]
fn when_pbkdf2(world: &mut ScryptWorld) {
    world.key = pbkdf2::pbkdf2_hmac_sha256(&world.password, &world.salt, world.output_len);
}

#[when("I expand the Scrypt input")]
fn when_expand(world: &mut ScryptWorld) {
    world.block = scrypt_educational::expand_input(&world.password, &world.salt, world.r, world.p);
}

#[when("I apply Salsa20/8")]
fn when_salsa(world: &mut ScryptWorld) {
    let mut block: [u8; 64] = world
        .block
        .as_slice()
        .try_into()
        .expect("Salsa20/8 needs 64 bytes");
    salsa20::salsa20_8(&mut block);
    world.block = block.to_vec();
}

#[when("I apply BlockMix")]
fn when_block_mix(world: &mut ScryptWorld) {
    world.block = block_mix::block_mix(&world.block, world.r as usize);
}

#[when("I apply Integerify")]
fn when_integerify(world: &mut ScryptWorld) {
    world.integer = romix::integerify(&world.block, world.r as usize);
}

#[then(expr = "the integer should equal {string}")]
fn then_integer(world: &mut ScryptWorld, expected: String) {
    assert_eq!(
        world.integer,
        u64::from_str_radix(&expected, 16).expect("valid hex integer")
    );
}

#[when("I apply ROMix")]
fn when_romix(world: &mut ScryptWorld) {
    romix::romix(&mut world.block, world.n as usize, world.r as usize);
}

#[when("I mix each Scrypt lane")]
fn when_lanes(world: &mut ScryptWorld) {
    let block_len = 128 * world.r as usize;
    assert_eq!(world.block.len(), block_len * world.p as usize);
    for block in world.block.chunks_exact_mut(block_len) {
        romix::romix(block, world.n as usize, world.r as usize);
    }
}

#[when("I finalize the Scrypt key")]
fn when_finalize(world: &mut ScryptWorld) {
    world.key = pbkdf2::pbkdf2_hmac_sha256(&world.password, &world.block, world.output_len);
}

#[then(expr = "the block should equal {string}")]
fn then_block(world: &mut ScryptWorld, expected: String) {
    assert_eq!(world.block, hex::decode(expected).expect("valid hex block"));
}

#[then(expr = "the expanded input should contain {int} bytes")]
fn then_expanded_len(world: &mut ScryptWorld, expected: usize) {
    assert_eq!(world.block.len(), expected);
}

#[when("I derive the Scrypt key")]
fn when_derive(world: &mut ScryptWorld) {
    world.key = scrypt_educational::derive_key(
        &world.password,
        &world.salt,
        world.n,
        world.r,
        world.p,
        world.output_len,
    );
}

#[then(expr = "the resulting key should equal {string}")]
fn then_key_equals(world: &mut ScryptWorld, expected_hex: String) {
    let expected = hex::decode(expected_hex).expect("scenario key must be valid hex");
    assert_eq!(world.key, expected);
}

#[tokio::main]
async fn main() {
    ScryptWorld::cucumber()
        .fail_on_skipped()
        .run_and_exit("features")
        .await;
}
