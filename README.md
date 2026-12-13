# Open Noice Canceling

**Free, open-source, real-time noise cancellation for everyone.**

Open Noice Canceling aims to make clear microphone audio accessible to everyone. It reduces unwanted background noise locally during calls, gaming, streaming, meetings, and recordings — without subscriptions or cloud processing.

> **Project status:** Early development. The first Windows desktop interface and experimental audio-processing engine are now available in the repository. This is not yet a production-ready virtual microphone.

## Desktop interface

The application is built with Rust and egui. It includes:

- A refreshed desktop dashboard with a live microphone input meter and animated audio visualizer.
- Session timer and a Space-key shortcut to start or stop processing.
- Visualizer toggle and reduced-motion setting.
- A desktop dashboard to start and stop the experimental audio-processing engine.
- Settings with dark and light appearance.
- Nine interface languages: English, German, Spanish, French, Italian, Dutch, Polish, Portuguese, and Turkish.
- A donation menu with PayPal and Ko-fi links.
- Local audio processing; microphone audio is not sent to a cloud service.

## Current audio prototype

- Audio input/output through [CPAL](https://github.com/RustAudio/cpal).
- Noise suppression through [nnnoiseless](https://github.com/jneem/nnnoiseless), a Rust implementation derived from RNNoise.
- Uses the system's default microphone and output device.
- Currently requires both devices to expose 48 kHz f32 audio.

**Limitations:** Device selection, sample-rate conversion, configurable suppression strength, and virtual microphone output are not implemented yet. This is an experimental audio pipeline, not a finished audio driver. Use headphones while testing to avoid feedback.

## Download for Windows

A Windows x64 executable is built automatically by GitHub Actions:

1. Open the [Actions page](https://github.com/SimonWalther-Dev/Open-Noice-Canceling/actions).
2. Select the latest successful **Windows Build** run.
3. Download the `Open-Noice-Canceling-Windows-x64` artifact.
4. Extract the ZIP and start `open-noice-canceling.exe`.

Artifacts are currently retained for 30 days. Tagged releases will be added later.

## Run from source

Install the stable Rust toolchain from [rustup.rs](https://rustup.rs/), clone the repository, then run:

```powershell
cargo run --release
```

On Windows, the application uses the default system microphone and output device. If startup reports an unsupported audio format, set both devices to 48 kHz and a format supported by the current prototype.

## Roadmap

- [x] Initial Rust audio-processing prototype using RNNoise
- [x] Desktop dashboard
- [x] Start/stop controls for the experimental audio engine
- [x] Live microphone input-level meter and animated visualizer
- [x] Session timer and Space-key start/stop shortcut
- [x] Visualizer toggle and reduced-motion option
- [x] Dark and light themes
- [x] Nine interface languages
- [x] Donation menu
- [x] Automated Windows x64 build
- [ ] Microphone and output device selection
- [ ] Sample-rate conversion and broader device format support
- [ ] Adjustable noise suppression strength
- [ ] More robust, low-latency audio buffering
- [ ] Virtual microphone output
- [ ] Linux support, then macOS support
- [ ] Installers and signed releases

## Privacy

Microphone audio is processed locally on the user's device. The application does not require an account and does not upload microphone audio. Any future feature that transmits audio or other sensitive data must be clearly documented.

## Contributing

Contributions, bug reports, ideas, and testing feedback are welcome. Please include your operating system, microphone model, and steps to reproduce audio issues when reporting bugs.

## Support the project

Open Noice Canceling is free and open source. If the project is useful to you, you can optionally support development:

- [Donate with PayPal](https://www.paypal.me/SimonWaltherDev)
- [Support on Ko-fi](https://ko-fi.com/simonwaltherdev)

Donations are optional. The application will remain free.

## License

Open Noice Canceling is licensed under the [MIT License](LICENSE).

---

**Open Noice Canceling — Better audio. No barriers.**
