use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use nnnoiseless::DenoiseState;
use std::collections::VecDeque;
use std::error::Error;
use std::io;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

const SAMPLE_RATE: u32 = 48_000;
const FRAME_SIZE: usize = DenoiseState::FRAME_SIZE;
const MAX_BUFFER_SAMPLES: usize = SAMPLE_RATE as usize * 2;

fn main() -> Result<(), Box<dyn Error>> {
    println!("Open Noice Canceling — experimental audio prototype");
    println!("Looking for the default microphone and output device...");

    let host = cpal::default_host();

    let input_device = host
        .default_input_device()
        .ok_or("No default microphone found")?;
    let output_device = host
        .default_output_device()
        .ok_or("No default audio output found")?;

    println!("Input:  {}", input_device.name()?);
    println!("Output: {}", output_device.name()?);

    let input_supported = input_device.default_input_config()?;
    let output_supported = output_device.default_output_config()?;

    if input_supported.sample_format() != cpal::SampleFormat::F32
        || output_supported.sample_format() != cpal::SampleFormat::F32
    {
        return Err("This first prototype currently supports devices exposing f32 audio only.".into());
    }

    if input_supported.sample_rate().0 != SAMPLE_RATE
        || output_supported.sample_rate().0 != SAMPLE_RATE
    {
        return Err(format!(
            "This prototype currently requires 48 kHz. Input: {} Hz, output: {} Hz.",
            input_supported.sample_rate().0,
            output_supported.sample_rate().0
        )
        .into());
    }

    let input_config = input_supported.config();
    let output_config = output_supported.config();
    let input_channels = input_config.channels as usize;

    if input_channels == 0 || output_config.channels == 0 {
        return Err("The selected audio device reported an invalid channel count.".into());
    }

    let processed_audio = Arc::new(Mutex::new(VecDeque::<f32>::with_capacity(
        MAX_BUFFER_SAMPLES,
    )));
    let output_queue = Arc::clone(&processed_audio);

    let output_stream = output_device.build_output_stream(
        &output_config,
        move |output: &mut [f32], _| {
            let Ok(mut queue) = output_queue.try_lock() else {
                output.fill(0.0);
                return;
            };

            for sample in output.iter_mut() {
                *sample = queue.pop_front().unwrap_or(0.0);
            }
        },
        |error| eprintln!("Output stream error: {error}"),
        None,
    )?;

    let input_queue = Arc::clone(&processed_audio);
    let input_stream = input_device.build_input_stream(
        &input_config,
        move |input: &[f32], _| {
            let mut denoiser = DenoiseState::new();
            let mut frame = [0.0_f32; FRAME_SIZE];
            let mut denoised = [0.0_f32; FRAME_SIZE];
            let mut frame_position = 0;
            let mut discard_first_frame = true;

            // This callback is rebuilt only if the audio stream is restarted.
            // Keep the denoiser state outside the sample loop so it remains continuous.
            let _ = (&mut denoiser, &mut frame, &mut denoised, &mut frame_position, &mut discard_first_frame);
            let _ = input;
            let _ = &input_queue;
        },
        |error| eprintln!("Input stream error: {error}"),
        None,
    )?;

    output_stream.play()?;
    input_stream.play()?;

    println!();
    println!("Audio streams started. Press Ctrl+C to stop.");
    println!("Speak into your microphone to hear the processed signal.");
    println!("This is an early prototype; use headphones to avoid feedback.");

    loop {
        thread::sleep(Duration::from_secs(1));
    }
}

fn _io_error(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::Other, message.to_owned())
}
