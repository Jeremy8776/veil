//! The body of an app message once its signature checks out: postcard decoding and the limits
//! `check` applies never panic. (The signature itself is the frame key's and ed25519's, so
//! the fuzzer starts after it.)
#![no_main]

use libfuzzer_sys::fuzz_target;
use veil_call::AppMessage;

fuzz_target!(|data: &[u8]| {
    if let Ok((message, _)) = postcard::take_from_bytes::<AppMessage>(data) {
        let _ = message.check();
    }
});
