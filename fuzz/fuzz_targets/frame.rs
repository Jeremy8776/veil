//! An encrypted media frame from a peer: any packet is refused or opened without a panic, and a
//! frame the sender sealed opens to the same bytes.
#![no_main]

use libfuzzer_sys::fuzz_target;
use veil_security::frame::{FrameReceiver, FrameSender, frame_id, frame_layer};

const SECRET: [u8; 32] = [7; 32];

fuzz_target!(|data: &[u8]| {
    let _ = frame_layer(data);
    let _ = frame_id(data);

    let mut receiver = FrameReceiver::new(&SECRET, 1).unwrap();
    let _ = receiver.decrypt(data);
    if let Ok(frame) = receiver.decrypt_signed(data) {
        let _ = receiver.confirm_signed(&frame);
    }

    let mut sender = FrameSender::new(&SECRET, 1, 3).unwrap();
    if let Ok(packet) = sender.encrypt(data) {
        let mut receiver = FrameReceiver::new(&SECRET, 1).unwrap();
        let (index, plain) = receiver.decrypt(&packet).expect("a sealed frame opens");
        assert_eq!(index, 3);
        assert_eq!(plain, data);
    }
});
