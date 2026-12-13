use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use nnnoiseless::DenoiseState;
use std::collections::VecDeque;
use std::error::Error;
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
    let output_channels = output_config.channels as usize;

    let output_stream = output_device.build_output_stream(
        &output_config,
        move |output: &mut [f32], _| {
            let Ok(mut queue) = output_queue.try_lock() else {
                output.fill(0.0);
                return;
            };

            for output_frame in output.chunks_mut(output_channels) {
                let mono_sample = queue.pop_front().unwrap_or(0.0);
                output_frame.fill(mono_sample);
            }
        },
        |error| eprintln!("Output stream error: {error}"),
        None,
    )?;

    let input_queue = Arc::clone(&processed_audio);
    let mut denoiser = DenoiseState::new();
    let mut frame = [0.0_f32; FRAME_SIZE];
    let mut denoised = [0.0_f32; FRAME_SIZE];
    let mut frame_position = 0;
    let mut discard_first_frame = true;

    let input_stream = input_device.build_input_stream(
        &input_config,
        move |input: &[f32], _| {
            for samples in input.chunks(input_channels) {
                let mono_sample =
                    samples.iter().copied().sum::<f32>() / input_channels as f32;

                // RNNoise expects f32 values scaled like signed 16-bit PCM.
                frame[frame_position] = mono_sample * i16::MAX as f32;
                frame_position += 1;

                if frame_position == FRAME_SIZE {
                    denoiser.process_frame(&mut denoised, &frame);
                    frame_position = 0;

                    // RNNoise's first frame can contain fade-in artifacts.
                    if discard_first_frame {
                        discard_first_frame = false;
                        continue;
                    }

                    if let Ok(mut queue) = input_queue.try_lock() {
                        while queue.len() + FRAME_SIZE > MAX_BUFFER_SAMPLES {
                            queue.pop_front();
                        }

                        for sample in denoised {
                            queue.push_back(sample / i16::MAX as f32);
                        }
                    }
                }
            }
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
