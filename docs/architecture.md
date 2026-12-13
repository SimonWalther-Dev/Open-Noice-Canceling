# Technical architecture

## Initial target

The first milestone targets Windows 10/11. The core audio processing is kept separate from the operating-system audio backend so additional platforms can be added later.

## Initial technology choices

- **Rust** for the application and processing pipeline.
- **CPAL** for audio input/output. It provides platform backends including WASAPI on Windows, ALSA on Linux, and CoreAudio on macOS.
- **nnnoiseless (RNNoise)** as the first noise-suppression engine. It is a Rust implementation derived from Xiph's RNNoise project.

## Processing flow

```text
Microphone
   |
   v
Audio input backend (CPAL)
   |
   v
Format / channel conversion
   |
   v
Noise suppression (nnnoiseless)
   |
   v
Output buffer
   |
   v
Audio output backend (CPAL)
   |
   v
Headphones / speakers
```

## Important prototype limitations

The first prototype is deliberately small. It is not yet a production virtual microphone.

- The first processing engine expects 48 kHz mono frames of 480 samples.
- The initial device path uses the system's default input and output devices.
- A dedicated virtual microphone will require a separate routing solution; on Windows, a production virtual device generally means a driver or a supported virtual-audio integration.
- Real-time callbacks must eventually use bounded, lock-free or carefully designed buffers. The first prototype is for validating the audio path, not a final low-latency implementation.
- Device format negotiation, resampling, channel mapping, settings, and robust error handling are future work.

## Platform plan

1. Windows: validate capture, processing, and playback.
2. Linux: add and test the appropriate CPAL backend and packaging.
3. macOS: add and test CoreAudio support.

The shared processing code should not contain platform-specific device code.
