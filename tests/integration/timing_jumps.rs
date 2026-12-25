//! Timing-jump test for every mode: audio lost or stalled halfway through a
//! transmission (a sound-card underrun, lost network packets) moves every
//! later sync pulse off the nominal timing. The decoder must re-lock on the
//! sync pulses and follow the new timing, garbling only the few rows around
//! the jump.

use crate::common::{mean_abs_error, save_decoded, test_image};
use sstv::{Decoder, Encoder, Mode, RgbPixel, Synthesizer, modes};

const SAMPLE_RATE: u32 = 24_000;

/// How much audio is dropped or inserted: longer than every mode's sync
/// pulse, so no later sync pulse lands where the nominal timing expects it.
const JUMP: usize = SAMPLE_RATE as usize / 20;

/// Acceptable mean absolute per-channel error between original and decode.
const MAX_ERROR: f64 = 12.0;

#[test]
fn scottie_1() {
    assert_recovers_from_timing_jumps(modes::SCOTTIE_1);
}

#[test]
fn scottie_2() {
    assert_recovers_from_timing_jumps(modes::SCOTTIE_2);
}

#[test]
fn scottie_dx() {
    assert_recovers_from_timing_jumps(modes::SCOTTIE_DX);
}

#[test]
fn martin_1() {
    assert_recovers_from_timing_jumps(modes::MARTIN_1);
}

#[test]
fn martin_2() {
    assert_recovers_from_timing_jumps(modes::MARTIN_2);
}

#[test]
fn robot_36() {
    assert_recovers_from_timing_jumps(modes::ROBOT_36);
}

#[test]
fn robot_72() {
    assert_recovers_from_timing_jumps(modes::ROBOT_72);
}

#[test]
fn wrasse_sc2_180() {
    assert_recovers_from_timing_jumps(modes::WRASSE_SC2_180);
}

#[test]
fn pasokon_p3() {
    assert_recovers_from_timing_jumps(modes::PASOKON_P3);
}

#[test]
fn pasokon_p5() {
    assert_recovers_from_timing_jumps(modes::PASOKON_P5);
}

#[test]
fn pasokon_p7() {
    assert_recovers_from_timing_jumps(modes::PASOKON_P7);
}

#[test]
fn pd_50() {
    assert_recovers_from_timing_jumps(modes::PD_50);
}

#[test]
fn pd_90() {
    assert_recovers_from_timing_jumps(modes::PD_90);
}

#[test]
fn pd_120() {
    assert_recovers_from_timing_jumps(modes::PD_120);
}

#[test]
fn pd_160() {
    assert_recovers_from_timing_jumps(modes::PD_160);
}

#[test]
fn pd_180() {
    assert_recovers_from_timing_jumps(modes::PD_180);
}

#[test]
fn pd_240() {
    assert_recovers_from_timing_jumps(modes::PD_240);
}

#[test]
fn pd_290() {
    assert_recovers_from_timing_jumps(modes::PD_290);
}

/// Encode an image, then decode it back twice: once with audio dropped
/// halfway through, which moves every later sync pulse earlier, and once
/// with silence inserted there, which moves them later.
fn assert_recovers_from_timing_jumps(mode: Mode) {
    let image = test_image(mode);
    let samples = encode(mode, &image);
    let middle = samples.len() / 2;

    let mut samples_with_audio_dropped = samples.clone();
    samples_with_audio_dropped.drain(middle..middle + JUMP);

    let mut samples_with_silence_inserted = samples;
    samples_with_silence_inserted.splice(middle..middle, vec![0; JUMP]);

    assert_decodes(
        &format!("{mode:?}-dropped"),
        samples_with_audio_dropped,
        mode,
        &image,
    );
    assert_decodes(
        &format!("{mode:?}-inserted"),
        samples_with_silence_inserted,
        mode,
        &image,
    );
}

fn encode(mode: Mode, image: &[RgbPixel]) -> Vec<i16> {
    let encoder = Encoder::new(mode, image.iter().copied()).expect("construct encoder");
    Synthesizer::new(encoder, SAMPLE_RATE).collect()
}

/// Decode `samples`, expecting a complete image in the given mode close to
/// `image`. The decoded image is saved as `name`.
fn assert_decodes(name: &str, samples: Vec<i16>, mode: Mode, image: &[RgbPixel]) {
    let image_decoded = Decoder::new(samples.into_iter(), SAMPLE_RATE)
        .decode()
        .expect("an image");
    save_decoded(name, &image_decoded);

    assert_eq!(image_decoded.mode(), mode);
    assert!(image_decoded.complete(), "image should decode completely");
    let error = mean_abs_error(image, image_decoded.pixels());
    assert!(error < MAX_ERROR, "mean abs error {error} too high");
}
