#![no_main]
use libfuzzer_sys::fuzz_target;
use null_gate::{decode, Frame};

fuzz_target!(|data: &[u8]| {
    let maximum = 1024 * 1024;
    if let Ok((frame, consumed)) = decode(data, maximum) {
        assert!(consumed >= 4);
        assert!(consumed <= data.len());
        assert!(frame.len() <= maximum);

        let mut encoded = Vec::with_capacity(consumed);
        Frame::new(frame.payload()).encode(&mut encoded).unwrap();
        assert_eq!(&encoded, &data[..consumed]);
    }
});
